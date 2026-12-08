// O Prismo no Linux: fala com o servidor X (X11, ou o XWayland dentro do
// Wayland). Janelinhas sem moldura e por cima de tudo (override-redirect,
// que nenhum gerenciador de janelas mexe, nem os lado a lado como dwm e i3),
// transparentes onde o desenho é vazio, e o clique passa por esses pixels
// (formato de entrada do SHAPE). O app em si (`crate::app`) é o mesmo do
// Windows; aqui só fica o que é do Linux.

mod audio;
mod saida;
pub use saida::som_inicia;
mod casa;
mod menu;
mod pad;
mod sprite;
mod sys;

use crate::app::{push, Ev, MenuItem, Px};
use crate::world::{Display, Rect, Win};
pub use sprite::Sprite;
use std::cell::Cell;
use std::collections::HashSet;
use std::io::Read;
use std::os::fd::AsRawFd;
use std::os::unix::net::UnixListener;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::{Duration, Instant};
use x11rb::connection::{Connection, RequestConnection};
use x11rb::protocol::randr::{self, ConnectionExt as _};
use x11rb::protocol::screensaver::ConnectionExt as _;
use x11rb::protocol::xproto::*;
use x11rb::protocol::Event;
use x11rb::rust_connection::RustConnection;

/// Uma janela nossa.
pub type Wid = u32;

/// Nem todo Linux tem bandeja: o botão direito no gato abre o menu completo.
pub const HAS_TRAY: bool = false;

x11rb::atom_manager! {
    pub Atoms: AtomsCookie {
        WM_PROTOCOLS,
        WM_DELETE_WINDOW,
        WM_STATE,
        WM_CLASS,
        WM_NAME,
        UTF8_STRING,
        RESOURCE_MANAGER,
        _NET_WM_NAME,
        _NET_WM_PID,
        _NET_WM_ICON,
        _NET_WM_STATE,
        _NET_WM_STATE_HIDDEN,
        _NET_WM_STATE_FULLSCREEN,
        _NET_WM_STATE_ABOVE,
        _NET_WM_STATE_SKIP_TASKBAR,
        _NET_WM_STATE_SKIP_PAGER,
        _NET_WM_WINDOW_TYPE,
        _NET_WM_WINDOW_TYPE_NORMAL,
        _NET_WM_WINDOW_TYPE_DIALOG,
        _NET_WM_WINDOW_TYPE_DOCK,
        _NET_WM_WINDOW_TYPE_DESKTOP,
        _NET_WM_WINDOW_TYPE_DND,
        _NET_WM_WINDOW_TYPE_POPUP_MENU,
        _NET_WM_STRUT,
        _NET_WM_STRUT_PARTIAL,
        _NET_FRAME_EXTENTS,
        _GTK_FRAME_EXTENTS,
        _NET_ACTIVE_WINDOW,
        _NET_CURRENT_DESKTOP,
        _NET_WM_DESKTOP,
        _NET_WM_BYPASS_COMPOSITOR,
        _COMPTON_SHADOW,
        _NET_WM_CM_S0,
    }
}

/// O que todo pedaço do Linux precisa: a conexão com o X e os nomes.
pub struct X {
    pub conn: RustConnection,
    pub root: Window,
    pub atoms: Atoms,
    pub screen: Screen,
    /// Visual de 32 bits com transparência (só se tiver compositor).
    pub argb: Option<(Visualid, Colormap)>,
    pub hand: Cursor,
    pub arrow: Cursor,
    pub has_shape: bool,
    pub has_render: bool,
}

/// Pasta dos arquivos do Prismo (~/.config/prismo).
pub fn data_dir() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))?;
    Some(base.join("prismo"))
}

/// No Linux não existiu o nome antigo.
pub fn old_config_path() -> Option<PathBuf> {
    None
}

/// Nome do programa de um processo (o arquivo do executável, em minúsculas).
pub fn exe_name(pid: u32) -> Option<String> {
    let p = std::fs::read_link(format!("/proc/{pid}/exe")).ok();
    let name = match p {
        Some(p) => p.file_name()?.to_string_lossy().into_owned(),
        None => std::fs::read_to_string(format!("/proc/{pid}/comm"))
            .ok()?
            .trim()
            .to_string(),
    };
    // "firefox (deleted)" depois de uma atualização.
    Some(name.trim_end_matches(" (deleted)").to_lowercase())
}

/// Códigos das teclas (keysyms do X) para cada tecla virtual do Windows que
/// o app usa.
fn keysyms_of(vk: u16) -> &'static [u32] {
    match vk {
        0x08 => &[0xff08],                 // Backspace
        0x09 => &[0xff09, 0xfe20],         // Tab
        0x0D => &[0xff0d, 0xff8d],         // Enter
        0x10 => &[0xffe1, 0xffe2],         // Shift
        0x11 => &[0xffe3, 0xffe4],         // Ctrl
        0x1B => &[0xff1b],                 // Esc
        0x20 => &[0x20],                   // Espaço
        0x25 => &[0xff51, 0xff96],         // Esquerda
        0x26 => &[0xff52, 0xff97],         // Cima
        0x27 => &[0xff53, 0xff98],         // Direita
        0x28 => &[0xff54, 0xff99],         // Baixo
        0x2E => &[0xffff, 0xff9f],         // Delete
        0x6B => &[0xffab],                 // + do teclado numérico
        0x6D => &[0xffad],                 // - do teclado numérico
        0xBB => &[0x3d, 0x2b],             // = e +
        0xBD => &[0x2d, 0x5f],             // - e _
        0xBC => &[0x2c, 0x3c],             // , e <
        0xBE => &[0x2e, 0x3e],             // . e >
        0x12 => &[0xffe9, 0xffea, 0xfe03], // Alt (e AltGr)
        // Números de cima: o símbolo sem Shift é o próprio número.
        0x30..=0x39 => &DIGITOS[(vk - 0x30) as usize..(vk - 0x30) as usize + 1],
        // Teclado numérico (com e sem o Num Lock).
        0x60..=0x69 => &NUMPAD[(vk - 0x60) as usize],
        0x70..=0x7B => &FS[(vk - 0x70) as usize..(vk - 0x70) as usize + 1],
        _ => &[],
    }
}

const DIGITOS: [u32; 10] = [0x30, 0x31, 0x32, 0x33, 0x34, 0x35, 0x36, 0x37, 0x38, 0x39];
const FS: [u32; 12] = [
    0xffbe, 0xffbf, 0xffc0, 0xffc1, 0xffc2, 0xffc3, 0xffc4, 0xffc5, 0xffc6, 0xffc7, 0xffc8, 0xffc9,
];
const NUMPAD: [[u32; 2]; 10] = [
    [0xffb0, 0xff9e],
    [0xffb1, 0xff9c],
    [0xffb2, 0xff99],
    [0xffb3, 0xff9b],
    [0xffb4, 0xff96],
    [0xffb5, 0xff9d],
    [0xffb6, 0xff98],
    [0xffb7, 0xff95],
    [0xffb8, 0xff97],
    [0xffb9, 0xff9a],
];

/// As teclas apertadas agora (uma foto do teclado do X).
pub struct Keys {
    map: [u8; 32],
    mask: u16,
    codes: Rc<Vec<Vec<u8>>>,
}

impl Keys {
    /// Tecla virtual do Windows (o app pensa nelas) apertada?
    pub fn down(&self, vk: u16) -> bool {
        match vk {
            0x01 => return self.mask & u16::from(KeyButMask::BUTTON1) != 0,
            0x02 => return self.mask & u16::from(KeyButMask::BUTTON3) != 0,
            0x04 => return self.mask & u16::from(KeyButMask::BUTTON2) != 0,
            _ => {}
        }
        let Some(codes) = self.codes.get(vk as usize) else {
            return false;
        };
        codes
            .iter()
            .any(|&c| self.map[(c / 8) as usize] >> (c % 8) & 1 == 1)
    }
}

pub struct Os {
    x: Rc<X>,
    /// Teclas virtuais -> teclas do X (keycodes).
    codes: Rc<Vec<Vec<u8>>>,
    /// Teclado: keycode -> keysyms (para as letras digitadas na casinha).
    keymap: (u8, u8, Vec<u32>),
    listener: Option<UnixListener>,
    windows_dirty: Cell<bool>,
    /// Janelas nossas (para não contar como "mudou alguma janela").
    own: HashSet<Window>,
    /// Ordem das janelinhas por cima de tudo (da de trás para a da frente).
    top: Vec<Window>,
    /// A ordem das janelas do último `windows()` (de cima para baixo), com a
    /// moldura e o retângulo de cada uma.
    stack: Vec<(Window, Window, Rect)>,
    /// Ociosidade: a última lida e uma marca que muda a cada uso.
    idle: Cell<(u32, u32)>,
    has_idle: bool,
    audio: audio::Audio,
    pad: pad::Pad,
    casa: Option<casa::Casa>,
    icon: Vec<u32>,
    menu_open: bool,
    /// Teclas que desceram desde o último quadro (um toque rápido, de menos
    /// de um quadro, também conta).
    latch: Cell<[u8; 32]>,
    latch_used: Cell<bool>,
}

impl Os {
    /// Liga no X. Já tendo outro Prismo aberto, chama ele e devolve None
    /// (este sai).
    pub fn init() -> Option<Os> {
        let listener = match single_instance() {
            Ok(l) => l,
            Err(()) => return None,
        };
        let (conn, num) = match x11rb::connect(None) {
            Ok(c) => c,
            Err(e) => {
                eprintln!(
                    "Prismo: não deu para abrir a tela (servidor X/XWayland): {e}.\n\
                     No Wayland, confira se o XWayland está ligado."
                );
                std::process::exit(1);
            }
        };
        let screen = conn.setup().roots[num].clone();
        let root = screen.root;
        let atoms = Atoms::new(&conn).ok()?.reply().ok()?;
        let has_shape = conn
            .extension_information(x11rb::protocol::shape::X11_EXTENSION_NAME)
            .ok()
            .flatten()
            .is_some();
        let has_render = conn
            .extension_information(x11rb::protocol::render::X11_EXTENSION_NAME)
            .ok()
            .flatten()
            .is_some();
        let has_idle = conn
            .extension_information(x11rb::protocol::screensaver::X11_EXTENSION_NAME)
            .ok()
            .flatten()
            .is_some();
        // Transparência de verdade só com compositor (picom, KWin, Mutter,
        // e sempre no XWayland). Sem ele, o desenho é recortado (SHAPE).
        let cm = format!("_NET_WM_CM_S{num}");
        let compositor = conn
            .intern_atom(false, cm.as_bytes())
            .ok()
            .and_then(|c| c.reply().ok())
            .and_then(|a| conn.get_selection_owner(a.atom).ok())
            .and_then(|c| c.reply().ok())
            .map_or(false, |r| r.owner != 0);
        let argb = if compositor {
            screen
                .allowed_depths
                .iter()
                .filter(|d| d.depth == 32)
                .flat_map(|d| d.visuals.iter())
                .find(|v| v.class == VisualClass::TRUE_COLOR)
                .and_then(|v| {
                    let cmap = conn.generate_id().ok()?;
                    conn.create_colormap(ColormapAlloc::NONE, cmap, root, v.visual_id)
                        .ok()?;
                    Some((v.visual_id, cmap))
                })
        } else {
            None
        };
        // Cursores do X: mãozinha (hand2) e seta (left_ptr).
        let font = conn.generate_id().ok()?;
        conn.open_font(font, b"cursor").ok()?;
        let mk = |shape: u16| -> Cursor {
            let c = conn.generate_id().unwrap_or(0);
            let _ = conn.create_glyph_cursor(
                c,
                font,
                font,
                shape,
                shape + 1,
                0,
                0,
                0,
                0xffff,
                0xffff,
                0xffff,
            );
            c
        };
        let hand = mk(60);
        let arrow = mk(68);
        // Avisos: janelas abrindo, fechando, mexendo e a janela da frente;
        // monitores mudando.
        let _ = conn.change_window_attributes(
            root,
            &ChangeWindowAttributesAux::new()
                .event_mask(EventMask::SUBSTRUCTURE_NOTIFY | EventMask::PROPERTY_CHANGE),
        );
        let _ = conn.randr_select_input(root, randr::NotifyMask::SCREEN_CHANGE);
        let x = X {
            conn,
            root,
            atoms,
            screen,
            argb,
            hand,
            arrow,
            has_shape,
            has_render,
        };
        let (codes, keymap) = keyboard(&x);
        let _ = x.conn.flush();
        Some(Os {
            x: Rc::new(x),
            codes: Rc::new(codes),
            keymap,
            listener,
            windows_dirty: Cell::new(true),
            own: HashSet::new(),
            top: Vec::new(),
            stack: Vec::new(),
            idle: Cell::new((0, 0)),
            has_idle,
            audio: audio::Audio::default(),
            pad: pad::Pad::default(),
            casa: None,
            icon: Vec::new(),
            menu_open: false,
            latch: Cell::new([0; 32]),
            latch_used: Cell::new(false),
        })
    }

    /// Zoom da tela (Xft.dpi / 96; 1.0 se não disser).
    pub fn dpi(&self) -> f64 {
        let rm = sys::get_text(&self.x, self.x.root, self.x.atoms.RESOURCE_MANAGER);
        rm.lines()
            .find_map(|l| l.strip_prefix("Xft.dpi:"))
            .and_then(|v| v.trim().parse::<f64>().ok())
            .map(|d| (d / 96.0).max(1.0))
            .unwrap_or(1.0)
    }

    pub fn displays(&mut self) -> Vec<Display> {
        sys::displays(&self.x)
    }

    pub fn windows(&mut self, own_pid: u32) -> Vec<(Win, u32)> {
        let (list, stack) = sys::windows(&self.x, own_pid, &self.own);
        if std::env::var_os("PRISMO_DEBUG").is_some() {
            let d: Vec<String> = list
                .iter()
                .map(|(w, p)| {
                    format!(
                        "{:x}@{},{} {}x{} pid {p}",
                        w.key, w.rect.x, w.rect.y, w.rect.width, w.rect.height
                    )
                })
                .collect();
            eprintln!("janelas: {d:?}");
        }
        self.stack = stack;
        list
    }

    pub fn foreground(&mut self, own_pid: u32) -> Option<(u64, Rect)> {
        sys::foreground(&self.x, own_pid, &self.stack)
    }

    pub fn windows_dirty(&self) -> bool {
        self.windows_dirty.get()
    }

    pub fn windows_polled(&mut self) {
        self.windows_dirty.set(false);
    }

    pub fn playing(&mut self, own_pid: u32) -> Vec<u32> {
        self.audio.playing(own_pid)
    }

    fn pointer(&self) -> Option<QueryPointerReply> {
        self.x.conn.query_pointer(self.x.root).ok()?.reply().ok()
    }

    pub fn cursor(&self) -> (i32, i32) {
        self.pointer()
            .map_or((0, 0), |p| (p.root_x as i32, p.root_y as i32))
    }

    pub fn buttons(&self) -> (bool, bool) {
        self.pointer().map_or((false, false), |p| {
            let m = u16::from(p.mask);
            (
                m & u16::from(KeyButMask::BUTTON1) != 0,
                m & u16::from(KeyButMask::BUTTON3) != 0,
            )
        })
    }

    /// Ociosidade pelo MIT-SCREEN-SAVER: quanto tempo sem mexer em nada.
    /// A marca muda sempre que a ociosidade volta para trás (mexeram).
    pub fn last_input(&self) -> Option<(u32, f64)> {
        if !self.has_idle {
            return None;
        }
        let ms = self
            .x
            .conn
            .screensaver_query_info(self.x.root)
            .ok()?
            .reply()
            .ok()?
            .ms_since_user_input;
        let (prev, mut mark) = self.idle.get();
        if ms < prev {
            mark = mark.wrapping_add(1);
        }
        self.idle.set((ms, mark));
        Some((mark, ms as f64 / 1000.0))
    }

    pub fn keys(&self) -> Keys {
        let map = self
            .x
            .conn
            .query_keymap()
            .ok()
            .and_then(|c| c.reply().ok())
            .map_or([0; 32], |r| r.keys);
        let mut map = map;
        for (m, l) in map.iter_mut().zip(self.latch.get()) {
            *m |= l;
        }
        self.latch_used.set(true);
        let mask = self.pointer().map_or(0, |p| u16::from(p.mask));
        Keys {
            map,
            mask,
            codes: self.codes.clone(),
        }
    }

    pub fn pad(&mut self) -> Option<crate::pad::RawPad> {
        self.pad.read()
    }

    /// No X, quem recebe o clique já fica com o mouse até soltar o botão.
    pub fn capture(&self, _w: Wid) {}

    pub fn release_capture(&self) {}

    pub fn sprite(&mut self, w: i32, h: i32) -> Sprite {
        let s = Sprite::new(self.x.clone(), w, h);
        self.own.insert(s.id());
        s
    }

    /// Esquece uma janelinha destruída.
    pub fn forget(&mut self, w: Wid) {
        self.own.remove(&w);
        self.top.retain(|&t| t != w);
    }

    pub fn keep_on_top(&mut self, order: &[&Sprite]) {
        self.top = order.iter().map(|s| s.id()).collect();
        self.raise();
    }

    fn raise(&self) {
        if self.menu_open {
            return;
        }
        for &w in &self.top {
            let _ = self
                .x
                .conn
                .configure_window(w, &ConfigureWindowAux::new().stack_mode(StackMode::ABOVE));
        }
        let _ = self.x.conn.flush();
    }

    /// Trata os avisos do X até `until` (ou até ter algo para o app).
    pub fn wait(&mut self, until: Instant) -> bool {
        loop {
            self.drain();
            if crate::app::has_events() {
                return false;
            }
            let left = until.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return true;
            }
            let _ = self.x.conn.flush();
            let mut fds = vec![libc::pollfd {
                fd: self.x.conn.stream().as_raw_fd(),
                events: libc::POLLIN,
                revents: 0,
            }];
            if let Some(l) = &self.listener {
                fds.push(libc::pollfd {
                    fd: l.as_raw_fd(),
                    events: libc::POLLIN,
                    revents: 0,
                });
            }
            let ms = left.as_micros().div_ceil(1000).min(i32::MAX as u128) as i32;
            unsafe { libc::poll(fds.as_mut_ptr(), fds.len() as _, ms) };
        }
    }

    /// Lê tudo o que o X e a outra instância mandaram.
    fn drain(&mut self) {
        // O quadro já leu as teclas apertadas: começa a juntar de novo.
        if self.latch_used.replace(false) {
            self.latch.set([0; 32]);
        }
        if let Some(l) = &self.listener {
            while let Ok((mut s, _)) = l.accept() {
                let mut b = [0u8; 8];
                let _ = s.set_read_timeout(Some(Duration::from_millis(200)));
                let _ = s.read(&mut b);
                push(Ev::Call);
            }
        }
        loop {
            let ev = match self.x.conn.poll_for_event() {
                Ok(Some(e)) => e,
                Ok(None) => break,
                Err(_) => {
                    // O X fechou (saiu da sessão).
                    push(Ev::Quit);
                    break;
                }
            };
            self.event(ev);
        }
    }

    fn event(&mut self, ev: Event) {
        let casa = self.casa.as_ref().map(|c| c.win);
        match ev {
            Event::ButtonPress(e) => {
                let w = e.event;
                match e.detail {
                    1 if Some(w) == casa => push(Ev::CasaDown(e.event_x as i32, e.event_y as i32)),
                    1 => push(Ev::Down(w, e.event_x as i32, e.event_y as i32)),
                    4 if Some(w) == casa => push(Ev::CasaWheel(120)),
                    5 if Some(w) == casa => push(Ev::CasaWheel(-120)),
                    _ => {}
                }
            }
            Event::ButtonRelease(e) => match e.detail {
                1 => push(Ev::Up(e.event)),
                3 => push(Ev::Menu(e.event)),
                _ => {}
            },
            Event::KeyPress(e) if Some(e.event) == casa => {
                let mut l = self.latch.get();
                l[(e.detail / 8) as usize] |= 1 << (e.detail % 8);
                self.latch.set(l);
                if let Some(c) = self.char_of(e.detail, u16::from(e.state)) {
                    push(Ev::CasaChar(c));
                }
            }
            Event::ClientMessage(e) if Some(e.window) == casa => {
                if e.type_ == self.x.atoms.WM_PROTOCOLS
                    && e.data.as_data32()[0] == self.x.atoms.WM_DELETE_WINDOW
                {
                    push(Ev::CasaClose);
                }
            }
            Event::Expose(e) if Some(e.window) == casa && e.count == 0 => {
                if let Some(c) = self.casa.as_mut() {
                    c.paint(&self.x);
                }
            }
            Event::ConfigureNotify(e) if Some(e.window) == casa => {
                if let Some(c) = self.casa.as_mut() {
                    c.resized(&self.x, e.width as i32, e.height as i32);
                }
            }
            Event::FocusIn(e) if Some(e.event) == casa => {
                if let Some(c) = self.casa.as_mut() {
                    c.focused = true;
                }
            }
            Event::FocusOut(e) if Some(e.event) == casa => {
                if let Some(c) = self.casa.as_mut() {
                    c.focused = false;
                }
            }
            Event::MapNotify(e) if Some(e.window) == casa => {
                if let Some(c) = self.casa.as_mut() {
                    c.mapped = true;
                }
            }
            Event::UnmapNotify(e) if Some(e.window) == casa => {
                if let Some(c) = self.casa.as_mut() {
                    c.mapped = false;
                    c.focused = false;
                }
            }
            Event::PropertyNotify(e) if Some(e.window) == casa => {
                if e.atom == self.x.atoms.WM_STATE || e.atom == self.x.atoms._NET_WM_STATE {
                    if let Some(c) = self.casa.as_mut() {
                        c.read_state(&self.x);
                    }
                }
            }
            Event::PropertyNotify(e) if e.window == self.x.root => {
                if e.atom == self.x.atoms._NET_ACTIVE_WINDOW
                    || e.atom == self.x.atoms._NET_CURRENT_DESKTOP
                {
                    self.windows_dirty.set(true);
                    self.raise();
                } else if e.atom == self.x.atoms.RESOURCE_MANAGER {
                    push(Ev::Displays);
                }
            }
            Event::RandrScreenChangeNotify(_) => push(Ev::Displays),
            // Alguma janela de outro programa abriu, fechou, mexeu ou subiu:
            // relê a lista e põe as nossas de volta por cima.
            Event::CreateNotify(e) if !self.own.contains(&e.window) => self.windows_dirty.set(true),
            Event::DestroyNotify(e) if !self.own.contains(&e.window) => {
                self.windows_dirty.set(true)
            }
            Event::MapNotify(e) if !self.own.contains(&e.window) => {
                self.windows_dirty.set(true);
                self.raise();
            }
            Event::UnmapNotify(e) if !self.own.contains(&e.window) => self.windows_dirty.set(true),
            Event::ConfigureNotify(e) if !self.own.contains(&e.window) => {
                self.windows_dirty.set(true);
                // Outra janela subiu para cima das nossas.
                if e.event == self.x.root && !self.top.is_empty() {
                    self.raise();
                }
            }
            _ => {}
        }
    }

    /// A letra de uma tecla (com Shift), para digitar o nome na casinha.
    fn char_of(&self, code: u8, state: u16) -> Option<char> {
        let (min, per, syms) = (&self.keymap.0, self.keymap.1 as usize, &self.keymap.2);
        if code < *min || per == 0 {
            return None;
        }
        let i = (code - min) as usize * per;
        let shift = state & u16::from(KeyButMask::SHIFT) != 0;
        let caps = state & u16::from(KeyButMask::LOCK) != 0;
        let base = *syms.get(i)?;
        let up = syms.get(i + 1).copied().filter(|&s| s != 0).unwrap_or(base);
        let mut sym = if shift { up } else { base };
        if caps && !shift && (0x61..=0x7a).contains(&base) {
            sym = up;
        }
        match sym {
            0x20..=0x7e | 0xa0..=0xff => char::from_u32(sym),
            0x0100_0000..=0x0110_ffff => char::from_u32(sym - 0x0100_0000),
            _ => None,
        }
    }

    pub fn popup(&mut self, items: &[MenuItem], at: (i32, i32)) -> u32 {
        self.menu_open = true;
        let mons = sys::displays(&self.x);
        let scale = if self.dpi() >= 1.5 { 2 } else { 1 };
        let id = menu::run(&self.x, items, at, &mons, scale);
        self.menu_open = false;
        self.raise();
        id
    }

    /// Ícone do programa (a casinha mostra na barra de tarefas).
    pub fn set_icon(&mut self, gw: i32, gh: i32, g: &[Option<Px>]) {
        self.icon = casa::icon_data(gw, gh, g);
        if let Some(c) = &self.casa {
            c.set_icon(&self.x, &self.icon);
        }
    }

    pub fn remove_tray(&mut self) {
        let _ = self.x.conn.flush();
    }

    // --- A janela da casinha ----------------------------------------------

    pub fn casa_create(&mut self, map_w: i32, map_h: i32, dpi: f64) -> Option<Wid> {
        let mons = sys::displays(&self.x);
        let c = casa::Casa::new(&self.x, map_w, map_h, dpi, &mons)?;
        c.set_icon(&self.x, &self.icon);
        let w = c.win;
        self.own.insert(w);
        self.casa = Some(c);
        Some(w)
    }

    pub fn casa_show(&mut self, px: &[u32], w: i32, h: i32, cat: Option<(i32, i32, i32, i32)>) {
        self.casa_show_scaled(px, w, h, cat, 1)
    }

    pub fn casa_show_scaled(
        &mut self,
        px: &[u32],
        w: i32,
        h: i32,
        cat: Option<(i32, i32, i32, i32)>,
        k: i32,
    ) {
        if let Some(c) = self.casa.as_mut() {
            c.show(&self.x, px, w, h, cat, k);
        }
    }

    pub fn casa_set_full(&mut self, on: bool) {
        if let Some(c) = self.casa.as_mut() {
            c.set_full(&self.x, on);
        }
    }

    /// No Linux a casinha não tem barra de menu (o aviso desenhado no jogo
    /// faz esse papel).
    pub fn casa_set_control(&self, _on: bool) {}

    pub fn casa_client(&self) -> (i32, i32) {
        self.casa.as_ref().map_or((0, 0), |c| (c.cw, c.ch))
    }

    pub fn casa_to_map(&self, x: i32, y: i32) -> (f64, f64) {
        self.casa.as_ref().map_or((0.0, 0.0), |c| c.to_map(x, y))
    }

    pub fn casa_zoom(&self) -> f64 {
        self.casa.as_ref().map_or(1.0, |c| c.zoom())
    }

    pub fn casa_from_screen(&self, x: i32, y: i32) -> (i32, i32) {
        let Some(c) = &self.casa else {
            return (-1, -1);
        };
        self.x
            .conn
            .translate_coordinates(self.x.root, c.win, x as i16, y as i16)
            .ok()
            .and_then(|r| r.reply().ok())
            .map_or((-1, -1), |r| (r.dst_x as i32, r.dst_y as i32))
    }

    pub fn casa_point_inside(&self, sx: i32, sy: i32) -> Option<(f64, f64)> {
        let c = self.casa.as_ref()?;
        if !c.visible() {
            return None;
        }
        let (x, y) = self.casa_from_screen(sx, sy);
        if x < 0 || y < 0 || x >= c.cw || y >= c.ch {
            return None;
        }
        // Outra janela na frente da casinha nesse ponto: não conta.
        for (client, _, r) in &self.stack {
            if *client == c.win {
                break;
            }
            let (fx, fy) = (sx as f64, sy as f64);
            if fx >= r.x && fy >= r.y && fx < r.x + r.width && fy < r.y + r.height {
                return None;
            }
        }
        let (mx, my) = c.to_map(x, y);
        c.inside_map(mx, my).then_some((mx, my))
    }

    pub fn casa_over_cat(&self, x: i32, y: i32) -> bool {
        self.casa.as_ref().map_or(false, |c| c.over_cat(x, y))
    }

    pub fn casa_open(&mut self) {
        if let Some(c) = self.casa.as_mut() {
            c.open(&self.x);
        }
    }

    pub fn casa_hide(&mut self) {
        if let Some(c) = self.casa.as_mut() {
            c.hide(&self.x);
        }
    }

    pub fn casa_visible(&self) -> bool {
        self.casa.as_ref().map_or(false, |c| c.visible())
    }

    pub fn casa_focused(&self) -> bool {
        self.casa
            .as_ref()
            .map_or(false, |c| c.focused && c.visible())
    }
}

/// Tabelas do teclado: tecla virtual -> keycodes, e o mapa inteiro.
fn keyboard(x: &X) -> (Vec<Vec<u8>>, (u8, u8, Vec<u32>)) {
    let setup = x.conn.setup();
    let (min, max) = (setup.min_keycode, setup.max_keycode);
    let Some(r) = x
        .conn
        .get_keyboard_mapping(min, max - min + 1)
        .ok()
        .and_then(|c| c.reply().ok())
    else {
        return (vec![Vec::new(); 256], (min, 0, Vec::new()));
    };
    let per = r.keysyms_per_keycode as usize;
    let mut codes = vec![Vec::new(); 256];
    for (vk, slot) in codes.iter_mut().enumerate() {
        let vk = vk as u16;
        let mut syms: Vec<u32> = keysyms_of(vk).to_vec();
        if (0x41..=0x5a).contains(&vk) {
            // Letras: minúscula e maiúscula.
            syms = vec![vk as u32 + 0x20, vk as u32];
        }
        if syms.is_empty() {
            continue;
        }
        for (i, chunk) in r.keysyms.chunks(per.max(1)).enumerate() {
            // Só os dois primeiros níveis (sem e com Shift).
            if chunk.iter().take(2).any(|s| syms.contains(s)) {
                slot.push(min + i as u8);
            }
        }
    }
    (codes, (min, r.keysyms_per_keycode, r.keysyms))
}

/// Uma instância só: um soquete com nome (abstrato, some sozinho quando o
/// programa fecha). Se já existe, avisa o outro e sai.
fn single_instance() -> Result<Option<UnixListener>, ()> {
    use std::os::linux::net::SocketAddrExt;
    use std::os::unix::net::{SocketAddr, UnixStream};
    let uid = unsafe { libc::getuid() };
    let name = format!("prismo-{uid}");
    let Ok(addr) = SocketAddr::from_abstract_name(name.as_bytes()) else {
        return Ok(None);
    };
    match UnixListener::bind_addr(&addr) {
        Ok(l) => {
            let _ = l.set_nonblocking(true);
            Ok(Some(l))
        }
        Err(_) => {
            if let Ok(mut s) = UnixStream::connect_addr(&addr) {
                use std::io::Write;
                let _ = s.write_all(b"call");
                return Err(());
            }
            // Ninguém respondeu: segue sem o aviso.
            Ok(None)
        }
    }
}

// --- Abrir junto com o computador (~/.config/autostart) ---------------------

fn autostart_file() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))?;
    Some(base.join("autostart").join("prismo.desktop"))
}

pub fn autostart_enabled() -> bool {
    autostart_file().map_or(false, |p| p.exists())
}

pub fn set_autostart(on: bool) {
    let Some(p) = autostart_file() else { return };
    if on {
        let Ok(exe) = std::env::current_exe() else {
            return;
        };
        if let Some(d) = p.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        // Abrindo junto com o computador, o gato já vai para a tela.
        let text = format!(
            "[Desktop Entry]\nType=Application\nName=Prismo\n\
             Comment=Um gatinho pixel art que vive na sua tela\n\
             Exec=\"{}\" --pc\nTerminal=false\nX-GNOME-Autostart-enabled=true\n",
            exe.display()
        );
        let _ = std::fs::write(p, text);
    } else {
        let _ = std::fs::remove_file(p);
    }
}
