// O app do gato: o loop, o mouse, os menus, a bolinha, as prateleiras e a
// casinha. Não fala direto com o sistema: tudo o que é do Windows ou do Linux
// passa por `crate::os` (win/ ou linux/), que têm as mesmas funções.

use crate::activity::{Activity, AWAY_AFTER_SECS};
use crate::ball::{Ball, BALL};
use crate::brain::{self, By, Cat, Command, St, ENERGY, TUNING};
use crate::config::{Config, COLORS, SIZES, SKINS};
use crate::layout::{js_round, zzz_pixels, Pose, Table, CH, CW};
use crate::os::{self, Os, Sprite, Wid};
use crate::world::{build_world, Aware, Display, Key, Win, World, SHELF, SHELF_H, SHELF_W};
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::PathBuf;
use std::time::{Duration, Instant};

/// Um pixel do desenho: cor (0xRRGGBB) ou "quase transparente", invisível mas
/// que ainda pega o mouse (a folga de 1 pixel em volta do gato).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Px {
    Color(u32),
    Grip,
}

/// Um item de menu (o sistema desenha: menu do Windows, ou o nosso no Linux).
#[derive(Clone, Debug)]
pub enum MenuItem {
    Item {
        id: u32,
        text: String,
        checked: bool,
        enabled: bool,
        /// Marcado com bolinha (um de vários), em vez do visto.
        radio: bool,
    },
    Sep,
    Sub(String, Vec<MenuItem>),
}

fn item(id: u32, text: &str, checked: bool, enabled: bool) -> MenuItem {
    MenuItem::Item {
        id,
        text: text.to_string(),
        checked,
        enabled,
        radio: false,
    }
}

fn radio(id: u32, text: &str, on: bool, enabled: bool) -> MenuItem {
    MenuItem::Item {
        id,
        text: text.to_string(),
        checked: on,
        enabled,
        radio: true,
    }
}

// --- Eventos: o sistema só anota o que aconteceu; o loop trata depois. ------

pub enum Ev {
    /// Botão esquerdo desceu numa janela nossa (ponto dentro dela).
    Down(Wid, i32, i32),
    Up(Wid),
    /// Botão direito numa janela nossa.
    Menu(Wid),
    Tray,
    /// Abriram o programa de novo.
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
}

pub fn push(e: Ev) {
    EVENTS.with(|q| q.borrow_mut().push(e));
}

pub fn has_events() -> bool {
    EVENTS.with(|q| !q.borrow().is_empty())
}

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
    os: Os,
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
    shelves: Vec<Shelf>,
    shelves_ver: u64,
    next_shelf_id: u64,
    /// Arrastando uma prateleira: qual, e onde o mouse pegou nela.
    shelf_drag: Option<(u64, i32, i32)>,
    /// Prateleira em que o menu foi aberto.
    menu_shelf: Option<u64>,
    /// A casinha (se o exe tem mapas e o pacote de gatos) e a janela dela.
    house: Option<crate::casa::House>,
    /// O progresso das quests (quest.txt).
    quest: crate::quest::Quest,
    /// Efeitos e música do jogo.
    tocador: crate::tocador::Tocador,
    casa: Option<Wid>,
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
    pad: crate::pad::PadMap,
    /// O controle nos menus, o estado cru dele neste quadro, e se o
    /// jogador está usando o controle (a interface mostra os botões dele).
    pad_menu: crate::pad::PadMenu,
    pad_raw: Option<crate::pad::RawPad>,
    usando_controle: bool,
    /// Teclas que dá para escolher, apertadas no quadro anterior (para
    /// achar a tecla nova na troca e notar o teclado).
    scan_prev: Vec<bool>,
    /// Cada ação apertada no quadro anterior (pelo teclado; o clique
    /// esquerdo conta pelo evento).
    keys_prev: [bool; crate::controles::N],
    keys_test: [bool; 2],
    /// Clique esquerdo na casinha controlando: bater (ou atirar).
    click_attack: bool,
    /// Quando e onde o gato do quarto foi pego (para saber se foi só um
    /// clique de carinho).
    casa_press: Option<(Instant, (i32, i32), crate::casa::Cat)>,
    next_reload: Instant,
    quit: bool,
}

/// Onde fica a arrumação do quarto (feita no editor).
fn room_path(name: &str) -> Option<PathBuf> {
    os::data_dir().map(|d| d.join(format!("quarto-{name}.txt")))
}

/// O progresso das quests.
fn quest_path() -> Option<PathBuf> {
    os::data_dir().map(|d| d.join("quest.txt"))
}

fn load_quest() -> crate::quest::Quest {
    quest_path()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .map(|t| crate::quest::Quest::from_text(&t))
        .unwrap_or_default()
}

/// A aventura salva (mapa e ponto onde o gato parou).
fn save_path() -> Option<PathBuf> {
    os::data_dir().map(|d| d.join("aventura.txt"))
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
    os::data_dir().map(|d| d.join("prismo-config.json"))
}

/// Abre o app: uma instância só (a segunda avisa a primeira e sai).
pub fn run() {
    let Some(os) = Os::init() else {
        return;
    };
    let mut app = App::new(os);
    app.main_loop();
    app.shutdown();
}

impl App {
    fn new(mut os: Os) -> App {
        let path = config_path();
        let config = path
            .as_ref()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .or_else(|| os::old_config_path().and_then(|p| std::fs::read_to_string(p).ok()))
            .map(|t| Config::parse(&t))
            .unwrap_or_default();
        crate::tempo::escolhe_periodo(config.periodo);
        let displays = os.displays();
        let dpi = os.dpi();
        let sprite = os.sprite(CW * 4, CH * 4);
        let pid = std::process::id();
        let autostart_on = os::autostart_enabled();
        let now = Instant::now();
        let mut app = App {
            os,
            pid,
            config,
            config_path: path,
            dpi: if dpi > 0.0 { dpi } else { 1.0 },
            cat: Cat::new(0.0, 0.0, 4.0),
            sprite,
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
            shelves: Vec::new(),
            shelves_ver: 1,
            next_shelf_id: 1,
            shelf_drag: None,
            menu_shelf: None,
            house: None,
            quest: load_quest(),
            tocador: crate::tocador::Tocador::new(),
            casa: None,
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
            autostart_on,
            casa_last: None,
            pad: crate::pad::PadMap::default(),
            pad_menu: Default::default(),
            pad_raw: None,
            usando_controle: false,
            scan_prev: vec![true; crate::controles::TECLAS.len()],
            keys_prev: [false; crate::controles::N],
            keys_test: [false; 2],
            click_attack: false,
            casa_press: None,
            next_reload: now,
            quit: false,
        };
        for (x, y) in app.config.shelves.clone() {
            app.add_shelf_at(x, y);
        }
        // O gato preto só existe depois da quest dele.
        if !app.quest.cor_liberada(&app.config.color) {
            app.config.color = "laranja".into();
            app.save();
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
        os::som_inicia();
        app.tocador.volumes(app.config.musica, app.config.efeitos);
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
        let d = self.os.displays();
        if d != self.displays && !d.is_empty() {
            self.displays = d;
            self.displays_ver += 1;
        }
        let dpi = self.os.dpi();
        if dpi > 0.0 && dpi != self.dpi {
            self.dpi = dpi;
            self.apply_scale();
        }
    }

    fn poll_windows(&mut self) {
        self.os.windows_polled();
        let (list, pids): (Vec<Win>, Vec<u32>) = if self.config.climb {
            self.os.windows(self.pid).into_iter().unzip()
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
        let fg = self.os.foreground(self.pid);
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
        if let Some(e) = self.exes.get(&pid) {
            return e.clone();
        }
        let e = os::exe_name(pid);
        self.exes.insert(pid, e.clone());
        e
    }

    /// Quem está tocando som agora (de 2 em 2 segundos).
    fn listen(&mut self) {
        let now = Instant::now();
        for pid in self.os.playing(self.pid) {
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
        let last = self.os.last_input();
        let (l, r) = self.os.buttons();
        let down = l || r;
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
        if let Some((tick, _)) = last {
            if tick != inp.last_input {
                // Mexeu em alguma coisa sem mexer o mouse: teclado.
                if cursor == inp.last_cursor && !down && !inp.down {
                    inp.typed_at = Some(now);
                }
                inp.last_input = tick;
            }
        }
        inp.idle = last.map_or(0.0, |l| l.1);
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
            sprite: self.os.sprite(SHELF_W * s, SHELF_H * s),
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
        let c = self.os.cursor();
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

    fn shelf_of(&self, h: Wid) -> Option<u64> {
        self.shelves
            .iter()
            .find(|o| o.sprite.id() == h)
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
        self.ball_sprite = Some(self.os.sprite(BW * 4, BW * 4));
        brain::command(&mut self.cat, Command::Ball);
    }

    /// A bolinha (a do PC, ou uma nova) vai para a mão, no cursor.
    fn ball_to_hand(&mut self) {
        let c = self.os.cursor();
        let s = self.base_scale() as f64;
        if self.ball.is_none() {
            self.ball = Some(Ball::new(c.0 as f64, c.1 as f64, s));
            self.ball_sprite = Some(self.os.sprite(BW * 4, BW * 4));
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
            self.os.capture(sp.id());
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
        if self.house.is_none() || self.casa.is_none() {
            return false;
        }
        let s = self.base_scale() as f64;
        let (sx, sy) = (b.x, b.y - (BALL / 2.0) * s);
        let Some((mx, my)) =
            self.os.casa_point_inside(sx.round() as i32, sy.round() as i32)
                .map(|p| self.to_world(p))
        else {
            return false;
        };
        let k = self.os.casa_zoom().max(0.1);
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
        let dirty = self.os.windows_dirty();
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

        let cursor = self.os.cursor();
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
        self.pad_raw = self.os.pad();
        self.tick_ui();
        if self.home {
            // O gato está na casinha: ele vive lá, e a janelinha do PC some.
            let inp = self.player_input();
            let walking = self.tick_house(elapsed, &inp);
            self.sprite.show(false);
            self.place_ball();
            self.place_shelves();
            self.tick_som();
            let manual = self.house.as_ref().map_or(false, |h| h.manual);
            self.calm = !walking
                && !manual
                && !self.ui.active()
                && self.ball.is_none()
                && self.shelf_drag.is_none();
            return;
        }
        self.draw_house();
        self.tick_som();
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
        let idle = self.os.last_input().map_or(0.0, |l| l.1);
        self.activity.push(idle < 1.5);
        if self.config.energy_auto {
            self.cat.energy = self.activity.level();
            brain::set_away(&mut self.cat, idle >= AWAY_AFTER_SECS);
        } else {
            brain::set_away(&mut self.cat, false);
        }
    }

    fn keep_on_top(&mut self) {
        // Prateleiras primeiro: o gato e a bolinha ficam na frente delas.
        let order: Vec<&Sprite> = self
            .shelves
            .iter()
            .map(|o| &o.sprite)
            .chain(self.ball_sprite.as_ref())
            .chain(std::iter::once(&self.sprite))
            .filter(|sp| sp.visible)
            .collect();
        self.os.keep_on_top(&order);
    }

    fn main_loop(&mut self) {
        let mut next = Instant::now();
        loop {
            loop {
                // Espera o próximo quadro, tratando o que o sistema avisar.
                let due = self.os.wait(next);
                self.handle_events();
                if self.quit {
                    // Fechando o jogo fora de casa: guarda onde parou.
                    if let Some(h) = self.house.as_ref() {
                        let here = h.here();
                        if here.is_some() {
                            write_save(&here);
                        }
                    }
                    return;
                }
                if due {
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

    fn is_ball(&self, h: Wid) -> bool {
        self.ball_sprite.as_ref().map_or(false, |s| s.id() == h)
    }

    fn handle(&mut self, e: Ev) {
        match e {
            Ev::Down(h, x, _y) if h == self.sprite.id() => {
                let s = self.scale();
                let lx = (x as f64 / s as f64).floor();
                // Pegou na frente do corpo: pendura pelo cangote. Atrás: pelo rabo.
                let a = self.table().anchor(&brain::pose(&self.cat));
                let front = (lx + 0.5 - a.0) * self.cat.face > -1.0;
                let c = self.os.cursor();
                self.pressed = Some(Pressed {
                    x: c.0,
                    y: c.1,
                    at: Instant::now(),
                    by: if front { By::Scruff } else { By::Tail },
                });
                self.os.capture(h);
                self.calm = false;
            }
            Ev::Down(h, _, _) if self.shelf_of(h).is_some() => {
                let id = self.shelf_of(h).unwrap();
                let c = self.os.cursor();
                if let Some(sh) = self.shelves.iter().find(|o| o.id == id) {
                    self.shelf_drag = Some((id, c.0 - sh.x, c.1 - sh.y));
                    self.os.capture(h);
                    self.calm = false;
                }
            }
            Ev::Up(h) if self.shelf_of(h).is_some() => {
                if self.shelf_drag.take().is_some() {
                    self.os.release_capture();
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
                self.os.capture(h);
            }
            Ev::Up(h) if self.is_ball(h) => {
                if self.ball_pressed {
                    self.ball_pressed = false;
                    if let Some(b) = self.ball.as_mut() {
                        b.release();
                    }
                    self.os.release_capture();
                    // Solta em cima da casinha: a bolinha cai no quarto.
                    self.ball_into_house();
                }
            }
            // Com um menu aberto, o mouse da casinha é dos menus.
            Ev::CasaDown(..) if self.ui.active() => {
                self.ui_click = true;
                self.ui_held = true;
                if let Some(c) = self.casa {
                    self.os.capture(c);
                }
            }
            Ev::Up(h) if self.casa == Some(h) && self.ui.active() => {
                if self.ui_held {
                    self.ui_held = false;
                    self.ui_release = true;
                    self.os.release_capture();
                }
            }
            Ev::Menu(h) if self.casa == Some(h) && self.ui.active() => {
                self.ui_rclick = true;
            }
            Ev::CasaWheel(d) => self.ui_wheel += d,
            Ev::CasaChar(c) => {
                if self.ui.active() && !c.is_control() {
                    self.ui_chars.push(c);
                }
            }
            Ev::CasaDown(x, y) => self.house_down(x, y),
            Ev::Up(h) if self.casa == Some(h) => {
                if self.carry {
                    self.carry = false;
                    self.pressed = None;
                    self.os.release_capture();
                    self.drop_cat();
                }
            }
            // Controlando, o botão direito é o escudo (sem menu).
            Ev::Menu(h)
                if self.casa == Some(h)
                    && self.house.as_ref().map_or(false, |h| h.manual) => {}
            Ev::Menu(h) if self.casa == Some(h) => self.popup(true),
            Ev::CasaClose => self.close_house(),
            Ev::CasaControl => self.toggle_control(),
            Ev::Up(h) if h == self.sprite.id() => {
                if self.cat.hold.is_some() {
                    self.pressed = None;
                    self.os.release_capture();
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
                    self.os.release_capture();
                }
            }
            Ev::Menu(h) if h == self.sprite.id() || self.is_ball(h) => self.popup(false),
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
        self.casa = self.os.casa_create(h.room.data.w, h.room.data.h, self.dpi);
        self.house = Some(h);
        if self.casa.is_none() {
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
                self.os.casa_set_full(true);
            }
        }
    }

    fn open_house(&mut self) {
        if self.casa.is_none() {
            return;
        }
        self.casa_last = None;
        self.draw_house_now();
        self.os.casa_open();
    }

    /// Fechar a casinha: com o gato fora, ele continua no PC. Com o gato
    /// dentro, é fechar o jogo.
    fn close_house(&mut self) {
        if self.home {
            self.quit = true;
        } else {
            self.os.casa_hide();
        }
    }

    fn casa_visible(&self) -> bool {
        self.casa.is_some() && self.os.casa_visible()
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

    /// Toca o que a casinha e os menus pediram e põe a música do lugar.
    /// Com o gato fora (no PC) ou a casinha escondida, fica tudo quieto.
    fn tick_som(&mut self) {
        let ouvindo = self.home && self.casa_visible();
        let mut pedidos = std::mem::take(&mut self.ui.sons);
        let mut tema = None;
        if let Some(h) = self.house.as_mut() {
            pedidos.append(&mut h.sons);
            tema = Some(h.tema());
        }
        if ouvindo {
            self.tocador.toca(pedidos);
            self.tocador.musica(tema);
        } else {
            self.tocador.musica(None);
        }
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
            let c = self.os.cursor();
            let pt = self.os.casa_from_screen(c.0, c.1);
            let (cw, ch) = self.os.casa_client();
            pt.0 >= 0 && pt.1 >= 0 && pt.0 < cw && pt.1 < ch && self.over_hint(pt.0, pt.1)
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
            self.os.casa_show(&self.ui_fb, cw, ch, None);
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
            let teclas = crate::ui::Teclas::de(&self.config.controles, self.usando_controle);
            crate::ui::draw_hint(&mut c, &self.config.name, h.manual, self.hint_hover, &teclas);
            if let Some(n) = h.nivel_masmorra() {
                crate::ui::draw_nivel(&mut c, n, h.recorde_masmorra);
            }
            if let Some((t, left)) = &h.notice {
                let text = t.replace("%n", &self.config.name);
                crate::ui::draw_notice(&mut c, &text, (left / 0.5).min(1.0));
            }
            self.os.casa_show_scaled(&self.ui_fb, cw, ch, Some(b), z);
        } else {
            self.os.casa_show(&self.casa_fb, w_, h_, None);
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
            musica: c.musica,
            efeitos: c.efeitos,
            controles: c.controles.clone(),
            controle: self.usando_controle,
            preto: self.trava_preto(),
            periodo: c.periodo,
        }
    }

    /// Se dá para virar o gato preto agora (a quest e os humanos por perto).
    fn trava_preto(&self) -> crate::ui::TravaPreto {
        use crate::ui::TravaPreto;
        if !self.quest.cor_liberada(crate::quest::COR_PRETO) {
            TravaPreto::Trancado
        } else if self.house.as_ref().map_or(false, |h| h.humanos_perto()) {
            TravaPreto::Humanos
        } else {
            TravaPreto::Livre
        }
    }

    /// Lê teclado e mouse para os menus, anda os menus e aplica o que mudou.
    /// Sem menu aberto, Esc (com a casinha na frente) abre o da pausa.
    fn tick_ui(&mut self) {
        let focused = self.casa.is_some() && self.casa_visible() && self.os.casa_focused();
        let keys = self.os.keys();
        let down = |vk: u16| keys.down(vk);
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
        // As teclas que dá para escolher: qual desceu agora (para trocar a
        // tecla de uma ação) e se está tudo solto.
        let mut tecla = None;
        let mut teclas_soltas = true;
        for (i, &(vk, _)) in crate::controles::TECLAS.iter().enumerate() {
            let d = down(vk);
            if d {
                teclas_soltas = false;
                if !self.scan_prev[i] && tecla.is_none() {
                    tecla = Some(vk);
                }
            }
            self.scan_prev[i] = d;
        }
        let tecla = tecla.filter(|_| focused);
        // O controle nos menus (A confirma, B volta) e quem o jogador está
        // usando: apertou o controle, a interface mostra os botões dele;
        // apertou tecla ou o mouse, volta para o teclado.
        let nav = self.pad_menu.read(self.pad_raw);
        let mexeu_controle = nav.novo != 0 || nav.up || nav.down || nav.left || nav.right;
        if focused && mexeu_controle && !self.usando_controle {
            self.usando_controle = true;
            self.casa_last = None;
        } else if focused && (tecla.is_some() || self.ui_click) && self.usando_controle {
            self.usando_controle = false;
            self.casa_last = None;
        }
        let nav = if focused { nav } else { Default::default() };
        let capturando = self.ui.capturando();
        let pad_nav = !capturando;
        let menu_pad = focused
            && self
                .config
                .controles
                .botao(crate::controles::Acao::Menu, nav.novo);
        let wheel = std::mem::take(&mut self.ui_wheel);
        let chars = std::mem::take(&mut self.ui_chars);
        let (click, release, rclick) = (
            std::mem::take(&mut self.ui_click),
            std::mem::take(&mut self.ui_release),
            std::mem::take(&mut self.ui_rclick),
        );
        if !self.ui.active() {
            if (hit(5) || menu_pad) && self.house.is_some() {
                self.ui.open(crate::ui::Screen::Pause);
                self.ui.sons.push(crate::efeitos::Efeito::Pausa);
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
        let c = self.os.cursor();
        let pt = self.os.casa_from_screen(c.0, c.1);
        let (cw, ch) = self.os.casa_client();
        let (mx, my) = self.os.casa_to_map(pt.0, pt.1);
        let inp = crate::ui::UiInput {
            mx,
            my,
            mouse_in: pt.0 >= 0 && pt.1 >= 0 && pt.0 < cw && pt.1 < ch,
            click,
            release,
            held: self.ui_held,
            rclick,
            wheel,
            up: (hit(0) && typing_keys && !capturando) || (pad_nav && nav.up),
            down: (hit(1) && typing_keys && !capturando) || (pad_nav && nav.down),
            left: (hit(2) && typing_keys && !capturando) || (pad_nav && nav.left),
            right: (hit(3) && typing_keys && !capturando) || (pad_nav && nav.right),
            enter: (hit(4) && !capturando) || (pad_nav && nav.enter),
            back: hit(5) || (pad_nav && (nav.back || menu_pad)),
            del: hit(6),
            rotate: hit(7) && !ctrl,
            bigger: hit(12),
            smaller: hit(13),
            undo: hit(8) && ctrl,
            save: hit(9) && ctrl,
            backspace: hit(10) && !capturando,
            chars,
            tecla,
            botao: if focused { nav.novo } else { 0 },
            solto: teclas_soltas && nav.solto,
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
                    self.keys_prev = [true; crate::controles::N];
                }
                crate::ui::Action::Quit => self.quit = true,
                crate::ui::Action::Aviso(t) => {
                    if let Some(h) = self.house.as_mut() {
                        h.notice = Some((t, 2.4));
                    }
                }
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
                crate::ui::Action::Masmorra => {
                    let mut control = false;
                    if let Some(h) = self.house.as_mut() {
                        h.comeca_masmorra();
                        write_save(&h.save);
                        // Na masmorra o jogo é brigar: controlando o gato.
                        control = !h.manual;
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
            os::set_autostart(b.autostart);
            self.autostart_on = os::autostart_enabled();
        }
        if a.musica != b.musica || a.efeitos != b.efeitos {
            self.config.musica = b.musica;
            self.config.efeitos = b.efeitos;
            self.tocador.volumes(b.musica, b.efeitos);
            self.save();
        }
        if a.house_full != b.house_full {
            self.config.house_full = b.house_full;
            self.os.casa_set_full(b.house_full);
            self.save();
        }
        if a.periodo != b.periodo {
            self.config.periodo = b.periodo;
            crate::tempo::escolhe_periodo(b.periodo);
            self.save();
        }
        if a.controles != b.controles {
            self.config.controles = b.controles.clone();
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
        let (mx, my) = self.to_world(self.os.casa_to_map(x, y));
        if self.house.as_ref().map_or(false, |h| h.ball_at(mx, my)) {
            if let Some(h) = self.house.as_mut() {
                h.take_ball();
            }
            self.casa_last = None;
            self.ball_to_hand();
            self.draw_house_now();
            return;
        }
        if !self.os.casa_over_cat(x, y) {
            // Com a bolinha no quarto, clicar no chão larga a bolinha ali.
            let (mx, my) = self.to_world(self.os.casa_to_map(x, y));
            if let Some(h) = self.house.as_mut().filter(|h| h.ball.is_some()) {
                h.drop_ball(mx, my + 4.0);
                self.casa_last = None;
            }
            return;
        }
        let c = self.os.cursor();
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
        if let Some(c) = self.casa {
                    self.os.capture(c);
                }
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
        let (mx, my) = self.os.casa_to_map(x, y);
        let z = crate::ui::ZOOM as f64;
        crate::ui::in_rect(
            crate::ui::hint_rect(
                &self.config.name,
                h.manual,
                &crate::ui::Teclas::de(&self.config.controles, self.usando_controle),
            ),
            mx * z,
            my * z,
        )
    }

    fn mouse_in_house(&self) -> Option<(f64, f64)> {
        if self.casa.is_none() || !self.casa_visible() {
            return None;
        }
        let c = self.os.cursor();
        self.os.casa_point_inside(c.0, c.1).map(|p| self.to_world(p))
    }

    /// Ponto da imagem da casinha (o que a câmera mostra) para o mapa.
    fn to_world(&self, p: (f64, f64)) -> (f64, f64) {
        self.house.as_ref().map_or(p, |h| h.to_world(p.0, p.1))
    }

    fn drop_cat(&mut self) {
        let c = self.os.cursor();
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
            self.os.casa_point_inside(c.0, c.1).map(|p| self.to_world(p))
        {
            // Os pés ficam um pouco abaixo da mão (pego pelo cangote).
            let k = self.os.casa_zoom().max(0.1);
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
        self.os.casa_set_control(on);
        self.calm = false;
    }

    /// Teclado (com a casinha na frente) e controle de videogame.
    fn player_input(&mut self) -> crate::casa::Input {
        let mut inp = crate::casa::Input::default();
        let focused = self.casa.is_some() && self.os.casa_focused();
        if !focused || !self.home || self.ui.active() {
            self.keys_prev = [true; crate::controles::N];
            return inp;
        }
        use crate::controles::{Acao, ACOES, N};
        let keys = self.os.keys();
        let down = |vk: u16| keys.down(vk);
        let ctl = self.config.controles.clone();
        // Cada ação pelo teclado: segurando, e o aperto deste quadro. O
        // clique esquerdo chega como evento (um clique rápido entre dois
        // quadros também conta).
        let click = std::mem::take(&mut self.click_attack);
        let held = |a: Acao| ctl.tecla(a, down);
        let mut now = [false; N];
        for a in ACOES {
            now[a.i()] = ctl.tecla(a, |vk| vk != 0x01 && down(vk));
        }
        let prev = self.keys_prev;
        self.keys_prev = now;
        let hit = |a: Acao| {
            (now[a.i()] && !prev[a.i()]) || (click && ctl.teclas[a.i()].contains(&0x01))
        };
        let manual = self.house.as_ref().map_or(false, |h| h.manual);
        let p = self.pad.map(self.pad_raw, &ctl);
        // Tecla (ou clique) do jogo: a interface volta para o teclado.
        if self.usando_controle && (now.iter().zip(prev.iter()).any(|(n, p)| *n && !*p) || click) {
            self.usando_controle = false;
            self.casa_last = None;
        }
        if hit(Acao::Controlar) || p.toggle {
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
        if held(Acao::Esquerda) {
            dx -= 1.0;
        }
        if held(Acao::Direita) {
            dx += 1.0;
        }
        if held(Acao::Cima) {
            dy -= 1.0;
        }
        if held(Acao::Baixo) {
            dy += 1.0;
        }
        if dx == 0.0 && dy == 0.0 {
            dx = p.dx;
            dy = p.dy;
        }
        inp.dx = dx;
        inp.dy = dy;
        inp.run = held(Acao::Correr) || p.run;
        inp.action = hit(Acao::Acao) || p.action;
        inp.roll = hit(Acao::Rolar) || p.roll;
        // Combate: arma principal, defesa e a habilidade da classe (o
        // laranja mira o arco). As teclas são as que o jogador escolheu.
        inp.attack = hit(Acao::ArmaPrimaria) || p.attack;
        inp.attack_held = held(Acao::ArmaPrimaria) || p.attack_held;
        inp.guard = held(Acao::ArmaSecundaria) || p.guard;
        let aim_key = held(Acao::Habilidade);
        inp.aim = aim_key || p.aim;
        inp.aim_dir = p.aim_dir;
        inp.look = p.aim_dir;
        // Lá no alto: segurando Rolar, a direção move a câmera; o
        // analógico direito também.
        inp.look_hold = held(Acao::Rolar) || p.roll_held;
        inp.stick2 = p.aim_dir;
        // Mouse dentro da casinha: o gato olha, bate e mira para ele.
        if let Some(h) = self.house.as_ref() {
            let c = self.os.cursor();
            let pt = self.os.casa_from_screen(c.0, c.1);
            let (cw, ch) = self.os.casa_client();
            if pt.0 >= 0 && pt.1 >= 0 && pt.0 < cw && pt.1 < ch && p.aim_dir.is_none() {
                let (mx, my) = self.os.casa_to_map(pt.0, pt.1);
                let (mx, my) = h.to_world(mx, my);
                let (ox, oz) = h.cat.mouth();
                inp.look = Some((mx - h.cat.x, my - h.cat.y));
                if aim_key {
                    inp.aim_dir = Some((mx - (h.cat.x + ox), my - (h.cat.y - oz)));
                }
            }
        }
        inp
    }

    fn call_cat(&mut self) {
        let c = self.os.cursor();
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

    /// O menu do gato. `full`: o completo (bandeja do Windows; no Linux,
    /// que nem sempre tem bandeja, é sempre o completo).
    fn popup(&mut self, tray: bool) {
        let full = tray || !os::HAS_TRAY;
        let now = self.activity.level();
        let mut energy = vec![
            radio(
                ID_ENERGY,
                &format!(
                    "Automático (agora: {} · {})",
                    now,
                    ENERGY[now as usize - 1].label
                ),
                self.config.energy_auto,
                true,
            ),
            MenuItem::Sep,
        ];
        for n in 1..=5u32 {
            energy.push(radio(
                ID_ENERGY + n,
                &format!("{} · {}", n, ENERGY[n as usize - 1].label),
                !self.config.energy_auto && self.config.energy as u32 == n,
                true,
            ));
        }
        let colors: Vec<MenuItem> = COLORS
            .iter()
            .enumerate()
            .filter(|(_, c)| self.quest.cor_liberada(c.0))
            .map(|(i, c)| radio(ID_COLOR + i as u32, c.1, c.0 == self.config.color, true))
            .collect();
        let ki = if self.table().k == 2 { 1 } else { 0 };
        let skins: Vec<MenuItem> = SKINS
            .iter()
            .enumerate()
            .map(|(i, k)| {
                let ok = k.0 != "detalhada" || crate::pack::available();
                radio(ID_SKIN + i as u32, k.1, i == ki, ok)
            })
            .collect();
        let sizes: Vec<MenuItem> = SIZES
            .iter()
            .enumerate()
            .map(|(i, z)| radio(ID_SIZE + i as u32, z.1, z.0 == self.config.scale, true))
            .collect();

        let ball_label = if self.ball.is_some() {
            "Guardar a bolinha"
        } else {
            "Brincar com a bolinha"
        };
        let multi = self.displays.len() > 1;
        let mut m = Vec::new();
        if full {
            m.push(item(0, "Prismo", false, false));
            m.push(MenuItem::Sep);
            if self.house.is_some() {
                m.push(item(ID_CASA, "Abrir a casinha", false, true));
                m.push(item(
                    ID_HOME,
                    "Levar o gato para a casinha",
                    false,
                    !self.home,
                ));
                m.push(item(ID_CASA_BALL, "Pôr uma bolinha na casinha", false, true));
                m.push(MenuItem::Sep);
            }
            m.push(item(ID_BALL, ball_label, false, true));
            m.push(item(ID_PLAY, "Brincar sozinho", false, true));
            m.push(item(ID_SLEEP, "Dormir", false, true));
            m.push(item(ID_CALL, "Chamar o gato até o mouse", false, true));
            m.push(MenuItem::Sep);
            m.push(item(ID_SHELF_ADD, "Adicionar prateleira", false, true));
            if self.menu_shelf.is_some() {
                m.push(item(ID_SHELF_DEL, "Tirar esta prateleira", false, true));
            }
            if !self.shelves.is_empty() {
                m.push(item(ID_SHELF_CLEAR, "Tirar todas as prateleiras", false, true));
            }
            m.push(MenuItem::Sep);
            m.push(MenuItem::Sub("Energia".into(), energy));
            if multi {
                m.push(item(
                    ID_LOCK,
                    "Travar neste monitor",
                    self.config.lock_display.is_some(),
                    true,
                ));
            }
            m.push(MenuItem::Sub("Visual".into(), skins));
            m.push(MenuItem::Sub("Cor".into(), colors));
            m.push(MenuItem::Sub("Tamanho".into(), sizes));
            m.push(item(ID_CLIMB, "Subir nas janelas", self.config.climb, true));
            m.push(item(
                ID_HIDE_FS,
                "Esconder com app em tela cheia",
                self.config.hide_fullscreen,
                true,
            ));
            m.push(item(
                ID_AUTOSTART,
                "Abrir junto com o computador",
                os::autostart_enabled(),
                true,
            ));
            m.push(MenuItem::Sep);
            m.push(item(ID_QUIT, "Sair", false, true));
        } else {
            m.push(item(ID_BALL, ball_label, false, true));
            if self.house.is_some() {
                m.push(item(ID_CASA_BALL, "Pôr uma bolinha na casinha", false, true));
            }
            m.push(MenuItem::Sub("Energia".into(), energy));
            if multi {
                m.push(item(
                    ID_LOCK,
                    "Travar neste monitor",
                    self.config.lock_display.is_some(),
                    true,
                ));
            }
            m.push(MenuItem::Sub("Visual".into(), skins));
            m.push(MenuItem::Sub("Cor".into(), colors));
            m.push(item(ID_SLEEP, "Dormir", false, true));
            m.push(MenuItem::Sep);
            m.push(item(ID_SHELF_ADD, "Adicionar prateleira", false, true));
            if self.menu_shelf.is_some() {
                m.push(item(ID_SHELF_DEL, "Tirar esta prateleira", false, true));
            }
        }

        // O gato espera enquanto o menu está aberto.
        let c = self.os.cursor();
        let id = self.os.popup(&m, c);
        self.pressed = None;
        self.last_tick = Instant::now();
        self.menu_command(id);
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
                let cor = COLORS[(id - ID_COLOR) as usize].0;
                if cor == crate::quest::COR_PRETO && cor != self.config.color {
                    match self.trava_preto() {
                        crate::ui::TravaPreto::Livre => {}
                        crate::ui::TravaPreto::Trancado => return,
                        crate::ui::TravaPreto::Humanos => {
                            if let Some(h) = self.house.as_mut() {
                                h.notice = Some((crate::ui::AVISO_HUMANOS.to_string(), 2.4));
                            }
                            return;
                        }
                    }
                }
                self.config.color = cor.to_string();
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
                os::set_autostart(!os::autostart_enabled());
                self.autostart_on = os::autostart_enabled();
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

    /// Ícone da bandeja (e da casinha): o gatinho sentado, na cor escolhida.
    fn add_tray(&mut self) {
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
            g[((y - miny) * gw + (x - minx)) as usize] = Some(Px::Color(pal[v as usize % pal.len()]));
        }
        self.os.set_icon(gw, gh, &g);
    }

    fn shutdown(&mut self) {
        self.os.remove_tray();
        self.stop_ball();
        self.sprite.destroy();
    }
}

