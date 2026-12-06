// A bolinha de brincar: gravidade, pousa no topo das janelas e no chão, quica,
// rola e para. (x, y) é o ponto de baixo da bolinha.

use crate::brain::TUNING;
use crate::world::{Key, Kind, Surface, World};

pub const BALL: f64 = 5.0; // diâmetro em pixels do desenho

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum BallSt {
    Air,
    Roll,
    Held,
    /// Na boca do gato.
    Carried,
}

#[derive(Clone, Copy, Debug)]
pub struct BallHold {
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
    pub px: Option<f64>,
    pub py: f64,
}

#[derive(Clone, Debug)]
pub struct Ball {
    pub scale: f64,
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
    pub st: BallSt,
    pub key: Option<Key>,
    pub ox: f64,
    pub hold: Option<BallHold>,
    /// Caindo porque o gato soltou da boca (não acorda ninguém).
    pub gentle: bool,
}

impl Ball {
    pub fn new(x: f64, y: f64, scale: f64) -> Self {
        Ball {
            scale,
            x,
            y,
            vx: 0.0,
            vy: 0.0,
            st: BallSt::Air,
            key: None,
            ox: 0.0,
            hold: None,
            gentle: false,
        }
    }

    pub fn grab(&mut self) {
        self.gentle = false;
        self.hold = Some(BallHold {
            x: self.x,
            y: self.y,
            vx: 0.0,
            vy: 0.0,
            px: None,
            py: 0.0,
        });
        self.key = None;
        self.st = BallSt::Held;
    }

    pub fn release(&mut self) {
        let Some(h) = self.hold.take() else { return };
        let lim = TUNING.max_throw * 1.4;
        self.vx = h.vx.clamp(-lim, lim);
        self.vy = h.vy.clamp(-lim, lim);
        self.st = BallSt::Air;
    }

    pub fn step(&mut self, dt: f64, world: &World) {
        let s = self.scale;
        let g = TUNING.gravity * s;
        let bounds = world.bounds;

        if self.st == BallSt::Carried {
            return; // o gato leva
        }
        if let Some(h) = self.hold.as_mut() {
            if let Some(px) = h.px {
                h.vx = h.vx * 0.5 + ((h.x - px) / dt.max(1e-3)) * 0.5;
                h.vy = h.vy * 0.5 + ((h.y - h.py) / dt.max(1e-3)) * 0.5;
            }
            h.px = Some(h.x);
            h.py = h.y;
            self.x = h.x;
            self.y = h.y;
            return;
        }

        if self.st == BallSt::Air {
            let py = self.y;
            self.vy += g * dt;
            self.x += self.vx * dt;
            self.y += self.vy * dt;
            let r = (BALL / 2.0) * s;
            if self.x < bounds.x1 + r || self.x > bounds.x2 - r {
                self.x = self.x.clamp(bounds.x1 + r, bounds.x2 - r);
                self.vx = -self.vx * 0.5;
            }
            if self.y - BALL * s < bounds.top - 200.0 * s {
                self.vy = self.vy.max(0.0);
            }
            if self.vy > 0.0 {
                let mut land: Option<Surface> = None;
                for sf in &world.surfaces {
                    if self.x < sf.x1 || self.x > sf.x2 {
                        continue;
                    }
                    if sf.y < py - 0.5 || sf.y > self.y {
                        continue;
                    }
                    if land.map_or(true, |l| sf.y < l.y) {
                        land = Some(*sf);
                    }
                }
                if land.is_none() && self.y >= bounds.bottom {
                    land = Some(Surface::plain(
                        Key::Floor,
                        Kind::Ground,
                        bounds.x1,
                        bounds.x2,
                        bounds.bottom,
                    ));
                }
                if let Some(l) = land {
                    self.y = l.y;
                    if self.vy > 40.0 * s {
                        // Quica.
                        self.vy = -self.vy * 0.45;
                        self.vx *= 0.8;
                    } else {
                        self.vy = 0.0;
                        self.gentle = false;
                        self.st = BallSt::Roll;
                        self.key = Some(l.key);
                        self.ox = l.ox;
                    }
                }
            }
            return;
        }

        // Rolando ou parada em cima de alguma superfície.
        let mut cur: Option<Surface> = None;
        for sf in &world.surfaces {
            if Some(sf.key) != self.key {
                continue;
            }
            let shift = sf.ox - self.ox;
            let x = self.x + if shift.abs() < 400.0 { shift } else { 0.0 };
            if x < sf.x1 - 1.0 || x > sf.x2 + 1.0 {
                continue;
            }
            if cur.map_or(true, |c| (sf.y - self.y).abs() < (c.y - self.y).abs()) {
                cur = Some(*sf);
            }
        }
        if cur.is_none() && self.key == Some(Key::Floor) {
            cur = Some(Surface::plain(
                Key::Floor,
                Kind::Ground,
                bounds.x1,
                bounds.x2,
                bounds.bottom,
            ));
        }
        let Some(cur) = cur else {
            self.key = None;
            self.st = BallSt::Air;
            return;
        };
        if cur.ox != self.ox {
            let d = cur.ox - self.ox;
            if d.abs() < 400.0 {
                self.x += d;
            }
            self.ox = cur.ox;
        }
        self.y = cur.y;
        self.vx *= (-2.5 * dt).exp();
        if self.vx.abs() < 4.0 {
            self.vx = 0.0;
        }
        self.x += self.vx * dt;
        if self.x < cur.x1 || self.x > cur.x2 {
            // Rolou para fora da beirada: cai.
            self.key = None;
            self.st = BallSt::Air;
        }
    }
}
