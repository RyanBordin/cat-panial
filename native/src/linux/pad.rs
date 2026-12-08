// Controle de videogame no Linux: lê direto do kernel (/dev/input/event*,
// evdev), sem biblioteca. Sem controle ligado, procura de novo a cada 2 s.
// Os botões viram o formato do XInput (o mesmo do Windows).

use crate::pad::*;
use std::fs::File;
use std::io::Read;
use std::os::fd::AsRawFd;
use std::time::{Duration, Instant};

const EV_KEY: u16 = 0x01;
const EV_ABS: u16 = 0x03;
const BTN_SOUTH: u16 = 0x130;
const KEY_MAX: usize = 0x2ff;
const ABS_CNT: usize = 0x40;

#[derive(Clone, Copy, Default)]
struct Axis {
    min: i32,
    max: i32,
}

pub struct Pad {
    dev: Option<File>,
    next_scan: Instant,
    raw: RawPad,
    axes: [Axis; ABS_CNT],
    hat: (i32, i32),
}

impl Default for Pad {
    fn default() -> Pad {
        Pad {
            dev: None,
            next_scan: Instant::now(),
            raw: RawPad::default(),
            axes: [Axis::default(); ABS_CNT],
            hat: (0, 0),
        }
    }
}

/// _IOC(READ, 'E', nr, size)
fn ioc_read(nr: u32, size: usize) -> libc::c_ulong {
    ((2u32 << 30) | ((size as u32) << 16) | ((b'E' as u32) << 8) | nr) as libc::c_ulong
}

fn has_bit(bits: &[u8], i: usize) -> bool {
    bits.get(i / 8).map_or(false, |b| b >> (i % 8) & 1 == 1)
}

impl Pad {
    fn scan(&mut self) {
        let Ok(dir) = std::fs::read_dir("/dev/input") else {
            return;
        };
        for e in dir.flatten() {
            let name = e.file_name();
            if !name.to_string_lossy().starts_with("event") {
                continue;
            }
            let Ok(f) = std::fs::OpenOptions::new()
                .read(true)
                .custom_flags(libc::O_NONBLOCK)
                .open(e.path())
            else {
                continue;
            };
            let fd = f.as_raw_fd();
            let mut keys = [0u8; KEY_MAX / 8 + 1];
            let r = unsafe {
                libc::ioctl(
                    fd,
                    ioc_read(0x20 + EV_KEY as u32, keys.len()) as libc::Ioctl,
                    keys.as_mut_ptr(),
                )
            };
            if r < 0 || !has_bit(&keys, BTN_SOUTH as usize) {
                continue;
            }
            // Faixa de cada eixo (os controles não concordam entre si).
            for (i, ax) in self.axes.iter_mut().enumerate() {
                let mut info = [0i32; 6];
                let r = unsafe {
                    libc::ioctl(
                        fd,
                        ioc_read(0x40 + i as u32, 24) as libc::Ioctl,
                        info.as_mut_ptr(),
                    )
                };
                if r >= 0 {
                    *ax = Axis {
                        min: info[1],
                        max: info[2],
                    };
                }
            }
            // Quem fez o controle (EVIOCGID: barramento, fabricante, ...).
            let mut id = [0u16; 4];
            let r = unsafe { libc::ioctl(fd, ioc_read(0x02, 8) as libc::Ioctl, id.as_mut_ptr()) };
            set_layout(if r >= 0 && id[1] == VENDOR_SONY {
                Layout::PlayStation
            } else {
                Layout::Xbox
            });
            self.raw = RawPad::default();
            self.hat = (0, 0);
            self.dev = Some(f);
            return;
        }
    }

    /// De -32768 a 32767 (o centro da faixa vira 0).
    fn stick(&self, code: usize, v: i32) -> i16 {
        let a = self.axes[code];
        if a.max <= a.min {
            return 0;
        }
        let mid = (a.max + a.min) as f64 / 2.0;
        let half = (a.max - a.min) as f64 / 2.0;
        (((v as f64 - mid) / half) * 32767.0).clamp(-32768.0, 32767.0) as i16
    }

    fn trigger(&self, code: usize, v: i32) -> u8 {
        let a = self.axes[code];
        if a.max <= a.min {
            return 0;
        }
        (((v - a.min) as f64 / (a.max - a.min) as f64) * 255.0).clamp(0.0, 255.0) as u8
    }

    fn event(&mut self, ty: u16, code: u16, v: i32) {
        let set = |b: &mut u16, bit: u16, on: bool| {
            if on {
                *b |= bit
            } else {
                *b &= !bit
            }
        };
        let stick = |i: usize| self.stick(i, v);
        let (s0, s1, s3, s4) = (stick(0), stick(1), stick(3), stick(4));
        let trig = self.trigger(code as usize & (ABS_CNT - 1), v);
        let r = &mut self.raw;
        match (ty, code) {
            (EV_KEY, 0x130) => set(&mut r.buttons, BTN_A, v != 0),
            (EV_KEY, 0x131) => set(&mut r.buttons, BTN_B, v != 0),
            // xpad: X é BTN_X (0x133) e Y é BTN_Y (0x134).
            (EV_KEY, 0x133) => set(&mut r.buttons, BTN_X, v != 0),
            (EV_KEY, 0x134) => set(&mut r.buttons, BTN_Y, v != 0),
            (EV_KEY, 0x136) => set(&mut r.buttons, BTN_LB, v != 0),
            (EV_KEY, 0x137) => set(&mut r.buttons, BTN_RB, v != 0),
            (EV_KEY, 0x13b) => set(&mut r.buttons, START, v != 0),
            (EV_KEY, 0x220) => set(&mut r.buttons, DPAD_UP, v != 0),
            (EV_KEY, 0x221) => set(&mut r.buttons, DPAD_DOWN, v != 0),
            (EV_KEY, 0x222) => set(&mut r.buttons, DPAD_LEFT, v != 0),
            (EV_KEY, 0x223) => set(&mut r.buttons, DPAD_RIGHT, v != 0),
            (EV_ABS, 0x00) => r.lx = s0,
            // No evdev, para baixo é positivo; no XInput, para cima.
            (EV_ABS, 0x01) => r.ly = s1.saturating_neg(),
            (EV_ABS, 0x03) => r.rx = s3,
            (EV_ABS, 0x04) => r.ry = s4.saturating_neg(),
            (EV_ABS, 0x02) | (EV_ABS, 0x0a) => r.left_trigger = trig,
            (EV_ABS, 0x05) | (EV_ABS, 0x09) => r.right_trigger = trig,
            (EV_ABS, 0x10) => self.hat.0 = v.signum(),
            (EV_ABS, 0x11) => self.hat.1 = v.signum(),
            _ => {}
        }
    }

    pub fn read(&mut self) -> Option<RawPad> {
        if self.dev.is_none() {
            let now = Instant::now();
            if now < self.next_scan {
                return None;
            }
            self.next_scan = now + Duration::from_secs(2);
            self.scan();
        }
        let mut buf = [0u8; 24 * 64];
        loop {
            let dev = self.dev.as_mut()?;
            match dev.read(&mut buf) {
                Ok(0) => {
                    self.dev = None;
                    return None;
                }
                Ok(n) => {
                    for ev in buf[..n].chunks_exact(24) {
                        let ty = u16::from_ne_bytes([ev[16], ev[17]]);
                        let code = u16::from_ne_bytes([ev[18], ev[19]]);
                        let v = i32::from_ne_bytes([ev[20], ev[21], ev[22], ev[23]]);
                        self.event(ty, code, v);
                    }
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => break,
                Err(_) => {
                    // Desligou o controle.
                    self.dev = None;
                    return None;
                }
            }
        }
        let mut r = self.raw;
        // Direcional como eixo (a maioria dos controles no Linux).
        match self.hat.0 {
            -1 => r.buttons |= DPAD_LEFT,
            1 => r.buttons |= DPAD_RIGHT,
            _ => {}
        }
        match self.hat.1 {
            -1 => r.buttons |= DPAD_UP,
            1 => r.buttons |= DPAD_DOWN,
            _ => {}
        }
        Some(r)
    }
}

use std::os::unix::fs::OpenOptionsExt;
