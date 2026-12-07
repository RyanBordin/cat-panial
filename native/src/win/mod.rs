// O gato no Windows: janelinha transparente, mouse, menus, bandeja e o loop.
// Mesmo comportamento da versão em Electron (src/main.js), sem navegador.

mod audio;
mod casinha;
mod gfx;
mod pad;
mod sys;

use crate::activity::{Activity, AWAY_AFTER_SECS};
use crate::ball::{Ball, BALL};
use crate::brain::{self, By, Cat, Command, St, ENERGY, TUNING};
use crate::config::{Config, COLORS, SIZES, SKINS};
use crate::layout::{js_round, zzz_pixels, Pose, Table, CH, CW};
use crate::world::{build_world, Aware, Display, Key, Win, World, SHELF, SHELF_H, SHELF_W};
use gfx::{Px, Sprite};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::path::PathBuf;
use std::ptr::{null, null_mut};
use std::time::{Duration, Instant};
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

// Ritmo do loop: 60 quadros por segundo quando ele se mexe; parado e sem o
// mouse por perto, 8 bastam.
const TICK: Duration = Duration::from_micros(16_667);
const CALM_TICK: Duration = Duration::from_millis(125);
const CALM_AFTER: Duration = Duration::from_millis(400);
const STEP_MAX: f64 = 0.05;
// As janelas são relidas quando o Windows avisa que algo mudou (abriu,
// fechou, minimizou, trocou de janela da frente, arrastou). Sem aviso, uma
// conferida por segundo pega o resto (maximizar, encaixar com Win+seta).
const POLL_SOON: Duration = Duration::from_millis(40);
const POLL_IDLE: Duration = Duration::from_secs(1);
/// De quanto em quanto tempo vê quem está tocando som.
const AUDIO_EVERY: Duration = Duration::from_secs(2);
/// Depois de parar de tocar, ainda conta como tocando por um tempo (pausa
/// curta, silêncio entre músicas).
const AUDIO_HOLD: Duration = Duration::from_secs(6);
/// Digitou há menos que isso: "está digitando".
const TYPING_HOLD: Duration = Duration::from_secs(4);
/// Cliques contam por esse tempo.
const CLICK_HOLD: Duration = Duration::from_secs(8);

const WM_TRAY: u32 = WM_APP + 1;
const WM_CALL: u32 = WM_APP + 2;
const BW: i32 = BALL as i32 + 2; // janela da bolinha, com 1 pixel de folga

// Itens dos menus.
const ID_BALL: u32 = 1;
const ID_PLAY: u32 = 2;
const ID_SLEEP: u32 = 3;
const ID_CALL: u32 = 4;
const ID_CASA: u32 = 5;
const ID_HOME: u32 = 6;
const ID_CASA_BALL: u32 = 7;
/// Pixels do mapa por pixel da skin simples na casinha.
const HOUSE_SIMPLE_SCALE: i32 = crate::casa::HOUSE_SCALE;
const ID_ENERGY: u32 = 10; // + 0 (Automático) ou 1..5
const ID_LOCK: u32 = 20;
const ID_COLOR: u32 = 30; // + índice
const ID_SIZE: u32 = 40; // + índice
const ID_CLIMB: u32 = 50;
const ID_HIDE_FS: u32 = 51;
const ID_AUTOSTART: u32 = 52;
const ID_SKIN: u32 = 70; // + índice
const ID_SHELF_ADD: u32 = 60;
const ID_SHELF_DEL: u32 = 61;
const ID_SHELF_CLEAR: u32 = 62;
const ID_QUIT: u32 = 99;

const RUN_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const RUN_VALUE: &str = "Prismo";
/// O valor da chave Run de antes do novo nome (nome antigo).
const OLD_RUN_VALUE: &str = "Cat Panial"; // nome antigo

fn w(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

// --- Eventos: a janela só anota o que aconteceu; o loop trata depois. -------

enum Ev {
    Down(HWND, i32, i32),
    Up(HWND),
    Menu(HWND),
    Tray,
    Call,
    Displays,
    TaskbarCreated,
    Quit,
    /// Clique na casinha (ponto da área do desenho).
    CasaDown(i32, i32),
    CasaClose,
    /// Botão "Controlar o gato" da casinha.
    CasaControl,
    /// Rodinha do mouse e letras digitadas na casinha (menus).
    CasaWheel(i32),
    CasaChar(char),
}

thread_local! {
    static EVENTS: RefCell<Vec<Ev>> = const { RefCell::new(Vec::new()) };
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

/// O que o app anota do uso do mouse e do teclado: só horários e posições
/// (nunca quais teclas).
#[derive(Default)]
struct Input {
    last_input: u32,
    last_cursor: (i32, i32),
    down: bool,
    typed_at: Option<Instant>,
    clicks: Vec<(f64, f64, Instant)>,
    idle: f64,
}

fn push(e: Ev) {
    EVENTS.with(|q| q.borrow_mut().push(e));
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

// --- O app ---------------------------------------------------------------

struct Pressed {
    x: i32,
    y: i32,
    at: Instant,
    by: By,
}

/// Uma prateleira: tábua que o dono põe onde quiser, na frente de tudo.
struct Shelf {
    id: u64,
    x: i32,
    y: i32,
    sprite: Sprite,
}

struct App {
    hinst: HINSTANCE,
    app_hwnd: HWND,
    pid: u32,
    config: Config,
    config_path: Option<PathBuf>,
    dpi: f64,
    cat: Cat,
    sprite: Sprite,
    ball: Option<Ball>,
    ball_sprite: Option<Sprite>,
    ball_pressed: bool,
    pressed: Option<Pressed>,
    displays: Vec<Display>,
    windows: Vec<Win>,
    /// Processo de cada janela de `windows`.
    pids: Vec<u32>,
    fg_fullscreen: bool,
    /// Janela da frente.
    fg_key: Option<u64>,
    input: Input,
    audio: audio::Audio,
    next_audio: Instant,
    /// Nome do .exe de cada processo (cache).
    exes: HashMap<u32, Option<String>>,
    /// Programas tocando som e quando foram ouvidos por último.
    heard: HashMap<String, Instant>,
    /// Janelas tocando som (pelas chaves).
    noisy: Vec<Key>,
    /// Janelas já vistas (para saber quando abre uma nova).
    seen: HashMap<u64, Instant>,
    seen_ready: bool,
    world: World,
    world_key: Option<(u64, u64, u64, Option<u64>, i32, Option<u64>)>,
    displays_ver: u64,
    windows_ver: u64,
    last_pose: Option<Pose>,
    last_tick: Instant,
    last_move: Instant,
    calm: bool,
    next_poll: Instant,
    next_top: Instant,
    next_displays: Instant,
    next_sleep_cmd: Instant,
    next_activity: Instant,
    activity: Activity,
    tray_icon: HICON,
    shelves: Vec<Shelf>,
    shelves_ver: u64,
    next_shelf_id: u64,
    /// Arrastando uma prateleira: qual, e onde o mouse pegou nela.
    shelf_drag: Option<(u64, i32, i32)>,
    /// Prateleira em que o menu foi aberto.
    menu_shelf: Option<u64>,
    /// A casinha (se o exe tem mapas e o pacote de gatos) e a janela dela.
    house: Option<crate::casa::House>,
    casa_hwnd: HWND,
    /// O gato está dentro da casinha.
    home: bool,
    /// Tirando o gato da casinha com o mouse.
    carry: bool,
    casa_fb: Vec<u32>,
    /// Menus e editor do quarto, desenhados por cima da casinha.
    ui: crate::ui::Ui,
    ui_fb: Vec<u32>,
    /// Teclas dos menus no quadro anterior, rodinha, letras e o mouse.
    ui_keys: [bool; 14],
    ui_wheel: i32,
    ui_chars: Vec<char>,
    ui_click: bool,
    ui_release: bool,
    ui_rclick: bool,
    ui_held: bool,
    /// Mouse em cima do aviso "Clique aqui para controlar".
    hint_hover: bool,
    /// "Abrir com o Windows" (ler o registro a cada quadro é caro).
    autostart_on: bool,
    /// O último desenho mostrado (posição, quadro, lado), para não repintar à toa.
    casa_last: Option<(i32, i32, &'static str, i32, bool, u32, (i32, i32))>,
    /// Controle de videogame e as teclas do quadro anterior (para pegar só
    /// o aperto).
    pad: pad::Pad,
    keys_prev: [bool; 4],
    keys_test: [bool; 2],
    /// Clique esquerdo na casinha controlando: bater (ou atirar).
    click_attack: bool,
    /// Quando e onde o gato do quarto foi pego (para saber se foi só um
    /// clique de carinho).
    casa_press: Option<(Instant, (i32, i32), crate::casa::Cat)>,
    next_reload: Instant,
    quit: bool,
}

pub fn run() {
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
            return;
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

        let mut app = App::new(hinst);
        app.main_loop();
        app.shutdown();
    }
}

fn sprite_window(hinst: HINSTANCE, w_: i32, h_: i32) -> HWND {
    let cls = w("PrismoSprite");
    let title = w("Prismo");
    unsafe {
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
            hinst,
            null(),
        )
    }
}

/// Onde fica a arrumação do quarto (feita no editor).
fn room_path(name: &str) -> Option<PathBuf> {
    std::env::var_os("APPDATA").map(|a| {
        PathBuf::from(a)
            .join("Prismo")
            .join(format!("quarto-{name}.txt"))
    })
}

/// A aventura salva (mapa e ponto onde o gato parou).
fn save_path() -> Option<PathBuf> {
    std::env::var_os("APPDATA").map(|a| PathBuf::from(a).join("Prismo").join("aventura.txt"))
}

fn write_save(save: &Option<crate::casa::Save>) {
    let (Some(p), Some(s)) = (save_path(), save) else {
        return;
    };
    if let Some(d) = p.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    let _ = std::fs::write(p, s.to_text());
}

fn config_path() -> Option<PathBuf> {
    std::env::var_os("APPDATA").map(|a| PathBuf::from(a).join("Prismo").join("prismo-config.json"))
}

/// Onde a configuração ficava antes do projeto virar Prismo (nome antigo).
/// Só é lida quando ainda não existe a nova, para ninguém perder cor e ajustes.
fn old_config_path() -> Option<PathBuf> {
    std::env::var_os("APPDATA").map(|a| {
        PathBuf::from(a)
            .join("Cat Panial") // nome antigo
            .join("cat-panial-config.json") // nome antigo
    })
}

fn cursor_pos() -> (i32, i32) {
    let mut p = POINT { x: 0, y: 0 };
    unsafe { GetCursorPos(&mut p) };
    (p.x, p.y)
}

impl App {
    fn new(hinst: HINSTANCE) -> App {
        let path = config_path();
        let config = path
            .as_ref()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .or_else(|| old_config_path().and_then(|p| std::fs::read_to_string(p).ok()))
            .map(|t| Config::parse(&t))
            .unwrap_or_default();
        let app_hwnd = unsafe {
            let cls = w("PrismoApp");
            let title = w("Prismo");
            CreateWindowExW(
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
            )
        };
        let displays = sys::displays();
        let dpi = unsafe { GetDpiForSystem() } as f64 / 96.0;
        let now = Instant::now();
        let mut app = App {
            hinst,
            app_hwnd,
            pid: unsafe { GetCurrentProcessId() },
            config,
            config_path: path,
            dpi: if dpi > 0.0 { dpi } else { 1.0 },
            cat: Cat::new(0.0, 0.0, 4.0),
            sprite: Sprite::new(sprite_window(hinst, CW * 4, CH * 4)),
            ball: None,
            ball_sprite: None,
            ball_pressed: false,
            pressed: None,
            displays,
            windows: Vec::new(),
            pids: Vec::new(),
            fg_fullscreen: false,
            fg_key: None,
            input: Input::default(),
            audio: audio::Audio::new(),
            next_audio: now,
            exes: HashMap::new(),
            heard: HashMap::new(),
            noisy: Vec::new(),
            seen: HashMap::new(),
            seen_ready: false,
            world: World::default(),
            world_key: None,
            displays_ver: 1,
            windows_ver: 1,
            last_pose: None,
            last_tick: now,
            last_move: now,
            calm: false,
            next_poll: now,
            next_top: now,
            next_displays: now + Duration::from_secs(3),
            next_sleep_cmd: now + Duration::from_millis(1500),
            next_activity: now,
            activity: Activity::default(),
            tray_icon: null_mut(),
            shelves: Vec::new(),
            shelves_ver: 1,
            next_shelf_id: 1,
            shelf_drag: None,
            menu_shelf: None,
            house: None,
            casa_hwnd: null_mut(),
            home: false,
            carry: false,
            casa_fb: Vec::new(),
            ui: crate::ui::Ui::new(),
            ui_fb: Vec::new(),
            ui_keys: [true; 14],
            ui_wheel: 0,
            ui_chars: Vec::new(),
            ui_click: false,
            ui_release: false,
            ui_rclick: false,
            ui_held: false,
            hint_hover: false,
            autostart_on: autostart_enabled(),
            casa_last: None,
            pad: pad::Pad::new(),
            keys_prev: [false; 4],
            keys_test: [false; 2],
            click_attack: false,
            casa_press: None,
            next_reload: now,
            quit: false,
        };
        for (x, y) in app.config.shelves.clone() {
            app.add_shelf_at(x, y);
        }
        let s = app.scale();
        let (x, y) = app
            .displays
            .first()
            .map(|d| (d.work.x + d.work.width / 2.0, d.work.y + 10.0))
            .unwrap_or((500.0, 10.0));
        app.cat = Cat::new(x, y, s as f64);
        app.cat.climb = app.config.climb;
        app.cat.energy = app.config.energy;
        if app.config.energy_auto {
            app.cat.energy = app.activity.level();
        }
        app.add_tray();
        app.make_house();
        hook_window_events();
        app.poll_windows();
        if std::env::var_os("PRISMO_BALL").is_some() {
            app.start_ball();
        }
        app
    }

    /// Tamanho de cada pixel do desenho na tela: o tamanho escolhido vezes o
    /// zoom do Windows, arredondado para o desenho continuar nítido.
    /// Na skin detalhada (o dobro de resolução) fica sempre par, para cada
    /// pixel dela ter um tamanho inteiro na tela.
    fn scale(&self) -> i32 {
        let s = self.base_scale();
        if self.table().k == 2 {
            // Cada pixel do pacote com 3/4 do pixel da simples: o gato
            // detalhado fica do tamanho do simples (ele tem mais pixels).
            2 * ((s * 3 + 2) / 4).max(1)
        } else {
            s
        }
    }

    /// O tamanho escolhido vezes o zoom do Windows (bolinha e prateleiras).
    fn base_scale(&self) -> i32 {
        ((self.config.scale as f64 * self.dpi).round() as i32).max(1)
    }

    /// Os quadros da skin e pelagem escolhidas.
    fn table(&self) -> &'static Table {
        if self.config.skin == "detalhada" {
            if let Some(t) = Table::detailed(&self.config.color) {
                return t;
            }
        }
        Table::simple()
    }

    /// Cor de cada índice dos quadros.
    fn palette(&self) -> Vec<u32> {
        if self.table().k == 2 {
            if let Some(c) = crate::pack::coat(&self.config.color) {
                return c.pal.to_vec();
            }
        }
        self.config.simple_pal().to_vec()
    }

    fn save(&self) {
        if let Some(p) = &self.config_path {
            if let Some(dir) = p.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            let _ = std::fs::write(p, self.config.to_json());
        }
    }

    // --- Mundo -------------------------------------------------------------

    fn refresh_displays(&mut self) {
        let d = sys::displays();
        if d != self.displays && !d.is_empty() {
            self.displays = d;
            self.displays_ver += 1;
        }
        let dpi = unsafe { GetDpiForSystem() } as f64 / 96.0;
        if dpi > 0.0 && dpi != self.dpi {
            self.dpi = dpi;
            self.apply_scale();
        }
    }

    fn poll_windows(&mut self) {
        WINDOWS_DIRTY.with(|c| c.set(false));
        let (list, pids): (Vec<Win>, Vec<u32>) = if self.config.climb {
            sys::windows(self.pid).into_iter().unzip()
        } else {
            (Vec::new(), Vec::new())
        };
        if list != self.windows {
            self.notice_new(&list);
            self.windows = list;
            self.pids = pids;
            self.windows_ver += 1;
            self.update_noisy();
        }
        let fg = sys::foreground(self.pid);
        self.fg_key = fg.map(|f| f.0);
        self.fg_fullscreen = fg.map_or(false, |(_, r)| {
            self.displays.iter().any(|d| {
                (r.x - d.bounds.x).abs() <= 2.0
                    && (r.y - d.bounds.y).abs() <= 2.0
                    && (r.width - d.bounds.width).abs() <= 2.0
                    && (r.height - d.bounds.height).abs() <= 2.0
            })
        });
    }

    /// Abriu uma janela que ele nunca viu (ou não via há muito tempo): o
    /// gato pode ir ver.
    fn notice_new(&mut self, list: &[Win]) {
        let now = Instant::now();
        let fresh = list
            .iter()
            .find(|w| !self.seen.contains_key(&w.key))
            .map(|w| w.key);
        for w in list {
            self.seen.insert(w.key, now);
        }
        if self.seen.len() > 400 {
            self.seen
                .retain(|_, t| now.duration_since(*t) < Duration::from_secs(600));
        }
        if let (Some(k), true) = (fresh, self.seen_ready) {
            brain::notice(&mut self.cat, Key::Win(k));
        }
        self.seen_ready = true;
    }

    fn exe(&mut self, pid: u32) -> Option<String> {
        if self.exes.len() > 500 {
            self.exes.clear();
        }
        self.exes
            .entry(pid)
            .or_insert_with(|| sys::exe_name(pid))
            .clone()
    }

    /// Quem está tocando som agora (de 2 em 2 segundos).
    fn listen(&mut self) {
        let now = Instant::now();
        for pid in self.audio.playing(self.pid) {
            if let Some(name) = self.exe(pid) {
                self.heard.insert(name, now);
            }
        }
        self.heard
            .retain(|_, t| now.duration_since(*t) < AUDIO_HOLD);
        self.update_noisy();
    }

    /// Janelas dos programas que estão tocando. O som de um navegador sai de
    /// outro processo do mesmo programa, por isso compara pelo nome do .exe.
    fn update_noisy(&mut self) {
        let mut noisy = Vec::new();
        if !self.heard.is_empty() {
            for i in 0..self.windows.len() {
                let pid = self.pids.get(i).copied().unwrap_or(0);
                if self.exe(pid).is_some_and(|n| self.heard.contains_key(&n)) {
                    noisy.push(Key::Win(self.windows[i].key));
                }
            }
        }
        self.noisy = noisy;
    }

    /// Mouse e teclado: onde clicou e se está digitando (só horários e
    /// posições, nunca as teclas). Botão do mouse apertado fora do gato,
    /// da bolinha e das prateleiras conta como clique.
    fn sample_input(&mut self, cursor: (i32, i32), now: Instant) {
        let mut lii = LASTINPUTINFO {
            cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32,
            dwTime: 0,
        };
        let ok = unsafe { GetLastInputInfo(&mut lii) } != 0;
        let down = unsafe {
            GetAsyncKeyState(VK_LBUTTON as i32) < 0 || GetAsyncKeyState(VK_RBUTTON as i32) < 0
        };
        let inp = &mut self.input;
        if down
            && !inp.down
            && self.pressed.is_none()
            && !self.ball_pressed
            && self.shelf_drag.is_none()
        {
            let over = |sp: &Sprite| {
                let (w, h) = sp.size();
                sp.visible
                    && cursor.0 >= sp.x
                    && cursor.0 < sp.x + w
                    && cursor.1 >= sp.y
                    && cursor.1 < sp.y + h
            };
            let mine = over(&self.sprite)
                || self.ball_sprite.as_ref().is_some_and(over)
                || self.shelves.iter().any(|o| over(&o.sprite));
            if !mine {
                inp.clicks.push((cursor.0 as f64, cursor.1 as f64, now));
            }
        }
        if ok && lii.dwTime != inp.last_input {
            // Mexeu em alguma coisa sem mexer o mouse: teclado.
            if cursor == inp.last_cursor && !down && !inp.down {
                inp.typed_at = Some(now);
            }
            inp.last_input = lii.dwTime;
        }
        inp.idle = if ok {
            unsafe { GetTickCount() }.wrapping_sub(lii.dwTime) as f64 / 1000.0
        } else {
            0.0
        };
        inp.down = down;
        inp.last_cursor = cursor;
        inp.clicks.retain(|c| now.duration_since(c.2) < CLICK_HOLD);
        if inp.clicks.len() > 8 {
            inp.clicks.remove(0);
        }
    }

    /// O que o gato percebe agora.
    fn aware(&self, now: Instant) -> Aware {
        let fg = self.fg_key.map(Key::Win);
        let typing = self
            .input
            .typed_at
            .is_some_and(|t| now.duration_since(t) < TYPING_HOLD);
        Aware {
            clicks: self.input.clicks.iter().map(|c| (c.0, c.1)).collect(),
            typing_in: if typing { fg } else { None },
            work: fg,
            follow: self.config.energy_auto,
            noisy: self.noisy.clone(),
            // Assistindo: tela cheia, ou a janela da frente está tocando.
            quiet: self.fg_fullscreen || fg.is_some_and(|k| self.noisy.contains(&k)),
            idle: self.input.idle,
        }
    }

    fn lock_id(&self) -> Option<u64> {
        self.config
            .lock_display
            .filter(|id| self.displays.iter().any(|d| d.id == *id))
    }

    fn display_at(&self, x: f64, y: f64) -> Option<&Display> {
        self.displays
            .iter()
            .find(|d| {
                x >= d.bounds.x
                    && x < d.bounds.x + d.bounds.width
                    && y >= d.bounds.y - 2000.0
                    && y < d.bounds.y + d.bounds.height + 2000.0
            })
            .or(self.displays.first())
    }

    /// Só remonta o mundo quando muda alguma coisa nele.
    fn update_world(&mut self, cursor: (i32, i32)) {
        let s = self.scale();
        let lock = self.lock_id();
        let (cx, cy) = (cursor.0 as f64, cursor.1 as f64);
        let home = if lock.is_none() && self.displays.len() > 1 {
            self.displays
                .iter()
                .find(|o| {
                    cx >= o.bounds.x
                        && cx < o.bounds.x + o.bounds.width
                        && cy >= o.bounds.y
                        && cy < o.bounds.y + o.bounds.height
                })
                .map(|d| d.id)
        } else {
            None
        };
        let key = (
            self.displays_ver,
            self.windows_ver,
            self.shelves_ver,
            lock,
            s,
            home,
        );
        if self.world_key != Some(key) {
            // As prateleiras ficam na frente de todas as janelas.
            let bs = self.base_scale();
            let mut wins: Vec<Win> = self
                .shelves
                .iter()
                .map(|sh| Win {
                    key: SHELF | sh.id,
                    rect: crate::world::Rect {
                        x: sh.x as f64,
                        y: sh.y as f64,
                        // A prateleira é desenhada no tamanho da bolinha (sem o
                        // ajuste da skin detalhada): a plataforma tem que ter
                        // o mesmo tamanho do desenho.
                        width: (SHELF_W * bs) as f64,
                        height: (SHELF_H * bs) as f64,
                    },
                })
                .collect();
            if self.config.climb {
                wins.extend_from_slice(&self.windows);
            }
            let sf = s as f64;
            self.world = build_world(
                &self.displays,
                &wins,
                lock,
                Some((cx, cy)),
                2.0 * TUNING.edge_margin * sf + 4.0 * sf,
                TUNING.headroom * sf,
            );
            self.world_key = Some(key);
        }
        self.world.cursor = Some((cx, cy));
    }

    // --- Desenho -----------------------------------------------------------

    fn cat_grid(&self, p: &Pose) -> Vec<Option<Px>> {
        let t = self.table();
        let pal = self.palette();
        let (cw, ch) = (t.cw(), t.ch());
        let mut g = vec![None; (cw * ch) as usize];
        let px = t.pixels(p);
        for &(x, y, v) in &px {
            if (0..cw).contains(&x) && (0..ch).contains(&y) {
                g[(y * cw + x) as usize] = Some(Px::Color(pal[v as usize % pal.len()]));
            }
        }
        // Folga em volta, invisível, para ficar fácil de pegar.
        let r = t.k;
        for &(x, y, _) in &px {
            for dy in -r..=r {
                for dx in -r..=r {
                    let (nx, ny) = (x + dx, y + dy);
                    if (0..cw).contains(&nx)
                        && (0..ch).contains(&ny)
                        && g[(ny * cw + nx) as usize].is_none()
                    {
                        g[(ny * cw + nx) as usize] = Some(Px::Grip);
                    }
                }
            }
        }
        if t.k == 1 {
            // O "zzz" dormindo, num tom mais claro da cor do gato.
            let rgb = pal[0];
            let light = |c: u32, sh: u32| {
                let v = (c >> sh) & 0xff;
                (v + (255 - v) * 45 / 100) << sh
            };
            let soft = light(rgb, 16) | light(rgb, 8) | light(rgb, 0);
            for (x, y) in zzz_pixels(p) {
                if (0..cw).contains(&x) && (0..ch).contains(&y) {
                    g[(y * cw + x) as usize] = Some(Px::Color(soft));
                }
            }
        } else {
            // Na detalhada, o balãozinho de sono do pacote.
            for (x, y, c) in t.bubble_pixels(p) {
                if (0..cw).contains(&x) && (0..ch).contains(&y) {
                    g[(y * cw + x) as usize] = Some(Px::Color(c));
                }
            }
        }
        g
    }

    fn ball_grid() -> Vec<Option<Px>> {
        const ROWS: [&str; 5] = [".###.", "#####", "#####", "#####", ".###."];
        let mut g = vec![Some(Px::Grip); (BW * BW) as usize];
        for (y, r) in ROWS.iter().enumerate() {
            for (x, c) in r.bytes().enumerate() {
                if c == b'#' {
                    g[(y as i32 + 1) as usize * BW as usize + x + 1] = Some(Px::Color(0xe8475f));
                }
            }
        }
        g[(2 * BW + 2) as usize] = Some(Px::Color(0xffd6dc)); // brilho
        g
    }

    fn place_cat(&mut self, now: Instant) {
        let s = self.scale();
        let p = brain::pose(&self.cat);
        let t = self.table();
        let a = t.anchor(&p);
        let x = js_round(self.cat.x - a.0 * s as f64) as i32;
        let y = js_round(self.cat.y - a.1 * s as f64) as i32;
        if (x, y) != (self.sprite.x, self.sprite.y) {
            self.last_move = now;
        }
        if self.last_pose != Some(p) || self.sprite.size() != (CW * s, CH * s) {
            self.last_pose = Some(p);
            let g = self.cat_grid(&p);
            self.sprite.draw(t.cw(), t.ch(), s / t.k, &g, x, y);
        } else {
            self.sprite.move_to(x, y);
        }
        let hide = self.config.hide_fullscreen && self.fg_fullscreen && self.cat.st != St::Held;
        self.sprite.show(!hide);
    }

    fn place_ball(&mut self) {
        let s = self.base_scale();
        let (Some(b), Some(sp)) = (self.ball.as_ref(), self.ball_sprite.as_mut()) else {
            return;
        };
        let x = js_round(b.x - (BW as f64 / 2.0) * s as f64) as i32;
        let y = js_round(b.y - (BW as f64 - 1.0) * s as f64) as i32;
        if sp.size() != (BW * s, BW * s) {
            sp.draw(BW, BW, s, &Self::ball_grid(), x, y);
        } else {
            sp.move_to(x, y);
        }
        sp.show(true);
    }

    // --- Prateleiras --------------------------------------------------------

    fn shelf_grid() -> Vec<Option<Px>> {
        const TOP: u32 = 0xd9a066;
        const WOOD: u32 = 0xa8703c;
        const DARK: u32 = 0x7a4a22;
        let (gw, gh) = (SHELF_W, SHELF_H);
        let mut g = vec![None; (gw * gh) as usize];
        for x in 0..gw {
            g[x as usize] = Some(Px::Color(TOP));
            g[(gw + x) as usize] = Some(Px::Color(WOOD));
        }
        // Mãos-francesas embaixo, nas duas pontas.
        for (y, cols) in [(2, [2, 3, 4]), (3, [2, 3, -1]), (4, [2, -1, -1])] {
            for c in cols.into_iter().filter(|c| *c >= 0) {
                g[(y * gw + c) as usize] = Some(Px::Color(DARK));
                g[(y * gw + gw - 1 - c) as usize] = Some(Px::Color(DARK));
            }
        }
        g
    }

    fn add_shelf_at(&mut self, x: i32, y: i32) {
        let id = self.next_shelf_id;
        self.next_shelf_id += 1;
        let s = self.base_scale();
        self.shelves.push(Shelf {
            id,
            x,
            y,
            sprite: Sprite::new(sprite_window(self.hinst, SHELF_W * s, SHELF_H * s)),
        });
        self.shelves_ver += 1;
        self.place_shelves();
        self.keep_on_top();
    }

    /// Prateleira nova: no meio do monitor do mouse, numa altura que ele
    /// alcança do chão. Já tendo outras ali, a nova vira um degrau acima da
    /// mais alta, um pouco para o lado.
    fn add_shelf(&mut self) {
        let s = self.base_scale();
        let c = cursor_pos();
        let Some(d) = self.display_at(c.0 as f64, c.1 as f64).copied() else {
            return;
        };
        let (wx, wy) = (d.work.x as i32, d.work.y as i32);
        let (ww, wh) = (d.work.width as i32, d.work.height as i32);
        let sw = SHELF_W * s;
        let mine: Vec<&Shelf> = self
            .shelves
            .iter()
            .filter(|o| o.x + sw / 2 >= wx && o.x + sw / 2 < wx + ww)
            .collect();
        let top_limit = wy + (TUNING.headroom as i32 + 16) * s;
        let (x, y) = match mine.iter().min_by_key(|o| o.y) {
            None => (wx + ww / 2 - sw / 2, wy + wh - 60 * s),
            Some(hi) => {
                let side = if mine.len() % 2 == 1 { 1 } else { -1 };
                let y = hi.y - 55 * s;
                if y < top_limit {
                    (wx + ww / 2 - sw / 2, wy + wh / 2)
                } else {
                    (hi.x + side * 50 * s, y)
                }
            }
        };
        let x = x.clamp(wx, wx + ww - sw);
        self.add_shelf_at(x, y.max(top_limit));
        self.save_shelves();
    }

    fn remove_shelf(&mut self, id: u64) {
        if let Some(i) = self.shelves.iter().position(|o| o.id == id) {
            let mut sh = self.shelves.remove(i);
            sh.sprite.destroy();
            self.shelves_ver += 1;
            self.save_shelves();
        }
    }

    fn save_shelves(&mut self) {
        self.config.shelves = self.shelves.iter().map(|o| (o.x, o.y)).collect();
        self.save();
    }

    fn place_shelves(&mut self) {
        let s = self.base_scale();
        let hide = self.config.hide_fullscreen && self.fg_fullscreen && self.cat.st != St::Held;
        for sh in self.shelves.iter_mut() {
            if sh.sprite.size() != (SHELF_W * s, SHELF_H * s) {
                sh.sprite
                    .draw(SHELF_W, SHELF_H, s, &Self::shelf_grid(), sh.x, sh.y);
            } else {
                sh.sprite.move_to(sh.x, sh.y);
            }
            sh.sprite.show(!hide);
        }
    }

    fn shelf_of(&self, h: HWND) -> Option<u64> {
        self.shelves
            .iter()
            .find(|o| o.sprite.hwnd == h)
            .map(|o| o.id)
    }

    // --- Bolinha -----------------------------------------------------------

    fn start_ball(&mut self) {
        if self.ball.is_some() {
            return;
        }
        let s = self.base_scale() as f64;
        let mut b = Ball::new(
            self.cat.x + self.cat.face * 40.0 * s,
            self.cat.y - 60.0 * s,
            s,
        );
        b.vx = self.cat.face * 60.0;
        self.ball = Some(b);
        self.ball_sprite = Some(Sprite::new(sprite_window(self.hinst, BW * 4, BW * 4)));
        brain::command(&mut self.cat, Command::Ball);
    }

    /// A bolinha (a do PC, ou uma nova) vai para a mão, no cursor.
    fn ball_to_hand(&mut self) {
        let c = cursor_pos();
        let s = self.base_scale() as f64;
        if self.ball.is_none() {
            self.ball = Some(Ball::new(c.0 as f64, c.1 as f64, s));
            self.ball_sprite = Some(Sprite::new(sprite_window(self.hinst, BW * 4, BW * 4)));
        }
        if let Some(b) = self.ball.as_mut() {
            b.x = c.0 as f64;
            b.y = c.1 as f64 + (BALL / 2.0) * s;
            b.vx = 0.0;
            b.vy = 0.0;
            b.grab();
        }
        self.ball_pressed = true;
        self.calm = false;
        self.place_ball();
        if let Some(sp) = self.ball_sprite.as_ref() {
            unsafe { SetCapture(sp.hwnd) };
        }
    }

    /// A bolinha do PC caiu (ou foi solta) em cima da casinha: entra no
    /// quarto do Prismo, com o embalo que tinha.
    fn ball_into_house(&mut self) -> bool {
        let Some(b) = self.ball.as_ref() else {
            return false;
        };
        if b.hold.is_some() || !matches!(b.st, crate::ball::BallSt::Air | crate::ball::BallSt::Held)
        {
            return false;
        }
        if self.house.is_none() || self.casa_hwnd.is_null() {
            return false;
        }
        let s = self.base_scale() as f64;
        let (sx, sy) = (b.x, b.y - (BALL / 2.0) * s);
        let Some((mx, my)) =
            casinha::screen_point_inside(self.casa_hwnd, sx.round() as i32, sy.round() as i32)
                .map(|p| self.to_world(p))
        else {
            return false;
        };
        let k = casinha::zoom(self.casa_hwnd).max(0.1);
        let (vx, vy) = (b.vx / k, b.vy / k);
        self.stop_ball();
        if let Some(h) = self.house.as_mut() {
            h.throw_ball_in(mx, my, vx, vy);
        }
        self.casa_last = None;
        self.draw_house_now();
        true
    }

    fn stop_ball(&mut self) {
        if let Some(mut sp) = self.ball_sprite.take() {
            sp.destroy();
        }
        self.ball = None;
        self.ball_pressed = false;
    }

    // --- Loop --------------------------------------------------------------

    fn tick(&mut self) {
        let now = Instant::now();
        let cap = if self.calm { 0.5 } else { STEP_MAX };
        let mut elapsed = (now - self.last_tick).as_secs_f64().min(cap);
        self.last_tick = now;

        if now >= self.next_displays {
            self.next_displays = now + Duration::from_secs(3);
            self.refresh_displays();
        }
        let dirty = WINDOWS_DIRTY.with(|c| c.get()) || WINDOW_MOVING.with(|c| c.get());
        if now >= self.next_poll || (dirty && now + POLL_IDLE - POLL_SOON >= self.next_poll) {
            self.poll_windows();
            self.next_poll = now + POLL_IDLE;
        }
        if now >= self.next_audio {
            self.next_audio = now + AUDIO_EVERY;
            self.listen();
        }
        if now >= self.next_top {
            self.next_top = now + Duration::from_secs(1);
            self.keep_on_top();
        }
        if now >= self.next_activity {
            self.next_activity = now + Duration::from_secs(1);
            self.sample_activity();
        }
        if std::env::var_os("PRISMO_SLEEP").is_some() && now >= self.next_sleep_cmd {
            // Usado para medir o consumo com ele dormindo.
            self.next_sleep_cmd = now + Duration::from_secs(1);
            if !matches!(self.cat.st, St::Sleep | St::Loaf) {
                brain::command(&mut self.cat, Command::Sleep);
            }
        }

        let cursor = cursor_pos();
        self.sample_input(cursor, now);
        if let Some(p) = &self.pressed {
            if self.cat.hold.is_none() {
                // Vira arraste se o mouse andou um pouco ou segurou um tempinho.
                let moved = (((cursor.0 - p.x).pow(2) + (cursor.1 - p.y).pow(2)) as f64).sqrt();
                if moved > 4.0 || p.at.elapsed() > Duration::from_millis(180) {
                    let by = p.by;
                    brain::grab(&mut self.cat, by);
                }
            }
        }
        if let Some(h) = self.cat.hold.as_mut() {
            h.x = cursor.0 as f64;
            h.y = cursor.1 as f64;
        }
        if let Some((id, dx, dy)) = self.shelf_drag {
            if let Some(sh) = self.shelves.iter_mut().find(|o| o.id == id) {
                let (x, y) = (cursor.0 - dx, cursor.1 - dy);
                if (x, y) != (sh.x, sh.y) {
                    sh.x = x;
                    sh.y = y;
                    self.shelves_ver += 1;
                }
            }
        }
        self.update_world(cursor);
        self.world.aware = self.aware(now);
        let s = self.base_scale() as f64;
        if let Some(b) = self.ball.as_mut() {
            if let Some(h) = b.hold.as_mut() {
                h.x = cursor.0 as f64;
                h.y = cursor.1 as f64 + (BALL / 2.0) * s;
            }
            b.step(elapsed, &self.world);
        }
        // Jogada voando por cima da casinha: entra no quarto.
        if self.ball.as_ref().map_or(false, |b| {
            b.st == crate::ball::BallSt::Air && b.hold.is_none()
        }) {
            self.ball_into_house();
        }
        if now >= self.next_reload {
            // Exe de teste: mapa salvo no Tiled aparece na hora.
            self.next_reload = now + Duration::from_secs(1);
            if self.casa_visible() && self.house.as_mut().map_or(false, |h| h.reload_if_changed()) {
                self.casa_last = None;
                self.draw_house_now();
            }
        }
        self.tick_ui();
        if self.home {
            // O gato está na casinha: ele vive lá, e a janelinha do PC some.
            let inp = self.player_input();
            let walking = self.tick_house(elapsed, &inp);
            self.sprite.show(false);
            self.place_ball();
            self.place_shelves();
            let manual = self.house.as_ref().map_or(false, |h| h.manual);
            self.calm = !walking
                && !manual
                && !self.ui.active()
                && self.ball.is_none()
                && self.shelf_drag.is_none();
            return;
        }
        self.draw_house();
        loop {
            let dt = elapsed.min(STEP_MAX);
            brain::step(&mut self.cat, dt, &self.world, self.ball.as_mut());
            elapsed -= dt;
            if elapsed <= 1e-4 {
                break;
            }
        }
        self.place_cat(now);
        self.place_ball();
        self.place_shelves();

        // Ritmo calmo: parado, sem bolinha, sem ninguém segurando e sem o
        // mouse perto (para pegar o gato responder na hora).
        let (sx, sy) = (self.sprite.x as i64, self.sprite.y as i64);
        let (ww, wh) = (self.sprite.size().0 as i64, self.sprite.size().1 as i64);
        let (cx, cy) = (cursor.0 as i64, cursor.1 as i64);
        let near = cx > sx - ww && cx < sx + 2 * ww && cy > sy - wh && cy < sy + 2 * wh;
        self.calm = self.ball.is_none()
            && self.shelf_drag.is_none()
            && self.pressed.is_none()
            && self.cat.hold.is_none()
            && !near
            && !self.cat.st.busy()
            && !self.ui.active()
            && now - self.last_move > CALM_AFTER;
    }

    /// Energia Automática: anota se o dono usou mouse ou teclado no último
    /// segundo e meio e ajusta o nível. Parado há um tempo, ele "saiu".
    fn sample_activity(&mut self) {
        let mut lii = LASTINPUTINFO {
            cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32,
            dwTime: 0,
        };
        let idle = if unsafe { GetLastInputInfo(&mut lii) } != 0 {
            unsafe { GetTickCount() }.wrapping_sub(lii.dwTime) as f64 / 1000.0
        } else {
            0.0
        };
        self.activity.push(idle < 1.5);
        if self.config.energy_auto {
            self.cat.energy = self.activity.level();
            brain::set_away(&mut self.cat, idle >= AWAY_AFTER_SECS);
        } else {
            brain::set_away(&mut self.cat, false);
        }
    }

    fn keep_on_top(&self) {
        // Prateleiras primeiro: o gato e a bolinha ficam na frente delas.
        let order = self
            .shelves
            .iter()
            .map(|o| &o.sprite)
            .chain(self.ball_sprite.as_ref())
            .chain(std::iter::once(&self.sprite));
        for sp in order {
            if sp.visible {
                unsafe {
                    SetWindowPos(
                        sp.hwnd,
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
    }

    unsafe fn main_loop(&mut self) {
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
        let mut next = Instant::now();
        loop {
            let wait = next.saturating_duration_since(Instant::now());
            let due: i64 = -((wait.as_micros() as i64 * 10).max(1));
            SetWaitableTimer(timer, &due, 0, None, null(), 0);
            loop {
                let r = MsgWaitForMultipleObjectsEx(
                    1,
                    &timer,
                    INFINITE,
                    QS_ALLINPUT,
                    MWMO_INPUTAVAILABLE,
                );
                let mut msg: MSG = std::mem::zeroed();
                while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
                    if msg.message == WM_QUIT {
                        self.quit = true;
                    }
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
                self.handle_events();
                if self.quit {
                    // Fechando o jogo fora de casa: guarda onde parou.
                    if let Some(h) = self.house.as_ref() {
                        let here = h.here();
                        if here.is_some() {
                            write_save(&here);
                        }
                    }
                    CloseHandle(timer);
                    return;
                }
                if r == WAIT_OBJECT_0 {
                    break;
                }
            }
            let start = Instant::now();
            self.tick();
            next = start + if self.calm { CALM_TICK } else { TICK };
        }
    }

    fn handle_events(&mut self) {
        loop {
            let evs = EVENTS.with(|q| std::mem::take(&mut *q.borrow_mut()));
            if evs.is_empty() {
                return;
            }
            for e in evs {
                self.handle(e);
            }
        }
    }

    fn is_ball(&self, h: HWND) -> bool {
        self.ball_sprite.as_ref().map_or(false, |s| s.hwnd == h)
    }

    fn handle(&mut self, e: Ev) {
        match e {
            Ev::Down(h, x, _y) if h == self.sprite.hwnd => {
                let s = self.scale();
                let lx = (x as f64 / s as f64).floor();
                // Pegou na frente do corpo: pendura pelo cangote. Atrás: pelo rabo.
                let a = self.table().anchor(&brain::pose(&self.cat));
                let front = (lx + 0.5 - a.0) * self.cat.face > -1.0;
                let c = cursor_pos();
                self.pressed = Some(Pressed {
                    x: c.0,
                    y: c.1,
                    at: Instant::now(),
                    by: if front { By::Scruff } else { By::Tail },
                });
                unsafe { SetCapture(h) };
                self.calm = false;
            }
            Ev::Down(h, _, _) if self.shelf_of(h).is_some() => {
                let id = self.shelf_of(h).unwrap();
                let c = cursor_pos();
                if let Some(sh) = self.shelves.iter().find(|o| o.id == id) {
                    self.shelf_drag = Some((id, c.0 - sh.x, c.1 - sh.y));
                    unsafe { SetCapture(h) };
                    self.calm = false;
                }
            }
            Ev::Up(h) if self.shelf_of(h).is_some() => {
                if self.shelf_drag.take().is_some() {
                    unsafe { ReleaseCapture() };
                    self.save_shelves();
                }
            }
            Ev::Menu(h) if self.shelf_of(h).is_some() => {
                self.menu_shelf = self.shelf_of(h);
                self.popup(false);
                self.menu_shelf = None;
            }
            Ev::Down(h, _, _) if self.is_ball(h) => {
                if let Some(b) = self.ball.as_mut() {
                    b.grab();
                }
                self.ball_pressed = true;
                unsafe { SetCapture(h) };
            }
            Ev::Up(h) if self.is_ball(h) => {
                if self.ball_pressed {
                    self.ball_pressed = false;
                    if let Some(b) = self.ball.as_mut() {
                        b.release();
                    }
                    unsafe { ReleaseCapture() };
                    // Solta em cima da casinha: a bolinha cai no quarto.
                    self.ball_into_house();
                }
            }
            // Com um menu aberto, o mouse da casinha é dos menus.
            Ev::CasaDown(..) if self.ui.active() => {
                self.ui_click = true;
                self.ui_held = true;
                unsafe { SetCapture(self.casa_hwnd) };
            }
            Ev::Up(h) if h == self.casa_hwnd && !h.is_null() && self.ui.active() => {
                if self.ui_held {
                    self.ui_held = false;
                    self.ui_release = true;
                    unsafe { ReleaseCapture() };
                }
            }
            Ev::Menu(h) if h == self.casa_hwnd && !h.is_null() && self.ui.active() => {
                self.ui_rclick = true;
            }
            Ev::CasaWheel(d) => self.ui_wheel += d,
            Ev::CasaChar(c) => {
                if self.ui.active() && !c.is_control() {
                    self.ui_chars.push(c);
                }
            }
            Ev::CasaDown(x, y) => self.house_down(x, y),
            Ev::Up(h) if h == self.casa_hwnd && !h.is_null() => {
                if self.carry {
                    self.carry = false;
                    self.pressed = None;
                    unsafe { ReleaseCapture() };
                    self.drop_cat();
                }
            }
            // Controlando, o botão direito é o escudo (sem menu).
            Ev::Menu(h)
                if h == self.casa_hwnd
                    && !h.is_null()
                    && self.house.as_ref().map_or(false, |h| h.manual) => {}
            Ev::Menu(h) if h == self.casa_hwnd && !h.is_null() => self.popup(true),
            Ev::CasaClose => self.close_house(),
            Ev::CasaControl => self.toggle_control(),
            Ev::Up(h) if h == self.sprite.hwnd => {
                if self.cat.hold.is_some() {
                    self.pressed = None;
                    unsafe { ReleaseCapture() };
                    self.drop_cat();
                    return;
                }
                if self.cat.hold.is_some() {
                    brain::release(&mut self.cat);
                    self.follow_lock();
                } else if self.pressed.is_some() {
                    brain::poke(&mut self.cat);
                }
                if self.pressed.take().is_some() {
                    unsafe { ReleaseCapture() };
                }
            }
            Ev::Menu(h) if h == self.sprite.hwnd || self.is_ball(h) => self.popup(false),
            Ev::Tray => self.popup(true),
            Ev::Call => {
                // Abriram o exe de novo: abre a casinha (ou chama o gato).
                if self.house.is_some() {
                    self.open_house();
                } else {
                    self.call_cat();
                }
            }
            Ev::Displays => {
                self.refresh_displays();
                self.last_pose = None;
            }
            Ev::TaskbarCreated => self.add_tray(),
            Ev::Quit => self.quit = true,
            _ => {}
        }
    }

    // --- A casinha ----------------------------------------------------------

    fn make_house(&mut self) {
        if !crate::casa::available() {
            return;
        }
        let Some(mut h) = crate::casa::House::new() else {
            return;
        };
        // A arrumação salva do quarto (editor).
        if let Some(text) =
            room_path(h.room.data.name).and_then(|p| std::fs::read_to_string(p).ok())
        {
            if let Some(l) = crate::casa::Layout::from_text(&text, h.room.data) {
                h.set_layout(&l);
            }
        }
        // A aventura salva (para "Voltar para a aventura").
        h.save = save_path()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|t| crate::casa::Save::from_text(&t));
        self.casa_hwnd = casinha::create(
            self.hinst,
            self.tray_icon,
            h.room.data.w,
            h.room.data.h,
            self.dpi,
        );
        self.house = Some(h);
        if self.casa_hwnd.is_null() {
            self.house = None;
            return;
        }
        // Abrindo o exe, o jogo é a casinha com o gato dentro. Abrindo junto
        // com o computador (--pc), ele vai direto para a tela.
        if !std::env::args().any(|a| a == "--pc") {
            self.home = true;
            self.ui.open(crate::ui::Screen::Main);
            self.open_house();
            if self.config.house_full {
                casinha::set_full(self.casa_hwnd, true);
            }
        }
    }

    fn open_house(&mut self) {
        if self.casa_hwnd.is_null() {
            return;
        }
        self.casa_last = None;
        self.draw_house_now();
        unsafe {
            if IsIconic(self.casa_hwnd) != 0 {
                ShowWindow(self.casa_hwnd, SW_RESTORE);
            } else {
                ShowWindow(self.casa_hwnd, SW_SHOW);
            }
            SetForegroundWindow(self.casa_hwnd);
        }
    }

    /// Fechar a casinha: com o gato fora, ele continua no PC. Com o gato
    /// dentro, é fechar o jogo.
    fn close_house(&mut self) {
        if self.home {
            self.quit = true;
        } else {
            unsafe { ShowWindow(self.casa_hwnd, SW_HIDE) };
        }
    }

    fn casa_visible(&self) -> bool {
        !self.casa_hwnd.is_null()
            && unsafe { IsWindowVisible(self.casa_hwnd) != 0 && IsIconic(self.casa_hwnd) == 0 }
    }

    /// Anda o gato da casinha e redesenha. Devolve se ele está andando.
    fn tick_house(&mut self, elapsed: f64, inp: &crate::casa::Input) -> bool {
        // O gato do quarto sabe onde está o mouse (dentro da casinha), a
        // energia e se o dono está vendo vídeo.
        let mouse = self.mouse_in_house();
        let Some(h) = self.house.as_mut() else {
            return false;
        };
        h.mouse = mouse;
        h.energy = self.cat.energy;
        h.quiet = self.world.aware.quiet;
        // A pelagem escolhida decide a classe (armas e habilidades).
        h.set_classe(crate::classes::Classe::da_cor(&self.config.color));
        // Menu do Esc e editor: o quarto fica parado.
        let elapsed = if self.ui.paused() { 0.0 } else { elapsed };
        h.step(elapsed, inp);
        // Bolinha rolando ou o gato brincando também pedem o ritmo rápido.
        let walking = h.cat.walking()
            || h.cam_moving()
            || h.animating()
            || h.chase
            || !h.cat.trans.is_empty()
            || h.heart > 0.0
            || h.ball
                .as_ref()
                .map_or(false, |b| b.speed() > 0.0 || b.z > 0.0 || b.carried);
        self.draw_house();
        walking
    }

    fn draw_house(&mut self) {
        if !self.casa_visible() {
            return;
        }
        let Some(h) = self.house.as_ref() else { return };
        let key = (
            h.cat.x.round() as i32,
            h.cat.y.round() as i32,
            h.cat.frame(),
            h.cat.face,
            self.home,
            h.hud.key(),
            (h.view().0, h.view().1),
        );
        // Flechas voando e a mira mudam sem o gato mudar: sempre redesenha.
        let fx = !h.arrows.is_empty()
            || h.animating()
            || h.cat.aiming.is_some()
            || h.heart > 0.0
            || h.ball.as_ref().map_or(false, |b| {
                b.carried || b.speed() > 0.0 || b.z > 0.0 || b.vz != 0.0
            });
        // Mouse entrou ou saiu do aviso de controlar: redesenha.
        let hover = self.home && !self.ui.active() && {
            let c = cursor_pos();
            let mut pt = POINT { x: c.0, y: c.1 };
            unsafe { windows_sys::Win32::Graphics::Gdi::ScreenToClient(self.casa_hwnd, &mut pt) };
            let (cw, ch) = casinha::client(self.casa_hwnd);
            pt.x >= 0 && pt.y >= 0 && pt.x < cw && pt.y < ch && self.over_hint(pt.x, pt.y)
        };
        let hover_changed = hover != self.hint_hover;
        self.hint_hover = hover;
        if self.casa_last == Some(key) && !fx && !self.ui.active() && !hover_changed {
            return;
        }
        self.casa_last = Some(key);
        self.draw_house_now();
    }

    fn draw_house_now(&mut self) {
        let Some(h) = self.house.as_ref() else { return };
        // Dentro de casa é sempre o gato simples (os desenhos são nossos, e
        // dá para criar qualquer pose), na pelagem escolhida, com cada pixel
        // dele valendo 2 pixels do mapa.
        let pal = self.config.simple_pal();
        let look = crate::casa::Look {
            table: Table::simple(),
            pal: &pal,
            scale: HOUSE_SIMPLE_SCALE,
        };
        let (w_, h_) = h.view_size();
        let view = h.view();
        if self.home {
            crate::casa::render_world(h, &look, &mut self.casa_fb);
            crate::casa::render_fx(h, &mut self.casa_fb);
            if !self.ui.active() {
                crate::casa::render_hud(&h.hud, w_, h_, &mut self.casa_fb);
            }
        } else {
            // Casinha vazia: o fundo e os móveis, sem o gato.
            crate::casa::render_view(&h.room, None, &look, view, &mut self.casa_fb);
            crate::casa::render_ball(h, &mut self.casa_fb);
        }
        if self.ui.active() {
            let (cw, ch) = self.ui.canvas_size(w_, h_);
            self.ui_fb.clear();
            self.ui_fb.resize((cw * ch) as usize, 0);
            let s = self.ui_settings();
            let mut c = crate::ui::Canvas {
                px: &mut self.ui_fb,
                w: cw,
                h: ch,
            };
            self.ui.draw(&mut c, &self.casa_fb, h, &s, &look);
            casinha::show(self.casa_hwnd, &self.ui_fb, cw, ch, None);
        } else if self.home {
            // Ampliado 2x, com o aviso de como jogar no canto de cima.
            let b = crate::casa::cat_box(&h.cat, &look);
            let b = (b.0 - view.0, b.1 - view.1, b.2 - view.0, b.3 - view.1);
            let z = crate::ui::ZOOM;
            let (cw, ch) = (w_ * z, h_ * z);
            self.ui_fb.clear();
            self.ui_fb.resize((cw * ch) as usize, 0);
            let mut c = crate::ui::Canvas {
                px: &mut self.ui_fb,
                w: cw,
                h: ch,
            };
            crate::ui::upscale(&mut c, &self.casa_fb, w_, h_);
            crate::ui::draw_hint(&mut c, &self.config.name, h.manual, self.hint_hover);
            if let Some((t, left)) = &h.notice {
                let text = t.replace("%n", &self.config.name);
                crate::ui::draw_notice(&mut c, &text, (left / 0.5).min(1.0));
            }
            casinha::show_scaled(self.casa_hwnd, &self.ui_fb, cw, ch, Some(b), z);
        } else {
            casinha::show(self.casa_hwnd, &self.casa_fb, w_, h_, None);
        }
    }

    // --- Menus ---------------------------------------------------------------

    fn ui_settings(&self) -> crate::ui::Settings {
        let c = &self.config;
        crate::ui::Settings {
            color: COLORS.iter().position(|k| k.0 == c.color).unwrap_or(0),
            skin: SKINS.iter().position(|k| k.0 == c.skin).unwrap_or(0),
            size: SIZES.iter().position(|k| k.0 == c.scale).unwrap_or(1),
            energy: if c.energy_auto { 0 } else { c.energy },
            climb: c.climb,
            hide_fs: c.hide_fullscreen,
            autostart: self.autostart_on,
            house_full: c.house_full,
            name: c.name.clone(),
            in_city: self.house.as_ref().map_or(false, |h| h.in_city()),
            has_city: crate::casa::House::has_city(),
            has_save: self.house.as_ref().map_or(false, |h| h.can_resume()),
        }
    }

    /// Lê teclado e mouse para os menus, anda os menus e aplica o que mudou.
    /// Sem menu aberto, Esc (com a casinha na frente) abre o da pausa.
    fn tick_ui(&mut self) {
        let focused = !self.casa_hwnd.is_null()
            && self.casa_visible()
            && unsafe { GetForegroundWindow() } == self.casa_hwnd;
        let down = |vk: i32| (unsafe { GetAsyncKeyState(vk) } as u16) & 0x8000 != 0;
        // Cima, baixo, esquerda, direita, Enter, Esc, Delete, R, Z, S,
        // Backspace (e as letras WASD contam como setas).
        let now = [
            down(0x26) || down(0x57),
            down(0x28) || down(0x53),
            down(0x25) || down(0x41),
            down(0x27) || down(0x44),
            down(0x0D),
            down(0x1B),
            down(0x2E),
            down(0x52),
            down(0x5A),
            down(0x53),
            down(0x08),
            false,
            down(0xBB) || down(0x6B),
            down(0xBD) || down(0x6D),
        ];
        let prev = self.ui_keys;
        self.ui_keys = now;
        let hit = |i: usize| focused && now[i] && !prev[i];
        let wheel = std::mem::take(&mut self.ui_wheel);
        let chars = std::mem::take(&mut self.ui_chars);
        let (click, release, rclick) = (
            std::mem::take(&mut self.ui_click),
            std::mem::take(&mut self.ui_release),
            std::mem::take(&mut self.ui_rclick),
        );
        if !self.ui.active() {
            if hit(5) && self.house.is_some() {
                self.ui.open(crate::ui::Screen::Pause);
                self.ui_keys = [true; 14];
                self.casa_last = None;
                self.draw_house_now();
            }
            return;
        }
        if self.house.is_none() || !self.casa_visible() {
            return;
        }
        let ctrl = down(0x11);
        let typing_keys = !ctrl;
        // Onde está o mouse na tela dos menus.
        let c = cursor_pos();
        let mut pt = POINT { x: c.0, y: c.1 };
        unsafe { windows_sys::Win32::Graphics::Gdi::ScreenToClient(self.casa_hwnd, &mut pt) };
        let (cw, ch) = casinha::client(self.casa_hwnd);
        let (mx, my) = casinha::to_map(self.casa_hwnd, pt.x, pt.y);
        let inp = crate::ui::UiInput {
            mx,
            my,
            mouse_in: pt.x >= 0 && pt.y >= 0 && pt.x < cw && pt.y < ch,
            click,
            release,
            held: self.ui_held,
            rclick,
            wheel,
            up: hit(0) && typing_keys,
            down: hit(1) && typing_keys,
            left: hit(2) && typing_keys,
            right: hit(3) && typing_keys,
            enter: hit(4),
            back: hit(5),
            del: hit(6),
            rotate: hit(7) && !ctrl,
            bigger: hit(12),
            smaller: hit(13),
            undo: hit(8) && ctrl,
            save: hit(9) && ctrl,
            backspace: hit(10),
            chars,
        };
        let before = self.ui_settings();
        let mut s = before.clone();
        let Some(h) = self.house.as_mut() else { return };
        let acts = self.ui.step(&inp, &mut s, h);
        if s != before {
            self.apply_settings(&before, &s);
        }
        for a in acts {
            match a {
                crate::ui::Action::Resume => {
                    self.ui_keys = [true; 14];
                    self.keys_prev = [true; 4];
                }
                crate::ui::Action::Quit => self.quit = true,
                crate::ui::Action::Ball => self.menu_command(ID_CASA_BALL),
                crate::ui::Action::City => {
                    let mut control = false;
                    if let Some(h) = self.house.as_mut() {
                        if h.in_city() {
                            h.go_home();
                            write_save(&h.save);
                        } else if h.go_city() {
                            // Na cidade o jogo é controlar o gato.
                            control = !h.manual;
                        }
                    }
                    if control {
                        self.toggle_control();
                    }
                }
                crate::ui::Action::Adventure => {
                    let mut control = false;
                    if let Some(h) = self.house.as_mut() {
                        if h.resume() {
                            control = !h.manual;
                        } else {
                            h.notice =
                                Some(("Não deu para voltar para a aventura.".to_string(), 2.6));
                        }
                    }
                    if control {
                        self.toggle_control();
                    }
                }
                crate::ui::Action::SaveRoom(text) => {
                    let name = self
                        .house
                        .as_ref()
                        .map(|h| h.room.data.name)
                        .unwrap_or("sala");
                    if let Some(p) = room_path(name) {
                        if let Some(d) = p.parent() {
                            let _ = std::fs::create_dir_all(d);
                        }
                        let _ = std::fs::write(p, text);
                    }
                }
            }
        }
        self.casa_last = None;
        self.draw_house_now();
    }

    fn apply_settings(&mut self, a: &crate::ui::Settings, b: &crate::ui::Settings) {
        if a.color != b.color {
            self.menu_command(ID_COLOR + b.color as u32);
        }
        if a.skin != b.skin {
            self.menu_command(ID_SKIN + b.skin as u32);
        }
        if a.size != b.size {
            self.menu_command(ID_SIZE + b.size as u32);
        }
        if a.energy != b.energy {
            self.menu_command(ID_ENERGY + b.energy as u32);
        }
        if a.climb != b.climb {
            self.menu_command(ID_CLIMB);
        }
        if a.hide_fs != b.hide_fs {
            self.menu_command(ID_HIDE_FS);
        }
        if a.autostart != b.autostart {
            set_autostart(b.autostart);
            self.autostart_on = autostart_enabled();
        }
        if a.house_full != b.house_full {
            self.config.house_full = b.house_full;
            casinha::set_full(self.casa_hwnd, b.house_full);
            self.save();
        }
        if a.name != b.name {
            self.config.name = crate::config::clean_name(&b.name);
            self.save();
        }
    }

    /// Clique na casinha: em cima do gato, tira ele de lá pela mão.
    fn house_down(&mut self, x: i32, y: i32) {
        if !self.home {
            return;
        }
        // O aviso do canto: começa (ou para) de controlar o gato.
        if self.over_hint(x, y) {
            self.toggle_control();
            self.casa_last = None;
            self.draw_house_now();
            return;
        }
        // Controlando, o botão esquerdo é a espada (ou o tiro do arco).
        if self.house.as_ref().map_or(false, |h| h.manual) {
            self.click_attack = true;
            return;
        }
        // Em cima da bolinha do quarto: pega ela com a mão (dá pra jogar
        // pra fora, no PC, ou de volta no quarto).
        let (mx, my) = self.to_world(casinha::to_map(self.casa_hwnd, x, y));
        if self.house.as_ref().map_or(false, |h| h.ball_at(mx, my)) {
            if let Some(h) = self.house.as_mut() {
                h.take_ball();
            }
            self.casa_last = None;
            self.ball_to_hand();
            self.draw_house_now();
            return;
        }
        if !casinha::over_cat(self.casa_hwnd, x, y) {
            // Com a bolinha no quarto, clicar no chão larga a bolinha ali.
            let (mx, my) = self.to_world(casinha::to_map(self.casa_hwnd, x, y));
            if let Some(h) = self.house.as_mut().filter(|h| h.ball.is_some()) {
                h.drop_ball(mx, my + 4.0);
                self.casa_last = None;
            }
            return;
        }
        let c = cursor_pos();
        self.casa_press = self
            .house
            .as_ref()
            .map(|h| (Instant::now(), c, h.cat.clone()));
        self.home = false;
        self.carry = true;
        self.casa_last = None;
        // O gato do PC aparece na mão, pendurado pelo cangote.
        let cat = &mut self.cat;
        cat.x = c.0 as f64;
        cat.y = c.1 as f64;
        cat.vx = 0.0;
        cat.vy = 0.0;
        cat.surf_key = None;
        cat.go_back = None;
        cat.grabbed_from = None;
        brain::grab(cat, By::Scruff);
        cat.grabbed_from = None;
        if let Some(h) = cat.hold.as_mut() {
            h.x = c.0 as f64;
            h.y = c.1 as f64;
        }
        self.last_pose = None;
        self.calm = false;
        unsafe { SetCapture(self.casa_hwnd) };
        self.draw_house_now();
    }

    /// Soltou o gato que estava na mão: em cima da casinha, ele entra; fora,
    /// fica no PC.
    /// O mouse dentro da casinha, no mapa (None se está fora ou se outra
    /// janela está na frente).
    /// O ponto da janela (área do desenho) está no aviso de controlar?
    fn over_hint(&self, x: i32, y: i32) -> bool {
        let Some(h) = self.house.as_ref() else {
            return false;
        };
        let (mx, my) = casinha::to_map(self.casa_hwnd, x, y);
        let z = crate::ui::ZOOM as f64;
        crate::ui::in_rect(
            crate::ui::hint_rect(&self.config.name, h.manual),
            mx * z,
            my * z,
        )
    }

    fn mouse_in_house(&self) -> Option<(f64, f64)> {
        if self.casa_hwnd.is_null() || !self.casa_visible() {
            return None;
        }
        let c = cursor_pos();
        casinha::screen_point_inside(self.casa_hwnd, c.0, c.1).map(|p| self.to_world(p))
    }

    /// Ponto da imagem da casinha (o que a câmera mostra) para o mapa.
    fn to_world(&self, p: (f64, f64)) -> (f64, f64) {
        self.house.as_ref().map_or(p, |h| h.to_world(p.0, p.1))
    }

    fn drop_cat(&mut self) {
        let c = cursor_pos();
        // Clique rápido no gato do quarto (sem arrastar): é carinho, ele
        // fica onde estava.
        if let Some((t, p, cat)) = self.casa_press.take() {
            if t.elapsed().as_secs_f64() < 0.35 && (c.0 - p.0).abs() + (c.1 - p.1).abs() < 8 {
                if let Some(h) = self.house.as_mut() {
                    self.cat.hold = None;
                    self.cat.go_back = None;
                    self.cat.grabbed_from = None;
                    h.cat = cat;
                    h.pet();
                    self.home = true;
                    self.carry = false;
                    self.casa_last = None;
                    self.sprite.show(false);
                    self.draw_house_now();
                    return;
                }
            }
        }
        if let Some((mx, my)) =
            casinha::screen_point_inside(self.casa_hwnd, c.0, c.1).map(|p| self.to_world(p))
        {
            // Os pés ficam um pouco abaixo da mão (pego pelo cangote).
            let k = casinha::zoom(self.casa_hwnd).max(0.1);
            let feet = my + (10.0 * self.scale() as f64 / 2.0) / k;
            self.go_home(mx, feet);
        } else {
            brain::release(&mut self.cat);
            self.follow_lock();
        }
    }

    fn go_home(&mut self, x: f64, y: f64) {
        let Some(h) = self.house.as_mut() else { return };
        self.cat.hold = None;
        self.cat.go_back = None;
        self.cat.grabbed_from = None;
        h.put_cat(x, y);
        self.home = true;
        self.carry = false;
        self.casa_last = None;
        self.sprite.show(false);
        self.draw_house_now();
    }

    /// Liga ou desliga o controle do gato na casinha.
    fn toggle_control(&mut self) {
        let Some(h) = self.house.as_mut() else { return };
        let on = !h.manual;
        h.set_manual(on);
        casinha::set_control(self.casa_hwnd, on);
        self.calm = false;
    }

    /// Teclado (com a casinha na frente) e controle de videogame.
    fn player_input(&mut self) -> crate::casa::Input {
        let mut inp = crate::casa::Input::default();
        let focused =
            !self.casa_hwnd.is_null() && unsafe { GetForegroundWindow() } == self.casa_hwnd;
        if !focused || !self.home || self.ui.active() {
            self.keys_prev = [true; 4];
            return inp;
        }
        let down = |vk: u16| (unsafe { GetAsyncKeyState(vk as i32) } as u16) & 0x8000 != 0;
        let any = |vks: &[u16]| vks.iter().any(|&v| down(v));
        // Tab liga/desliga, Esc desliga, Ctrl ou E é a ação (sentar,
        // deitar, dormir, falar com quem está do lado), Espaço rola.
        let now = [down(0x09), down(0x1B), down(0x11) || down(0x45), down(0x20)];
        let prev = self.keys_prev;
        let hit = |i: usize| now[i] && !prev[i];
        let (toggle, stop, action, roll) = (hit(0), hit(1), hit(2), hit(3));
        self.keys_prev = now;
        let manual = self.house.as_ref().map_or(false, |h| h.manual);
        let p = self.pad.read();
        // Esc abre o menu da pausa (em tick_ui).
        let _ = stop;
        if toggle || p.toggle {
            self.toggle_control();
            return inp;
        }
        if !manual {
            return inp;
        }
        // Exe de teste: H tira uma vida, J devolve (para ver as setas).
        #[cfg(feature = "mapas-ao-vivo")]
        {
            let hj = [down(0x48), down(0x4A)];
            if let Some(h) = self.house.as_mut() {
                if hj[0] && !self.keys_test[0] {
                    h.hurt();
                }
                if hj[1] && !self.keys_test[1] {
                    h.hud.heal();
                }
            }
            self.keys_test = hj;
        }
        let mut dx: f64 = 0.0;
        let mut dy: f64 = 0.0;
        if any(&[0x41, 0x25]) {
            dx -= 1.0;
        }
        if any(&[0x44, 0x27]) {
            dx += 1.0;
        }
        if any(&[0x57, 0x26]) {
            dy -= 1.0;
        }
        if any(&[0x53, 0x28]) {
            dy += 1.0;
        }
        if dx == 0.0 && dy == 0.0 {
            dx = p.dx;
            dy = p.dy;
        }
        inp.dx = dx;
        inp.dy = dy;
        inp.run = down(0x10) || p.run;
        inp.action = action || p.action;
        inp.roll = roll || p.roll;
        // Combate: clique esquerdo = arma principal, direito = secundária
        // (defesa), F = habilidade da classe (o laranja mira o arco).
        inp.attack = std::mem::take(&mut self.click_attack) || p.attack;
        inp.attack_held = down(0x01) || p.attack_held;
        inp.guard = down(0x02) || p.guard;
        inp.aim = down(0x46) || p.aim;
        inp.aim_dir = p.aim_dir;
        inp.look = p.aim_dir;
        // Lá no alto: segurando Espaço (ou A), a direção move a câmera; o
        // analógico direito também.
        inp.look_hold = down(0x20) || p.roll_held;
        inp.stick2 = p.aim_dir;
        // Mouse dentro da casinha: o gato olha, bate e mira para ele.
        if let Some(h) = self.house.as_ref() {
            let c = cursor_pos();
            let mut pt = POINT { x: c.0, y: c.1 };
            unsafe { windows_sys::Win32::Graphics::Gdi::ScreenToClient(self.casa_hwnd, &mut pt) };
            let (cw, ch) = casinha::client(self.casa_hwnd);
            if pt.x >= 0 && pt.y >= 0 && pt.x < cw && pt.y < ch && p.aim_dir.is_none() {
                let (mx, my) = casinha::to_map(self.casa_hwnd, pt.x, pt.y);
                let (mx, my) = h.to_world(mx, my);
                let (ox, oz) = h.cat.mouth();
                inp.look = Some((mx - h.cat.x, my - h.cat.y));
                if down(0x46) {
                    inp.aim_dir = Some((mx - (h.cat.x + ox), my - (h.cat.y - oz)));
                }
            }
        }
        inp
    }

    fn call_cat(&mut self) {
        let c = cursor_pos();
        let top = self
            .display_at(c.0 as f64, c.1 as f64)
            .map_or(c.1 as f64, |d| d.work.y + 10.0);
        self.pressed = None;
        if self.cat.hold.is_some() {
            brain::release(&mut self.cat);
        }
        let cat = &mut self.cat;
        cat.x = c.0 as f64;
        cat.y = top;
        cat.vx = 0.0;
        cat.vy = 0.0;
        cat.st = St::Air;
        cat.surf_key = None;
        cat.target = None;
        cat.wall = None;
        cat.ceil = None;
        self.follow_lock();
    }

    /// Travado e solto em outro monitor pela mão do dono: a trava vai junto.
    fn follow_lock(&mut self) {
        if self.config.lock_display.is_none() {
            return;
        }
        let id = self.display_at(self.cat.x, self.cat.y - 4.0).map(|d| d.id);
        if id.is_some() && id != self.config.lock_display {
            self.config.lock_display = id;
            self.save();
        }
    }

    fn apply_scale(&mut self) {
        let s = self.scale() as f64;
        self.cat.scale = s;
        let bs = self.base_scale() as f64;
        if let Some(b) = self.ball.as_mut() {
            b.scale = bs;
        }
        // O gato e a bolinha se redesenham no próximo quadro com o tamanho novo.
        self.last_pose = None;
    }

    // --- Menus e bandeja -----------------------------------------------------

    fn popup(&mut self, tray: bool) {
        unsafe {
            let m = CreatePopupMenu();
            let add = |menu: HMENU, id: u32, text: &str, checked: bool, enabled: bool| {
                let t = w(text);
                let mut f = MF_STRING;
                if checked {
                    f |= MF_CHECKED;
                }
                if !enabled {
                    f |= MF_GRAYED;
                }
                AppendMenuW(menu, f, id as usize, t.as_ptr());
            };
            let sep = |menu: HMENU| {
                AppendMenuW(menu, MF_SEPARATOR, 0, null());
            };
            let sub = |menu: HMENU, child: HMENU, text: &str| {
                let t = w(text);
                AppendMenuW(menu, MF_POPUP, child as usize, t.as_ptr());
            };
            let radio = |menu: HMENU, first: u32, last: u32, on: u32| {
                CheckMenuRadioItem(menu, first, last, on, MF_BYCOMMAND);
            };

            let energy = CreatePopupMenu();
            let now = self.activity.level();
            add(
                energy,
                ID_ENERGY,
                &format!(
                    "Automático (agora: {} · {})",
                    now,
                    ENERGY[now as usize - 1].label
                ),
                false,
                true,
            );
            sep(energy);
            for n in 1..=5u32 {
                add(
                    energy,
                    ID_ENERGY + n,
                    &format!("{} · {}", n, ENERGY[n as usize - 1].label),
                    false,
                    true,
                );
            }
            let on = if self.config.energy_auto {
                ID_ENERGY
            } else {
                ID_ENERGY + self.config.energy as u32
            };
            radio(energy, ID_ENERGY, ID_ENERGY + 5, on);
            let colors = CreatePopupMenu();
            for (i, c) in COLORS.iter().enumerate() {
                add(colors, ID_COLOR + i as u32, c.1, false, true);
            }
            let ci = COLORS
                .iter()
                .position(|c| c.0 == self.config.color)
                .unwrap_or(0) as u32;
            radio(
                colors,
                ID_COLOR,
                ID_COLOR + COLORS.len() as u32 - 1,
                ID_COLOR + ci,
            );

            let skins = CreatePopupMenu();
            for (i, k) in SKINS.iter().enumerate() {
                let ok = k.0 != "detalhada" || crate::pack::available();
                add(skins, ID_SKIN + i as u32, k.1, false, ok);
            }
            let ki = if self.table().k == 2 { 1 } else { 0 };
            radio(
                skins,
                ID_SKIN,
                ID_SKIN + SKINS.len() as u32 - 1,
                ID_SKIN + ki,
            );

            let ball_label = if self.ball.is_some() {
                "Guardar a bolinha"
            } else {
                "Brincar com a bolinha"
            };
            let multi = self.displays.len() > 1;
            if tray {
                add(m, 0, "Prismo", false, false);
                sep(m);
                if self.house.is_some() {
                    add(m, ID_CASA, "Abrir a casinha", false, true);
                    add(m, ID_HOME, "Levar o gato para a casinha", false, !self.home);
                    add(m, ID_CASA_BALL, "Pôr uma bolinha na casinha", false, true);
                    sep(m);
                }
                add(m, ID_BALL, ball_label, false, true);
                add(m, ID_PLAY, "Brincar sozinho", false, true);
                add(m, ID_SLEEP, "Dormir", false, true);
                add(m, ID_CALL, "Chamar o gato até o mouse", false, true);
                sep(m);
                add(m, ID_SHELF_ADD, "Adicionar prateleira", false, true);
                if !self.shelves.is_empty() {
                    add(m, ID_SHELF_CLEAR, "Tirar todas as prateleiras", false, true);
                }
                sep(m);
                sub(m, energy, "Energia");
                if multi {
                    add(
                        m,
                        ID_LOCK,
                        "Travar neste monitor",
                        self.config.lock_display.is_some(),
                        true,
                    );
                }
                sub(m, skins, "Visual");
                sub(m, colors, "Cor");
                let sizes = CreatePopupMenu();
                for (i, s) in SIZES.iter().enumerate() {
                    add(sizes, ID_SIZE + i as u32, s.1, false, true);
                }
                let si = SIZES
                    .iter()
                    .position(|s| s.0 == self.config.scale)
                    .map(|i| i as u32);
                if let Some(si) = si {
                    radio(
                        sizes,
                        ID_SIZE,
                        ID_SIZE + SIZES.len() as u32 - 1,
                        ID_SIZE + si,
                    );
                }
                sub(m, sizes, "Tamanho");
                add(m, ID_CLIMB, "Subir nas janelas", self.config.climb, true);
                add(
                    m,
                    ID_HIDE_FS,
                    "Esconder com app em tela cheia",
                    self.config.hide_fullscreen,
                    true,
                );
                add(
                    m,
                    ID_AUTOSTART,
                    "Abrir junto com o computador",
                    autostart_enabled(),
                    true,
                );
                sep(m);
                add(m, ID_QUIT, "Sair", false, true);
            } else {
                add(m, ID_BALL, ball_label, false, true);
                if self.house.is_some() {
                    add(m, ID_CASA_BALL, "Pôr uma bolinha na casinha", false, true);
                }
                sub(m, energy, "Energia");
                if multi {
                    add(
                        m,
                        ID_LOCK,
                        "Travar neste monitor",
                        self.config.lock_display.is_some(),
                        true,
                    );
                }
                sub(m, skins, "Visual");
                sub(m, colors, "Cor");
                add(m, ID_SLEEP, "Dormir", false, true);
                sep(m);
                add(m, ID_SHELF_ADD, "Adicionar prateleira", false, true);
                if self.menu_shelf.is_some() {
                    add(m, ID_SHELF_DEL, "Tirar esta prateleira", false, true);
                }
            }

            // O menu só fecha direito (clicando fora) se a dona dele estiver
            // em primeiro plano. O gato espera enquanto o menu está aberto.
            let c = cursor_pos();
            SetForegroundWindow(self.app_hwnd);
            let id = TrackPopupMenuEx(
                m,
                TPM_RETURNCMD | TPM_RIGHTBUTTON | TPM_NONOTIFY,
                c.0,
                c.1,
                self.app_hwnd,
                null(),
            ) as u32;
            PostMessageW(self.app_hwnd, WM_NULL, 0, 0);
            DestroyMenu(m);
            self.pressed = None;
            self.last_tick = Instant::now();
            self.menu_command(id);
        }
    }

    fn menu_command(&mut self, id: u32) {
        match id {
            ID_BALL => {
                if self.ball.is_some() {
                    self.stop_ball()
                } else {
                    self.start_ball()
                }
            }
            ID_PLAY => brain::command(&mut self.cat, Command::Play),
            ID_SLEEP => brain::command(&mut self.cat, Command::Sleep),
            ID_CALL => {
                if self.home {
                    self.home = false;
                }
                self.call_cat()
            }
            ID_CASA => self.open_house(),
            ID_CASA_BALL => {
                self.open_house();
                // Uma bolinha nova cai no meio do quarto (a de antes some).
                if let Some(h) = self.house.as_mut() {
                    let (w, hh) = h.view_size();
                    let (x, y) = h.to_world(w as f64 / 2.0, hh as f64 * 0.7);
                    h.drop_ball(x, y);
                }
                self.casa_last = None;
            }
            ID_HOME => {
                self.open_house();
                if let Some(h) = self.house.as_ref() {
                    let (w, hh) = h.view_size();
                    let (x, y) = h.to_world(w as f64 / 2.0, hh as f64 - 10.0);
                    self.go_home(x, y);
                }
            }
            ID_ENERGY => {
                self.config.energy_auto = true;
                self.cat.energy = self.activity.level();
                self.save();
            }
            _ if (ID_ENERGY + 1..=ID_ENERGY + 5).contains(&id) => {
                self.config.energy_auto = false;
                self.config.energy = (id - ID_ENERGY) as u8;
                self.cat.energy = self.config.energy;
                brain::set_away(&mut self.cat, false);
                self.save();
            }
            ID_LOCK => {
                self.config.lock_display = if self.config.lock_display.is_some() {
                    None
                } else {
                    self.display_at(self.cat.x, self.cat.y - 4.0).map(|d| d.id)
                };
                self.save();
            }
            _ if (ID_COLOR..ID_COLOR + COLORS.len() as u32).contains(&id) => {
                self.config.color = COLORS[(id - ID_COLOR) as usize].0.to_string();
                self.casa_last = None;
                self.save();
                self.last_pose = None;
                self.apply_scale();
                self.add_tray();
            }
            _ if (ID_SKIN..ID_SKIN + SKINS.len() as u32).contains(&id) => {
                self.config.skin = SKINS[(id - ID_SKIN) as usize].0.to_string();
                self.casa_last = None;
                self.save();
                self.last_pose = None;
                self.apply_scale();
                self.add_tray();
            }
            _ if (ID_SIZE..ID_SIZE + SIZES.len() as u32).contains(&id) => {
                self.config.scale = SIZES[(id - ID_SIZE) as usize].0;
                self.save();
                self.apply_scale();
            }
            ID_CLIMB => {
                self.config.climb = !self.config.climb;
                self.cat.climb = self.config.climb;
                self.save();
                self.poll_windows();
            }
            ID_HIDE_FS => {
                self.config.hide_fullscreen = !self.config.hide_fullscreen;
                self.save();
            }
            ID_AUTOSTART => {
                set_autostart(!autostart_enabled());
                self.autostart_on = autostart_enabled();
            }
            ID_SHELF_ADD => self.add_shelf(),
            ID_SHELF_DEL => {
                if let Some(id) = self.menu_shelf {
                    self.remove_shelf(id);
                }
            }
            ID_SHELF_CLEAR => {
                for id in self.shelves.iter().map(|o| o.id).collect::<Vec<_>>() {
                    self.remove_shelf(id);
                }
            }
            ID_QUIT => self.quit = true,
            _ => {}
        }
    }

    fn tray_data(&self) -> NOTIFYICONDATAW {
        let mut nid: NOTIFYICONDATAW = unsafe { std::mem::zeroed() };
        nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
        nid.hWnd = self.app_hwnd;
        nid.uID = 1;
        nid
    }

    /// Ícone da bandeja: o gatinho sentado, na cor escolhida.
    fn add_tray(&mut self) {
        unsafe {
            let size = GetSystemMetrics(SM_CXSMICON).max(16);
            let p = Pose {
                frame: "sit_a",
                face: 1,
                mode: crate::layout::Mode::Stand,
                shear: 0.0,
                zzz: -1,
            };
            let t = self.table();
            let pal = self.palette();
            let px = t.pixels(&p);
            let (minx, maxx) = (
                px.iter().map(|p| p.0).min().unwrap(),
                px.iter().map(|p| p.0).max().unwrap(),
            );
            let (miny, maxy) = (
                px.iter().map(|p| p.1).min().unwrap(),
                px.iter().map(|p| p.1).max().unwrap(),
            );
            let (gw, gh) = (maxx - minx + 1, maxy - miny + 1);
            let mut g = vec![None; (gw * gh) as usize];
            for (x, y, v) in px {
                g[((y - miny) * gw + (x - minx)) as usize] =
                    Some(Px::Color(pal[v as usize % pal.len()]));
            }
            let icon = gfx::make_icon(size, gw, gh, &g);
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
            if !self.tray_icon.is_null() {
                DestroyIcon(self.tray_icon);
            }
            self.tray_icon = icon;
        }
    }

    fn shutdown(&mut self) {
        unsafe {
            let nid = self.tray_data();
            Shell_NotifyIconW(NIM_DELETE, &nid);
        }
        self.stop_ball();
        self.sprite.destroy();
    }
}

// --- Abrir junto com o computador (chave Run do usuário) --------------------

fn autostart_enabled() -> bool {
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

fn set_autostart(on: bool) {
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
