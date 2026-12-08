// A janela da casinha no Linux: uma janela comum (o gerenciador põe moldura,
// ou encaixa lado a lado no i3/dwm), com o cômodo em pixel art ampliado e
// centralizado. O desenho é feito em `crate::casa::render`; aqui só mostra.
//
// Com RENDER (quase sempre), a imagem vai pequena para o X e ele mesmo
// amplia (pixel duro, sem borrar). Sem RENDER, amplia aqui e manda pronta.

use super::sprite::put_image;
use super::X;
use crate::app::Px;
use crate::world::Display;
use x11rb::connection::{Connection, RequestConnection};
use x11rb::protocol::render::{self, ConnectionExt as _};
use x11rb::protocol::xproto::*;
use x11rb::wrapper::ConnectionExt as _;

pub struct Casa {
    pub win: Window,
    gc: Gcontext,
    pub cw: i32,
    pub ch: i32,
    /// Pixels do mapa (0xRRGGBB) e o tamanho da imagem.
    px: Vec<u32>,
    w: i32,
    h: i32,
    /// Onde o gato está, em pixels do mapa (x0, y0, x1, y1), para a mãozinha.
    cat: Option<(i32, i32, i32, i32)>,
    /// Quantos pixels da imagem valem um pixel do mapa.
    k: i32,
    pub mapped: bool,
    iconic: bool,
    pub focused: bool,
    full: bool,
    hand: bool,
    /// RENDER: imagem do tamanho original num pixmap, e as "pictures".
    rend: Option<Rend>,
}

struct Rend {
    win_pic: render::Picture,
    pix: Pixmap,
    pix_pic: render::Picture,
    size: (i32, i32),
    fmt: render::Pictformat,
}

/// Ampliação e deslocamento do mapa dentro da área da janela.
fn fit(cw: i32, ch: i32, w: i32, h: i32) -> (f64, i32, i32, i32, i32) {
    if w <= 0 || h <= 0 || cw <= 0 || ch <= 0 {
        return (1.0, 0, 0, w.max(1), h.max(1));
    }
    let s = (cw as f64 / w as f64).min(ch as f64 / h as f64);
    let (dw, dh) = ((w as f64 * s).round() as i32, (h as f64 * s).round() as i32);
    (s, (cw - dw) / 2, (ch - dh) / 2, dw, dh)
}

/// Ícone no formato do _NET_WM_ICON (largura, altura, ARGB...), 32x32.
pub fn icon_data(gw: i32, gh: i32, g: &[Option<Px>]) -> Vec<u32> {
    let size = 32;
    let big = gw.max(gh).max(1);
    let f = ((size - 2) / big).max(1);
    let (dw, dh) = (gw * f, gh * f);
    let (ox, oy) = ((size - dw) / 2, (size - dh) / 2);
    let mut out = vec![size as u32, size as u32];
    out.resize(2 + (size * size) as usize, 0);
    for y in 0..dh.min(size) {
        for x in 0..dw.min(size) {
            if let Some(Px::Color(c)) = g[((y / f) * gw + x / f) as usize] {
                out[2 + ((oy + y) * size + ox + x) as usize] = 0xff00_0000 | c;
            }
        }
    }
    out
}

impl Casa {
    pub fn new(x: &X, map_w: i32, map_h: i32, dpi: f64, mons: &[Display]) -> Option<Casa> {
        let c = &x.conn;
        // Começa com cada pixel do mapa valendo 4 pixels (vezes o zoom), sem
        // passar de 85% do monitor principal.
        let m = mons.first()?;
        let (sw, sh) = (m.bounds.width as i32, m.bounds.height as i32);
        let mut k = ((4.0 * dpi).round() as i32).max(1);
        while k > 1 && (map_w * k > sw * 85 / 100 || map_h * k > sh * 85 / 100) {
            k -= 1;
        }
        let (ww, wh) = (map_w * k, map_h * k);
        let win = c.generate_id().ok()?;
        c.create_window(
            x.screen.root_depth,
            win,
            x.root,
            (m.bounds.x as i32 + (sw - ww) / 2) as i16,
            (m.bounds.y as i32 + (sh - wh) / 2) as i16,
            ww as u16,
            wh as u16,
            0,
            WindowClass::INPUT_OUTPUT,
            x.screen.root_visual,
            &CreateWindowAux::new()
                .background_pixel(x.screen.black_pixel)
                .cursor(x.arrow)
                .event_mask(
                    EventMask::EXPOSURE
                        | EventMask::STRUCTURE_NOTIFY
                        | EventMask::PROPERTY_CHANGE
                        | EventMask::FOCUS_CHANGE
                        | EventMask::KEY_PRESS
                        | EventMask::BUTTON_PRESS
                        | EventMask::BUTTON_RELEASE,
                ),
        )
        .ok()?;
        let a = &x.atoms;
        let title = "Casinha do gato";
        let _ = c.change_property8(
            PropMode::REPLACE,
            win,
            a._NET_WM_NAME,
            a.UTF8_STRING,
            title.as_bytes(),
        );
        let _ = c.change_property8(
            PropMode::REPLACE,
            win,
            AtomEnum::WM_NAME,
            AtomEnum::STRING,
            b"Casinha do gato",
        );
        let _ = c.change_property8(
            PropMode::REPLACE,
            win,
            AtomEnum::WM_CLASS,
            AtomEnum::STRING,
            b"prismo\0Prismo\0",
        );
        let _ = c.change_property32(
            PropMode::REPLACE,
            win,
            a.WM_PROTOCOLS,
            AtomEnum::ATOM,
            &[a.WM_DELETE_WINDOW],
        );
        let _ = c.change_property32(
            PropMode::REPLACE,
            win,
            a._NET_WM_PID,
            AtomEnum::CARDINAL,
            &[std::process::id()],
        );
        // Tamanho mínimo e a proporção do mapa (WM_NORMAL_HINTS).
        let flags: u32 = 16 | 128; // PMinSize | PAspect
        let mut hints = vec![0u32; 18];
        hints[0] = flags;
        hints[5] = 320;
        hints[6] = 260;
        hints[11] = map_w as u32;
        hints[12] = map_h as u32;
        hints[13] = map_w as u32;
        hints[14] = map_h as u32;
        let _ = c.change_property32(
            PropMode::REPLACE,
            win,
            AtomEnum::WM_NORMAL_HINTS,
            AtomEnum::WM_SIZE_HINTS,
            &hints,
        );
        let gc = c.generate_id().ok()?;
        c.create_gc(gc, win, &CreateGCAux::new().graphics_exposures(0))
            .ok()?;
        let rend = if x.has_render {
            Rend::new(x, win)
        } else {
            None
        };
        let _ = c.flush();
        Some(Casa {
            win,
            gc,
            cw: ww,
            ch: wh,
            px: Vec::new(),
            w: 0,
            h: 0,
            cat: None,
            k: 1,
            mapped: false,
            iconic: false,
            focused: false,
            full: false,
            hand: false,
            rend,
        })
    }

    pub fn set_icon(&self, x: &X, icon: &[u32]) {
        if icon.len() > 2 {
            let _ = x.conn.change_property32(
                PropMode::REPLACE,
                self.win,
                x.atoms._NET_WM_ICON,
                AtomEnum::CARDINAL,
                icon,
            );
            let _ = x.conn.flush();
        }
    }

    pub fn visible(&self) -> bool {
        self.mapped && !self.iconic
    }

    /// Minimizada? (WM_STATE Iconic ou _NET_WM_STATE_HIDDEN)
    pub fn read_state(&mut self, x: &X) {
        let ws = super::sys::get32(x, self.win, x.atoms.WM_STATE);
        let net = super::sys::get32(x, self.win, x.atoms._NET_WM_STATE);
        self.iconic = ws.first() == Some(&3) || net.contains(&x.atoms._NET_WM_STATE_HIDDEN);
        self.full = net.contains(&x.atoms._NET_WM_STATE_FULLSCREEN);
    }

    pub fn open(&mut self, x: &X) {
        let c = &x.conn;
        let _ = c.map_window(self.win);
        // Pede ao gerenciador para trazer para a frente (e desminimizar).
        let ev = ClientMessageEvent::new(32, self.win, x.atoms._NET_ACTIVE_WINDOW, [2, 0, 0, 0, 0]);
        let _ = c.send_event(
            false,
            x.root,
            EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY,
            ev,
        );
        let _ = c.configure_window(
            self.win,
            &ConfigureWindowAux::new().stack_mode(StackMode::ABOVE),
        );
        let _ = c.flush();
        self.iconic = false;
    }

    pub fn hide(&mut self, x: &X) {
        let c = &x.conn;
        let _ = c.unmap_window(self.win);
        // ICCCM: avisa o gerenciador que a janela saiu de vez.
        let ev = UnmapNotifyEvent {
            response_type: UNMAP_NOTIFY_EVENT,
            sequence: 0,
            event: x.root,
            window: self.win,
            from_configure: false,
        };
        let _ = c.send_event(
            false,
            x.root,
            EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY,
            ev,
        );
        let _ = c.flush();
    }

    pub fn set_full(&mut self, x: &X, on: bool) {
        if self.full == on {
            return;
        }
        self.full = on;
        let ev = ClientMessageEvent::new(
            32,
            self.win,
            x.atoms._NET_WM_STATE,
            [on as u32, x.atoms._NET_WM_STATE_FULLSCREEN, 0, 1, 0],
        );
        let _ = x.conn.send_event(
            false,
            x.root,
            EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY,
            ev,
        );
        let _ = x.conn.flush();
    }

    pub fn resized(&mut self, x: &X, w: i32, h: i32) {
        if (w, h) != (self.cw, self.ch) {
            self.cw = w;
            self.ch = h;
            self.paint(x);
        }
    }

    pub fn to_map(&self, x: i32, y: i32) -> (f64, f64) {
        let (k, ox, oy, _, _) = fit(self.cw, self.ch, self.w, self.h);
        let k = k * self.k.max(1) as f64;
        ((x - ox) as f64 / k, (y - oy) as f64 / k)
    }

    pub fn zoom(&self) -> f64 {
        fit(self.cw, self.ch, self.w, self.h).0 * self.k.max(1) as f64
    }

    pub fn inside_map(&self, mx: f64, my: f64) -> bool {
        let k = self.k.max(1) as f64;
        mx >= 0.0 && my >= 0.0 && mx < self.w as f64 / k && my < self.h as f64 / k
    }

    pub fn over_cat(&self, x: i32, y: i32) -> bool {
        let (mx, my) = self.to_map(x, y);
        self.cat.map_or(false, |(x0, y0, x1, y1)| {
            mx >= x0 as f64 - 1.0
                && mx <= x1 as f64 + 1.0
                && my >= y0 as f64 - 1.0
                && my <= y1 as f64 + 1.0
        })
    }

    pub fn show(
        &mut self,
        x: &X,
        px: &[u32],
        w: i32,
        h: i32,
        cat: Option<(i32, i32, i32, i32)>,
        k: i32,
    ) {
        self.px.clear();
        self.px.extend_from_slice(px);
        self.w = w;
        self.h = h;
        self.cat = cat;
        self.k = k.max(1);
        if self.visible() {
            self.paint(x);
        }
        // Mãozinha em cima do gato.
        let p = x
            .conn
            .query_pointer(self.win)
            .ok()
            .and_then(|c| c.reply().ok());
        let hand = p.map_or(false, |p| {
            p.same_screen && self.over_cat(p.win_x as i32, p.win_y as i32)
        });
        if hand != self.hand {
            self.hand = hand;
            let _ = x.conn.change_window_attributes(
                self.win,
                &ChangeWindowAttributesAux::new().cursor(if hand { x.hand } else { x.arrow }),
            );
            let _ = x.conn.flush();
        }
    }

    pub fn paint(&mut self, x: &X) {
        let (cw, ch) = (self.cw, self.ch);
        if self.px.len() != (self.w * self.h) as usize || self.w <= 0 || cw <= 0 || ch <= 0 {
            return;
        }
        let (s, ox, oy, dw, dh) = fit(cw, ch, self.w, self.h);
        let c = &x.conn;
        // Sobra em volta do desenho (arredondamento): preto.
        for (rx, ry, rw, rh) in [
            (0, 0, cw, oy),
            (0, oy + dh, cw, ch - oy - dh),
            (0, oy, ox, dh),
            (ox + dw, oy, cw - ox - dw, dh),
        ] {
            if rw > 0 && rh > 0 {
                let _ = c.clear_area(false, self.win, rx as i16, ry as i16, rw as u16, rh as u16);
            }
        }
        let bytes: Vec<u8> = self
            .px
            .iter()
            .flat_map(|p| (p | 0xff00_0000).to_le_bytes())
            .collect();
        if let Some(r) = self.rend.as_mut() {
            if r.size != (self.w, self.h) {
                r.resize(x, self.win, self.w, self.h);
            }
            put_image(
                x,
                r.pix,
                self.gc,
                x.screen.root_depth,
                self.w,
                self.h,
                &bytes,
            );
            // O X amplia: a transformação leva o ponto da janela ao da imagem.
            let inv = 1.0 / s;
            let f = |v: f64| (v * 65536.0).round() as i32;
            let t = render::Transform {
                matrix11: f(inv),
                matrix12: 0,
                matrix13: 0,
                matrix21: 0,
                matrix22: f(inv),
                matrix23: 0,
                matrix31: 0,
                matrix32: 0,
                matrix33: f(1.0),
            };
            let _ = c.render_set_picture_transform(r.pix_pic, t);
            let _ = c.render_composite(
                render::PictOp::SRC,
                r.pix_pic,
                x11rb::NONE,
                r.win_pic,
                0,
                0,
                0,
                0,
                ox as i16,
                oy as i16,
                dw as u16,
                dh as u16,
            );
        } else {
            // Sem RENDER: amplia aqui, pixel por pixel.
            let mut big = vec![0u8; (dw * dh * 4) as usize];
            for y in 0..dh {
                let sy = ((y as f64 / s) as i32).min(self.h - 1);
                for xx in 0..dw {
                    let sx = ((xx as f64 / s) as i32).min(self.w - 1);
                    let i = ((sy * self.w + sx) * 4) as usize;
                    let o = ((y * dw + xx) * 4) as usize;
                    big[o..o + 4].copy_from_slice(&bytes[i..i + 4]);
                }
            }
            put_image_at(x, self.win, self.gc, dw, dh, ox, oy, &big);
        }
        let _ = c.flush();
    }
}

/// Como `put_image`, num ponto da janela.
fn put_image_at(x: &X, d: Drawable, gc: Gcontext, w: i32, h: i32, ox: i32, oy: i32, buf: &[u8]) {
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
            ox as i16,
            (oy + y) as i16,
            0,
            x.screen.root_depth,
            part,
        );
        y += n;
    }
}

impl Rend {
    fn new(x: &X, win: Window) -> Option<Rend> {
        let c = &x.conn;
        let formats = c.render_query_pict_formats().ok()?.reply().ok()?;
        // O formato que corresponde ao visual da tela.
        let fmt = formats
            .screens
            .iter()
            .flat_map(|s| s.depths.iter())
            .flat_map(|d| d.visuals.iter())
            .find(|v| v.visual == x.screen.root_visual)?
            .format;
        let win_pic = c.generate_id().ok()?;
        c.render_create_picture(win_pic, win, fmt, &render::CreatePictureAux::new())
            .ok()?;
        let mut r = Rend {
            win_pic,
            pix: 0,
            pix_pic: 0,
            size: (0, 0),
            fmt,
        };
        r.resize(x, win, 1, 1);
        Some(r)
    }

    fn resize(&mut self, x: &X, win: Window, w: i32, h: i32) {
        let c = &x.conn;
        if self.pix != 0 {
            let _ = c.render_free_picture(self.pix_pic);
            let _ = c.free_pixmap(self.pix);
        }
        self.pix = c.generate_id().unwrap_or(0);
        self.pix_pic = c.generate_id().unwrap_or(0);
        let _ = c.create_pixmap(
            x.screen.root_depth,
            self.pix,
            win,
            w.max(1) as u16,
            h.max(1) as u16,
        );
        let _ = c.render_create_picture(
            self.pix_pic,
            self.pix,
            self.fmt,
            &render::CreatePictureAux::new(),
        );
        // Pixel duro ao ampliar.
        let _ = c.render_set_picture_filter(self.pix_pic, b"nearest", &[]);
        self.size = (w, h);
    }
}
