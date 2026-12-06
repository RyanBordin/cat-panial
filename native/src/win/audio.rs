// Quem está tocando som agora: o Windows lista as "sessões de áudio" de cada
// programa (o mesmo que aparece no Mixer de Volume). Pegamos o pico de volume
// de cada sessão ativa e, se passar de um mínimo, anotamos o programa (nome
// do .exe). Só isso: nada do conteúdo do som.
//
// COM na mão (sem o crate `windows`, para o exe continuar pequeno): cada
// interface é um ponteiro para uma tabela de funções, e só chamamos as
// posições que usamos.

use std::ffi::c_void;
use std::ptr::null_mut;
use windows_sys::core::GUID;
use windows_sys::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CLSCTX_ALL, COINIT_APARTMENTTHREADED,
};

const CLSID_MM_DEVICE_ENUMERATOR: GUID = GUID::from_u128(0xBCDE0395_E52F_467C_8E3D_C4579291692E);
const IID_IMM_DEVICE_ENUMERATOR: GUID = GUID::from_u128(0xA95664D2_9614_4F35_A746_DE8DB63617E6);
const IID_IAUDIO_SESSION_MANAGER2: GUID = GUID::from_u128(0x77AA99A0_1BD6_484F_8BC7_2C654C9A9B6F);
const IID_IAUDIO_SESSION_CONTROL2: GUID = GUID::from_u128(0xBFB7FF88_7239_4FC9_8FA2_07C950BE9C6D);
const IID_IAUDIO_METER_INFORMATION: GUID = GUID::from_u128(0xC02216F6_8C67_4B5B_9D00_D008E73E0064);

/// Saída (eRender), papel multimídia (eMultimedia).
const E_RENDER: i32 = 0;
const E_MULTIMEDIA: i32 = 1;
const SESSION_ACTIVE: i32 = 1;
/// Pico mínimo para contar como "tocando" (silêncio de vídeo pausado é 0).
const MIN_PEAK: f32 = 0.005;

type Fn0 = unsafe extern "system" fn(*mut c_void) -> u32;
type QueryInterface = unsafe extern "system" fn(*mut c_void, *const GUID, *mut *mut c_void) -> i32;

/// Ponteiro para a função na posição `i` da tabela da interface.
unsafe fn slot(obj: *mut c_void, i: usize) -> *const c_void {
    let vtbl = *(obj as *const *const *const c_void);
    *vtbl.add(i)
}

unsafe fn release(obj: *mut c_void) {
    if !obj.is_null() {
        let f: Fn0 = std::mem::transmute(slot(obj, 2));
        f(obj);
    }
}

unsafe fn query(obj: *mut c_void, iid: &GUID) -> *mut c_void {
    let f: QueryInterface = std::mem::transmute(slot(obj, 0));
    let mut out = null_mut();
    if f(obj, iid, &mut out) < 0 {
        return null_mut();
    }
    out
}

/// Gerente de sessões do alto-falante padrão. Refeito de tempos em tempos,
/// para acompanhar quando o dono troca de fone para caixa de som.
pub struct Audio {
    manager: *mut c_void,
    made: std::time::Instant,
}

impl Audio {
    pub fn new() -> Audio {
        unsafe {
            CoInitializeEx(std::ptr::null(), COINIT_APARTMENTTHREADED as u32);
        }
        Audio {
            manager: null_mut(),
            made: std::time::Instant::now(),
        }
    }

    unsafe fn manager(&mut self) -> *mut c_void {
        if !self.manager.is_null() && self.made.elapsed().as_secs() < 30 {
            return self.manager;
        }
        release(self.manager);
        self.manager = null_mut();
        self.made = std::time::Instant::now();
        let mut en: *mut c_void = null_mut();
        if CoCreateInstance(
            &CLSID_MM_DEVICE_ENUMERATOR,
            null_mut(),
            CLSCTX_ALL,
            &IID_IMM_DEVICE_ENUMERATOR,
            &mut en,
        ) < 0
            || en.is_null()
        {
            return null_mut();
        }
        // IMMDeviceEnumerator::GetDefaultAudioEndpoint (posição 4).
        let get_default: unsafe extern "system" fn(*mut c_void, i32, i32, *mut *mut c_void) -> i32 =
            std::mem::transmute(slot(en, 4));
        let mut dev: *mut c_void = null_mut();
        let ok = get_default(en, E_RENDER, E_MULTIMEDIA, &mut dev) >= 0 && !dev.is_null();
        release(en);
        if !ok {
            return null_mut();
        }
        // IMMDevice::Activate (posição 3).
        let activate: unsafe extern "system" fn(
            *mut c_void,
            *const GUID,
            u32,
            *const c_void,
            *mut *mut c_void,
        ) -> i32 = std::mem::transmute(slot(dev, 3));
        let mut mgr: *mut c_void = null_mut();
        let ok = activate(
            dev,
            &IID_IAUDIO_SESSION_MANAGER2,
            CLSCTX_ALL,
            std::ptr::null(),
            &mut mgr,
        ) >= 0;
        release(dev);
        if ok {
            self.manager = mgr;
        }
        self.manager
    }

    /// Processos (ids) com som saindo agora.
    pub fn playing(&mut self, own_pid: u32) -> Vec<u32> {
        let mut out = Vec::new();
        unsafe {
            let mgr = self.manager();
            if mgr.is_null() {
                return out;
            }
            // IAudioSessionManager2::GetSessionEnumerator (posição 5).
            let get_enum: unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> i32 =
                std::mem::transmute(slot(mgr, 5));
            let mut en: *mut c_void = null_mut();
            if get_enum(mgr, &mut en) < 0 || en.is_null() {
                // O aparelho pode ter sumido: refaz na próxima.
                release(self.manager);
                self.manager = null_mut();
                return out;
            }
            // IAudioSessionEnumerator::GetCount (3) e GetSession (4).
            let count: unsafe extern "system" fn(*mut c_void, *mut i32) -> i32 =
                std::mem::transmute(slot(en, 3));
            let get: unsafe extern "system" fn(*mut c_void, i32, *mut *mut c_void) -> i32 =
                std::mem::transmute(slot(en, 4));
            let mut n = 0;
            count(en, &mut n);
            for i in 0..n.min(256) {
                let mut ctl: *mut c_void = null_mut();
                if get(en, i, &mut ctl) < 0 || ctl.is_null() {
                    continue;
                }
                // IAudioSessionControl::GetState (posição 3).
                let state: unsafe extern "system" fn(*mut c_void, *mut i32) -> i32 =
                    std::mem::transmute(slot(ctl, 3));
                let mut st = 0;
                if state(ctl, &mut st) >= 0 && st == SESSION_ACTIVE {
                    let c2 = query(ctl, &IID_IAUDIO_SESSION_CONTROL2);
                    let meter = query(ctl, &IID_IAUDIO_METER_INFORMATION);
                    if !c2.is_null() && !meter.is_null() {
                        // IAudioSessionControl2::GetProcessId (14) e
                        // IsSystemSoundsSession (15, devolve 0 se for).
                        let pid_of: unsafe extern "system" fn(*mut c_void, *mut u32) -> i32 =
                            std::mem::transmute(slot(c2, 14));
                        let system: unsafe extern "system" fn(*mut c_void) -> i32 =
                            std::mem::transmute(slot(c2, 15));
                        // IAudioMeterInformation::GetPeakValue (3).
                        let peak_of: unsafe extern "system" fn(*mut c_void, *mut f32) -> i32 =
                            std::mem::transmute(slot(meter, 3));
                        let mut pid = 0u32;
                        let mut peak = 0f32;
                        if system(c2) != 0
                            && pid_of(c2, &mut pid) >= 0
                            && pid != 0
                            && pid != own_pid
                            && peak_of(meter, &mut peak) >= 0
                            && peak > MIN_PEAK
                        {
                            out.push(pid);
                        }
                    }
                    release(c2);
                    release(meter);
                }
                release(ctl);
            }
            release(en);
        }
        out
    }
}

impl Drop for Audio {
    fn drop(&mut self) {
        unsafe { release(self.manager) };
    }
}
