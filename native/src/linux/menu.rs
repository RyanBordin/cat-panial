// O menu do gato no Linux, desenhado por nós com a fonte em pixels do jogo
// (o Linux não tem um menu pronto que sirva em todo lugar). Abre no mouse,
// os submenus abrem ao passar por cima, e fecha clicando fora ou com Esc.
// Enquanto está aberto, o gato espera (como no Windows).

use super::sprite::put_image;
use super::X;
use crate::app::MenuItem;
use crate::ui::{text_w, Canvas};
use crate::world::Display;
use x11rb::connection::Connection;
use x11rb::protocol::xproto::*;
use x11rb::protocol::Event;
use x11rb::wrapper::ConnectionExt as _;

const BG: u32 = 0x2b2135;
const EDGE: u32 = 0xf2c48e;
const INK: u32 = 0xfbf2e4;
const DIM: u32 = 0x7d7085;
const HOT: u32 = 0xe8893f;
const LINE: u32 = 0x4a3d55;

struct Level<'a> {
    items: &'a [MenuItem],
    win: Window,
    gc: Gcontext,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    /// (topo, altura) de cada item.
    rows: Vec<(i32, i32)>,
    hover: Option<usize>,
}

fn row_h(s: i32) -> i32 {
    (crate::fonte::HEIGHT + 8) * s
}

fn layout(items: &[MenuItem], s: i32) -> (i32, i32, Vec<(i32, i32)>) {
    let pad = 3 * s;
    let mut y = pad;
    let mut rows = Vec::new();
    let mut w = 0;
    for it in items {
        let h = match it {
            MenuItem::Sep => 7 * s,
            MenuItem::Item { text, .. } | MenuItem::Sub(text, _) => {
                w = w.max(text_w(text, s));
                row_h(s)
            }
        };
        rows.push((y, h));
        y += h;
    }
    // Espaço da marca (esquerda) e da setinha (direita).
    (w + 40 * s, y + pad, rows)
}

impl<'a> Level<'a> {
    fn open(
        x: &X,
        items: &'a [MenuItem],
        at: (i32, i32),
        mon: &Display,
        s: i32,
        flip: i32,
    ) -> Option<Level<'a>> {
        let (w, h, rows) = layout(items, s);
        let b = mon.bounds;
        let (bx, by) = (b.x as i32, b.y as i32);
        let (bw, bh) = (b.width as i32, b.height as i32);
        let mut px = at.0;
        if px + w > bx + bw {
            px = (flip - w).max(bx);
        }
        let py = at.1.min(by + bh - h).max(by);
        let c = &x.conn;
        let win = c.generate_id().ok()?;
        c.create_window(
            x.screen.root_depth,
            win,
            x.root,
            px as i16,
            py as i16,
            w as u16,
            h as u16,
            0,
            WindowClass::INPUT_OUTPUT,
            x.screen.root_visual,
            &CreateWindowAux::new()
                .override_redirect(1)
                .background_pixel(BG)
                .cursor(x.arrow)
                .event_mask(
                    EventMask::EXPOSURE
                        | EventMask::BUTTON_PRESS
                        | EventMask::BUTTON_RELEASE
                        | EventMask::POINTER_MOTION,
                ),
        )
        .ok()?;
        let a = &x.atoms;
        let _ = c.change_property32(
            PropMode::REPLACE,
            win,
            a._NET_WM_WINDOW_TYPE,
            AtomEnum::ATOM,
            &[a._NET_WM_WINDOW_TYPE_POPUP_MENU],
        );
        let gc = c.generate_id().ok()?;
        c.create_gc(gc, win, &CreateGCAux::new().graphics_exposures(0))
            .ok()?;
        c.map_window(win).ok()?;
        let mut l = Level {
            items,
            win,
            gc,
            x: px,
            y: py,
            w,
            h,
            rows,
            hover: None,
        };
        l.draw(x, s);
        Some(l)
    }

    fn close(&self, x: &X) {
        let _ = x.conn.free_gc(self.gc);
        let _ = x.conn.destroy_window(self.win);
    }

    fn at(&self, rx: i32, ry: i32) -> Option<Option<usize>> {
        if rx < self.x || ry < self.y || rx >= self.x + self.w || ry >= self.y + self.h {
            return None;
        }
        let ly = ry - self.y;
        Some(self.rows.iter().position(|&(t, h)| ly >= t && ly < t + h))
    }

    fn draw(&mut self, x: &X, s: i32) {
        let (w, h) = (self.w, self.h);
        let mut px = vec![BG; (w * h) as usize];
        let mut c = Canvas { px: &mut px, w, h };
        c.frame(0, 0, w, h, EDGE);
        for (i, it) in self.items.iter().enumerate() {
            let (top, rh) = self.rows[i];
            match it {
                MenuItem::Sep => c.fill(6 * s, top + rh / 2, w - 12 * s, s, LINE, 1.0),
                MenuItem::Item {
                    text,
                    checked,
                    enabled,
                    radio,
                    ..
                } => {
                    let hot = self.hover == Some(i) && *enabled;
                    if hot {
                        c.fill(2 * s, top, w - 4 * s, rh, HOT, 1.0);
                    }
                    let ink = if *enabled { INK } else { DIM };
                    let ty = top + 4 * s;
                    c.text(18 * s, ty, text, ink, s);
                    if *checked {
                        let (cx, cy) = (6 * s, top + rh / 2);
                        if *radio {
                            c.fill(cx + s, cy - 2 * s, 4 * s, 4 * s, ink, 1.0);
                        } else {
                            // Um visto em pixels.
                            for (dx, dy) in
                                [(0, 0), (1, 1), (2, 2), (3, 1), (4, 0), (5, -1), (6, -2)]
                            {
                                c.fill(cx + dx * s, cy + dy * s, s, 2 * s, ink, 1.0);
                            }
                        }
                    }
                }
                MenuItem::Sub(text, _) => {
                    if self.hover == Some(i) {
                        c.fill(2 * s, top, w - 4 * s, rh, HOT, 1.0);
                    }
                    c.text(18 * s, top + 4 * s, text, INK, s);
                    // Setinha para a direita.
                    let (ax, ay) = (w - 12 * s, top + rh / 2);
                    for k in 0..4 {
                        c.fill(
                            ax + k * s,
                            ay - (3 - k) * s,
                            s,
                            (2 * (3 - k) + 1) * s,
                            INK,
                            1.0,
                        );
                    }
                }
            }
        }
        let bytes: Vec<u8> = px.iter().flat_map(|p| p.to_le_bytes()).collect();
        put_image(x, self.win, self.gc, x.screen.root_depth, w, h, &bytes);
        let _ = x.conn.flush();
    }
}

/// Mostra o menu em `at` e espera escolher. Devolve o id do item (0: nada).
pub fn run(x: &X, items: &[MenuItem], at: (i32, i32), mons: &[Display], s: i32) -> u32 {
    let mon = mons
        .iter()
        .find(|d| {
            let b = d.bounds;
            (at.0 as f64) >= b.x
                && (at.0 as f64) < b.x + b.width
                && (at.1 as f64) >= b.y
                && (at.1 as f64) < b.y + b.height
        })
        .or(mons.first())
        .copied();
    let Some(mon) = mon else { return 0 };
    let Some(first) = Level::open(x, items, at, &mon, s, at.0) else {
        return 0;
    };
    let mut levels = vec![first];
    let c = &x.conn;
    // Pega o mouse e o teclado: clicar fora fecha o menu.
    let _ = c.grab_pointer(
        true,
        levels[0].win,
        EventMask::BUTTON_PRESS | EventMask::BUTTON_RELEASE | EventMask::POINTER_MOTION,
        GrabMode::ASYNC,
        GrabMode::ASYNC,
        x11rb::NONE,
        x.arrow,
        x11rb::CURRENT_TIME,
    );
    let _ = c.grab_keyboard(
        true,
        levels[0].win,
        x11rb::CURRENT_TIME,
        GrabMode::ASYNC,
        GrabMode::ASYNC,
    );
    let _ = c.flush();
    let opened = std::time::Instant::now();
    let mut chosen = 0;
    loop {
        let Ok(ev) = c.wait_for_event() else { break };
        match ev {
            Event::Expose(e) => {
                if let Some(l) = levels.iter_mut().find(|l| l.win == e.window) {
                    l.draw(x, s);
                }
            }
            Event::MotionNotify(e) => {
                let (rx, ry) = (e.root_x as i32, e.root_y as i32);
                let hit = levels
                    .iter()
                    .enumerate()
                    .rev()
                    .find_map(|(i, l)| l.at(rx, ry).map(|r| (i, r)));
                let Some((li, row)) = hit else { continue };
                if levels[li].hover != row {
                    // Fecha os submenus mais fundos.
                    while levels.len() > li + 1 {
                        levels.pop().unwrap().close(x);
                    }
                    levels[li].hover = row;
                    levels[li].draw(x, s);
                    if let Some(r) = row {
                        let l = &levels[li];
                        if let MenuItem::Sub(_, children) = &l.items[r] {
                            let at = (l.x + l.w - 2 * s, l.y + l.rows[r].0 - 3 * s);
                            let flip = l.x + 2 * s;
                            if let Some(n) = Level::open(x, children, at, &mon, s, flip) {
                                levels.push(n);
                            }
                        }
                    }
                }
            }
            Event::ButtonPress(e) => {
                let (rx, ry) = (e.root_x as i32, e.root_y as i32);
                if !levels.iter().any(|l| l.at(rx, ry).is_some()) {
                    break;
                }
            }
            Event::ButtonRelease(e) => {
                let (rx, ry) = (e.root_x as i32, e.root_y as i32);
                let hit = levels
                    .iter()
                    .rev()
                    .find_map(|l| l.at(rx, ry).flatten().map(|r| &l.items[r]));
                if let Some(MenuItem::Item {
                    id, enabled: true, ..
                }) = hit
                {
                    chosen = *id;
                    break;
                }
                // Soltou fora logo depois de abrir (era o clique que abriu).
                if hit.is_none()
                    && opened.elapsed().as_millis() > 400
                    && !levels.iter().any(|l| l.at(rx, ry).is_some())
                {
                    break;
                }
            }
            Event::KeyPress(e) => {
                // Esc fecha.
                if e.detail == 9 {
                    break;
                }
            }
            _ => {}
        }
    }
    let _ = c.ungrab_pointer(x11rb::CURRENT_TIME);
    let _ = c.ungrab_keyboard(x11rb::CURRENT_TIME);
    for l in levels {
        l.close(x);
    }
    let _ = c.flush();
    chosen
}
