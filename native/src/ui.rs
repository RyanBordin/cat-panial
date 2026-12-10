//! Os menus do jogo e o editor do quarto, desenhados em pixels por cima da
//! casinha. Não depende do Windows: recebe o mouse e as teclas já lidos e
//! devolve o que mudou (configurações) e o que fazer (ações).
//!
//! A tela dos menus tem o dobro da resolução do mapa (cada pixel do mapa
//! vira 2x2), para o texto ficar legível. No editor, embaixo do quarto
//! aparece a barra dos móveis.

use crate::casa::{self, House, Layout, Look, Placed, Src, CATEGORIES, PIECES};
use crate::config::{COLORS, SIZES, SKINS};
use crate::controles::Acao;
use crate::fonte;
use std::collections::HashMap;

/// Quanto o mapa é ampliado na tela dos menus.
pub const ZOOM: i32 = 2;
/// Altura da barra do editor (pixels da tela dos menus).
pub const BAR: i32 = 96;

// --- Desenho -------------------------------------------------------------

pub struct Canvas<'a> {
    pub px: &'a mut [u32],
    pub w: i32,
    pub h: i32,
}

fn mix(dst: u32, src: u32, a: f64) -> u32 {
    let ch = |s: u32| {
        let d = (dst >> s) & 0xff;
        let c = (src >> s) & 0xff;
        ((d as f64 + (c as f64 - d as f64) * a).round() as u32).min(255) << s
    };
    ch(16) | ch(8) | ch(0)
}

impl Canvas<'_> {
    pub fn put(&mut self, x: i32, y: i32, c: u32) {
        if x >= 0 && y >= 0 && x < self.w && y < self.h {
            self.px[(y * self.w + x) as usize] = c & 0xff_ffff;
        }
    }

    pub fn fill(&mut self, x: i32, y: i32, w: i32, h: i32, c: u32, a: f64) {
        let (x0, y0) = (x.max(0), y.max(0));
        let (x1, y1) = ((x + w).min(self.w), (y + h).min(self.h));
        for yy in y0..y1 {
            for xx in x0..x1 {
                let i = (yy * self.w + xx) as usize;
                self.px[i] = if a >= 1.0 { c } else { mix(self.px[i], c, a) };
            }
        }
    }

    pub fn frame(&mut self, x: i32, y: i32, w: i32, h: i32, c: u32) {
        self.fill(x, y, w, 1, c, 1.0);
        self.fill(x, y + h - 1, w, 1, c, 1.0);
        self.fill(x, y, 1, h, c, 1.0);
        self.fill(x + w - 1, y, 1, h, c, 1.0);
    }

    /// Escreve o texto com a fonte em pixels (ampliada `s` vezes). Devolve
    /// a largura.
    pub fn text(&mut self, x: i32, y: i32, t: &str, c: u32, s: i32) -> i32 {
        let mut cx = x;
        for ch in t.chars() {
            let Some(g) = glyph(ch) else {
                cx += 4 * s;
                continue;
            };
            for (row, bits) in g.2.iter().enumerate() {
                for bx in 0..32 {
                    if bits >> bx & 1 == 1 {
                        self.fill(cx + (bx - 1) * s, y + row as i32 * s, s, s, c, 1.0);
                    }
                }
            }
            cx += g.1 as i32 * s;
        }
        cx - x
    }

    /// Texto com uma sombra de 1 pixel embaixo (lê em cima de qualquer fundo).
    pub fn text_shadow(&mut self, x: i32, y: i32, t: &str, c: u32, s: i32) -> i32 {
        self.text(x + s, y + s, t, 0x1a1420, s);
        self.text(x, y, t, c, s)
    }
}

fn glyph(ch: char) -> Option<&'static (char, u8, [u32; 12])> {
    fonte::GLYPHS.iter().find(|g| g.0 == ch)
}

pub fn text_w(t: &str, s: i32) -> i32 {
    t.chars()
        .map(|c| glyph(c).map_or(4, |g| g.1 as i32) * s)
        .sum()
}

pub(crate) const INK: u32 = 0xfbf2e4;
pub(crate) const DIM: u32 = 0xb3a6b8;
pub(crate) const PANEL: u32 = 0x2b2135;
pub(crate) const EDGE: u32 = 0xf2c48e;
pub(crate) const HOT: u32 = 0xe8893f;
pub(crate) const DARK: u32 = 0x1a1420;

// --- Entrada e saída -----------------------------------------------------

/// O que a janela leu neste quadro (mouse em pixels da tela dos menus).
#[derive(Default, Clone, Debug)]
pub struct UiInput {
    pub mx: f64,
    pub my: f64,
    pub mouse_in: bool,
    /// O botão esquerdo desceu / subiu / está apertado.
    pub click: bool,
    pub release: bool,
    pub held: bool,
    pub rclick: bool,
    /// Rodinha: positivo = para cima.
    pub wheel: i32,
    pub up: bool,
    pub down: bool,
    pub left: bool,
    pub right: bool,
    pub enter: bool,
    pub back: bool,
    pub del: bool,
    pub rotate: bool,
    /// + e - (tamanho do móvel no editor).
    pub bigger: bool,
    pub smaller: bool,
    pub undo: bool,
    pub save: bool,
    pub backspace: bool,
    pub chars: Vec<char>,
    /// Trocando uma tecla: a tecla (ou botão do mouse) que desceu agora, os
    /// botões do controle que desceram, e se está tudo solto.
    pub tecla: Option<u16>,
    pub botao: u16,
    pub solto: bool,
}

/// As configurações que os menus mostram e mudam. A janela monta a partir
/// da config e aplica o que mudou.
#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    /// Índice em COLORS.
    pub color: usize,
    /// Índice em SKINS (o gato no PC).
    pub skin: usize,
    /// Índice em SIZES.
    pub size: usize,
    /// 0 = Automática, 1..5.
    pub energy: u8,
    pub climb: bool,
    pub hide_fs: bool,
    pub autostart: bool,
    pub house_full: bool,
    pub name: String,
    /// O gato está passeando na cidade (e o exe tem a cidade).
    pub in_city: bool,
    pub has_city: bool,
    /// No quarto, com uma aventura salva para voltar.
    pub has_save: bool,
    /// Volume da música e dos efeitos (0 a 4).
    pub musica: u8,
    pub efeitos: u8,
    /// Teclas e botões de cada ação.
    pub controles: crate::controles::Controles,
    /// O jogador está usando o controle: a interface mostra os botões dele.
    pub controle: bool,
    /// Se dá para virar o gato preto agora.
    pub preto: TravaPreto,
    /// Período do dia preso (índice em tempo::PERIODOS; 0 = hora do PC).
    pub periodo: usize,
}

/// O gato preto (BMO) só aparece depois da quest dele, e nunca perto de
/// humanos.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TravaPreto {
    #[default]
    Livre,
    /// A quest ainda não foi feita: a pelagem nem aparece.
    Trancado,
    /// Tem humano por perto: o menu pula o preto e avisa.
    Humanos,
}

/// O aviso quando tenta virar o gato preto perto de gente.
pub const AVISO_HUMANOS: &str = "Tem humanos por perto.";

#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    /// Fechou os menus: volta ao jogo.
    Resume,
    /// Sair do jogo.
    Quit,
    /// Uma bolinha nova no meio do quarto.
    Ball,
    /// Salvar a arrumação do quarto (texto do arquivo).
    SaveRoom(String),
    /// Ir passear na cidade de Rivera, ou voltar para o quarto (salvando
    /// onde a aventura parou).
    City,
    /// Voltar para a aventura salva.
    Adventure,
    /// Descer a masmorra infinita, do nível 1.
    Masmorra,
    /// Um aviso rápido na tela (ex.: humanos por perto).
    Aviso(String),
}

/// A classe da pelagem `i` do menu (na ordem de COLORS).
pub fn classe_da(i: usize) -> crate::classes::Classe {
    crate::classes::Classe::da_cor(COLORS[i % COLORS.len()].0)
}

// --- As telas ------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Screen {
    Main,
    Pause,
    Prismo,
    Config,
    Controls,
    Editor,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Id {
    Play,
    Resume,
    City,
    Adventure,
    Masmorra,
    Prismo,
    Room,
    Ball,
    Config,
    MainMenu,
    Quit,
    Back,
    Name,
    Color,
    Skin,
    Size,
    Energy,
    Climb,
    HideFs,
    Autostart,
    HouseFull,
    Controls,
    Musica,
    Efeitos,
    Periodo,
    Info,
}

struct Item {
    id: Id,
    label: String,
    /// Valor à direita (escolha ou liga/desliga).
    value: Option<String>,
}

fn item(id: Id, label: &str) -> Item {
    Item {
        id,
        label: label.to_string(),
        value: None,
    }
}

fn opt(id: Id, label: &str, value: String) -> Item {
    Item {
        id,
        label: label.to_string(),
        value: Some(value),
    }
}

fn volume(v: u8) -> String {
    match v {
        0 => "Desligado".into(),
        n => format!("{}%", n as u32 * 25),
    }
}

fn on_off(b: bool) -> String {
    if b { "Sim" } else { "Não" }.to_string()
}

pub struct Ui {
    stack: Vec<Screen>,
    /// O item escolhido em cada tela de baixo (para voltar nele).
    sels: Vec<usize>,
    sel: usize,
    /// Escrevendo o nome.
    typing: bool,
    pub editor: Editor,
    /// A tela de Controles (abas, trocar teclas).
    pub controles: crate::tela_controles::TelaControles,
    last_mouse: (f64, f64),
    /// Os sons dos menus neste passo (o app toca e esvazia).
    pub sons: Vec<crate::efeitos::Efeito>,
}

impl Default for Ui {
    fn default() -> Self {
        Ui::new()
    }
}

impl Ui {
    pub fn new() -> Ui {
        Ui {
            stack: Vec::new(),
            sels: Vec::new(),
            sel: 0,
            typing: false,
            editor: Editor::default(),
            controles: Default::default(),
            last_mouse: (-1.0, -1.0),
            sons: Vec::new(),
        }
    }

    /// Algum menu aberto?
    pub fn active(&self) -> bool {
        !self.stack.is_empty()
    }

    pub fn screen(&self) -> Option<Screen> {
        self.stack.last().copied()
    }

    pub fn open(&mut self, s: Screen) {
        self.stack.clear();
        self.sels.clear();
        self.stack.push(s);
        self.sel = 0;
        self.typing = false;
    }

    fn push(&mut self, s: Screen) {
        self.sels.push(self.sel);
        self.stack.push(s);
        self.sel = 0;
        self.typing = false;
    }

    /// Esperando o jogador apertar a tecla (ou botão) nova na tela de
    /// Controles: as teclas não fazem mais nada até lá.
    pub fn capturando(&self) -> bool {
        self.screen() == Some(Screen::Controls) && self.controles.esperando
    }

    /// O jogo fica parado (menu do Esc e editor), ou segue vivo atrás
    /// (menu principal)?
    pub fn paused(&self) -> bool {
        self.stack.iter().any(|s| *s != Screen::Main)
    }

    /// Tamanho da tela dos menus para um mapa w x h.
    pub fn canvas_size(&self, map_w: i32, map_h: i32) -> (i32, i32) {
        let extra = if self.screen() == Some(Screen::Editor) {
            BAR
        } else {
            0
        };
        (map_w * ZOOM, map_h * ZOOM + extra)
    }

    fn items(&self, s: &Settings) -> Vec<Item> {
        match self.screen() {
            Some(Screen::Main) => {
                let mut v = vec![item(Id::Play, "Jogar")];
                if s.has_save && !s.in_city {
                    v.push(item(Id::Adventure, "Voltar para a aventura"));
                }
                if s.has_city && !s.in_city {
                    v.push(item(Id::City, "Passear em Rivera"));
                }
                v.push(item(Id::Masmorra, "Masmorra"));
                v.push(item(Id::Prismo, &s.name));
                if !s.in_city {
                    v.push(item(Id::Room, "Quarto"));
                }
                v.push(item(Id::Config, "Configurações"));
                v.push(item(Id::Quit, "Sair"));
                v
            }
            Some(Screen::Pause) => {
                let mut v = vec![item(Id::Resume, "Continuar")];
                if s.in_city {
                    v.push(item(Id::City, "Voltar para o quarto"));
                } else {
                    if s.has_save {
                        v.push(item(Id::Adventure, "Voltar para a aventura"));
                    }
                    if s.has_city {
                        v.push(item(Id::City, "Passear em Rivera"));
                    }
                }
                v.push(item(Id::Masmorra, "Masmorra"));
                v.push(item(Id::Prismo, &s.name));
                // O editor e a bolinha são do quarto.
                if !s.in_city {
                    v.push(item(Id::Room, "Quarto"));
                    v.push(item(Id::Ball, "Bolinha"));
                }
                v.push(item(Id::Config, "Configurações"));
                v.push(item(Id::MainMenu, "Menu principal"));
                v
            }
            Some(Screen::Prismo) => vec![
                opt(Id::Name, "Nome", s.name.clone()),
                opt(
                    Id::Color,
                    "Pelagem",
                    COLORS[s.color % COLORS.len()].1.into(),
                ),
                opt(Id::Info, "Classe", classe_da(s.color).nome().into()),
                opt(
                    Id::Info,
                    &s.controles.nome_para(Acao::ArmaPrimaria, s.controle),
                    classe_da(s.color).botoes()[0].into(),
                ),
                opt(
                    Id::Info,
                    &s.controles.nome_para(Acao::ArmaSecundaria, s.controle),
                    classe_da(s.color).botoes()[1].into(),
                ),
                opt(
                    Id::Info,
                    &s.controles.nome_para(Acao::Habilidade, s.controle),
                    classe_da(s.color).botoes()[2].into(),
                ),
                item(Id::Back, "Voltar"),
            ],
            Some(Screen::Config) => vec![
                opt(
                    Id::Periodo,
                    "Período do dia",
                    crate::tempo::PERIODOS[s.periodo % crate::tempo::PERIODOS.len()]
                        .1
                        .into(),
                ),
                opt(
                    Id::Energy,
                    "Energia",
                    if s.energy == 0 {
                        "Automática".into()
                    } else {
                        format!("Nível {}", s.energy)
                    },
                ),
                opt(
                    Id::Size,
                    "Tamanho no PC",
                    SIZES[s.size % SIZES.len()].1.into(),
                ),
                opt(
                    Id::Skin,
                    "Visual no PC",
                    SKINS[s.skin % SKINS.len()].1.into(),
                ),
                opt(Id::Climb, "Subir nas janelas", on_off(s.climb)),
                opt(Id::HideFs, "Sumir em tela cheia", on_off(s.hide_fs)),
                opt(Id::Autostart, "Abrir com o Windows", on_off(s.autostart)),
                opt(Id::HouseFull, "Casinha em tela cheia", on_off(s.house_full)),
                opt(Id::Musica, "Música", volume(s.musica)),
                opt(Id::Efeitos, "Efeitos sonoros", volume(s.efeitos)),
                opt(Id::Info, "Idioma", "Português".into()),
                item(Id::Controls, "Controles"),
                item(Id::Back, "Voltar"),
            ],
            _ => Vec::new(),
        }
    }

    fn selectable(it: &Item) -> bool {
        it.id != Id::Info
    }

    /// Volta uma tela. Fechou tudo: o jogo continua.
    fn back(&mut self, out: &mut Vec<Action>) {
        if self.screen() == Some(Screen::Main) {
            return;
        }
        self.stack.pop();
        self.sel = self.sels.pop().unwrap_or(0);
        self.typing = false;
        if self.stack.is_empty() {
            out.push(Action::Resume);
        }
    }

    /// Um quadro dos menus: lê a entrada, muda `s` e devolve as ações.
    pub fn step(&mut self, inp: &UiInput, s: &mut Settings, house: &mut House) -> Vec<Action> {
        use crate::efeitos::Efeito as E;
        if self.screen() == Some(Screen::Controls) {
            return self.step_controles(inp, s, house);
        }
        let editor = self.screen() == Some(Screen::Editor);
        let (sel, telas, antes, typing) = (self.sel, self.stack.len(), s.clone(), self.typing);
        let out = self.step_sem_som(inp, s, house);
        if editor && self.screen() == Some(Screen::Editor) {
            return out;
        }
        let saiu = self.stack.len() < telas || out.contains(&Action::Resume);
        if inp.back && saiu {
            self.sons.push(E::MenuVolta);
        } else if self.stack.len() > telas || saiu || !out.is_empty() || self.typing != typing {
            self.sons.push(E::MenuConfirma);
        } else if self.sel != sel || *s != antes {
            self.sons.push(E::MenuMover);
        }
        out
    }

    fn step_controles(&mut self, inp: &UiInput, s: &mut Settings, house: &House) -> Vec<Action> {
        use crate::efeitos::Efeito as E;
        use crate::tela_controles::Saida;
        let mut out = Vec::new();
        let (vw, vh) = house.view_size();
        let antes = s.controles.clone();
        match self.controles.step(inp, &mut s.controles, vw * ZOOM, vh * ZOOM) {
            Saida::Fica => {}
            Saida::Mexeu => self.sons.push(E::MenuMover),
            Saida::Confirmou => self.sons.push(E::MenuConfirma),
            Saida::Volta => {
                self.sons.push(E::MenuVolta);
                self.back(&mut out);
            }
        }
        if s.controles != antes && self.sons.is_empty() {
            self.sons.push(E::MenuMover);
        }
        out
    }

    fn step_sem_som(&mut self, inp: &UiInput, s: &mut Settings, house: &mut House) -> Vec<Action> {
        let mut out = Vec::new();
        if self.screen() == Some(Screen::Editor) {
            let (w, h) = (house.room.data.w, house.room.data.h);
            match self.editor.step(inp, house, w * ZOOM, h * ZOOM) {
                EditorExit::Stay => {}
                EditorExit::Save => {
                    out.push(Action::SaveRoom(house.room.layout().to_text()));
                    self.back(&mut out);
                }
                EditorExit::Cancel => self.back(&mut out),
            }
            return out;
        }
        let items = self.items(s);
        if items.is_empty() {
            return out;
        }
        if self.typing {
            for &c in &inp.chars {
                if s.name.chars().count() < 14 && glyph(c).is_some() && c != '"' && c != '\\' {
                    s.name.push(c);
                }
            }
            if inp.backspace {
                s.name.pop();
            }
            if inp.enter || inp.back || inp.click {
                self.typing = false;
                if s.name.trim().is_empty() {
                    s.name = "Prismo".into();
                }
            }
            return out;
        }
        let n = items.len();
        self.sel = self.sel.min(n - 1);
        let step_sel = |sel: usize, d: i32| -> usize {
            let mut i = sel as i32;
            for _ in 0..n {
                i = (i + d).rem_euclid(n as i32);
                if Self::selectable(&items[i as usize]) {
                    break;
                }
            }
            i as usize
        };
        if !Self::selectable(&items[self.sel]) {
            self.sel = step_sel(self.sel, 1);
        }
        if inp.up {
            self.sel = step_sel(self.sel, -1);
        }
        if inp.down {
            self.sel = step_sel(self.sel, 1);
        }
        // O mouse escolhe o item embaixo dele (só quando ele mexe).
        let mut clicked = None;
        let moved = (inp.mx, inp.my) != self.last_mouse;
        self.last_mouse = (inp.mx, inp.my);
        if inp.mouse_in {
            for (i, r) in self.rows(&items, house).iter().enumerate() {
                let inside = inp.mx >= r.0 as f64
                    && inp.mx < (r.0 + r.2) as f64
                    && inp.my >= r.1 as f64
                    && inp.my < (r.1 + r.3) as f64;
                if inside && Self::selectable(&items[i]) {
                    if moved {
                        self.sel = i;
                    }
                    if inp.click {
                        self.sel = i;
                        clicked = Some(inp.mx >= (r.0 + r.2 / 2) as f64);
                    }
                }
            }
        }
        if inp.back {
            self.back(&mut out);
            return out;
        }
        let it = &items[self.sel];
        let dir = if inp.left {
            -1
        } else if inp.right || inp.enter || clicked == Some(true) {
            1
        } else if clicked == Some(false) {
            if it.value.is_some() {
                -1
            } else {
                1
            }
        } else {
            0
        };
        if dir == 0 {
            return out;
        }
        let press = inp.enter || clicked.is_some();
        let cycle = |v: usize, n: usize| (v as i32 + dir).rem_euclid(n as i32) as usize;
        match it.id {
            Id::Play | Id::Resume if press => {
                self.stack.clear();
                out.push(Action::Resume);
            }
            Id::City if press => {
                self.stack.clear();
                out.push(Action::City);
                out.push(Action::Resume);
            }
            Id::Adventure if press => {
                self.stack.clear();
                out.push(Action::Adventure);
                out.push(Action::Resume);
            }
            Id::Masmorra if press => {
                self.stack.clear();
                out.push(Action::Masmorra);
                out.push(Action::Resume);
            }
            Id::Prismo if press => self.push(Screen::Prismo),
            Id::Config if press => self.push(Screen::Config),
            Id::Controls if press => {
                self.controles.abre(s.controle);
                self.push(Screen::Controls);
            }
            Id::Room if press => {
                self.editor.begin(house);
                self.push(Screen::Editor);
            }
            Id::Ball if press => {
                self.stack.clear();
                out.push(Action::Ball);
                out.push(Action::Resume);
            }
            Id::MainMenu if press => self.open(Screen::Main),
            Id::Quit if press => out.push(Action::Quit),
            Id::Back if press => self.back(&mut out),
            Id::Name if press => self.typing = true,
            Id::Color => {
                let mut c = cycle(s.color, COLORS.len());
                if COLORS[c].0 == crate::quest::COR_PRETO && s.preto != TravaPreto::Livre {
                    if s.preto == TravaPreto::Humanos {
                        out.push(Action::Aviso(AVISO_HUMANOS.to_string()));
                    }
                    c = (c as i32 + dir).rem_euclid(COLORS.len() as i32) as usize;
                }
                s.color = c;
            }
            Id::Skin => s.skin = cycle(s.skin, SKINS.len()),
            Id::Size => s.size = cycle(s.size, SIZES.len()),
            Id::Energy => s.energy = cycle(s.energy as usize, 6) as u8,
            Id::Climb => s.climb = !s.climb,
            Id::HideFs => s.hide_fs = !s.hide_fs,
            Id::Autostart => s.autostart = !s.autostart,
            Id::HouseFull => s.house_full = !s.house_full,
            Id::Musica => s.musica = cycle(s.musica as usize, 5) as u8,
            Id::Efeitos => s.efeitos = cycle(s.efeitos as usize, 5) as u8,
            Id::Periodo => s.periodo = cycle(s.periodo, crate::tempo::PERIODOS.len()),
            _ => {}
        }
        out
    }

    /// Onde fica cada linha do menu: (x, y, largura, altura).
    fn rows(&self, items: &[Item], house: &House) -> Vec<(i32, i32, i32, i32)> {
        let (vw, vh) = house.view_size();
        let (cw, ch) = (vw * ZOOM, vh * ZOOM);
        let wide = items.iter().any(|i| i.value.is_some());
        let pw = if wide { 300 } else { 180 };
        let rh = 22;
        let top = self.title_h();
        let ph = top + rh * items.len() as i32 + 12;
        let px = if self.screen() == Some(Screen::Prismo) {
            cw - pw - 24
        } else {
            (cw - pw) / 2
        };
        let py = ((ch - ph) / 2).max(4);
        (0..items.len())
            .map(|i| (px + 8, py + top + i as i32 * rh, pw - 16, rh - 2))
            .collect()
    }

    fn title_h(&self) -> i32 {
        if self.screen() == Some(Screen::Main) {
            58
        } else {
            34
        }
    }

    fn title(&self, s: &Settings) -> String {
        match self.screen() {
            Some(Screen::Main) => "Prismo".into(),
            Some(Screen::Pause) => "Pausa".into(),
            Some(Screen::Prismo) => s.name.clone(),
            Some(Screen::Config) => "Configurações".into(),
            Some(Screen::Controls) => "Controles".into(),
            _ => String::new(),
        }
    }

    /// Desenha os menus por cima da casinha. `room` é o quadro do quarto já
    /// desenhado (pixels do mapa); a tela `c` tem o tamanho de
    /// `canvas_size`.
    pub fn draw(&mut self, c: &mut Canvas, room: &[u32], house: &House, s: &Settings, look: &Look) {
        let (vw, vh) = house.view_size();
        upscale(c, room, vw, vh);
        if self.screen() == Some(Screen::Editor) {
            self.editor.draw(c, house);
            return;
        }
        if self.screen() == Some(Screen::Controls) {
            c.fill(0, 0, c.w, c.h, DARK, 0.55);
            self.controles.draw(c, &s.controles);
            return;
        }
        let items = self.items(s);
        if items.is_empty() {
            return;
        }
        let dim = if self.screen() == Some(Screen::Main) {
            0.35
        } else {
            0.55
        };
        c.fill(0, 0, c.w, c.h, DARK, dim);
        let rows = self.rows(&items, house);
        let (x0, y0) = (rows[0].0 - 8, rows[0].1 - self.title_h());
        let pw = rows[0].2 + 16;
        let ph = self.title_h() + 22 * items.len() as i32 + 12;
        c.fill(x0, y0, pw, ph, PANEL, 0.92);
        c.frame(x0, y0, pw, ph, EDGE);
        c.frame(x0 + 2, y0 + 2, pw - 4, ph - 4, 0x5a4766);
        let title = self.title(s);
        if self.screen() == Some(Screen::Main) {
            let tw = text_w(&title, 3);
            c.text_shadow(x0 + (pw - tw) / 2, y0 + 12, &title, EDGE, 3);
        } else {
            let tw = text_w(&title, 2);
            c.text_shadow(x0 + (pw - tw) / 2, y0 + 7, &title, EDGE, 2);
        }
        for (i, (it, r)) in items.iter().zip(&rows).enumerate() {
            let selected = i == self.sel && Self::selectable(it);
            let ink = if it.id == Id::Info { DIM } else { INK };
            if selected {
                c.fill(r.0, r.1, r.2, r.3, HOT, 1.0);
            }
            let ink = if selected { DARK } else { ink };
            let ty = r.1 + (r.3 - fonte::HEIGHT) / 2 + 1;
            match &it.value {
                None => {
                    let tw = text_w(&it.label, 1);
                    c.text(r.0 + (r.2 - tw) / 2, ty, &it.label, ink, 1);
                }
                Some(v) => {
                    c.text(r.0 + 6, ty, &it.label, ink, 1);
                    let mut v = v.clone();
                    if self.typing && it.id == Id::Name {
                        v.push('_');
                    } else if selected && it.id != Id::Name {
                        v = format!("< {v} >");
                    }
                    let vw = text_w(&v, 1);
                    c.text(r.0 + r.2 - 6 - vw, ty, &v, ink, 1);
                }
            }
        }
        // Na tela do Prismo, ele aparece grande do lado do painel.
        if self.screen() == Some(Screen::Prismo) {
            let k = 5;
            let (fx, fy) = (x0 / 2, c.h / 2 + 50);
            c.fill(fx - 50, fy + 1, 100, 5, DARK, 0.4);
            let one = Look {
                table: look.table,
                pal: look.pal,
                scale: 1,
            };
            for (dx, dy, col) in one.pixels("sit_a", 1) {
                c.fill(fx + dx * k, fy + dy * k, k, k, col, 1.0);
            }
            let cls = classe_da(s.color).nome();
            let tw = text_w(cls, 1);
            c.text_shadow(fx - tw / 2, fy + 14, cls, DIM, 1);
        }
        if self.screen() == Some(Screen::Main) {
            let hint = if s.controle {
                "Direcional escolhe, A confirma, B volta"
            } else {
                "Setas ou mouse para escolher, Enter confirma"
            };
            let tw = text_w(hint, 1);
            c.text_shadow((c.w - tw) / 2, c.h - 18, hint, DIM, 1);
        }
    }
}

/// O quarto (pixels do mapa) ampliado ZOOM vezes na tela `c`.
pub fn upscale(c: &mut Canvas, room: &[u32], mw: i32, mh: i32) {
    for y in 0..(mh * ZOOM).min(c.h) {
        let row = &room[((y / ZOOM) * mw) as usize..((y / ZOOM) * mw + mw) as usize];
        for x in 0..(mw * ZOOM).min(c.w) {
            c.px[(y * c.w + x) as usize] = row[(x / ZOOM) as usize] & 0xff_ffff;
        }
    }
}

// --- O aviso de como jogar ---------------------------------------------

/// As teclas do aviso: a de controlar e a do menu (as do controle, se é
/// ele que está em uso).
pub struct Teclas {
    pub controlar: String,
    pub menu: String,
    pub controle: bool,
}

impl Teclas {
    pub fn de(c: &crate::controles::Controles, controle: bool) -> Teclas {
        Teclas {
            controlar: c.nome_para(Acao::Controlar, controle),
            menu: if controle {
                c.nome_no_controle(Acao::Menu)
            } else {
                "Esc".into()
            },
            controle,
        }
    }
}

fn hint_texts(name: &str, manual: bool, t: &Teclas) -> (String, String) {
    let (c, m) = (&t.controlar, &t.menu);
    match (manual, t.controle) {
        (true, _) => ("Soltar".to_string(), format!("{c}  ({m} abre o menu)")),
        (false, true) => (
            format!("Aperte {c} para controlar o {name}"),
            format!("({m} abre o menu)"),
        ),
        (false, false) => (
            format!("Clique aqui para controlar o {name}"),
            format!("ou aperte {c}  ({m} abre o menu)"),
        ),
    }
}

/// Onde fica o aviso do canto de cima (pixels da tela ampliada).
pub fn hint_rect(name: &str, manual: bool, tecla: &Teclas) -> (i32, i32, i32, i32) {
    let (a, b) = hint_texts(name, manual, tecla);
    let w = text_w(&a, 1).max(text_w(&b, 1));
    (4, 4, 40 + w + 8, 36)
}

pub fn in_rect(r: (i32, i32, i32, i32), x: f64, y: f64) -> bool {
    x >= r.0 as f64 && y >= r.1 as f64 && x < (r.0 + r.2) as f64 && y < (r.1 + r.3) as f64
}

/// O botão de jogar (ou de soltar, controlando) com o aviso ao lado, no
/// canto de cima à esquerda.
pub fn draw_hint(c: &mut Canvas, name: &str, manual: bool, hover: bool, tecla: &Teclas) {
    let r = hint_rect(name, manual, tecla);
    let (a, b) = hint_texts(name, manual, tecla);
    // Fundo escuro para ler em cima de qualquer parede.
    c.fill(r.0, r.1, r.2, r.3, PANEL, if hover { 0.92 } else { 0.72 });
    if hover {
        c.frame(r.0, r.1, r.2, r.3, EDGE);
    }
    // Botões do pacote de interface: tocar e pausar, solto e apertado.
    let key = match (manual, hover) {
        (false, false) => "free:192:0",
        (false, true) => "free:208:0",
        (true, false) => "free:224:0",
        (true, true) => "free:240:0",
    };
    let (bx, by) = (r.0 + 2, r.1 + 2);
    if let Some(i) = casa::piece_by_key(key) {
        let px = casa::piece_pixels(i);
        let (w, h) = (PIECES[i].w, PIECES[i].h);
        for y in 0..h {
            for x in 0..w {
                let p = px[(y * w + x) as usize];
                if p != 0 {
                    c.fill(bx + x * 2, by + y * 2, 2, 2, p & 0xff_ffff, 1.0);
                }
            }
        }
    } else {
        // Sem o pacote: um quadrado com um triângulo.
        c.fill(bx, by, 32, 32, HOT, 1.0);
        for i in 0..10 {
            c.fill(bx + 12 + i, by + 6 + i, 1, 20 - 2 * i, DARK, 1.0);
        }
    }
    let ink = if manual { DIM } else { INK };
    c.text_shadow(bx + 38, by + 3, &a, if hover { EDGE } else { ink }, 1);
    c.text_shadow(bx + 38, by + 17, &b, DIM, 1);
}

/// O contador da masmorra, no canto de cima à direita: o nível da caverna
/// em que o gato está (o número grande) e o recorde embaixo.
pub fn draw_nivel(c: &mut Canvas, nivel: u32, recorde: u32) {
    let num = nivel.to_string();
    let rot = "nível";
    let rec = format!("recorde {recorde}");
    let w = (text_w(&num, 2) + text_w(rot, 1) + 18).max(text_w(&rec, 1) + 12);
    let (x, y) = (c.w - w - 6, 6);
    c.fill(x, y, w, 36, PANEL, 0.72);
    c.fill(x, y + 35, w, 1, EDGE, 0.5);
    c.text_shadow(x + 6, y + 6, rot, DIM, 1);
    c.text_shadow(x + w - 6 - text_w(&num, 2), y + 2, &num, EDGE, 2);
    c.text_shadow(x + 6, y + 23, &rec, DIM, 1);
}

/// Aviso no meio da tela, em cima (caminho fechado, desmaiou...), que
/// some aos poucos (`a` de 0 a 1).
pub fn draw_notice(c: &mut Canvas, text: &str, a: f64) {
    let s = 1;
    let w = text_w(text, s) + 16;
    let x = (c.w - w) / 2;
    let y = 50;
    c.fill(x, y, w, 20, PANEL, 0.8 * a);
    if a > 0.5 {
        c.text_shadow(x + 8, y + 4, text, INK, s);
    }
}

// --- O editor do quarto --------------------------------------------------

/// Um móvel na mão (seguindo o mouse).
#[derive(Clone, Copy, Debug)]
struct Held {
    src: Src,
    flip: bool,
    size: u16,
    /// Onde o mouse segura, em relação ao canto do móvel (pixels do mapa).
    dx: i32,
    dy: i32,
    /// Veio do quarto (arrastando) e onde estava.
    from: Option<Placed>,
}

#[derive(PartialEq, Debug)]
pub enum EditorExit {
    Stay,
    Save,
    Cancel,
}

#[derive(Default)]
pub struct Editor {
    pub cat: usize,
    scroll: usize,
    held: Option<Held>,
    undo: Vec<Layout>,
    start: Layout,
    /// Onde o botão desceu (para saber se foi clique ou arrasto).
    press: Option<(f64, f64)>,
    dragged: bool,
    thumbs: HashMap<usize, Vec<u32>>,
    /// O móvel do quarto embaixo do mouse.
    hover: Option<usize>,
    mouse: (f64, f64),
}

const THUMB: i32 = 44;
const TABS_Y: i32 = 3;
const THUMBS_Y: i32 = 22;
const BUTTONS_Y: i32 = 72;

const BUTTONS: [&str; 4] = ["Salvar e sair", "Cancelar", "Desfazer", "Restaurar"];

impl Editor {
    pub fn begin(&mut self, house: &House) {
        self.start = house.room.layout();
        self.undo.clear();
        self.held = None;
        self.press = None;
        self.scroll = 0;
    }

    fn pieces(&self) -> Vec<usize> {
        let k = CATEGORIES[self.cat % CATEGORIES.len()].0;
        (0..PIECES.len()).filter(|&i| PIECES[i].cat == k).collect()
    }

    fn per_page(cw: i32) -> usize {
        ((cw - 40) / (THUMB + 2)).max(1) as usize
    }

    fn tab_rects(cw: i32, y0: i32) -> Vec<(i32, i32, i32, i32)> {
        let n = CATEGORIES.len() as i32;
        let w = (cw - 8) / n;
        (0..n)
            .map(|i| (4 + i * w, y0 + TABS_Y, w - 2, 16))
            .collect()
    }

    fn thumb_rects(cw: i32, y0: i32, count: usize) -> Vec<(i32, i32, i32, i32)> {
        let per = Self::per_page(cw);
        let total = per as i32 * (THUMB + 2) - 2;
        let x0 = (cw - total) / 2;
        (0..count.min(per))
            .map(|i| (x0 + i as i32 * (THUMB + 2), y0 + THUMBS_Y, THUMB, THUMB))
            .collect()
    }

    fn arrow_rects(cw: i32, y0: i32) -> [(i32, i32, i32, i32); 2] {
        let per = Self::per_page(cw);
        let total = per as i32 * (THUMB + 2) - 2;
        let x0 = (cw - total) / 2;
        [
            (x0 - 18, y0 + THUMBS_Y, 14, THUMB),
            (x0 + total + 4, y0 + THUMBS_Y, 14, THUMB),
        ]
    }

    fn button_rects(y0: i32) -> Vec<(i32, i32, i32, i32)> {
        let mut x = 6;
        BUTTONS
            .iter()
            .map(|b| {
                let w = text_w(b, 1) + 14;
                let r = (x, y0 + BUTTONS_Y, w, 18);
                x += w + 4;
                r
            })
            .collect()
    }

    fn inside(r: (i32, i32, i32, i32), x: f64, y: f64) -> bool {
        x >= r.0 as f64 && y >= r.1 as f64 && x < (r.0 + r.2) as f64 && y < (r.1 + r.3) as f64
    }

    fn remember(&mut self, house: &House) {
        self.undo.push(house.room.layout());
        if self.undo.len() > 200 {
            self.undo.remove(0);
        }
    }

    fn size_of(src: Src, size: u16, house: &House) -> (i32, i32) {
        let (w, h) = match src {
            Src::Map(i) => {
                let o = &house.room.data.objects[i];
                (o.w, o.h)
            }
            Src::Piece(i) => (PIECES[i].w, PIECES[i].h),
        };
        casa::scaled(w, h, size)
    }

    /// Muda o tamanho do móvel na mão, ou do que está embaixo do mouse
    /// (esse fica com o pé no mesmo lugar).
    fn resize(&mut self, house: &mut House, up: bool) {
        if let Some(h) = self.held.as_mut() {
            let (w0, h0) = Self::size_of(h.src, h.size, house);
            h.size = casa::next_size(h.size, up);
            let (w1, h1) = Self::size_of(h.src, h.size, house);
            h.dx = h.dx * w1 / w0.max(1);
            h.dy = h.dy * h1 / h0.max(1);
        } else if let Some(i) = self.hover {
            let mut l = house.room.layout();
            let p = l.0[i];
            let size = casa::next_size(p.size, up);
            if size == p.size {
                return;
            }
            self.remember(house);
            let (w0, h0) = Self::size_of(p.src, p.size, house);
            let (w1, h1) = Self::size_of(p.src, size, house);
            l.0[i].size = size;
            l.0[i].x = p.x + (w0 - w1) / 2;
            l.0[i].y = p.y + h0 - h1;
            house.set_layout(&l);
        }
    }

    /// Onde o móvel na mão ficaria agora (canto, pixels do mapa).
    fn held_spot(h: &Held, house: &House, mx: f64, my: f64) -> (i32, i32) {
        let (w, hh) = Self::size_of(h.src, h.size, house);
        let (rw, rh) = (house.room.data.w, house.room.data.h);
        let x = (mx / ZOOM as f64).floor() as i32 - h.dx;
        let y = (my / ZOOM as f64).floor() as i32 - h.dy;
        (x.clamp(4 - w, rw - 4), y.clamp(4 - hh, rh - 4))
    }

    fn place(&mut self, house: &mut House, mx: f64, my: f64) {
        let Some(h) = self.held.take() else { return };
        let (x, y) = Self::held_spot(&h, house, mx, my);
        let mut l = house.room.layout();
        l.0.push(Placed {
            src: h.src,
            x,
            y,
            flip: h.flip,
            size: h.size,
        });
        house.set_layout(&l);
    }

    /// Larga o móvel na mão sem pôr: volta para onde estava (ou some).
    fn drop_held(&mut self, house: &mut House) {
        let Some(h) = self.held.take() else { return };
        if let Some(p) = h.from {
            let mut l = house.room.layout();
            l.0.push(p);
            house.set_layout(&l);
            self.undo.pop();
        }
    }

    pub fn step(&mut self, inp: &UiInput, house: &mut House, cw: i32, ch: i32) -> EditorExit {
        let (mx, my) = (inp.mx, inp.my);
        self.mouse = (mx, my);
        let in_room = inp.mouse_in && my < ch as f64 && mx >= 0.0 && mx < cw as f64;
        let y0 = ch;
        let list = self.pieces();
        let per = Self::per_page(cw);
        // Rodinha e setas passam os móveis.
        let max_scroll = list.len().saturating_sub(per);
        if inp.wheel != 0 && !in_room {
            let d = (per / 2).max(1);
            self.scroll = if inp.wheel < 0 {
                (self.scroll + d).min(max_scroll)
            } else {
                self.scroll.saturating_sub(d)
            };
        }
        if inp.right && self.held.is_none() {
            self.scroll = (self.scroll + per).min(max_scroll);
        }
        if inp.left && self.held.is_none() {
            self.scroll = self.scroll.saturating_sub(per);
        }
        // Mouse em cima de um móvel do quarto (para destacar e apagar).
        self.hover = if in_room && self.held.is_none() {
            house
                .room
                .obj_at((mx / ZOOM as f64) as i32, (my / ZOOM as f64) as i32)
        } else {
            None
        };
        // Rodinha no quarto (ou + e -): tamanho do móvel.
        if inp.wheel != 0 && in_room {
            self.resize(house, inp.wheel > 0);
        }
        if inp.bigger || inp.smaller {
            self.resize(house, inp.bigger);
        }
        if inp.undo {
            self.held = None;
            if let Some(l) = self.undo.pop() {
                house.set_layout(&l);
            }
            return EditorExit::Stay;
        }
        if inp.rotate {
            if let Some(h) = self.held.as_mut() {
                let (w, _) = Self::size_of(h.src, h.size, house);
                h.flip = !h.flip;
                h.dx = w - 1 - h.dx;
            } else if let Some(i) = self.hover {
                self.remember(house);
                let mut l = house.room.layout();
                l.0[i].flip = !l.0[i].flip;
                house.set_layout(&l);
            }
        }
        if inp.del {
            if self.held.is_some() {
                self.held = None;
            } else if let Some(i) = self.hover {
                self.remember(house);
                let mut l = house.room.layout();
                l.0.remove(i);
                house.set_layout(&l);
                self.hover = None;
            }
        }
        if inp.rclick {
            if self.held.is_some() {
                self.drop_held(house);
            } else if let Some(i) = self.hover {
                self.remember(house);
                let mut l = house.room.layout();
                l.0.remove(i);
                house.set_layout(&l);
                self.hover = None;
            }
        }
        if inp.back {
            if self.held.is_some() {
                self.drop_held(house);
                return EditorExit::Stay;
            }
            return EditorExit::Save;
        }
        if inp.save {
            self.drop_held(house);
            return EditorExit::Save;
        }
        if inp.click {
            self.press = Some((mx, my));
            self.dragged = false;
            if in_room {
                if self.held.is_some() {
                    self.remember(house);
                    self.place(house, mx, my);
                    self.press = None;
                } else if let Some(i) = self.hover {
                    // Pega o móvel: sai do quarto e vai para a mão.
                    self.remember(house);
                    let mut l = house.room.layout();
                    let p = l.0.remove(i);
                    house.set_layout(&l);
                    let (px, py) = ((mx / ZOOM as f64) as i32, (my / ZOOM as f64) as i32);
                    self.held = Some(Held {
                        src: p.src,
                        flip: p.flip,
                        size: p.size,
                        dx: px - p.x,
                        dy: py - p.y,
                        from: Some(p),
                    });
                    self.hover = None;
                }
            } else {
                for (i, r) in Self::tab_rects(cw, y0).into_iter().enumerate() {
                    if Self::inside(r, mx, my) {
                        self.cat = i;
                        self.scroll = 0;
                    }
                }
                let list = self.pieces();
                let shown = &list[self.scroll.min(list.len())..];
                for (k, r) in Self::thumb_rects(cw, y0, shown.len())
                    .into_iter()
                    .enumerate()
                {
                    if Self::inside(r, mx, my) {
                        let i = shown[k];
                        self.drop_held(house);
                        self.held = Some(Held {
                            src: Src::Piece(i),
                            flip: false,
                            size: 100,
                            dx: PIECES[i].w / 2,
                            dy: PIECES[i].h - 2,
                            from: None,
                        });
                    }
                }
                let [l, r] = Self::arrow_rects(cw, y0);
                if Self::inside(l, mx, my) {
                    self.scroll = self.scroll.saturating_sub(per);
                }
                if Self::inside(r, mx, my) {
                    self.scroll = (self.scroll + per).min(max_scroll);
                }
                for (i, r) in Self::button_rects(y0).into_iter().enumerate() {
                    if !Self::inside(r, mx, my) {
                        continue;
                    }
                    match i {
                        0 => {
                            self.drop_held(house);
                            return EditorExit::Save;
                        }
                        1 => {
                            self.held = None;
                            house.set_layout(&self.start.clone());
                            return EditorExit::Cancel;
                        }
                        2 => {
                            self.held = None;
                            if let Some(l) = self.undo.pop() {
                                house.set_layout(&l);
                            }
                        }
                        _ => {
                            self.drop_held(house);
                            self.remember(house);
                            house.set_layout(&Layout::default_for(house.room.data));
                        }
                    }
                }
            }
        }
        if inp.held {
            if let Some((px, py)) = self.press {
                if (mx - px).hypot(my - py) > 6.0 {
                    self.dragged = true;
                }
            }
        }
        if inp.release {
            // Arrastou e soltou no quarto: põe ali.
            if self.dragged && self.held.is_some() {
                if in_room {
                    self.place(house, mx, my);
                } else if self.held.map_or(false, |h| h.from.is_some()) {
                    // Arrastou de volta para a barra: tira do quarto.
                    self.held = None;
                }
            }
            self.press = None;
            self.dragged = false;
        }
        EditorExit::Stay
    }

    fn thumb(&mut self, i: usize) -> &Vec<u32> {
        self.thumbs
            .entry(i)
            .or_insert_with(|| casa::piece_pixels(i))
    }

    pub fn draw(&mut self, c: &mut Canvas, house: &House) {
        let (mw, mh) = (house.room.data.w, house.room.data.h);
        let (cw, y0) = (mw * ZOOM, mh * ZOOM);
        // Móvel embaixo do mouse: contorno.
        if let Some(i) = self.hover {
            if let Some(o) = house.room.objs.get(i) {
                c.frame(
                    o.x * ZOOM - 1,
                    o.y * ZOOM - 1,
                    o.w * ZOOM + 2,
                    o.h * ZOOM + 2,
                    EDGE,
                );
            }
        }
        // O móvel na mão, onde vai ficar.
        if let Some(h) = self.held {
            let (x, y) = Self::held_spot(&h, house, self.mouse.0, self.mouse.1);
            let p = Placed {
                src: h.src,
                x,
                y,
                flip: h.flip,
                size: h.size,
            };
            let (w, hh, px) = casa::placed_pixels(house.room.data, &p);
            for yy in 0..hh {
                for xx in 0..w {
                    let p = px[(yy * w + xx) as usize];
                    if p != 0 {
                        c.fill(
                            (x + xx) * ZOOM,
                            (y + yy) * ZOOM,
                            ZOOM,
                            ZOOM,
                            p & 0xff_ffff,
                            0.85,
                        );
                    }
                }
            }
            c.frame(x * ZOOM - 1, y * ZOOM - 1, w * ZOOM + 2, hh * ZOOM + 2, HOT);
            if h.size != 100 {
                let t = format!("{}%", h.size);
                c.text_shadow(x * ZOOM, (y * ZOOM - 14).max(0), &t, INK, 1);
            }
        }
        // A barra.
        c.fill(0, y0, cw, c.h - y0, PANEL, 1.0);
        c.fill(0, y0, cw, 1, EDGE, 1.0);
        for (i, r) in Self::tab_rects(cw, y0).into_iter().enumerate() {
            let on = i == self.cat;
            c.fill(r.0, r.1, r.2, r.3, if on { HOT } else { 0x3d3049 }, 1.0);
            let name = CATEGORIES[i].1;
            let tw = text_w(name, 1);
            c.text(
                r.0 + (r.2 - tw) / 2,
                r.1 + 3,
                name,
                if on { DARK } else { INK },
                1,
            );
        }
        let list = self.pieces();
        let shown: Vec<usize> = list[self.scroll.min(list.len())..].to_vec();
        for (k, r) in Self::thumb_rects(cw, y0, shown.len())
            .into_iter()
            .enumerate()
        {
            let i = shown[k];
            let hot = Self::inside(r, self.mouse.0, self.mouse.1);
            c.fill(
                r.0,
                r.1,
                r.2,
                r.3,
                if hot { 0x5a4766 } else { 0x3d3049 },
                1.0,
            );
            let (w, h) = (PIECES[i].w, PIECES[i].h);
            let s = ((r.2 - 4) as f64 / w as f64)
                .min((r.3 - 4) as f64 / h as f64)
                .min(2.0);
            let (dw, dh) = ((w as f64 * s) as i32, (h as f64 * s) as i32);
            let (ox, oy) = (r.0 + (r.2 - dw) / 2, r.1 + (r.3 - dh) / 2);
            let px = self.thumb(i).clone();
            for y in 0..dh {
                for x in 0..dw {
                    let sx = ((x as f64 / s) as i32).min(w - 1);
                    let sy = ((y as f64 / s) as i32).min(h - 1);
                    let p = px[(sy * w + sx) as usize];
                    if p != 0 {
                        c.put(ox + x, oy + y, p);
                    }
                }
            }
        }
        let per = Self::per_page(cw);
        let [l, r] = Self::arrow_rects(cw, y0);
        if self.scroll > 0 {
            c.fill(l.0, l.1, l.2, l.3, 0x3d3049, 1.0);
            c.text(l.0 + 4, l.1 + 16, "<", INK, 1);
        }
        if self.scroll + per < list.len() {
            c.fill(r.0, r.1, r.2, r.3, 0x3d3049, 1.0);
            c.text(r.0 + 4, r.1 + 16, ">", INK, 1);
        }
        for (i, r) in Self::button_rects(y0).into_iter().enumerate() {
            let hot = Self::inside(r, self.mouse.0, self.mouse.1);
            c.fill(r.0, r.1, r.2, r.3, if hot { HOT } else { 0x3d3049 }, 1.0);
            c.text(
                r.0 + 7,
                r.1 + 4,
                BUTTONS[i],
                if hot { DARK } else { INK },
                1,
            );
        }
        let last = Self::button_rects(y0)
            .last()
            .copied()
            .unwrap_or((0, 0, 0, 0));
        let hint = "Ctrl+Z desfaz";
        let tw = text_w(hint, 1);
        if last.0 + last.2 + 8 + tw < cw {
            c.text(cw - tw - 6, y0 + BUTTONS_Y + 4, hint, DIM, 1);
        }
        // As teclas do quarto, numa faixa logo acima da barra.
        let keys = "Rodinha ou +/-: tamanho    R: espelha    Delete: apaga";
        let tw = text_w(keys, 1);
        c.fill(0, y0 - 16, cw, 16, PANEL, 0.7);
        c.text(((cw - tw) / 2).max(2), y0 - 13, keys, INK, 1);
    }
}
