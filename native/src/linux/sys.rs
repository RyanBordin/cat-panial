// O que o gato precisa saber do X: monitores (RandR), janelas abertas (de
// cima para baixo) e a janela da frente. Funciona com qualquer gerenciador
// de janelas: a ordem vem da árvore de janelas do X, e cada janela de
// programa é achada pela marca WM_STATE que todo gerenciador põe.

use super::X;
use crate::world::{Display, Rect, Win};
use std::collections::HashSet;
use x11rb::protocol::randr::ConnectionExt as _;
use x11rb::protocol::xproto::*;

/// Lê uma propriedade de números de 32 bits.
pub fn get32(x: &X, w: Window, atom: Atom) -> Vec<u32> {
    x.conn
        .get_property(false, w, atom, AtomEnum::ANY, 0, 4096)
        .ok()
        .and_then(|c| c.reply().ok())
        .and_then(|r| r.value32().map(|v| v.collect()))
        .unwrap_or_default()
}

/// Lê uma propriedade de texto.
pub fn get_text(x: &X, w: Window, atom: Atom) -> String {
    x.conn
        .get_property(false, w, atom, AtomEnum::ANY, 0, 1 << 20)
        .ok()
        .and_then(|c| c.reply().ok())
        .map(|r| String::from_utf8_lossy(&r.value).into_owned())
        .unwrap_or_default()
}

/// Id estável de um monitor: um hash do nome (HDMI-1, eDP-1...).
fn name_id(name: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &c in name {
        h ^= c as u64;
        h = h.wrapping_mul(0x100_0000_01b3);
    }
    h >> 11
}

fn rect(x: i32, y: i32, w: i32, h: i32) -> Rect {
    Rect {
        x: x as f64,
        y: y as f64,
        width: w as f64,
        height: h as f64,
    }
}

/// Os monitores, com a área livre de cada um (sem as barras que reservam
/// espaço: polybar, i3bar, painéis).
pub fn displays(x: &X) -> Vec<Display> {
    let mut out: Vec<Display> = Vec::new();
    if let Some(r) = x
        .conn
        .randr_get_monitors(x.root, true)
        .ok()
        .and_then(|c| c.reply().ok())
    {
        for m in r.monitors {
            if m.width == 0 || m.height == 0 {
                continue;
            }
            let name = x
                .conn
                .get_atom_name(m.name)
                .ok()
                .and_then(|c| c.reply().ok())
                .map(|n| n.name)
                .unwrap_or_default();
            let b = rect(m.x as i32, m.y as i32, m.width as i32, m.height as i32);
            let d = Display {
                id: name_id(&name),
                bounds: b,
                work: b,
            };
            // O principal vai primeiro.
            if m.primary {
                out.insert(0, d);
            } else {
                out.push(d);
            }
        }
    }
    if out.is_empty() {
        let s = &x.screen;
        let b = rect(0, 0, s.width_in_pixels as i32, s.height_in_pixels as i32);
        out.push(Display {
            id: 1,
            bounds: b,
            work: b,
        });
    }
    apply_struts(x, &mut out);
    out
}

/// Barras que reservam espaço na borda da tela (_NET_WM_STRUT_PARTIAL).
fn apply_struts(x: &X, out: &mut [Display]) {
    let (sw, sh) = (
        x.screen.width_in_pixels as f64,
        x.screen.height_in_pixels as f64,
    );
    let Some(tree) = x.conn.query_tree(x.root).ok().and_then(|c| c.reply().ok()) else {
        return;
    };
    let mut cut = |r: Rect, side: u8| {
        for d in out.iter_mut() {
            let b = d.bounds;
            let ix = r.x < b.x + b.width && r.x + r.width > b.x;
            let iy = r.y < b.y + b.height && r.y + r.height > b.y;
            if !(ix && iy) {
                continue;
            }
            let w = &mut d.work;
            match side {
                0 => {
                    let nx = (r.x + r.width).max(w.x);
                    w.width -= nx - w.x;
                    w.x = nx;
                }
                1 => w.width = w.width.min(r.x - w.x),
                2 => {
                    let ny = (r.y + r.height).max(w.y);
                    w.height -= ny - w.y;
                    w.y = ny;
                }
                _ => w.height = w.height.min(r.y - w.y),
            }
        }
    };
    let mut wins: Vec<Window> = Vec::new();
    for &c in &tree.children {
        wins.push(c);
        // Gerenciadores que põem moldura: a barra é a janela de dentro.
        if let Some(t) = x.conn.query_tree(c).ok().and_then(|c| c.reply().ok()) {
            wins.extend(t.children.iter().take(4));
        }
    }
    for w in wins {
        let mut s = get32(x, w, x.atoms._NET_WM_STRUT_PARTIAL);
        if s.len() < 12 {
            let o = get32(x, w, x.atoms._NET_WM_STRUT);
            if o.len() < 4 {
                continue;
            }
            s = vec![
                o[0], o[1], o[2], o[3], 0, sh as u32, 0, sh as u32, 0, sw as u32, 0, sw as u32,
            ];
        }
        let f = |i: usize| s[i] as f64;
        if s[0] > 0 {
            cut(
                Rect {
                    x: 0.0,
                    y: f(4),
                    width: f(0),
                    height: f(5) - f(4) + 1.0,
                },
                0,
            );
        }
        if s[1] > 0 {
            cut(
                Rect {
                    x: sw - f(1),
                    y: f(6),
                    width: f(1),
                    height: f(7) - f(6) + 1.0,
                },
                1,
            );
        }
        if s[2] > 0 {
            cut(
                Rect {
                    x: f(8),
                    y: 0.0,
                    width: f(9) - f(8) + 1.0,
                    height: f(2),
                },
                2,
            );
        }
        if s[3] > 0 {
            cut(
                Rect {
                    x: f(10),
                    y: sh - f(3),
                    width: f(11) - f(10) + 1.0,
                    height: f(3),
                },
                3,
            );
        }
    }
}

/// A janela do programa dentro de uma janela de cima (a moldura do
/// gerenciador): a que tem WM_STATE.
fn client_of(x: &X, frame: Window, depth: u32) -> Option<Window> {
    let has = x
        .conn
        .get_property(false, frame, x.atoms.WM_STATE, AtomEnum::ANY, 0, 2)
        .ok()
        .and_then(|c| c.reply().ok())
        .map_or(false, |r| r.type_ != 0);
    if has {
        return Some(frame);
    }
    if depth >= 3 {
        return None;
    }
    let t = x.conn.query_tree(frame).ok()?.reply().ok()?;
    t.children
        .iter()
        .rev()
        .find_map(|&c| client_of(x, c, depth + 1))
}

/// Janelas abertas de outros programas, da que está na frente para a de
/// trás, e o processo de cada uma. Devolve também a pilha inteira (com as
/// nossas), para saber o que está na frente da casinha.
pub fn windows(
    x: &X,
    own_pid: u32,
    own: &HashSet<Window>,
) -> (Vec<(Win, u32)>, Vec<(Window, Window, Rect)>) {
    let mut out = Vec::new();
    let mut stack = Vec::new();
    let Some(tree) = x.conn.query_tree(x.root).ok().and_then(|c| c.reply().ok()) else {
        return (out, stack);
    };
    let a = &x.atoms;
    let skip_types = [
        a._NET_WM_WINDOW_TYPE_DOCK,
        a._NET_WM_WINDOW_TYPE_DESKTOP,
        a._NET_WM_WINDOW_TYPE_DND,
        a._NET_WM_WINDOW_TYPE_POPUP_MENU,
    ];
    // A árvore vem de trás para a frente.
    for &frame in tree.children.iter().rev() {
        let Some(attr) = x
            .conn
            .get_window_attributes(frame)
            .ok()
            .and_then(|c| c.reply().ok())
        else {
            continue;
        };
        // Só as visíveis. (Moldura com override-redirect conta: o i3 faz
        // assim. Menus e dicas soltos não têm WM_STATE e ficam de fora.)
        if attr.map_state != MapState::VIEWABLE {
            continue;
        }
        let Some(client) = client_of(x, frame, 0) else {
            continue;
        };
        let Some(g) = x.conn.get_geometry(frame).ok().and_then(|c| c.reply().ok()) else {
            continue;
        };
        let bw = g.border_width as i32;
        let mut r = rect(
            g.x as i32,
            g.y as i32,
            g.width as i32 + 2 * bw,
            g.height as i32 + 2 * bw,
        );
        // Janela sem moldura do gerenciador e com sombra desenhada pelo
        // próprio programa (GTK): tira a sombra.
        if client == frame {
            let e = get32(x, client, a._GTK_FRAME_EXTENTS);
            if e.len() == 4 {
                r.x += e[0] as f64;
                r.width -= (e[0] + e[1]) as f64;
                r.y += e[2] as f64;
                r.height -= (e[2] + e[3]) as f64;
            }
        }
        stack.push((client, frame, r));
        if own.contains(&client) {
            continue;
        }
        let types = get32(x, client, a._NET_WM_WINDOW_TYPE);
        if types.iter().any(|t| skip_types.contains(t)) {
            continue;
        }
        let state = get32(x, client, a._NET_WM_STATE);
        if state.contains(&a._NET_WM_STATE_HIDDEN) {
            continue;
        }
        let pid = get32(x, client, a._NET_WM_PID)
            .first()
            .copied()
            .unwrap_or(0);
        if pid == own_pid {
            continue;
        }
        if r.width >= 120.0 && r.height >= 60.0 {
            out.push((
                Win {
                    key: client as u64,
                    rect: r,
                },
                pid,
            ));
        }
    }
    (out, stack)
}

/// A janela da frente (chave e retângulo), se for de um programa.
pub fn foreground(x: &X, own_pid: u32, stack: &[(Window, Window, Rect)]) -> Option<(u64, Rect)> {
    let active = get32(x, x.root, x.atoms._NET_ACTIVE_WINDOW)
        .first()
        .copied()
        .filter(|&w| w != 0)
        .or_else(|| {
            x.conn
                .get_input_focus()
                .ok()?
                .reply()
                .ok()
                .map(|r| r.focus)
                .filter(|&w| w > 1)
        })?;
    // A janela com foco pode ser uma de dentro do programa: sobe até achar
    // uma da pilha.
    let mut w = active;
    for _ in 0..8 {
        if let Some((client, _, r)) = stack.iter().find(|s| s.0 == w || s.1 == w) {
            let pid = get32(x, *client, x.atoms._NET_WM_PID)
                .first()
                .copied()
                .unwrap_or(0);
            if pid == own_pid {
                return None;
            }
            return Some((*client as u64, *r));
        }
        let t = x.conn.query_tree(w).ok()?.reply().ok()?;
        if t.parent == 0 || t.parent == x.root {
            break;
        }
        w = t.parent;
    }
    None
}
