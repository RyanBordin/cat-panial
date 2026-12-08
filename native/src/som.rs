//! Sons do Prismo: um sintetizador 8-bit pequeno, sem arquivos de áudio.
//! Cada som é uma lista de notas (onda, altura, envelope); as músicas também
//! (veja `musica.rs`). O `Mixer` soma o que está tocando e entrega amostras
//! para o sistema (waveOut no Windows, PulseAudio/ALSA no Linux).

use std::f32::consts::TAU;

pub const TAXA: u32 = 44_100;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Onda {
    /// Pulso com a largura dada (0.5 = quadrada, 0.25 e 0.125 mais finas).
    Pulso(f32),
    Triangulo,
    Serra,
    Seno,
    /// Ruído em degraus: a "altura" é a velocidade dos degraus.
    Ruido,
}

#[derive(Clone, Copy, Debug)]
pub struct Nota {
    /// Início e duração (sustentada) em segundos; `rel` é o fim depois disso.
    pub t: f32,
    pub dur: f32,
    pub f0: f32,
    /// Altura no fim (desliza de `f0` até `f1` ao longo de dur + rel).
    pub f1: f32,
    pub onda: Onda,
    pub vol: f32,
    pub ataque: f32,
    pub queda: f32,
    pub sus: f32,
    pub rel: f32,
    /// Vibrato: profundidade em semitons e velocidade em Hz.
    pub vib: f32,
    pub vib_hz: f32,
}

impl Nota {
    pub const fn new(t: f32, dur: f32, f: f32, onda: Onda, vol: f32) -> Nota {
        Nota {
            t,
            dur,
            f0: f,
            f1: f,
            onda,
            vol,
            ataque: 0.004,
            queda: 0.0,
            sus: 1.0,
            rel: 0.03,
            vib: 0.0,
            vib_hz: 5.5,
        }
    }
    pub const fn ate(mut self, f1: f32) -> Nota {
        self.f1 = f1;
        self
    }
    pub const fn env(mut self, ataque: f32, queda: f32, sus: f32, rel: f32) -> Nota {
        self.ataque = ataque;
        self.queda = queda;
        self.sus = sus;
        self.rel = rel;
        self
    }
    pub const fn vibrato(mut self, semitons: f32, hz: f32) -> Nota {
        self.vib = semitons;
        self.vib_hz = hz;
        self
    }
    pub fn fim(&self) -> f32 {
        self.t + self.dur + self.rel
    }

    fn envelope(&self, t: f32) -> f32 {
        let a = if t < self.ataque {
            t / self.ataque.max(1e-5)
        } else if self.queda > 0.0 {
            let k = ((t - self.ataque) / self.queda).min(8.0);
            self.sus + (1.0 - self.sus) * (-k * 1.6).exp()
        } else {
            1.0
        };
        if t > self.dur {
            let r = 1.0 - (t - self.dur) / self.rel.max(1e-5);
            a.min(self.nivel_em(self.dur)) * r.max(0.0)
        } else {
            a
        }
    }
    fn nivel_em(&self, t: f32) -> f32 {
        if t < self.ataque {
            t / self.ataque.max(1e-5)
        } else if self.queda > 0.0 {
            let k = ((t - self.ataque) / self.queda).min(8.0);
            self.sus + (1.0 - self.sus) * (-k * 1.6).exp()
        } else {
            1.0
        }
    }

    /// Fase (em ciclos) e frequência no instante `t` desde o início da nota.
    fn fase(&self, t: f32) -> (f32, f32) {
        let l = (self.dur + self.rel).max(1e-4);
        let (mut fase, mut f) = if (self.f1 - self.f0).abs() < 1e-3 {
            (self.f0 * t, self.f0)
        } else {
            let r = self.f1 / self.f0;
            let lr = r.ln();
            let p = r.powf((t / l).min(1.0));
            let mut fase = self.f0 * l * (p - 1.0) / lr;
            if t > l {
                fase += self.f1 * (t - l);
            }
            (fase, self.f0 * p)
        };
        if self.vib > 0.0 {
            // O vibrato entra devagar, como num instrumento de verdade.
            let entra = ((t - 0.12) / 0.25).clamp(0.0, 1.0);
            let prof = (2f32.powf(self.vib / 12.0) - 1.0) * f * entra;
            fase += prof / (TAU * self.vib_hz) * (TAU * self.vib_hz * t).sin();
            f += prof * (TAU * self.vib_hz * t).cos();
        }
        (fase, f)
    }

    /// A amostra da nota `t` segundos depois do início dela.
    pub fn amostra(&self, t: f32) -> f32 {
        if t < 0.0 || t > self.dur + self.rel {
            return 0.0;
        }
        let (fase, f) = self.fase(t);
        let dt = f / TAXA as f32;
        let p = fase.fract();
        let v = match self.onda {
            Onda::Pulso(w) => {
                let mut v = if p < w { 1.0 } else { -1.0 };
                v += blep(p, dt);
                v -= blep((p - w + 1.0).fract(), dt);
                v - (2.0 * w - 1.0)
            }
            Onda::Triangulo => {
                // Triângulo em 16 degraus, como nos consoles antigos.
                let tri = if p < 0.5 {
                    4.0 * p - 1.0
                } else {
                    3.0 - 4.0 * p
                };
                (tri * 7.5).round() / 7.5
            }
            Onda::Serra => 2.0 * p - 1.0 - blep(p, dt),
            Onda::Seno => (TAU * p).sin(),
            Onda::Ruido => {
                let n = fase as u32;
                let h = n.wrapping_mul(0x9E37_79B1) ^ (n >> 15).wrapping_mul(0x85EB_CA77);
                let h = (h ^ (h >> 13)).wrapping_mul(0xC2B2_AE3D);
                (h >> 8) as f32 / (1u32 << 23) as f32 - 1.0
            }
        };
        v * self.envelope(t) * self.vol
    }
}

/// Correção PolyBLEP: tira o chiado (aliasing) das quinas do pulso e da serra.
fn blep(p: f32, dt: f32) -> f32 {
    if dt <= 0.0 {
        return 0.0;
    }
    if p < dt {
        let x = p / dt;
        x + x - x * x - 1.0
    } else if p > 1.0 - dt {
        let x = (p - 1.0) / dt;
        x * x + x + x + 1.0
    } else {
        0.0
    }
}

/// Frequência de uma nota MIDI (69 = Lá 440).
pub fn hz(midi: f32) -> f32 {
    440.0 * 2f32.powf((midi - 69.0) / 12.0)
}

/// Um som pronto: as notas ordenadas pelo início, e quanto dura.
#[derive(Clone, Debug, Default)]
pub struct Som {
    pub notas: Vec<Nota>,
    pub dur: f32,
    /// Música: volta para `laco` ao chegar em `dur`.
    pub laco: Option<f32>,
    /// Quanto de eco (0 a 1): as músicas usam para ficar macias.
    pub eco: f32,
}

impl Som {
    pub fn new(mut notas: Vec<Nota>) -> Som {
        notas.sort_by(|a, b| a.t.total_cmp(&b.t));
        let dur = notas.iter().map(|n| n.fim()).fold(0.0, f32::max);
        Som {
            notas,
            dur,
            laco: None,
            eco: 0.0,
        }
    }

    /// Renderiza o som inteiro (para as prévias e os testes).
    pub fn render(&self, segundos: f32) -> Vec<f32> {
        let mut m = Mixer::new();
        m.vol_musica = 1.0;
        m.vol_efeitos = 1.0;
        if self.laco.is_some() {
            m.musica(self.clone());
        } else {
            m.tocar_som(self.clone(), 1.0);
        }
        let n = (segundos * TAXA as f32) as usize;
        let mut out = vec![0.0; n];
        m.preenche(&mut out);
        out
    }
}

struct Tocando {
    som: std::sync::Arc<Som>,
    pos: usize,
    vol: f32,
    /// Notas que já acabaram (antes daqui) e a próxima a começar.
    ini: usize,
    prox: usize,
    vivas: Vec<usize>,
}

impl Tocando {
    fn new(som: std::sync::Arc<Som>, vol: f32) -> Tocando {
        Tocando {
            som,
            pos: 0,
            vol,
            ini: 0,
            prox: 0,
            vivas: Vec::new(),
        }
    }
    fn reinicia(&mut self, t: f32) {
        self.pos = (t * TAXA as f32) as usize;
        self.ini = 0;
        self.prox = 0;
        self.vivas.clear();
        // Notas que começaram antes do laço e ainda soam.
        for (i, n) in self.som.notas.iter().enumerate() {
            if n.t <= t {
                if n.fim() > t {
                    self.vivas.push(i);
                }
                self.prox = i + 1;
            } else {
                break;
            }
        }
    }
    /// Soma `out.len()` amostras; diz se acabou.
    fn soma(&mut self, out: &mut [f32], vol: f32) -> bool {
        let taxa = TAXA as f32;
        for o in out.iter_mut() {
            let t = self.pos as f32 / taxa;
            if let Some(l) = self.som.laco {
                if t >= self.som.dur {
                    self.reinicia(l);
                    // Notas que passavam do fim tocam por cima do recomeço.
                    continue;
                }
            } else if t >= self.som.dur {
                return true;
            }
            while self.prox < self.som.notas.len() && self.som.notas[self.prox].t <= t {
                self.vivas.push(self.prox);
                self.prox += 1;
            }
            let mut s = 0.0;
            let notas = &self.som.notas;
            self.vivas.retain(|&i| {
                let n = &notas[i];
                if t > n.fim() {
                    return false;
                }
                s += n.amostra(t - n.t);
                true
            });
            *o += s * self.vol * vol;
            self.pos += 1;
        }
        let _ = self.ini;
        false
    }
}

/// Junta os efeitos e a música numa saída só.
pub struct Mixer {
    efeitos: Vec<Tocando>,
    musica: Option<Tocando>,
    /// A música anterior sumindo enquanto a nova entra.
    saindo: Option<(Tocando, f32)>,
    entrando: f32,
    pub vol_musica: f32,
    pub vol_efeitos: f32,
    eco: Vec<f32>,
    eco_pos: usize,
    eco_q: f32,
    passa_baixa: f32,
    buf: Vec<f32>,
}

impl Default for Mixer {
    fn default() -> Self {
        Mixer::new()
    }
}

impl Mixer {
    pub fn new() -> Mixer {
        Mixer {
            efeitos: Vec::new(),
            musica: None,
            saindo: None,
            entrando: 1.0,
            vol_musica: 0.55,
            vol_efeitos: 0.8,
            eco: vec![0.0; (TAXA as f32 * 0.33) as usize],
            eco_pos: 0,
            eco_q: 0.0,
            passa_baixa: 0.0,
            buf: Vec::new(),
        }
    }

    pub fn tocar_som(&mut self, som: Som, vol: f32) {
        self.tocar(std::sync::Arc::new(som), vol);
    }

    pub fn tocar(&mut self, som: std::sync::Arc<Som>, vol: f32) {
        // Muitos sons iguais ao mesmo tempo viram barulho: corta os mais velhos.
        if self.efeitos.len() >= 24 {
            self.efeitos.remove(0);
        }
        self.efeitos.push(Tocando::new(som, vol));
    }

    /// Troca a música, com a antiga sumindo em meio segundo.
    pub fn musica(&mut self, som: Som) {
        self.musica_arc(std::sync::Arc::new(som));
    }

    pub fn musica_arc(&mut self, som: std::sync::Arc<Som>) {
        if let Some(m) = &self.musica {
            if std::sync::Arc::ptr_eq(&m.som, &som) {
                return;
            }
        }
        self.eco_q = som.eco;
        let nova = Tocando::new(som, 1.0);
        if let Some(velha) = self.musica.replace(nova) {
            self.saindo = Some((velha, 1.0));
            self.entrando = 0.0;
        }
    }

    pub fn para_musica(&mut self) {
        if let Some(velha) = self.musica.take() {
            self.saindo = Some((velha, 1.0));
        }
    }

    pub fn tocando_musica(&self) -> bool {
        self.musica.is_some()
    }

    pub fn preenche(&mut self, out: &mut [f32]) {
        for o in out.iter_mut() {
            *o = 0.0;
        }
        let n = out.len();
        self.buf.resize(n, 0.0);
        // Música (com eco e um passa-baixa leve, para ficar macia).
        for b in self.buf.iter_mut() {
            *b = 0.0;
        }
        if let Some(m) = &mut self.musica {
            m.soma(&mut self.buf, 1.0);
        }
        let passo = 1.0 / (0.6 * TAXA as f32);
        if self.entrando < 1.0 {
            for b in self.buf.iter_mut() {
                *b *= self.entrando;
                self.entrando = (self.entrando + passo).min(1.0);
            }
        }
        if let Some((s, g)) = &mut self.saindo {
            let mut tmp = vec![0.0; n];
            s.soma(&mut tmp, 1.0);
            for (b, x) in self.buf.iter_mut().zip(tmp) {
                *b += x * *g;
                *g = (*g - passo).max(0.0);
            }
            if *g <= 0.0 {
                self.saindo = None;
            }
        }
        let a = 0.45;
        for (o, b) in out.iter_mut().zip(self.buf.iter()) {
            self.passa_baixa += a * (*b - self.passa_baixa);
            let seco = self.passa_baixa;
            let e = self.eco[self.eco_pos];
            self.eco[self.eco_pos] = seco + e * 0.38;
            self.eco_pos = (self.eco_pos + 1) % self.eco.len();
            *o += (seco + e * self.eco_q) * self.vol_musica;
        }
        // Efeitos.
        let vol = self.vol_efeitos;
        self.efeitos.retain_mut(|t| !t.soma(out, vol));
        // Limitador suave: nunca estoura.
        for o in out.iter_mut() {
            *o = (*o * 0.9).tanh();
        }
    }
}

/// Escreve um WAV mono 16 bits (para as prévias).
pub fn wav(amostras: &[f32]) -> Vec<u8> {
    let dados = amostras.len() as u32 * 2;
    let mut v = Vec::with_capacity(44 + dados as usize);
    v.extend_from_slice(b"RIFF");
    v.extend_from_slice(&(36 + dados).to_le_bytes());
    v.extend_from_slice(b"WAVEfmt ");
    v.extend_from_slice(&16u32.to_le_bytes());
    v.extend_from_slice(&1u16.to_le_bytes());
    v.extend_from_slice(&1u16.to_le_bytes());
    v.extend_from_slice(&TAXA.to_le_bytes());
    v.extend_from_slice(&(TAXA * 2).to_le_bytes());
    v.extend_from_slice(&2u16.to_le_bytes());
    v.extend_from_slice(&16u16.to_le_bytes());
    v.extend_from_slice(b"data");
    v.extend_from_slice(&dados.to_le_bytes());
    for &a in amostras {
        let s = (a.clamp(-1.0, 1.0) * 32767.0) as i16;
        v.extend_from_slice(&s.to_le_bytes());
    }
    v
}
