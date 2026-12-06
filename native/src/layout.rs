// Como um quadro vira pixels dentro da janelinha do gato, e qual ponto da
// janela corresponde à posição do gato no mundo.

use crate::frames::{FRAMES, HANG_SCRUFF_ROW};
use std::collections::HashMap;
use std::sync::OnceLock;

/// Tamanho da janela do gato, em pixels do desenho.
pub const CW: i32 = 24;
pub const CH: i32 = 20;
const CENTER: i32 = 12;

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
}

struct Frame {
    w: i32,
    h: i32,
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
            t.insert(
                *name,
                Frame {
                    w,
                    h: rows.len() as i32,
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
        _ => (CENTER as f64, (CH - 1) as f64),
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
            let base = CH - 1 - f.h;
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
            let base = CH - 1 - f.h; // última linha do quadro em CH-2
            for &(x, y) in &f.px {
                out.push((col(f, x, p.face), base + y));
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
                    }) {
                        assert!(
                            (0..CW).contains(&x) && (0..CH).contains(&y),
                            "{name} {mode:?} {face}: {x},{y}"
                        );
                    }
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
                }) {
                    assert!((0..CW).contains(&x) && (0..CH).contains(&y));
                }
            }
        }
    }
}
