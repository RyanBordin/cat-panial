// O Prismo no Windows: janelinhas transparentes, mouse, teclado, menus,
// bandeja, a janela da casinha e a espera entre os quadros. O app em si
// (`crate::app`) é o mesmo do Linux; aqui só fica o que é do Windows.

mod audio;
mod saida;
pub use saida::som_inicia;
mod casinha;
mod gfx;
mod pad;
mod sys;

use crate::app::{push, Ev, MenuItem, Px};
use crate::world::{Display, Rect, Win};
pub use gfx::Sprite;
use std::cell::Cell;
use std::path::PathBuf;
use std::ptr::{null, null_mut};
use std::time::Instant;
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Registry::*;
use windows_sys::Win32::System::SystemInformation::GetTickCount;
use windows_sys::Win32::System::Threading::*;
use windows_sys::Win32::UI::Accessibility::{SetWinEventHook, HWINEVENTHOOK};
use windows_sys::Win32::UI::HiDpi::{
    GetDpiForSystem, SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, GetLastInputInfo, ReleaseCapture, SetCapture, LASTINPUTINFO, VK_LBUTTON,
    VK_RBUTTON,
};
use windows_sys::Win32::UI::Shell::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

/// Uma janela nossa.
pub type Wid = HWND;

/// O Windows tem bandeja: o botão direito no gato abre o menu curto.
pub const HAS_TRAY: bool = true;

const WM_TRAY: u32 = WM_APP + 1;
const WM_CALL: u32 = WM_APP + 2;

const RUN_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const RUN_VALUE: &str = "Prismo";
/// O valor da chave Run de antes do novo nome (nome antigo).
const OLD_RUN_VALUE: &str = "Cat Panial"; // nome antigo

fn w(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

thread_local! {
    static TASKBAR_MSG: Cell<u32> = const { Cell::new(0) };
    /// O Windows avisou que alguma janela mudou: reler a lista.
    static WINDOWS_DIRTY: Cell<bool> = const { Cell::new(true) };
    /// Alguém está arrastando ou redimensionando uma janela.
    static WINDOW_MOVING: Cell<bool> = const { Cell::new(false) };
}

const WINEVENT_SKIPOWNPROCESS: u32 = 2;

/// Avisos do Windows sobre janelas (sem ficar perguntando o tempo todo).
unsafe extern "system" fn win_event(
    _: HWINEVENTHOOK,
    event: u32,
    hwnd: HWND,
    id_object: i32,
    id_child: i32,
    _: u32,
    _: u32,
) {
    if hwnd.is_null() || id_object != OBJID_WINDOW || id_child != 0 {
        return;
    }
    match event {
        EVENT_SYSTEM_MOVESIZESTART => WINDOW_MOVING.with(|c| c.set(true)),
        EVENT_SYSTEM_MOVESIZEEND => {
            WINDOW_MOVING.with(|c| c.set(false));
            WINDOWS_DIRTY.with(|c| c.set(true));
        }
        // Mostrar e esconder acontecem com muita coisinha dentro das
        // janelas: só interessam as janelas de verdade.
        EVENT_OBJECT_SHOW | EVENT_OBJECT_HIDE if GetAncestor(hwnd, GA_ROOT) != hwnd => {}
        _ => WINDOWS_DIRTY.with(|c| c.set(true)),
    }
}

fn hook_window_events() {
    for (a, b) in [
        (EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_FOREGROUND),
        (EVENT_SYSTEM_MOVESIZESTART, EVENT_SYSTEM_MOVESIZEEND),
        (EVENT_SYSTEM_MINIMIZESTART, EVENT_SYSTEM_MINIMIZEEND),
        (EVENT_OBJECT_DESTROY, EVENT_OBJECT_HIDE),
    ] {
        unsafe {
            SetWinEventHook(
                a,
                b,
                null_mut(),
                Some(win_event),
                0,
                0,
                WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
            );
        }
    }
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let x = (lp & 0xffff) as i16 as i32;
    let y = ((lp >> 16) & 0xffff) as i16 as i32;
    match msg {
        WM_LBUTTONDOWN => push(Ev::Down(hwnd, x, y)),
        WM_LBUTTONUP | WM_CAPTURECHANGED => push(Ev::Up(hwnd)),
        WM_RBUTTONUP => push(Ev::Menu(hwnd)),
        WM_MOUSEACTIVATE => return MA_NOACTIVATE as LRESULT,
        WM_SETCURSOR => {
            SetCursor(LoadCursorW(null_mut(), IDC_HAND));
            return 1;
        }
        WM_TRAY => {
            let m = (lp & 0xffff) as u32;
            if m == WM_LBUTTONUP || m == WM_RBUTTONUP {
                push(Ev::Tray);
            }
        }
        WM_CALL => push(Ev::Call),
        WM_DISPLAYCHANGE | WM_SETTINGCHANGE | WM_DPICHANGED => push(Ev::Displays),
        WM_ENDSESSION if wp != 0 => push(Ev::Quit),
        _ if msg != 0 && msg == TASKBAR_MSG.with(|c| c.get()) => push(Ev::TaskbarCreated),
        _ => return DefWindowProcW(hwnd, msg, wp, lp),
    }
    0
}

/// Pasta dos arquivos do Prismo (%APPDATA%\Prismo).
pub fn data_dir() -> Option<PathBuf> {
    std::env::var_os("APPDATA").map(|a| PathBuf::from(a).join("Prismo"))
}

/// Onde a configuração ficava antes do projeto virar Prismo (nome antigo).
/// Só é lida quando ainda não existe a nova, para ninguém perder cor e ajustes.
pub fn old_config_path() -> Option<PathBuf> {
    std::env::var_os("APPDATA").map(|a| {
        PathBuf::from(a)
            .join("Cat Panial") // nome antigo
            .join("cat-panial-config.json") // nome antigo
    })
}

/// Nome do programa (o .exe, em minúsculas) de um processo.
pub fn exe_name(pid: u32) -> Option<String> {
    sys::exe_name(pid)
}

/// As teclas apertadas agora (códigos de tecla virtual do Windows).
pub struct Keys;

impl Keys {
    pub fn down(&self, vk: u16) -> bool {
        (unsafe { GetAsyncKeyState(vk as i32) } as u16) & 0x8000 != 0
    }
}

pub struct Os {
    hinst: HINSTANCE,
    app_hwnd: HWND,
    audio: audio::Audio,
    pad: pad::Pad,
    icon: HICON,
    casa: HWND,
    timer: HANDLE,
}

impl Os {
    /// Prepara o Windows. Já tendo outro Prismo aberto, chama ele e devolve
    /// None (este sai).
    pub fn init() -> Option<Os> {
        unsafe {
            // Uma instância só: a segunda chama o gato até o mouse e sai.
            let mutex_name = w("PrismoNative.SingleInstance");
            CreateMutexW(null(), 1, mutex_name.as_ptr());
            if GetLastError() == ERROR_ALREADY_EXISTS {
                let cls = w("PrismoApp");
                let other = FindWindowW(cls.as_ptr(), null());
                if !other.is_null() {
                    PostMessageW(other, WM_CALL, 0, 0);
                }
                return None;
            }
            SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
            migrate_autostart();
            let hinst = GetModuleHandleW(null());
            for (name, cursor) in [("PrismoApp", false), ("PrismoSprite", true)] {
                let cls = w(name);
                let wc = WNDCLASSW {
                    style: 0,
                    lpfnWndProc: Some(wndproc),
                    cbClsExtra: 0,
                    cbWndExtra: 0,
                    hInstance: hinst,
                    hIcon: null_mut(),
                    hCursor: if cursor {
                        LoadCursorW(null_mut(), IDC_HAND)
                    } else {
                        null_mut()
                    },
                    hbrBackground: null_mut(),
                    lpszMenuName: null(),
                    lpszClassName: cls.as_ptr(),
                };
                RegisterClassW(&wc);
                std::mem::forget(cls);
            }
            let tb = w("TaskbarCreated");
            TASKBAR_MSG.with(|c| c.set(RegisterWindowMessageW(tb.as_ptr())));
            let cls = w("PrismoApp");
            let title = w("Prismo");
            let app_hwnd = CreateWindowExW(
                WS_EX_TOOLWINDOW,
                cls.as_ptr(),
                title.as_ptr(),
                WS_POPUP,
                0,
                0,
                0,
                0,
                null_mut(),
                null_mut(),
                hinst,
                null(),
            );
            hook_window_events();
            let timer = CreateWaitableTimerExW(
                null(),
                null(),
                CREATE_WAITABLE_TIMER_HIGH_RESOLUTION,
                TIMER_ALL_ACCESS,
            );
            let timer = if timer.is_null() {
                CreateWaitableTimerW(null(), 0, null())
            } else {
                timer
            };
            Some(Os {
                hinst,
                app_hwnd,
                audio: audio::Audio::new(),
                pad: pad::Pad::new(),
                icon: null_mut(),
                casa: null_mut(),
                timer,
            })
        }
    }

    /// Zoom do Windows (1.0 = 100%).
    pub fn dpi(&self) -> f64 {
        unsafe { GetDpiForSystem() as f64 / 96.0 }
    }

    pub fn displays(&mut self) -> Vec<Display> {
        sys::displays()
    }

    pub fn windows(&mut self, own_pid: u32) -> Vec<(Win, u32)> {
        sys::windows(own_pid)
    }

    pub fn foreground(&mut self, own_pid: u32) -> Option<(u64, Rect)> {
        sys::foreground(own_pid)
    }

    /// Mudou alguma janela desde a última leitura?
    pub fn windows_dirty(&self) -> bool {
        WINDOWS_DIRTY.with(|c| c.get()) || WINDOW_MOVING.with(|c| c.get())
    }

    /// As janelas acabaram de ser lidas.
    pub fn windows_polled(&mut self) {
        WINDOWS_DIRTY.with(|c| c.set(false));
    }

    /// Processos tocando som agora.
    pub fn playing(&mut self, own_pid: u32) -> Vec<u32> {
        self.audio.playing(own_pid)
    }

    pub fn cursor(&self) -> (i32, i32) {
        let mut p = POINT { x: 0, y: 0 };
        unsafe { GetCursorPos(&mut p) };
        (p.x, p.y)
    }

    /// Botões esquerdo e direito do mouse apertados agora.
    pub fn buttons(&self) -> (bool, bool) {
        unsafe {
            (
                GetAsyncKeyState(VK_LBUTTON as i32) < 0,
                GetAsyncKeyState(VK_RBUTTON as i32) < 0,
            )
        }
    }

    /// Última vez que o dono mexeu em mouse ou teclado: uma marca (muda a
    /// cada uso) e há quantos segundos foi.
    pub fn last_input(&self) -> Option<(u32, f64)> {
        let mut lii = LASTINPUTINFO {
            cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32,
            dwTime: 0,
        };
        if unsafe { GetLastInputInfo(&mut lii) } == 0 {
            return None;
        }
        let idle = unsafe { GetTickCount() }.wrapping_sub(lii.dwTime) as f64 / 1000.0;
        Some((lii.dwTime, idle))
    }

    pub fn keys(&self) -> Keys {
        Keys
    }

    pub fn pad(&mut self) -> Option<crate::pad::RawPad> {
        self.pad.read()
    }

    /// O mouse continua mandando para esta janela até soltar o botão.
    pub fn capture(&self, w: Wid) {
        unsafe { SetCapture(w) };
    }

    pub fn release_capture(&self) {
        unsafe { ReleaseCapture() };
    }

    /// Uma janelinha transparente nova, sempre por cima (gato, bolinha,
    /// prateleira).
    pub fn sprite(&mut self, w_: i32, h_: i32) -> Sprite {
        let cls = w("PrismoSprite");
        let title = w("Prismo");
        let hwnd = unsafe {
            CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE,
                cls.as_ptr(),
                title.as_ptr(),
                WS_POPUP,
                0,
                0,
                w_,
                h_,
                null_mut(),
                null_mut(),
                self.hinst,
                null(),
            )
        };
        Sprite::new(hwnd)
    }

    /// Põe as janelinhas por cima de tudo, nesta ordem (a última fica na
    /// frente).
    pub fn keep_on_top(&self, order: &[&Sprite]) {
        for sp in order {
            unsafe {
                SetWindowPos(
                    sp.id(),
                    HWND_TOPMOST,
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
                )
            };
        }
    }

    /// Espera até `until` tratando as mensagens do Windows. Devolve true
    /// quando chegou a hora (false: acordou antes, com algo para tratar).
    pub fn wait(&mut self, until: Instant) -> bool {
        unsafe {
            let wait = until.saturating_duration_since(Instant::now());
            let due: i64 = -((wait.as_micros() as i64 * 10).max(1));
            SetWaitableTimer(self.timer, &due, 0, None, null(), 0);
            let r = MsgWaitForMultipleObjectsEx(
                1,
                &self.timer,
                INFINITE,
                QS_ALLINPUT,
                MWMO_INPUTAVAILABLE,
            );
            let mut msg: MSG = std::mem::zeroed();
            while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
                if msg.message == WM_QUIT {
                    push(Ev::Quit);
                }
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            r == WAIT_OBJECT_0
        }
    }

    /// Mostra o menu no ponto e devolve o item escolhido (0: nenhum).
    pub fn popup(&mut self, items: &[MenuItem], at: (i32, i32)) -> u32 {
        unsafe fn build(items: &[MenuItem]) -> HMENU {
            let m = CreatePopupMenu();
            let mut radios: Vec<(u32, bool)> = Vec::new();
            let flush = |radios: &mut Vec<(u32, bool)>| {
                if let (Some(f), Some(l)) = (radios.first(), radios.last()) {
                    if let Some(on) = radios.iter().find(|r| r.1) {
                        CheckMenuRadioItem(m, f.0, l.0, on.0, MF_BYCOMMAND);
                    }
                }
                radios.clear();
            };
            for it in items {
                match it {
                    MenuItem::Item {
                        id,
                        text,
                        checked,
                        enabled,
                        radio,
                    } => {
                        let t = w(text);
                        let mut f = MF_STRING;
                        if *checked && !radio {
                            f |= MF_CHECKED;
                        }
                        if !enabled {
                            f |= MF_GRAYED;
                        }
                        AppendMenuW(m, f, *id as usize, t.as_ptr());
                        if *radio {
                            radios.push((*id, *checked));
                        } else {
                            flush(&mut radios);
                        }
                    }
                    MenuItem::Sep => {
                        flush(&mut radios);
                        AppendMenuW(m, MF_SEPARATOR, 0, null());
                    }
                    MenuItem::Sub(text, children) => {
                        flush(&mut radios);
                        let t = w(text);
                        AppendMenuW(m, MF_POPUP, build(children) as usize, t.as_ptr());
                    }
                }
            }
            flush(&mut radios);
            m
        }
        unsafe {
            let m = build(items);
            // O menu só fecha direito (clicando fora) se a dona dele estiver
            // em primeiro plano.
            SetForegroundWindow(self.app_hwnd);
            let id = TrackPopupMenuEx(
                m,
                TPM_RETURNCMD | TPM_RIGHTBUTTON | TPM_NONOTIFY,
                at.0,
                at.1,
                self.app_hwnd,
                null(),
            ) as u32;
            PostMessageW(self.app_hwnd, WM_NULL, 0, 0);
            DestroyMenu(m);
            id
        }
    }

    fn tray_data(&self) -> NOTIFYICONDATAW {
        let mut nid: NOTIFYICONDATAW = unsafe { std::mem::zeroed() };
        nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
        nid.hWnd = self.app_hwnd;
        nid.uID = 1;
        nid
    }

    /// Ícone do programa (bandeja e casinha) a partir do desenho do gato.
    pub fn set_icon(&mut self, gw: i32, gh: i32, g: &[Option<Px>]) {
        unsafe {
            let size = GetSystemMetrics(SM_CXSMICON).max(16);
            let icon = gfx::make_icon(size, gw, gh, g);
            let mut nid = self.tray_data();
            nid.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
            nid.uCallbackMessage = WM_TRAY;
            nid.hIcon = icon;
            for (i, c) in "Prismo".encode_utf16().enumerate() {
                nid.szTip[i] = c;
            }
            if Shell_NotifyIconW(NIM_MODIFY, &nid) == 0 {
                Shell_NotifyIconW(NIM_ADD, &nid);
            }
            if !self.icon.is_null() {
                DestroyIcon(self.icon);
            }
            self.icon = icon;
        }
    }

    pub fn remove_tray(&mut self) {
        unsafe {
            let nid = self.tray_data();
            Shell_NotifyIconW(NIM_DELETE, &nid);
            CloseHandle(self.timer);
        }
    }

    // --- A janela da casinha ----------------------------------------------

    pub fn casa_create(&mut self, map_w: i32, map_h: i32, dpi: f64) -> Option<Wid> {
        let h = casinha::create(self.hinst, self.icon, map_w, map_h, dpi);
        self.casa = h;
        (!h.is_null()).then_some(h)
    }

    pub fn casa_show(&self, px: &[u32], w_: i32, h_: i32, cat: Option<(i32, i32, i32, i32)>) {
        casinha::show(self.casa, px, w_, h_, cat)
    }

    pub fn casa_show_scaled(
        &self,
        px: &[u32],
        w_: i32,
        h_: i32,
        cat: Option<(i32, i32, i32, i32)>,
        k: i32,
    ) {
        casinha::show_scaled(self.casa, px, w_, h_, cat, k)
    }

    pub fn casa_set_full(&self, on: bool) {
        casinha::set_full(self.casa, on)
    }

    pub fn casa_set_control(&self, on: bool) {
        casinha::set_control(self.casa, on)
    }

    pub fn casa_client(&self) -> (i32, i32) {
        casinha::client(self.casa)
    }

    pub fn casa_to_map(&self, x: i32, y: i32) -> (f64, f64) {
        casinha::to_map(self.casa, x, y)
    }

    pub fn casa_zoom(&self) -> f64 {
        casinha::zoom(self.casa)
    }

    pub fn casa_point_inside(&self, sx: i32, sy: i32) -> Option<(f64, f64)> {
        casinha::screen_point_inside(self.casa, sx, sy)
    }

    pub fn casa_over_cat(&self, x: i32, y: i32) -> bool {
        casinha::over_cat(self.casa, x, y)
    }

    /// Ponto da tela para a área do desenho da casinha.
    pub fn casa_from_screen(&self, x: i32, y: i32) -> (i32, i32) {
        let mut pt = POINT { x, y };
        unsafe { windows_sys::Win32::Graphics::Gdi::ScreenToClient(self.casa, &mut pt) };
        (pt.x, pt.y)
    }

    /// Mostra a casinha (desminimiza) e traz para a frente.
    pub fn casa_open(&self) {
        unsafe {
            if IsIconic(self.casa) != 0 {
                ShowWindow(self.casa, SW_RESTORE);
            } else {
                ShowWindow(self.casa, SW_SHOW);
            }
            SetForegroundWindow(self.casa);
        }
    }

    pub fn casa_hide(&self) {
        unsafe { ShowWindow(self.casa, SW_HIDE) };
    }

    pub fn casa_visible(&self) -> bool {
        !self.casa.is_null()
            && unsafe { IsWindowVisible(self.casa) != 0 && IsIconic(self.casa) == 0 }
    }

    /// A casinha é a janela da frente (recebe o teclado)?
    pub fn casa_focused(&self) -> bool {
        !self.casa.is_null() && unsafe { GetForegroundWindow() } == self.casa
    }
}

// --- Abrir junto com o computador (chave Run do usuário) --------------------

pub fn autostart_enabled() -> bool {
    let key = w(RUN_KEY);
    let val = w(RUN_VALUE);
    unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            key.as_ptr(),
            val.as_ptr(),
            RRF_RT_REG_SZ,
            null_mut(),
            null_mut(),
            null_mut(),
        ) == 0
    }
}
/// Quem marcou "Abrir com o Windows" ainda com o nome antigo continua com
/// ele marcado: troca o valor antigo da chave Run pelo novo, apontando para
/// este exe.
fn migrate_autostart() {
    let key = w(RUN_KEY);
    let old = w(OLD_RUN_VALUE);
    let had_old = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            key.as_ptr(),
            old.as_ptr(),
            RRF_RT_REG_SZ,
            null_mut(),
            null_mut(),
            null_mut(),
        ) == 0
    };
    if had_old {
        unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, key.as_ptr(), old.as_ptr()) };
        set_autostart(true);
    }
}

pub fn set_autostart(on: bool) {
    let key = w(RUN_KEY);
    let val = w(RUN_VALUE);
    unsafe {
        if on {
            let Ok(exe) = std::env::current_exe() else {
                return;
            };
            // Abrindo junto com o computador, o gato já vai para o PC.
            let data = w(&format!("\"{}\" --pc", exe.display()));
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                key.as_ptr(),
                val.as_ptr(),
                REG_SZ,
                data.as_ptr() as *const _,
                (data.len() * 2) as u32,
            );
        } else {
            RegDeleteKeyValueW(HKEY_CURRENT_USER, key.as_ptr(), val.as_ptr());
        }
    }
}
