//! Peças de cenário que mexem: moitas, árvores, flores, capim e samambaias
//! balançam com o vento o tempo todo (fogo e água no ritmo deles) e sacodem quando alguém encosta (o
//! gato ou um monstro). Os quadros vêm de tools/cenario (cenario_dados.rs).
//! Cada peça do mapa com o mesmo nome (e o mesmo tamanho) de uma arte daqui
//! é desenhada com os quadros dela no lugar da imagem parada.
use std::sync::OnceLock;

#[path = "cenario_dados.rs"]
mod dados;
pub use dados::{Arte, ARTES, PAL, SACODE_T, VENTO_T};
use dados::{BYTES, QUADROS, ZIP};

static RAW: OnceLock<Vec<u16>> = OnceLock::new();

fn raw() -> &'static [u16] {
    RAW.get_or_init(|| {
        let v = miniz_oxide::inflate::decompress_to_vec_zlib(ZIP).unwrap_or_default();
        if v.len() == BYTES {
            v.chunks_exact(2)
                .map(|b| u16::from_le_bytes([b[0], b[1]]))
                .collect()
        } else {
            Vec::new()
        }
    })
}

/// O jeito de mexer de uma peça do mapa.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mexe {
    pub arte: u16,
    /// Defasagem do vento (0..1), pra moitas vizinhas não balançarem juntas.
    pub fase: f32,
    /// Quando foi a última sacudida (no relógio do cômodo) e pra que lado.
    pub kick: f64,
    pub lado: i8,
}

/// A arte com esse nome e tamanho (a peça do mapa pode ser uma comprada
/// antiga com o mesmo nome: aí fica parada).
pub fn arte(nome: &str, w: i32, h: i32) -> Option<u16> {
    ARTES
        .iter()
        .position(|a| a.nome == nome && a.w == w && a.h == h)
        .map(|i| i as u16)
}

impl Mexe {
    pub fn new(arte: u16, x: i32, y: i32) -> Mexe {
        // Defasagem pela posição: a "onda" de vento atravessa o mapa.
        let fase = ((x as f32 * 0.0041 + y as f32 * 0.0023)
            + ((x * 7 + y * 13) % 17) as f32 * 0.013)
            .fract();
        Mexe {
            arte,
            fase,
            kick: -99.0,
            lado: 1,
        }
    }

    pub fn arte(&self) -> &'static Arte {
        &ARTES[self.arte as usize]
    }

    /// Sacode (se não estiver sacudindo há pouco).
    pub fn empurra(&mut self, t: f64, lado: i8) -> bool {
        if self.arte().sacode_d.is_empty() || t - self.kick < SACODE_T * 0.7 {
            return false;
        }
        self.kick = t;
        self.lado = if lado < 0 { -1 } else { 1 };
        true
    }

    /// Índice do quadro na hora `t`.
    pub fn quadro_id(&self, t: f64) -> u16 {
        let a = self.arte();
        let d = t - self.kick;
        if d >= 0.0 && d < SACODE_T && !a.sacode_d.is_empty() {
            let l = if self.lado < 0 {
                a.sacode_e
            } else {
                a.sacode_d
            };
            let k = ((d / SACODE_T) * l.len() as f64) as usize;
            return l[k.min(l.len() - 1)];
        }
        let n = a.vento.len();
        let k = ((t / a.periodo + self.fase as f64).rem_euclid(1.0) * n as f64) as usize;
        a.vento[k.min(n - 1)]
    }

    /// Os índices de cor (0 = vazio) do quadro, linha por linha (w x h).
    pub fn quadro(&self, t: f64) -> &'static [u16] {
        let a = self.arte();
        let r = raw();
        let s = QUADROS[self.quadro_id(t) as usize] as usize;
        let n = (a.w * a.h) as usize;
        r.get(s..s + n).unwrap_or(&[])
    }
}

/// A cor (0xRRGGBB) de um índice.
pub fn cor(i: u16) -> u32 {
    PAL[i as usize]
}
