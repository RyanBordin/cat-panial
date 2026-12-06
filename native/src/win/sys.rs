// O que o gato precisa saber do Windows: monitores, janelas abertas (de cima
// para baixo) e a janela em primeiro plano. Tudo em pixels físicos.

use crate::world::{Display, Rect, Win};
use std::mem::{size_of, zeroed};
use windows_sys::Win32::Foundation::{BOOL, HWND, LPARAM, RECT, TRUE};
use windows_sys::Win32::Graphics::Dwm::{
    DwmGetWindowAttribute, DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS,
};
use windows_sys::Win32::Graphics::Gdi::{
    EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITORINFOEXW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

const IGNORED_CLASSES: [&str; 6] = [
    "Progman",
    "WorkerW",
    "Shell_TrayWnd",
    "Shell_SecondaryTrayWnd",
    "NotifyIconOverflowWindow",
    "Windows.UI.Core.CoreWindow",
];

fn to_rect(r: &RECT) -> Rect {
    Rect {
        x: r.left as f64,
        y: r.top as f64,
        width: (r.right - r.left) as f64,
        height: (r.bottom - r.top) as f64,
    }
}

/// Id estável de um monitor: um hash do nome do dispositivo (\\.\DISPLAY1).
fn device_id(name: &[u16]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &c in name.iter().take_while(|&&c| c != 0) {
        h ^= c as u64;
        h = h.wrapping_mul(0x100_0000_01b3);
    }
    h >> 11 // cabe num número do JSON sem perder precisão
}

unsafe extern "system" fn monitor_cb(hm: HMONITOR, _: HDC, _: *mut RECT, data: LPARAM) -> BOOL {
    let out = &mut *(data as *mut Vec<Display>);
    let mut mi: MONITORINFOEXW = zeroed();
    mi.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
    if GetMonitorInfoW(hm, &mut mi as *mut _ as *mut _) != 0 {
        let d = Display {
            id: device_id(&mi.szDevice),
            bounds: to_rect(&mi.monitorInfo.rcMonitor),
            work: to_rect(&mi.monitorInfo.rcWork),
        };
        // O principal (que começa em 0,0) vai primeiro.
        if mi.monitorInfo.rcMonitor.left == 0 && mi.monitorInfo.rcMonitor.top == 0 {
            out.insert(0, d);
        } else {
            out.push(d);
        }
    }
    TRUE
}

pub fn displays() -> Vec<Display> {
    let mut out: Vec<Display> = Vec::new();
    unsafe {
        EnumDisplayMonitors(
            std::ptr::null_mut(),
            std::ptr::null(),
            Some(monitor_cb),
            &mut out as *mut _ as LPARAM,
        );
    }
    out
}

fn class_name(h: HWND) -> String {
    let mut buf = [0u16; 256];
    let n = unsafe { GetClassNameW(h, buf.as_mut_ptr(), buf.len() as i32) };
    String::from_utf16_lossy(&buf[..n.max(0) as usize])
}

fn rect_of(h: HWND) -> Option<Rect> {
    unsafe {
        let mut r: RECT = zeroed();
        if DwmGetWindowAttribute(
            h,
            DWMWA_EXTENDED_FRAME_BOUNDS as u32,
            &mut r as *mut _ as *mut _,
            size_of::<RECT>() as u32,
        ) != 0
            && GetWindowRect(h, &mut r) == 0
        {
            return None;
        }
        Some(to_rect(&r))
    }
}

fn is_cloaked(h: HWND) -> bool {
    let mut v: u32 = 0;
    unsafe {
        DwmGetWindowAttribute(h, DWMWA_CLOAKED as u32, &mut v as *mut _ as *mut _, 4) == 0 && v != 0
    }
}

/// Janelas abertas de outros programas, da que está na frente para a de trás,
/// e o processo de cada uma.
pub fn windows(own_pid: u32) -> Vec<(Win, u32)> {
    let mut out = Vec::new();
    unsafe {
        let mut h = GetTopWindow(std::ptr::null_mut());
        let mut guard = 0;
        while !h.is_null() && guard < 2000 {
            guard += 1;
            let next = GetWindow(h, GW_HWNDNEXT);
            if IsWindowVisible(h) != 0 && IsIconic(h) == 0 && !is_cloaked(h) {
                let ex = GetWindowLongPtrW(h, GWL_EXSTYLE) as u32;
                let mut pid = 0u32;
                GetWindowThreadProcessId(h, &mut pid);
                if pid != own_pid
                    && ex & WS_EX_TOOLWINDOW == 0
                    && ex & WS_EX_NOACTIVATE == 0
                    && GetWindowTextLengthW(h) > 0
                {
                    let cls = class_name(h);
                    if !IGNORED_CLASSES.contains(&cls.as_str()) {
                        if let Some(r) = rect_of(h) {
                            if r.width >= 120.0 && r.height >= 60.0 {
                                out.push((
                                    Win {
                                        key: h as usize as u64,
                                        rect: r,
                                    },
                                    pid,
                                ));
                            }
                        }
                    }
                }
            }
            h = next;
        }
    }
    out
}

/// A janela em primeiro plano (chave e retângulo), se for de verdade um
/// programa.
pub fn foreground(own_pid: u32) -> Option<(u64, Rect)> {
    unsafe {
        let fg = GetForegroundWindow();
        if fg.is_null() {
            return None;
        }
        let mut pid = 0u32;
        GetWindowThreadProcessId(fg, &mut pid);
        if pid == own_pid || IGNORED_CLASSES.contains(&class_name(fg).as_str()) {
            return None;
        }
        rect_of(fg).map(|r| (fg as usize as u64, r))
    }
}

/// Nome do programa (o .exe, em minúsculas) de um processo.
pub fn exe_name(pid: u32) -> Option<String> {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32,
        PROCESS_QUERY_LIMITED_INFORMATION,
    };
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if h.is_null() {
            return None;
        }
        let mut buf = [0u16; 520];
        let mut n = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, buf.as_mut_ptr(), &mut n) != 0;
        CloseHandle(h);
        if !ok {
            return None;
        }
        let path = String::from_utf16_lossy(&buf[..n as usize]);
        Some(path.rsplit('\\').next().unwrap_or(&path).to_lowercase())
    }
}
