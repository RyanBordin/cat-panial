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
    px: Vec<(i32, i32)>,
}

fn table() -> &'static HashMap<&'static str, Frame> {
    static T: OnceLock<HashMap<&'static str, Frame>> = OnceLock::new();
    T.get_or_init(|| {
        let mut t = HashMap::new();
        for (name, rows) in FRAMES {
            let w = rows.iter().map(|r| r.len() as i32).max().unwrap_or(0);
            let mut px = Vec::new();
            for (y, r) in rows.iter().enumerate() {
                for (x, c) in r.bytes().enumerate() {
                    if c == b'#' {
                        px.push((x as i32, y as i32));
                    }
                }
            }
            let below = BELOW.iter().find(|b| b.0 == *name).map_or(0, |b| b.1);
            t.insert(
                *name,
                Frame {
                    w,
                    h: rows.len() as i32,
                    below,
                    px,
                },
            );
        }
        // Escalando: o quadro de andar deitado de lado, com as patas na parede
        // (à direita do gato quando face = 1) e a cabeça para cima.
        for (k, name) in ["climb1", "climb2", "climb3", "climb4"].iter().enumerate() {
            let f = &t[["walk1", "walk2", "walk3", "walk4"][k]];
            let c = Frame {
                w: f.h,
                h: f.w,
                below: 0,
                px: f.px.iter().map(|&(x, y)| (y, f.w - 1 - x)).collect(),
            };
            t.insert(*name, c);
        }
        t
    })
}

fn frame(name: &str) -> &'static Frame {
    let t = table();
    t.get(name).unwrap_or(&t["sit_a"])
}

fn tail_tip() -> i32 {
    let f = frame("hang");
    f.px.iter()
        .find(|p| p.1 == f.h - 1)
        .map(|p| p.0)
        .unwrap_or(f.w / 2)
}

fn col(f: &Frame, x: i32, face: i32) -> i32 {
    let off = x - f.w.div_euclid(2);
    CENTER + off * face - if face < 0 && f.w % 2 == 0 { 1 } else { 0 }
}

/// Ponto da janela (em pixels do desenho) que corresponde à posição do gato:
/// os pés quando está em pé, a mão quando está pendurado.
pub fn anchor(p: &Pose) -> (f64, f64) {
    match p.mode {
        Mode::Scruff => (CENTER as f64 + 0.5, 5.5),
        Mode::Ceiling => (CENTER as f64, 1.0),
        Mode::Tail => (col(frame("hang"), tail_tip(), p.face) as f64 + 0.5, 1.5),
        _ => (CENTER as f64, GROUND as f64),
    }
}

/// Pixels [x, y] da janela que o quadro ocupa.
pub fn pixels(p: &Pose) -> Vec<(i32, i32)> {
    let f = frame(p.frame);
    let mut out = Vec::with_capacity(f.px.len());
    match p.mode {
        Mode::Ceiling => {
            // De ponta-cabeça: o quadro virado de cima para baixo, patas no teto.
            for &(x, y) in &f.px {
                out.push((col(f, x, p.face), 1 + (f.h - 1 - y)));
            }
        }
        Mode::Climb => {
            // A parede fica na coluna CENTER (lado direito quando face = 1).
            let base = GROUND - f.h;
            for &(x, y) in &f.px {
                out.push((
                    if p.face > 0 {
                        CENTER - f.w + x
                    } else {
                        CENTER + (f.w - 1 - x)
                    },
                    base + y,
                ));
            }
        }
        Mode::Scruff | Mode::Tail => {
            let scruff = p.mode == Mode::Scruff;
            let top = if scruff { 5 - HANG_SCRUFF_ROW } else { 1 };
            for &(x, y) in &f.px {
                // De cabeça para baixo quando pendurado pelo rabo.
                let row = if scruff { y } else { f.h - 1 - y };
                let dist = if scruff {
                    (y - HANG_SCRUFF_ROW).max(0)
                } else {
                    row
                };
                let shift = js_round(p.shear * dist as f64 / 10.0) as i32;
                out.push((col(f, x, p.face) + shift, top + row));
            }
        }
        Mode::Stand => {
            let base = GROUND - (f.h - f.below); // pés logo acima do chão
            for &(x, y) in &f.px {
                out.push((col(f, x, p.face), base + y));
            }
        }
    }
    out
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

    #[test]
    fn todos_os_quadros_cabem_na_janela() {
        for (name, _) in FRAMES {
            for mode in [Mode::Stand, Mode::Scruff, Mode::Tail, Mode::Ceiling] {
                for face in [1, -1] {
                    for (x, y) in pixels(&Pose {
                        frame: name,
                        face,
                        mode,
                        shear: 0.0,
                        zzz: -1,
                    }) {
                        assert!(
                            (0..CW).contains(&x) && (0..CH).contains(&y),
                            "{name} {mode:?} {face}: {x},{y}"
                        );
                    }
                }
            }
        }
        for zzz in 0..10 {
            for face in [1, -1] {
                for (x, y) in zzz_pixels(&Pose {
                    frame: "sleep1",
                    face,
                    mode: Mode::Stand,
                    shear: 0.0,
                    zzz,
                }) {
                    assert!((0..CW).contains(&x) && (0..CH).contains(&y));
                }
            }
        }
        for name in ["climb1", "climb2", "climb3", "climb4"] {
            for face in [1, -1] {
                for (x, y) in pixels(&Pose {
                    frame: name,
                    face,
                    mode: Mode::Climb,
                    shear: 0.0,
                    zzz: -1,
                }) {
                    assert!((0..CW).contains(&x) && (0..CH).contains(&y));
                }
            }
        }
    }
}
