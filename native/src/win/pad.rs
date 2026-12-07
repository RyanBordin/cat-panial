// Controle de videogame (XInput: Xbox e compatíveis). A DLL é carregada só
// quando precisa, e sem controle ligado ele só procura de novo a cada 2 s
// (perguntar por um controle desligado é lento).

use std::time::{Duration, Instant};
use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};

#[repr(C)]
#[derive(Default, Clone, Copy)]
struct Gamepad {
    buttons: u16,
    left_trigger: u8,
    right_trigger: u8,
    lx: i16,
    ly: i16,
    rx: i16,
    ry: i16,
}

#[repr(C)]
#[derive(Default, Clone, Copy)]
struct State {
    packet: u32,
    pad: Gamepad,
}

type GetState = unsafe extern "system" fn(u32, *mut State) -> u32;

const DPAD_UP: u16 = 0x0001;
const DPAD_DOWN: u16 = 0x0002;
const DPAD_LEFT: u16 = 0x0004;
const DPAD_RIGHT: u16 = 0x0008;
const START: u16 = 0x0010;
const BTN_A: u16 = 0x1000;
const BTN_B: u16 = 0x2000;
const BTN_X: u16 = 0x4000;
const BTN_Y: u16 = 0x8000;
const BTN_RB: u16 = 0x0200;
const BTN_LB: u16 = 0x0100;
const DEADZONE: f64 = 7849.0;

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

pub struct Pad {
    get: Option<GetState>,
    loaded: bool,
    slot: Option<u32>,
    next_scan: Instant,
    prev: u16,
}

impl Pad {
    pub fn new() -> Pad {
        Pad {
            get: None,
            loaded: false,
            slot: None,
            next_scan: Instant::now(),
            prev: 0,
        }
    }

    fn load(&mut self) {
        if self.loaded {
            return;
        }
        self.loaded = true;
        for dll in ["xinput1_4.dll", "xinput9_1_0.dll", "xinput1_3.dll"] {
            let name: Vec<u16> = dll.encode_utf16().chain(Some(0)).collect();
            unsafe {
                let h = LoadLibraryW(name.as_ptr());
                if h.is_null() {
                    continue;
                }
                if let Some(f) = GetProcAddress(h, b"XInputGetState\0".as_ptr()) {
                    self.get = Some(std::mem::transmute::<_, GetState>(f));
                    return;
                }
            }
        }
    }

    pub fn read(&mut self) -> PadInput {
        self.load();
        let Some(get) = self.get else {
            return PadInput::default();
        };
        let now = Instant::now();
        let mut st = State::default();
        let slot = match self.slot {
            Some(s) => s,
            None => {
                if now < self.next_scan {
                    return PadInput::default();
                }
                self.next_scan = now + Duration::from_secs(2);
                match (0..4).find(|&i| unsafe { get(i, &mut st) } == 0) {
                    Some(i) => i,
                    None => return PadInput::default(),
                }
            }
        };
        if unsafe { get(slot, &mut st) } != 0 {
            self.slot = None;
            self.prev = 0;
            return PadInput::default();
        }
        self.slot = Some(slot);
        let g = st.pad;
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
