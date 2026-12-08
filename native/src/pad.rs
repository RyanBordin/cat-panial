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
    pub fn map(&mut self, raw: Option<RawPad>) -> PadInput {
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
        let b = g.buttons;
        if b & DPAD_LEFT != 0 {
            dx = -1.0;
        }
        if b & DPAD_RIGHT != 0 {
            dx = 1.0;
        }
        if b & DPAD_UP != 0 {
            dy = -1.0;
        }
        if b & DPAD_DOWN != 0 {
            dy = 1.0;
        }
        let pressed = b & !self.prev;
        self.prev = b;
        let (ax, ay) = (
            stick(g.rx).clamp(-1.0, 1.0),
            (-stick(g.ry)).clamp(-1.0, 1.0),
        );
        PadInput {
            dx,
            dy,
            run: g.right_trigger > 60 || b & BTN_RB != 0,
            action: pressed & BTN_Y != 0,
            roll: pressed & BTN_A != 0,
            roll_held: b & BTN_A != 0,
            toggle: pressed & START != 0,
            attack: pressed & BTN_X != 0,
            attack_held: b & BTN_X != 0,
            guard: b & BTN_B != 0,
            // LT ou LB: a habilidade da classe (o laranja mira o arco).
            aim: g.left_trigger > 60 || b & BTN_LB != 0,
            aim_dir: (ax.hypot(ay) > 0.3).then_some((ax, ay)),
        }
    }
}
