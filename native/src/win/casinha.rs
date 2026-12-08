// A janela da casinha: uma janela comum do Windows, com o cômodo em pixel art
// ampliado por um número inteiro (nítido) e centralizado. O desenho é feito
// em `crate::casa::render`; aqui só mostra, e avisa cliques e o fechar.

use super::w;
use crate::app::{push, Ev};
use std::cell::RefCell;
use std::mem::{size_of, zeroed};
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

pub const CLASS: &str = "PrismoCasa";
/// Botão da barra de cima: ligar e desligar o controle do gato.
const ID_CONTROL: u32 = 100;

struct Screen {
    /// Pixels do mapa (0xRRGGBB) e o tamanho do mapa.
    px: Vec<u32>,
    w: i32,
    h: i32,
    /// Onde o gato está, em pixels do mapa (x0, y0, x1, y1), para a mãozinha.
    cat: Option<(i32, i32, i32, i32)>,
    /// Tamanho do mapa (a janela mantém essa proporção, mesmo com os menus
    /// mostrando outra tela).
    aw: i32,
    ah: i32,
    /// Quantos pixels da imagem mostrada valem um pixel do mapa (a imagem
    /// do jogo pode vir ampliada para o texto do aviso ficar nítido).
    k: i32,
    /// Tela cheia: onde a janela estava e a barra de cima guardada.
    saved: Option<(RECT, HMENU)>,
}

thread_local! {
    static SCREEN: RefCell<Screen> = const {
        RefCell::new(Screen { px: Vec::new(), w: 0, h: 0, cat: None, k: 1, aw: 0, ah: 0, saved: None })
    };
}

/// Liga ou desliga a tela cheia da casinha (sem bordas, o monitor todo).
pub fn set_full(hwnd: HWND, on: bool) {
    if hwnd.is_null() {
        return;
    }
    let was = SCREEN.with(|s| s.borrow().saved.is_some());
    if was == on {
        return;
    }
    unsafe {
        if on {
            let mut r: RECT = zeroed();
            GetWindowRect(hwnd, &mut r);
            let menu = GetMenu(hwnd);
            SCREEN.with(|s| s.borrow_mut().saved = Some((r, menu)));
            SetMenu(hwnd, null_mut());
            let style = GetWindowLongW(hwnd, GWL_STYLE) as u32;
            SetWindowLongW(
                hwnd,
                GWL_STYLE,
                ((style & !WS_OVERLAPPEDWINDOW) | WS_POPUP) as i32,
            );
            let mon = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
            let mut mi: MONITORINFO = zeroed();
            mi.cbSize = size_of::<MONITORINFO>() as u32;
            GetMonitorInfoW(mon, &mut mi);
            let m = mi.rcMonitor;
            SetWindowPos(
                hwnd,
                HWND_TOP,
                m.left,
                m.top,
                m.right - m.left,
                m.bottom - m.top,
                SWP_FRAMECHANGED | SWP_NOOWNERZORDER,
            );
        } else {
            let Some((r, menu)) = SCREEN.with(|s| s.borrow_mut().saved.take()) else {
                return;
            };
            let style = GetWindowLongW(hwnd, GWL_STYLE) as u32;
            SetWindowLongW(
                hwnd,
                GWL_STYLE,
                ((style & !WS_POPUP) | WS_OVERLAPPEDWINDOW) as i32,
            );
            SetMenu(hwnd, menu);
            SetWindowPos(
                hwnd,
                null_mut(),
                r.left,
                r.top,
                r.right - r.left,
                r.bottom - r.top,
                SWP_FRAMECHANGED | SWP_NOOWNERZORDER | SWP_NOZORDER,
            );
        }
        InvalidateRect(hwnd, null(), 1);
    }
}

/// Ampliação e deslocamento do mapa dentro da área da janela: o desenho
/// ocupa a janela toda (a janela mantém a proporção do mapa ao redimensionar).
fn fit(cw: i32, ch: i32, w: i32, h: i32) -> (f64, i32, i32, i32, i32) {
    if w <= 0 || h <= 0 || cw <= 0 || ch <= 0 {
        return (1.0, 0, 0, w.max(1), h.max(1));
    }
    let s = (cw as f64 / w as f64).min(ch as f64 / h as f64);
    let (dw, dh) = ((w as f64 * s).round() as i32, (h as f64 * s).round() as i32);
    (s, (cw - dw) / 2, (ch - dh) / 2, dw, dh)
}

/// Tamanho das bordas da janela (o que não é área de desenho, com a barra
/// de cima).
fn frame_extra(hwnd: HWND) -> (i32, i32) {
    let mut wr: RECT = unsafe { zeroed() };
    unsafe { GetWindowRect(hwnd, &mut wr) };
    let (cw, ch) = client(hwnd);
    (wr.right - wr.left - cw, wr.bottom - wr.top - ch)
}

fn control_label(on: bool) -> &'static str {
    if on {
        "■ Parar de controlar  (Esc)"
    } else {
        "▶ Controlar o gato  (Tab)"
    }
}

/// Troca o texto do botão de controle na barra de cima.
pub fn set_control(hwnd: HWND, on: bool) {
    unsafe {
        let m = GetMenu(hwnd);
        if m.is_null() {
            return;
        }
        let t = w(control_label(on));
        ModifyMenuW(
            m,
            ID_CONTROL,
            MF_BYCOMMAND | MF_STRING,
            ID_CONTROL as usize,
            t.as_ptr(),
        );
        DrawMenuBar(hwnd);
    }
}

pub fn client(hwnd: HWND) -> (i32, i32) {
    let mut r: RECT = unsafe { zeroed() };
    unsafe { GetClientRect(hwnd, &mut r) };
    (r.right - r.left, r.bottom - r.top)
}

/// Ponto da janela (em pixels da tela, relativo à área do desenho) para
/// pixels do mapa.
pub fn to_map(hwnd: HWND, x: i32, y: i32) -> (f64, f64) {
    let (cw, ch) = client(hwnd);
    SCREEN.with(|s| {
        let s = s.borrow();
        let (k, ox, oy, _, _) = fit(cw, ch, s.w, s.h);
        let k = k * s.k.max(1) as f64;
        ((x - ox) as f64 / k, (y - oy) as f64 / k)
    })
}

/// Tamanho de um pixel do mapa na tela agora.
pub fn zoom(hwnd: HWND) -> f64 {
    let (cw, ch) = client(hwnd);
    SCREEN.with(|s| {
        let s = s.borrow();
        fit(cw, ch, s.w, s.h).0 * s.k.max(1) as f64
    })
}

/// O cursor (coordenadas da tela) está sobre o desenho da casinha?
pub fn screen_point_inside(hwnd: HWND, sx: i32, sy: i32) -> Option<(f64, f64)> {
    unsafe {
        if hwnd.is_null() || IsWindowVisible(hwnd) == 0 || IsIconic(hwnd) != 0 {
            return None;
        }
        let mut p = POINT { x: sx, y: sy };
        ScreenToClient(hwnd, &mut p);
        let (cw, ch) = client(hwnd);
        if p.x < 0 || p.y < 0 || p.x >= cw || p.y >= ch {
            return None;
        }
        // Outra janela na frente da casinha nesse ponto: não conta.
        let top = WindowFromPoint(POINT { x: sx, y: sy });
        if !top.is_null() && top != hwnd && GetAncestor(top, GA_ROOT) != hwnd {
            let cls = {
                let mut buf = [0u16; 64];
                let n = GetClassNameW(top, buf.as_mut_ptr(), 64);
                String::from_utf16_lossy(&buf[..n.max(0) as usize])
            };
            // O próprio gato (ou a bolinha) por cima não atrapalha.
            if cls != "PrismoSprite" {
                return None;
            }
        }
        let (mx, my) = to_map(hwnd, p.x, p.y);
        SCREEN.with(|s| {
            let s = s.borrow();
            let k = s.k.max(1) as f64;
            (mx >= 0.0 && my >= 0.0 && mx < s.w as f64 / k && my < s.h as f64 / k)
                .then_some((mx, my))
        })
    }
}

/// Troca o desenho mostrado e pede para repintar.
pub fn show(hwnd: HWND, px: &[u32], w_: i32, h_: i32, cat: Option<(i32, i32, i32, i32)>) {
    show_scaled(hwnd, px, w_, h_, cat, 1);
}

/// Como `show`, com a imagem já ampliada `k` vezes (o mouse continua em
/// pixels do mapa).
pub fn show_scaled(
    hwnd: HWND,
    px: &[u32],
    w_: i32,
    h_: i32,
    cat: Option<(i32, i32, i32, i32)>,
    k: i32,
) {
    SCREEN.with(|s| {
        let mut s = s.borrow_mut();
        s.px.clear();
        s.px.extend_from_slice(px);
        s.w = w_;
        s.h = h_;
        s.cat = cat;
        s.k = k.max(1);
    });
    unsafe { InvalidateRect(hwnd, null(), 0) };
}

pub fn create(hinst: HINSTANCE, icon: HICON, map_w: i32, map_h: i32, dpi: f64) -> HWND {
    unsafe {
        let cls = w(CLASS);
        let wc = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(proc_),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinst,
            hIcon: icon,
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            hbrBackground: null_mut(),
            lpszMenuName: null(),
            lpszClassName: cls.as_ptr(),
        };
        RegisterClassW(&wc);
        // Começa com cada pixel do mapa valendo 4 pixels (vezes o zoom do
        // Windows), sem passar de 85% da tela.
        let sw = GetSystemMetrics(SM_CXSCREEN);
        let sh = GetSystemMetrics(SM_CYSCREEN);
        let mut k = ((4.0 * dpi).round() as i32).max(1);
        while k > 1 && (map_w * k > sw * 85 / 100 || map_h * k > sh * 85 / 100) {
            k -= 1;
        }
        let style = WS_OVERLAPPEDWINDOW;
        let mut r = RECT {
            left: 0,
            top: 0,
            right: map_w * k,
            bottom: map_h * k,
        };
        AdjustWindowRectEx(&mut r, style, 1, 0);
        SCREEN.with(|s| {
            let mut s = s.borrow_mut();
            s.aw = map_w;
            s.ah = map_h;
        });
        let (ww, wh) = (r.right - r.left, r.bottom - r.top);
        let title = w("Casinha do gato");
        let hwnd = CreateWindowExW(
            0,
            cls.as_ptr(),
            title.as_ptr(),
            style,
            (sw - ww) / 2,
            (sh - wh) / 2,
            ww,
            wh,
            null_mut(),
            null_mut(),
            hinst,
            null(),
        );
        // A barra de cima, com o botão de controlar o gato.
        let bar = CreateMenu();
        let t = w(control_label(false));
        AppendMenuW(bar, MF_STRING, ID_CONTROL as usize, t.as_ptr());
        SetMenu(hwnd, bar);
        if !icon.is_null() {
            SendMessageW(hwnd, WM_SETICON, ICON_BIG as usize, icon as isize);
            SendMessageW(hwnd, WM_SETICON, ICON_SMALL as usize, icon as isize);
        }
        hwnd
    }
}

unsafe fn paint(hwnd: HWND) {
    let mut ps: PAINTSTRUCT = zeroed();
    let hdc = BeginPaint(hwnd, &mut ps);
    let (cw, ch) = client(hwnd);
    SCREEN.with(|s| {
        let s = s.borrow();
        let (_, ox, oy, dw, dh) = fit(cw, ch, s.w, s.h);
        // Sobra de 1 ou 2 pixels em volta do desenho (arredondamento): preto.
        let brush = CreateSolidBrush(0);
        for r in [
            RECT {
                left: 0,
                top: 0,
                right: cw,
                bottom: oy,
            },
            RECT {
                left: 0,
                top: oy + dh,
                right: cw,
                bottom: ch,
            },
            RECT {
                left: 0,
                top: oy,
                right: ox,
                bottom: oy + dh,
            },
            RECT {
                left: ox + dw,
                top: oy,
                right: cw,
                bottom: oy + dh,
            },
        ] {
            if r.right > r.left && r.bottom > r.top {
                FillRect(hdc, &r, brush);
            }
        }
        DeleteObject(brush);
        if s.px.len() == (s.w * s.h) as usize && s.w > 0 {
            let mut bi: BITMAPINFO = zeroed();
            bi.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
            bi.bmiHeader.biWidth = s.w;
            bi.bmiHeader.biHeight = -s.h;
            bi.bmiHeader.biPlanes = 1;
            bi.bmiHeader.biBitCount = 32;
            bi.bmiHeader.biCompression = BI_RGB;
            SetStretchBltMode(hdc, COLORONCOLOR);
            StretchDIBits(
                hdc,
                ox,
                oy,
                dw,
                dh,
                0,
                0,
                s.w,
                s.h,
                s.px.as_ptr() as *const _,
                &bi,
                DIB_RGB_COLORS,
                SRCCOPY,
            );
        }
    });
    EndPaint(hwnd, &ps);
}

/// O ponto da janela está em cima do gato?
pub fn over_cat(hwnd: HWND, x: i32, y: i32) -> bool {
    let (mx, my) = to_map(hwnd, x, y);
    SCREEN.with(|s| {
        s.borrow().cat.map_or(false, |(x0, y0, x1, y1)| {
            mx >= x0 as f64 - 1.0
                && mx <= x1 as f64 + 1.0
                && my >= y0 as f64 - 1.0
                && my <= y1 as f64 + 1.0
        })
    })
}

unsafe extern "system" fn proc_(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let x = (lp & 0xffff) as i16 as i32;
    let y = ((lp >> 16) & 0xffff) as i16 as i32;
    match msg {
        WM_PAINT => paint(hwnd),
        WM_ERASEBKGND => return 1,
        WM_LBUTTONDOWN => push(Ev::CasaDown(x, y)),
        WM_LBUTTONUP | WM_CAPTURECHANGED => push(Ev::Up(hwnd)),
        WM_RBUTTONUP => push(Ev::Menu(hwnd)),
        WM_MOUSEWHEEL => push(Ev::CasaWheel(((wp >> 16) & 0xffff) as i16 as i32)),
        WM_CHAR => {
            if let Some(c) = char::from_u32(wp as u32) {
                push(Ev::CasaChar(c));
            }
        }
        WM_CLOSE => push(Ev::CasaClose),
        WM_COMMAND if (wp & 0xffff) as u32 == ID_CONTROL => push(Ev::CasaControl),
        WM_SETCURSOR if (lp & 0xffff) as u32 == HTCLIENT => {
            let mut p: POINT = zeroed();
            GetCursorPos(&mut p);
            ScreenToClient(hwnd, &mut p);
            let c = if over_cat(hwnd, p.x, p.y) {
                IDC_HAND
            } else {
                IDC_ARROW
            };
            SetCursor(LoadCursorW(null_mut(), c));
            return 1;
        }
        WM_SIZING => {
            // Mantém a proporção do mapa: sem faixas em volta do desenho.
            let r = &mut *(lp as *mut RECT);
            let (mw, mh) = SCREEN.with(|s| {
                let s = s.borrow();
                if s.aw > 0 {
                    (s.aw, s.ah)
                } else {
                    (s.w, s.h)
                }
            });
            if mw > 0 && mh > 0 {
                let (ex, ey) = frame_extra(hwnd);
                let cw = (r.right - r.left - ex).max(1);
                let ch = (r.bottom - r.top - ey).max(1);
                let edge = wp as u32;
                if edge == WMSZ_TOP || edge == WMSZ_BOTTOM {
                    // Puxando em cima ou embaixo: a largura acompanha.
                    let nw = (ch as f64 * mw as f64 / mh as f64).round() as i32;
                    r.right = r.left + nw + ex;
                } else {
                    let nh = (cw as f64 * mh as f64 / mw as f64).round() as i32;
                    if edge == WMSZ_TOPLEFT || edge == WMSZ_TOPRIGHT {
                        r.top = r.bottom - nh - ey;
                    } else {
                        r.bottom = r.top + nh + ey;
                    }
                }
            }
            return 1;
        }
        WM_GETMINMAXINFO => {
            let mm = &mut *(lp as *mut MINMAXINFO);
            mm.ptMinTrackSize = POINT { x: 320, y: 260 };
        }
        _ => return DefWindowProcW(hwnd, msg, wp, lp),
    }
    0
}
