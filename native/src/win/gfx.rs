// Janelinhas transparentes do gato e da bolinha (layered windows): o desenho
// é uma imagem com transparência por pixel, e o Windows deixa o clique passar
// direto nos pixels transparentes. Sem navegador, sem placa de vídeo.

use std::mem::{size_of, zeroed};
use std::ptr::null_mut;
use windows_sys::Win32::Foundation::{HWND, POINT, SIZE};
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

/// Um pixel do desenho: cor (0xRRGGBB) ou "quase transparente", invisível mas
/// que ainda pega o mouse (a folga de 1 pixel em volta do gato).
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Px {
    Color(u32),
    Grip,
}

pub struct Sprite {
    pub hwnd: HWND,
    dc: HDC,
    bmp: HBITMAP,
    bits: *mut u32,
    w: i32,
    h: i32,
    pub x: i32,
    pub y: i32,
    pub visible: bool,
}

impl Sprite {
    pub fn new(hwnd: HWND) -> Sprite {
        Sprite {
            hwnd,
            dc: null_mut(),
            bmp: null_mut(),
            bits: null_mut(),
            w: 0,
            h: 0,
            x: i32::MIN,
            y: i32::MIN,
            visible: false,
        }
    }

    fn ensure(&mut self, w: i32, h: i32) {
        if self.w == w && self.h == h && !self.bits.is_null() {
            return;
        }
        unsafe {
            self.free();
            let screen = GetDC(null_mut());
            self.dc = CreateCompatibleDC(screen);
            ReleaseDC(null_mut(), screen);
            let mut bi: BITMAPINFO = zeroed();
            bi.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
            bi.bmiHeader.biWidth = w;
            bi.bmiHeader.biHeight = -h; // de cima para baixo
            bi.bmiHeader.biPlanes = 1;
            bi.bmiHeader.biBitCount = 32;
            bi.bmiHeader.biCompression = BI_RGB;
            let mut bits: *mut core::ffi::c_void = null_mut();
            self.bmp = CreateDIBSection(self.dc, &bi, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
            SelectObject(self.dc, self.bmp);
            self.bits = bits as *mut u32;
            self.w = w;
            self.h = h;
        }
    }

    unsafe fn free(&mut self) {
        if !self.dc.is_null() {
            DeleteDC(self.dc);
        }
        if !self.bmp.is_null() {
            DeleteObject(self.bmp);
        }
        self.dc = null_mut();
        self.bmp = null_mut();
        self.bits = null_mut();
    }

    /// Desenha a grade `gw`x`gh` (pixels do desenho) ampliada `scale` vezes e
    /// põe a janela em (x, y), tudo de uma vez.
    pub fn draw(&mut self, gw: i32, gh: i32, scale: i32, grid: &[Option<Px>], x: i32, y: i32) {
        let (w, h) = (gw * scale, gh * scale);
        self.ensure(w, h);
        if self.bits.is_null() {
            return;
        }
        let buf = unsafe { std::slice::from_raw_parts_mut(self.bits, (w * h) as usize) };
        buf.fill(0);
        for gy in 0..gh {
            for gx in 0..gw {
                let Some(p) = grid[(gy * gw + gx) as usize] else {
                    continue;
                };
                // ARGB pré-multiplicado: cor cheia, ou alfa 1 sem cor.
                let v = match p {
                    Px::Color(rgb) => 0xff00_0000 | rgb,
                    Px::Grip => 0x0100_0000,
                };
                for yy in gy * scale..(gy + 1) * scale {
                    let row = (yy * w) as usize;
                    buf[row + (gx * scale) as usize..row + ((gx + 1) * scale) as usize].fill(v);
                }
            }
        }
        unsafe {
            let pt = POINT { x, y };
            let sz = SIZE { cx: w, cy: h };
            let src = POINT { x: 0, y: 0 };
            let blend = BLENDFUNCTION {
                BlendOp: AC_SRC_OVER as u8,
                BlendFlags: 0,
                SourceConstantAlpha: 255,
                AlphaFormat: AC_SRC_ALPHA as u8,
            };
            UpdateLayeredWindow(
                self.hwnd,
                null_mut(),
                &pt,
                &sz,
                self.dc,
                &src,
                0,
                &blend,
                ULW_ALPHA,
            );
        }
        self.x = x;
        self.y = y;
    }

    pub fn move_to(&mut self, x: i32, y: i32) {
        if x == self.x && y == self.y {
            return;
        }
        unsafe {
            SetWindowPos(
                self.hwnd,
                null_mut(),
                x,
                y,
                0,
                0,
                SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
            );
        }
        self.x = x;
        self.y = y;
    }

    pub fn size(&self) -> (i32, i32) {
        (self.w, self.h)
    }

    pub fn show(&mut self, on: bool) {
        if on == self.visible {
            return;
        }
        self.visible = on;
        unsafe {
            ShowWindow(self.hwnd, if on { SW_SHOWNOACTIVATE } else { SW_HIDE });
        }
    }

    pub fn destroy(&mut self) {
        unsafe {
            DestroyWindow(self.hwnd);
            self.free();
        }
    }
}

/// Ícone (bandeja) a partir de uma grade de pixels, centralizada em `size`.
/// Se a grade não cabe (skin detalhada num ícone pequeno), é reduzida.
pub fn make_icon(size: i32, gw: i32, gh: i32, grid: &[Option<Px>]) -> HICON {
    let inner = (size - 2).max(1);
    let big = gw.max(gh);
    // Tamanho de cada pixel do desenho no ícone (pode ser menor que 1).
    let f = if big <= inner {
        (inner / big) as f64
    } else {
        inner as f64 / big as f64
    };
    let (dw, dh) = (
        ((gw as f64 * f).round() as i32).clamp(1, size),
        ((gh as f64 * f).round() as i32).clamp(1, size),
    );
    let ox = (size - dw) / 2;
    let oy = (size - dh) / 2;
    unsafe {
        let mut bi: BITMAPINFO = zeroed();
        bi.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
        bi.bmiHeader.biWidth = size;
        bi.bmiHeader.biHeight = -size;
        bi.bmiHeader.biPlanes = 1;
        bi.bmiHeader.biBitCount = 32;
        bi.bmiHeader.biCompression = BI_RGB;
        let mut bits: *mut core::ffi::c_void = null_mut();
        let color = CreateDIBSection(null_mut(), &bi, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
        let buf = std::slice::from_raw_parts_mut(bits as *mut u32, (size * size) as usize);
        buf.fill(0);
        for y in 0..dh {
            for x in 0..dw {
                let gx = ((x as f64 / f) as i32).min(gw - 1);
                let gy = ((y as f64 / f) as i32).min(gh - 1);
                if let Some(Px::Color(rgb)) = grid[(gy * gw + gx) as usize] {
                    buf[((oy + y) * size + ox + x) as usize] = 0xff00_0000 | rgb;
                }
            }
        }
        let zeros = vec![0u8; (((size + 15) / 16) * 2 * size) as usize];
        let mask = CreateBitmap(size, size, 1, 1, zeros.as_ptr() as *const _);
        let info = ICONINFO {
            fIcon: 1,
            xHotspot: 0,
            yHotspot: 0,
            hbmMask: mask,
            hbmColor: color,
        };
        let icon = CreateIconIndirect(&info);
        DeleteObject(color);
        DeleteObject(mask);
        icon
    }
}
