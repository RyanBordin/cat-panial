//! Liga o jogo ao som: guarda os sons prontos, toca os efeitos que a
//! casinha e os menus pedem e troca a música conforme o lugar.
//! O mixer fica num lugar só (`mixer()`); o fio de som do sistema (veja
//! `win/saida.rs` e `linux/saida.rs`) pede amostras a ele.

use crate::efeitos::{self, Efeito};
use crate::musica::{self, Tema};
use crate::som::{Mixer, Som};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

static MIXER: OnceLock<Arc<Mutex<Mixer>>> = OnceLock::new();

pub fn mixer() -> Arc<Mutex<Mixer>> {
    MIXER
        .get_or_init(|| Arc::new(Mutex::new(Mixer::new())))
        .clone()
}

/// Preenche `out` com o som de agora (16 bits, mono, `som::TAXA`).
pub fn preenche(out: &mut [i16], buf: &mut Vec<f32>) {
    buf.resize(out.len(), 0.0);
    if let Ok(mut m) = mixer().lock() {
        m.preenche(buf);
    } else {
        buf.iter_mut().for_each(|b| *b = 0.0);
    }
    for (o, b) in out.iter_mut().zip(buf.iter()) {
        *o = (b.clamp(-1.0, 1.0) * 32767.0) as i16;
    }
}

/// Volume de 0 a 4 no menu → ganho (curva de ouvido, não linear).
pub fn ganho(v: u8) -> f32 {
    [0.0, 0.12, 0.3, 0.55, 0.85][v.min(4) as usize]
}

#[derive(Default)]
pub struct Tocador {
    efeitos: HashMap<Efeito, Arc<Som>>,
    temas: HashMap<Tema, Arc<Som>>,
    ultimo: HashMap<Efeito, Instant>,
    tema: Option<Tema>,
}

impl Tocador {
    pub fn new() -> Tocador {
        Tocador::default()
    }

    pub fn volumes(&mut self, musica: u8, efeitos: u8) {
        if let Ok(mut m) = mixer().lock() {
            m.vol_musica = ganho(musica);
            m.vol_efeitos = ganho(efeitos) * 1.1;
        }
    }

    /// Toca os efeitos pedidos. O mesmo efeito repetido em menos de 60 ms
    /// toca uma vez só (escudo segurando vários golpes, vários acertos).
    pub fn toca(&mut self, pedidos: impl IntoIterator<Item = Efeito>) {
        let agora = Instant::now();
        let mut novos = Vec::new();
        for e in pedidos {
            let perto = self.ultimo.get(&e).map_or(false, |t| {
                agora.duration_since(*t) < Duration::from_millis(60)
            });
            if perto {
                continue;
            }
            self.ultimo.insert(e, agora);
            let som = self
                .efeitos
                .entry(e)
                .or_insert_with(|| Arc::new(efeitos::som(e)))
                .clone();
            // Passos e braçadas mais baixinhos que o resto.
            let vol = match e {
                Efeito::PassoGrama | Efeito::PassoPedra | Efeito::PassoMadeira | Efeito::Nadar => {
                    0.7
                }
                _ => 1.0,
            };
            novos.push((som, vol));
        }
        if novos.is_empty() {
            return;
        }
        if let Ok(mut m) = mixer().lock() {
            for (s, v) in novos {
                m.tocar(s, v);
            }
        }
    }

    /// Troca a música (None: silêncio). Montar um tema leva um instante,
    /// então cada um é montado uma vez só.
    pub fn musica(&mut self, t: Option<Tema>) {
        if t == self.tema {
            return;
        }
        self.tema = t;
        let som = t.map(|t| {
            self.temas
                .entry(t)
                .or_insert_with(|| Arc::new(musica::som(t)))
                .clone()
        });
        if let Ok(mut m) = mixer().lock() {
            match som {
                Some(s) => m.musica_arc(s),
                None => m.para_musica(),
            }
        }
    }
}
