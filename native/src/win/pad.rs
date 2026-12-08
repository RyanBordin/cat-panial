// Controle de videogame (XInput: Xbox e compatíveis). A DLL é carregada só
// quando precisa, e sem controle ligado ele só procura de novo a cada 2 s
// (perguntar por um controle desligado é lento).

use std::time::{Duration, Instant};
use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};

use crate::pad::RawPad as Gamepad;

#[repr(C)]
#[derive(Default, Clone, Copy)]
struct State {
    packet: u32,
    pad: Gamepad,
}

type GetState = unsafe extern "system" fn(u32, *mut State) -> u32;

pub struct Pad {
    get: Option<GetState>,
    loaded: bool,
    slot: Option<u32>,
    next_scan: Instant,
}

impl Pad {
    pub fn new() -> Pad {
        Pad {
            get: None,
            loaded: false,
            slot: None,
            next_scan: Instant::now(),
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

    pub fn read(&mut self) -> Option<Gamepad> {
        self.load();
        let get = self.get?;
        let now = Instant::now();
        let mut st = State::default();
        let slot = match self.slot {
            Some(s) => s,
            None => {
                if now < self.next_scan {
                    return None;
                }
                self.next_scan = now + Duration::from_secs(2);
                (0..4).find(|&i| unsafe { get(i, &mut st) } == 0)?
            }
        };
        if unsafe { get(slot, &mut st) } != 0 {
            self.slot = None;
            return None;
        }
        self.slot = Some(slot);
        Some(st.pad)
    }
}
