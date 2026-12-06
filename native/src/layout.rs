// Como um quadro vira pixels dentro da janelinha do gato, e qual ponto da
// janela corresponde à posição do gato no mundo.

use crate::frames::{BELOW, FRAMES, HANG_SCRUFF_ROW};
use std::collections::HashMap;
use std::sync::OnceLock;

/// Tamanho da janela do gato, em pixels do desenho.
pub const CW: i32 = 24;
pub const CH: i32 = 24;
const CENTER: i32 = 12;
/// Linha do chão: as patas ficam logo acima dela. As linhas de baixo são
/// para o rabo pendurado na frente da janela.
const GROUND: i32 = 19;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    Stand,
    Climb,
    Ceiling,
    Scruff,
    Tail,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Pose {
    pub frame: &'static str,
    pub face: i32,
    pub mode: Mode,
    pub shear: f64,
    /// Dormindo: em que ponto da animação do "zzz" está (-1 = sem zzz).
    pub zzz: i32,
}

struct Frame {
    w: i32,
    h: i32,
    /// Linhas abaixo do chão.
    below: i32,
    /// Pixels e a cor de cada um (índice na paleta da pelagem).
    px: Vec<(i32, i32, u8)>,
}

/// Os quadros de uma skin. `k` é quantos pixels do desenho cabem em um
/// pixel da skin simples (a detalhada tem o dobro de resolução).
pub struct Table {
    pub k: i32,
    frames: HashMap<&'static str, Frame>,
    scruff_row: i32,
}

/// Manchas da tricolor na skin simples: 0 = fundo, 1 = preto, 2 = marrom.
fn patch(x: i32, y: i32, w: i32, h: i32) -> u8 {
    let (fx, fy) = (x as f64 / w as f64, y as f64 / h as f64);
    if (fx - 0.3).powi(2) + (fy - 0.5).powi(2) * 0.6 < 0.04
        || (fx - 0.05).powi(2) + fy.powi(2) < 0.03
    {
        1
    } else if (fx - 0.75).powi(2) * 1.2 + (fy - 0.15).powi(2) < 0.035 {
        2
    } else {
        0
    }
}

fn add_climb(t: &mut HashMap<&'static str, Frame>) {
    // Escalando: o quadro de andar deitado de lado, com as patas na parede
    // (à direita do gato quando face = 1) e a cabeça para cima.
    for (k, name) in ["climb1", "climb2", "climb3", "climb4"].iter().enumerate() {
        let Some(f) = t.get(["walk1", "walk2", "walk3", "walk4"][k]) else {
            continue;
        };
        let c = Frame {
            w: f.h,
            h: f.w,
            below: 0,
            px: f.px.iter().map(|&(x, y, v)| (y, f.w - 1 - x, v)).collect(),
        };
        t.insert(*name, c);
    }
}

impl Table {
    /// A skin simples (os quadros de '#'), com as manchas da tricolor.
    pub fn simple() -> &'static Table {
        static T: OnceLock<Table> = OnceLock::new();
        T.get_or_init(|| {
            let mut t = HashMap::new();
            for (name, rows) in FRAMES {
                let w = rows.iter().map(|r| r.len() as i32).max().unwrap_or(0);
                let h = rows.len() as i32;
                let mut px = Vec::new();
                for (y, r) in rows.iter().enumerate() {
                    for (x, c) in r.bytes().enumerate() {
                        if c == b'#' {
                            let (x, y) = (x as i32, y as i32);
                            px.push((x, y, patch(x, y, w, h)));
                        }
                    }
                }
                let below = BELOW.iter().find(|b| b.0 == *name).map_or(0, |b| b.1);
                t.insert(*name, Frame { w, h, below, px });
            }
            add_climb(&mut t);
            Table {
                k: 1,
                frames: t,
                scruff_row: HANG_SCRUFF_ROW,
            }
        })
    }

    /// A skin detalhada de uma pelagem, se o exe tem o pacote.
    pub fn detailed(coat: &str) -> Option<&'static Table> {
        use std::sync::Mutex;
        static T: OnceLock<Mutex<HashMap<&'static str, &'static Table>>> = OnceLock::new();
        let c = crate::pack::coat(coat)?;
        let mut m = T.get_or_init(Default::default).lock().unwrap();
        Some(*m.entry(c.id).or_insert_with(|| {
            let mut t = HashMap::new();
            for &(name, w, h, below, px) in c.frames {
                t.insert(
                    name,
                    Frame {
                        w,
                        h,
                        below,
                        px: px
                            .iter()
                            .map(|&(x, y, v)| (x as i32, y as i32, v))
                            .collect(),
                    },
                );
            }
            add_climb(&mut t);
            Box::leak(Box::new(Table {
                k: 2,
                frames: t,
                scruff_row: 2,
            }))
        }))
    }

    pub fn cw(&self) -> i32 {
        CW * self.k
    }
    pub fn ch(&self) -> i32 {
        CH * self.k
    }

    fn frame(&self, name: &str) -> &Frame {
        // Quadro que essa skin não tem: os de borda viram o normal, o resto
        // vira sentado.
        self.frames
            .get(name)
            .or_else(|| self.frames.get(name.trim_end_matches("_edge")))
            .unwrap_or(&self.frames["sit_a"])
    }

    fn tail_tip(&self) -> i32 {
        let f = self.frame("hang");
        f.px.iter()
            .find(|p| p.1 == f.h - 1)
            .map(|p| p.0)
            .unwrap_or(f.w / 2)
    }

    fn col(&self, f: &Frame, x: i32, face: i32) -> i32 {
        let off = x - f.w.div_euclid(2);
        CENTER * self.k + off * face - if face < 0 && f.w % 2 == 0 { 1 } else { 0 }
    }

    /// Ponto da janela (em pixels da skin simples) que corresponde à posição
    /// do gato: os pés quando está em pé, a mão quando está pendurado.
    pub fn anchor(&self, p: &Pose) -> (f64, f64) {
        let k = self.k as f64;
        match p.mode {
            Mode::Scruff => (CENTER as f64 + 0.5, 5.5),
            Mode::Ceiling => (CENTER as f64, 1.0),
            Mode::Tail => (
                (self.col(self.frame("hang"), self.tail_tip(), p.face) as f64 + 0.5) / k,
                1.5,
            ),
            _ => (CENTER as f64, GROUND as f64),
        }
    }

    /// Pixels [x, y] da janela que o quadro ocupa, com a cor de cada um.
    pub fn pixels(&self, p: &Pose) -> Vec<(i32, i32, u8)> {
        let k = self.k;
        let f = self.frame(p.frame);
        let mut out = Vec::with_capacity(f.px.len());
        match p.mode {
            Mode::Ceiling => {
                // De ponta-cabeça: o quadro virado de cima para baixo, patas no teto.
                for &(x, y, v) in &f.px {
                    out.push((self.col(f, x, p.face), k + (f.h - 1 - y), v));
                }
            }
            Mode::Climb => {
                // A parede fica na coluna do centro (lado direito quando face = 1).
                let base = GROUND * k - f.h;
                let c = CENTER * k;
                for &(x, y, v) in &f.px {
                    out.push((
                        if p.face > 0 {
                            c - f.w + x
                        } else {
                            c + (f.w - 1 - x)
                        },
                        base + y,
                        v,
                    ));
                }
            }
            Mode::Scruff | Mode::Tail => {
                let scruff = p.mode == Mode::Scruff;
                // A mão segura o cangote na linha 5 (da skin simples).
                let top = if scruff {
                    5 * k + k / 2 - self.scruff_row
                } else {
                    k
                };
                for &(x, y, v) in &f.px {
                    // De cabeça para baixo quando pendurado pelo rabo.
                    let row = if scruff { y } else { f.h - 1 - y };
                    let dist = if scruff {
                        (y - self.scruff_row).max(0)
                    } else {
                        row
                    };
                    let shift = js_round(p.shear * dist as f64 / 10.0) as i32;
                    out.push((self.col(f, x, p.face) + shift, top + row, v));
                }
            }
            Mode::Stand => {
                let base = GROUND * k - (f.h - f.below); // pés logo acima do chão
                for &(x, y, v) in &f.px {
                    out.push((self.col(f, x, p.face), base + y, v));
                }
            }
        }
        out
    }

    /// Balãozinho de sono da skin detalhada, ao lado da cabeça: pixels e cor.
    pub fn bubble_pixels(&self, p: &Pose) -> Vec<(i32, i32, u32)> {
        let mut out = Vec::new();
        if p.zzz < 0 || self.k == 1 {
            return out;
        }
        let Some(&(_, pal, w, h, px)) = crate::pack::emote("sleep") else {
            return out;
        };
        let f = self.frame(p.frame);
        let x0 = CENTER * self.k + 1;
        let left = if p.face > 0 { x0 } else { self.cw() - x0 - w };
        // Sobe e desce devagarinho.
        let bob = if p.zzz % 2 == 0 { 0 } else { 1 };
        let top = (GROUND * self.k - (f.h - f.below) - h + 4 + bob).max(0);
        for &(x, y, v) in px {
            out.push((left + x as i32, top + y as i32, pal[v as usize]));
        }
        out
    }
}

/// Ponto da janela que corresponde à posição do gato (skin simples).
pub fn anchor(p: &Pose) -> (f64, f64) {
    Table::simple().anchor(p)
}

/// Pixels [x, y] da janela que o quadro ocupa (skin simples).
pub fn pixels(p: &Pose) -> Vec<(i32, i32)> {
    Table::simple()
        .pixels(p)
        .into_iter()
        .map(|(x, y, _)| (x, y))
        .collect()
}

/// O "zzz" de quem está dormindo: letras subindo ao lado da cabeça.
pub fn zzz_pixels(p: &Pose) -> Vec<(i32, i32)> {
    const SMALL: [&str; 4] = ["###", "..#", ".#.", "###"];
    const BIG: [&str; 5] = ["####", "...#", "..#.", ".#..", "####"];
    // Caminho de cada letra (canto de cima, olhando para a direita): nasce
    // pequena perto da cabeça, sobe e cresce, e some.
    const PATH: [(i32, i32, bool); 3] = [(13, 10, false), (15, 6, false), (17, 1, true)];
    let mut out = Vec::new();
    if p.zzz < 0 {
        return out;
    }
    // Duas letras, uma atrás da outra.
    for k in [0, 2] {
        let i = (p.zzz + k) as usize % 4;
        let Some(&(x0, y0, big)) = PATH.get(i) else {
            continue; // intervalo entre uma e outra
        };
        let rows: &[&str] = if big { &BIG } else { &SMALL };
        let w = rows[0].len() as i32;
        // Olhando para a esquerda, o caminho vira, mas a letra não.
        let left = if p.face > 0 { x0 } else { CW - x0 - w };
        for (y, r) in rows.iter().enumerate() {
            for (x, c) in r.bytes().enumerate() {
                if c == b'#' {
                    out.push((left + x as i32, y0 + y as i32));
                }
            }
        }
    }
    out
}

/// Math.round do JavaScript (meio arredonda para cima, também nos negativos).
pub fn js_round(v: f64) -> f64 {
    (v + 0.5).floor()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tables() -> Vec<&'static Table> {
        let mut v = vec![Table::simple()];
        for c in crate::pack::COATS {
            v.push(Table::detailed(c.id).unwrap());
        }
        v
    }

    #[test]
    fn todos_os_quadros_cabem_na_janela() {
        for t in tables() {
            let (cw, ch) = (t.cw(), t.ch());
            let names: Vec<&str> = FRAMES
                .iter()
                .map(|f| f.0)
                .chain(["groom1", "groom2", "groom3", "lie1", "lie2", "lie3", "lie4"])
                .collect();
            for name in names {
                for mode in [Mode::Stand, Mode::Scruff, Mode::Tail, Mode::Ceiling] {
                    for face in [1, -1] {
                        let p = Pose {
                            frame: name,
                            face,
                            mode,
                            shear: 0.0,
                            zzz: -1,
                        };
                        for (x, y, _) in t.pixels(&p) {
                            assert!(
                                (0..cw).contains(&x) && (0..ch).contains(&y),
                                "k={} {name} {mode:?} {face}: {x},{y}",
                                t.k
                            );
                        }
                    }
                }
            }
            for zzz in 0..10 {
                for face in [1, -1] {
                    let p = Pose {
                        frame: "sleep1",
                        face,
                        mode: Mode::Stand,
                        shear: 0.0,
                        zzz,
                    };
                    for (x, y) in zzz_pixels(&p) {
                        assert!((0..CW).contains(&x) && (0..CH).contains(&y));
                    }
                    for (x, y, _) in t.bubble_pixels(&p) {
                        assert!((0..cw).contains(&x) && (0..ch).contains(&y));
                    }
                }
            }
            for name in ["climb1", "climb2", "climb3", "climb4"] {
                for face in [1, -1] {
                    for (x, y, _) in t.pixels(&Pose {
                        frame: name,
                        face,
                        mode: Mode::Climb,
                        shear: 0.0,
                        zzz: -1,
                    }) {
                        assert!((0..cw).contains(&x) && (0..ch).contains(&y));
                    }
                }
            }
        }
    }

    #[test]
    fn detalhada_tem_todos_os_quadros_do_cerebro() {
        for c in crate::pack::COATS {
            let t = Table::detailed(c.id).unwrap();
            for (name, _) in FRAMES {
                let base = name.trim_end_matches("_edge");
                // Comer e beber ainda não são usados; os "c_" são só da
                // casinha, que usa sempre a skin simples.
                if base.starts_with("eat") || base.starts_with("drink") || base.starts_with("c_") {
                    continue;
                }
                assert!(t.frames.contains_key(base), "{} sem {base}", c.id);
            }
        }
    }
}
