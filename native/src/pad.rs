// Controle de videogame: o sistema lê o estado cru (no formato do XInput, o
// do controle de Xbox) e aqui vira o que o jogo usa. Igual no Windows e no
// Linux.

pub const DPAD_UP: u16 = 0x0001;
pub const DPAD_DOWN: u16 = 0x0002;
pub const DPAD_LEFT: u16 = 0x0004;
pub const DPAD_RIGHT: u16 = 0x0008;
pub const START: u16 = 0x0010;
pub const BTN_A: u16 = 0x1000;
pub const BTN_B: u16 = 0x2000;
pub const BTN_X: u16 = 0x4000;
pub const BTN_Y: u16 = 0x8000;
pub const BTN_RB: u16 = 0x0200;
pub const BTN_LB: u16 = 0x0100;
const DEADZONE: f64 = 7849.0;

/// O desenho do controle ligado: Xbox (o padrão, e o de quase todo
/// controle de PC) ou PlayStation. Quem lê o controle no sistema avisa.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Layout {
    Xbox,
    PlayStation,
}

static PLAYSTATION: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Fabricante dos controles de PlayStation (USB e Bluetooth).
pub const VENDOR_SONY: u16 = 0x054c;

pub fn layout() -> Layout {
    if PLAYSTATION.load(std::sync::atomic::Ordering::Relaxed) {
        Layout::PlayStation
    } else {
        Layout::Xbox
    }
}

pub fn set_layout(l: Layout) {
    PLAYSTATION.store(
        l == Layout::PlayStation,
        std::sync::atomic::Ordering::Relaxed,
    );
}

/// Estado cru do controle (botões no formato do XInput, analógicos de
/// -32768 a 32767 com cima positivo, gatilhos de 0 a 255).
#[repr(C)]
#[derive(Default, Clone, Copy, Debug)]
pub struct RawPad {
    pub buttons: u16,
    pub left_trigger: u8,
    pub right_trigger: u8,
    pub lx: i16,
    pub ly: i16,
    pub rx: i16,
    pub ry: i16,
}

/// O que o controle mandou neste quadro.
#[derive(Default, Clone, Copy, Debug)]
pub struct PadInput {
    pub dx: f64,
    pub dy: f64,
    pub run: bool,
    /// Botões apertados agora (só no quadro em que desceram).
    pub action: bool,
    pub roll: bool,
    /// Segurando A (lá no alto, olhar longe).
    pub roll_held: bool,
    pub toggle: bool,
    /// Abrir o menu da pausa.
    pub menu: bool,
    /// Combate: X bate (ou atira mirando), B segura o escudo, gatilho
    /// esquerdo mira (o analógico direito aponta).
    pub attack: bool,
    /// Segurando o botão de bater (o arqueiro carrega a flecha).
    pub attack_held: bool,
    pub guard: bool,
    pub aim: bool,
    pub aim_dir: Option<(f64, f64)>,
}

/// Guarda os botões do quadro anterior (para pegar só o aperto).
#[derive(Default)]
pub struct PadMap {
    prev: u16,
}

impl PadMap {
    /// Lê o controle com os botões que o jogador escolheu (`c`). O
    /// analógico esquerdo sempre anda e o direito sempre mira.
    pub fn map(&mut self, raw: Option<RawPad>, c: &crate::controles::Controles) -> PadInput {
        use crate::controles::Acao;
        let Some(g) = raw else {
            self.prev = 0;
            return PadInput::default();
        };
        let stick = |v: i16| {
            let v = v as f64;
            if v.abs() < DEADZONE {
                0.0
            } else {
                (v - DEADZONE * v.signum()) / (32767.0 - DEADZONE)
            }
        };
        let mut dx = stick(g.lx).clamp(-1.0, 1.0);
        // No controle, para cima é positivo; no mapa, para baixo.
        let mut dy = (-stick(g.ly)).clamp(-1.0, 1.0);
        let b = crate::controles::bits(&g);
        let held = |a: Acao| c.botao(a, b);
        if held(Acao::Esquerda) {
            dx = -1.0;
        }
        if held(Acao::Direita) {
            dx = 1.0;
        }
        if held(Acao::Cima) {
            dy = -1.0;
        }
        if held(Acao::Baixo) {
            dy = 1.0;
        }
        let pressed = b & !self.prev;
        self.prev = b;
        let hit = |a: Acao| c.botao(a, pressed);
        let (ax, ay) = (
            stick(g.rx).clamp(-1.0, 1.0),
            (-stick(g.ry)).clamp(-1.0, 1.0),
        );
        PadInput {
            dx,
            dy,
            run: held(Acao::Correr),
            action: hit(Acao::Acao),
            roll: hit(Acao::Rolar),
            roll_held: held(Acao::Rolar),
            toggle: hit(Acao::Controlar),
            menu: hit(Acao::Menu),
            attack: hit(Acao::ArmaPrimaria),
            attack_held: held(Acao::ArmaPrimaria),
            guard: held(Acao::ArmaSecundaria),
            aim: held(Acao::Habilidade),
            aim_dir: (ax.hypot(ay) > 0.3).then_some((ax, ay)),
        }
    }
}

/// O controle nos menus (fixo, não muda com a troca de botões): direcional
/// ou analógico escolhem, A confirma, B volta. Só o aperto conta; segurar
/// uma direção repete devagar.
#[derive(Default)]
pub struct PadMenu {
    prev: u16,
    /// Direção segurada e quadros até repetir.
    hold: (u16, u32),
}

/// O que o controle fez no menu neste quadro.
#[derive(Default, Clone, Copy, Debug, PartialEq)]
pub struct PadNav {
    pub up: bool,
    pub down: bool,
    pub left: bool,
    pub right: bool,
    pub enter: bool,
    pub back: bool,
    /// Botões que desceram agora (para trocar o botão de uma ação).
    pub novo: u16,
    /// Nada apertado.
    pub solto: bool,
}

impl PadMenu {
    pub fn read(&mut self, raw: Option<RawPad>) -> PadNav {
        let Some(g) = raw else {
            self.prev = 0;
            return PadNav {
                solto: true,
                ..PadNav::default()
            };
        };
        let mut b = crate::controles::bits(&g);
        let solto = b == 0 && g.lx.unsigned_abs() < 16000 && g.ly.unsigned_abs() < 16000;
        // O analógico vira direcional nos menus.
        if g.lx < -16000 {
            b |= DPAD_LEFT;
        }
        if g.lx > 16000 {
            b |= DPAD_RIGHT;
        }
        if g.ly > 16000 {
            b |= DPAD_UP;
        }
        if g.ly < -16000 {
            b |= DPAD_DOWN;
        }
        let novo = crate::controles::bits(&g) & !self.prev;
        let mut pressed = b & !self.prev;
        self.prev = b;
        // Segurando a direção: repete depois de um tempinho.
        let dir = b & (DPAD_UP | DPAD_DOWN | DPAD_LEFT | DPAD_RIGHT);
        if dir != 0 && dir == self.hold.0 {
            self.hold.1 += 1;
            if self.hold.1 > 24 && self.hold.1 % 6 == 0 {
                pressed |= dir;
            }
        } else {
            self.hold = (dir, 0);
        }
        PadNav {
            up: pressed & DPAD_UP != 0,
            down: pressed & DPAD_DOWN != 0,
            left: pressed & DPAD_LEFT != 0,
            right: pressed & DPAD_RIGHT != 0,
            enter: pressed & BTN_A != 0,
            back: pressed & BTN_B != 0,
            novo,
            solto,
        }
    }
}
