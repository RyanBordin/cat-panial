// Controle de videogame (XInput: Xbox e compatíveis). A DLL é carregada só
// quando precisa, e sem controle ligado ele só procura de novo a cada 2 s
// (perguntar por um controle desligado é lento).

use std::time::{Duration, Instant};
use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};

use crate::pad::RawPad as Gamepad;
use crate::pad::{set_layout, Layout, VENDOR_SONY};
use windows_sys::Win32::UI::Input::{
    GetRawInputDeviceInfoW, GetRawInputDeviceList, RAWINPUTDEVICELIST, RIDI_DEVICEINFO,
    RID_DEVICE_INFO, RIM_TYPEHID,
};

/// Tem um controle de PlayStation ligado? O XInput só fala de controles de
/// Xbox (o de PlayStation chega a ele pelo Steam ou pelo DS4Windows), então
/// quem diz o fabricante é a lista de aparelhos do Raw Input.
fn tem_controle_sony() -> bool {
    let tam = std::mem::size_of::<RAWINPUTDEVICELIST>() as u32;
    let mut n = 0u32;
    unsafe {
        if GetRawInputDeviceList(std::ptr::null_mut(), &mut n, tam) != 0 || n == 0 {
            return false;
        }
        let mut lista: Vec<RAWINPUTDEVICELIST> = Vec::with_capacity(n as usize);
        let got = GetRawInputDeviceList(lista.as_mut_ptr(), &mut n, tam);
        if got == u32::MAX {
            return false;
        }
        lista.set_len(got as usize);
        lista.iter().any(|d| {
            if d.dwType != RIM_TYPEHID {
                return false;
            }
            let mut info: RID_DEVICE_INFO = std::mem::zeroed();
            info.cbSize = std::mem::size_of::<RID_DEVICE_INFO>() as u32;
            let mut sz = info.cbSize;
            let r = GetRawInputDeviceInfoW(
                d.hDevice,
                RIDI_DEVICEINFO,
                &mut info as *mut _ as *mut core::ffi::c_void,
                &mut sz,
            );
            if r == u32::MAX || r == 0 {
                return false;
            }
            let hid = info.Anonymous.hid;
            // Página 1 (Generic Desktop), uso 4 ou 5: joystick ou gamepad.
            hid.dwVendorId == VENDOR_SONY as u32
                && hid.usUsagePage == 1
                && (hid.usUsage == 4 || hid.usUsage == 5)
        })
    }
}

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
                let s = (0..4).find(|&i| unsafe { get(i, &mut st) } == 0)?;
                set_layout(if tem_controle_sony() {
                    Layout::PlayStation
                } else {
                    Layout::Xbox
                });
                s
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
