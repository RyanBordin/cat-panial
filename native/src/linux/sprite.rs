// Janelinhas do gato, da bolinha e das prateleiras no X: sem moldura, fora
// do gerenciador de janelas (override-redirect), por cima de tudo.
//
// Com compositor: janela de 32 bits com transparência por pixel; a folga em
// volta do gato é quase transparente e ainda pega o mouse.
// Sem compositor (i3, dwm puros): a janela é recortada no formato do desenho
// (SHAPE), e o resto da tela aparece por trás.
// Nos dois casos, o formato de entrada faz o clique passar direto pelos
// pixels vazios.

use super::X;
use crate::app::Px;
use std::rc::Rc;
use x11rb::connection::{Connection, RequestConnection};
use x11rb::protocol::shape::{self, ConnectionExt as _};
use x11rb::protocol::xproto::*;
use x11rb::wrapper::ConnectionExt as _;

pub struct Sprite {
    xc: Rc<X>,
    win: Window,
    gc: Gcontext,
    /// O desenho fica num pixmap que é o fundo da janela: o X repinta
    /// sozinho quando a janela aparece ou é descoberta.
    pix: Pixmap,
    pix_size: (i32, i32),
    depth: u8,
    w: i32,
    h: i32,
    pub x: i32,
    pub y: i32,
    pub visible: bool,
    /// O último desenho (para não mandar de novo o mesmo formato).
    last: Vec<Option<Px>>,
    last_scale: i32,
}

impl Sprite {
    pub fn new(x: Rc<X>, w: i32, h: i32) -> Sprite {
        let c = &x.conn;
        let win = c.generate_id().unwrap_or(0);
        let gc = c.generate_id().unwrap_or(0);
        let (depth, visual, aux) = match x.argb {
            Some((v, cmap)) => (
                32,
                v,
                CreateWindowAux::new()
                    .colormap(cmap)
                    .border_pixel(0)
                    .background_pixel(0),
            ),
            None => (
                x.screen.root_depth,
                x.screen.root_visual,
                CreateWindowAux::new().background_pixel(x.screen.black_pixel),
            ),
        };
        let aux = aux
            .override_redirect(1)
            .cursor(x.hand)
            .event_mask(EventMask::BUTTON_PRESS | EventMask::BUTTON_RELEASE);
        let _ = c.create_window(
            depth,
            win,
            x.root,
            -10000,
            -10000,
            w.max(1) as u16,
            h.max(1) as u16,
            0,
            WindowClass::INPUT_OUTPUT,
            visual,
            &aux,
        );
        let a = &x.atoms;
        // Sem sombra e sem efeitos de compositor (picom e companhia), e
        // nome e classe para quem quiser achar a janela.
        let _ = c.change_property32(
            PropMode::REPLACE,
            win,
            a._COMPTON_SHADOW,
            AtomEnum::CARDINAL,
            &[0],
        );
        let _ = c.change_property32(
            PropMode::REPLACE,
            win,
            a._NET_WM_WINDOW_TYPE,
            AtomEnum::ATOM,
            &[a._NET_WM_WINDOW_TYPE_DND],
        );
        let _ = c.change_property8(
            PropMode::REPLACE,
            win,
            AtomEnum::WM_CLASS,
            AtomEnum::STRING,
            b"prismo\0Prismo\0",
        );
        let _ = c.change_property8(
            PropMode::REPLACE,
            win,
            AtomEnum::WM_NAME,
            AtomEnum::STRING,
            b"Prismo",
        );
        let _ = c.change_property32(
            PropMode::REPLACE,
            win,
            a._NET_WM_PID,
            AtomEnum::CARDINAL,
            &[std::process::id()],
        );
        let _ = c.create_gc(gc, win, &CreateGCAux::new().graphics_exposures(0));
        Sprite {
            xc: x,
            win,
            gc,
            pix: 0,
            pix_size: (0, 0),
            depth,
            w: 0,
            h: 0,
            x: i32::MIN,
            y: i32::MIN,
            visible: false,
            last: Vec::new(),
            last_scale: 0,
        }
    }

    pub fn id(&self) -> Window {
        self.win
    }

    pub fn size(&self) -> (i32, i32) {
        (self.w, self.h)
    }

    /// Desenha a grade `gw`x`gh` (pixels do desenho) ampliada `scale` vezes e
    /// põe a janela em (x, y).
    pub fn draw(&mut self, gw: i32, gh: i32, scale: i32, grid: &[Option<Px>], x: i32, y: i32) {
        let (w, h) = (gw * scale, gh * scale);
        let c = &self.xc.conn;
        let argb = self.depth == 32;
        if (w, h) != (self.w, self.h) || (x, y) != (self.x, self.y) {
            let _ = c.configure_window(
                self.win,
                &ConfigureWindowAux::new()
                    .x(x)
                    .y(y)
                    .width(w.max(1) as u32)
                    .height(h.max(1) as u32),
            );
        }
        self.w = w;
        self.h = h;
        self.x = x;
        self.y = y;
        // O formato (onde tem desenho) só muda quando muda o quadro.
        if self.last.as_slice() != grid || self.last_scale != scale {
            self.last = grid.to_vec();
            self.last_scale = scale;
            if self.xc.has_shape {
                let solid = |p: &Option<Px>| match p {
                    Some(Px::Color(_)) => true,
                    Some(Px::Grip) => argb,
                    None => false,
                };
                let any = |p: &Option<Px>| p.is_some();
                let bounding = runs(gw, gh, scale, grid, &solid);
                let input = runs(gw, gh, scale, grid, &any);
                let _ = c.shape_rectangles(
                    shape::SO::SET,
                    shape::SK::BOUNDING,
                    ClipOrdering::UNSORTED,
                    self.win,
                    0,
                    0,
                    &bounding,
                );
                let _ = c.shape_rectangles(
                    shape::SO::SET,
                    shape::SK::INPUT,
                    ClipOrdering::UNSORTED,
                    self.win,
                    0,
                    0,
                    &input,
                );
            }
        }
        // Os pixels: ARGB pré-multiplicado (com compositor) ou só a cor.
        let mut buf = vec![0u8; (w * h * 4) as usize];
        for gy in 0..gh {
            for gx in 0..gw {
                let Some(p) = grid[(gy * gw + gx) as usize] else {
                    continue;
                };
                let v: u32 = match p {
                    Px::Color(rgb) => 0xff00_0000 | rgb,
                    // Quase transparente: invisível, mas pega o mouse.
                    Px::Grip => {
                        if argb {
                            0x0100_0000
                        } else {
                            0
                        }
                    }
                };
                let b = v.to_le_bytes();
                for yy in gy * scale..(gy + 1) * scale {
                    for xx in gx * scale..(gx + 1) * scale {
                        let i = ((yy * w + xx) * 4) as usize;
                        buf[i..i + 4].copy_from_slice(&b);
                    }
                }
            }
        }
        if self.pix_size != (w, h) || self.pix == 0 {
            if self.pix != 0 {
                let _ = c.free_pixmap(self.pix);
            }
            self.pix = c.generate_id().unwrap_or(0);
            let _ = c.create_pixmap(
                self.depth,
                self.pix,
                self.win,
                w.max(1) as u16,
                h.max(1) as u16,
            );
            self.pix_size = (w, h);
        }
        put_image(&self.xc, self.pix, self.gc, self.depth, w, h, &buf);
        let _ = c.change_window_attributes(
            self.win,
            &ChangeWindowAttributesAux::new().background_pixmap(self.pix),
        );
        let _ = c.clear_area(false, self.win, 0, 0, 0, 0);
        let _ = c.flush();
    }

    pub fn move_to(&mut self, x: i32, y: i32) {
        if x == self.x && y == self.y {
            return;
        }
        let _ = self
            .xc
            .conn
            .configure_window(self.win, &ConfigureWindowAux::new().x(x).y(y));
        let _ = self.xc.conn.flush();
        self.x = x;
        self.y = y;
    }

    pub fn show(&mut self, on: bool) {
        if on == self.visible {
            return;
        }
        self.visible = on;
        let c = &self.xc.conn;
        if on {
            let _ = c.map_window(self.win);
            let _ = c.configure_window(
                self.win,
                &ConfigureWindowAux::new().stack_mode(StackMode::ABOVE),
            );
        } else {
            let _ = c.unmap_window(self.win);
        }
        let _ = c.flush();
    }

    pub fn destroy(&mut self) {
        let c = &self.xc.conn;
        let _ = c.free_gc(self.gc);
        if self.pix != 0 {
            let _ = c.free_pixmap(self.pix);
        }
        let _ = c.destroy_window(self.win);
        let _ = c.flush();
        self.visible = false;
    }
}

/// Os pixels que contam, como retângulos (um por trecho de linha).
fn runs(
    gw: i32,
    gh: i32,
    scale: i32,
    grid: &[Option<Px>],
    on: &dyn Fn(&Option<Px>) -> bool,
) -> Vec<Rectangle> {
    let mut out = Vec::new();
    for gy in 0..gh {
        let mut gx = 0;
        while gx < gw {
            if !on(&grid[(gy * gw + gx) as usize]) {
                gx += 1;
                continue;
            }
            let start = gx;
            while gx < gw && on(&grid[(gy * gw + gx) as usize]) {
                gx += 1;
            }
            out.push(Rectangle {
                x: (start * scale) as i16,
                y: (gy * scale) as i16,
                width: ((gx - start) * scale) as u16,
                height: scale as u16,
            });
        }
    }
    out
}

/// Manda uma imagem (32 bits por pixel, BGRA na memória) em faixas que
/// cabem num pedido do X.
pub fn put_image(x: &X, d: Drawable, gc: Gcontext, depth: u8, w: i32, h: i32, buf: &[u8]) {
    if w <= 0 || h <= 0 {
        return;
    }
    let max = x.conn.maximum_request_bytes().saturating_sub(64).max(4096);
    let row = (w * 4) as usize;
    let rows = (max / row).max(1) as i32;
    let mut y = 0;
    while y < h {
        let n = rows.min(h - y);
        let part = &buf[y as usize * row..(y + n) as usize * row];
        let _ = x.conn.put_image(
            ImageFormat::Z_PIXMAP,
            d,
            gc,
            w as u16,
            n as u16,
            0,
            y as i16,
            0,
            depth,
            part,
        );
        y += n;
    }
}
