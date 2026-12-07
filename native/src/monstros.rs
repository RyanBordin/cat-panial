//! Os monstros da floresta. Os desenhos vêm do pacote comprado
//! (pixelartpack/Monsters: 8 direções de cada um, sem passos, então o
//! andar é um balancinho); sem o pacote, um desenho nosso simples. Nascem
//! nos pontos `m_<tipo>` do mapa e voltam a nascer quando o gato entra de
//! novo.
//!
//! - Gosma: pula atrás do gato quando ele chega perto.
//! - Goblin, esqueleto e zumbi: andam atrás do gato e dão um botezinho
//!   quando chegam perto (o goblin é rápido, o zumbi lento e duro).
//! - Ogro: dorme até o gato chegar perto; treme e investe em linha reta, e
//!   se bater em árvore ou pedra fica tonto (a hora de bater nele).
//! - Encapuzado: fica de longe, some e aparece do lado do gato, e investe.
//!
//! Cada um tira um tanto de vida (em meias setas): a gosma meia, o ogro duas.

use crate::casa::Room;
use crate::rng::{chance, rnd, rnd_range};
use std::f64::consts::PI;
use std::sync::OnceLock;

pub struct MobSprite {
    pub name: &'static str,
    /// Direção: 0 leste, 1 sudeste, 2 sul... (sentido horário, y para baixo).
    pub dir: u8,
    pub w: i32,
    pub h: i32,
    pub start: usize,
    pub len: usize,
}

include!(concat!(env!("OUT_DIR"), "/monstros.rs"));

/// Pixels (0 = vazio) de cada desenho do pacote, abertos uma vez só.
fn sprite_pixels() -> &'static Vec<Vec<u32>> {
    static PX: OnceLock<Vec<Vec<u32>>> = OnceLock::new();
    PX.get_or_init(|| {
        let pal: Vec<u32> = MOB_PAL
            .chunks_exact(3)
            .map(|c| (c[0] as u32) << 16 | (c[1] as u32) << 8 | c[2] as u32)
            .collect();
        MOB_SPRITES
            .iter()
            .map(|s| {
                crate::casa::unpack(
                    &MOB_PX[s.start..s.start + s.len],
                    &pal,
                    (s.w * s.h) as usize,
                )
            })
            .collect()
    })
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Gosma,
    Goblin,
    Esqueleto,
    Zumbi,
    Ogro,
    Encapuzado,
}

/// Como cada um se comporta.
struct Stats {
    hp: i32,
    /// Quanto tira do gato, em meias setas.
    damage: u8,
    /// Velocidade andando atrás do gato.
    speed: f64,
    /// Distância em que prepara o bote, quanto treme antes, e o bote
    /// (velocidade e duração).
    reach: f64,
    windup: f64,
    dash: f64,
    dash_time: f64,
    aggro: f64,
    /// Pesado: quase não é empurrado pelos golpes.
    heavy: bool,
}

impl Kind {
    pub fn from_point(name: &str) -> Option<Kind> {
        Some(match name.strip_prefix("m_")? {
            "gosma" => Kind::Gosma,
            "goblin" => Kind::Goblin,
            "esqueleto" => Kind::Esqueleto,
            "zumbi" => Kind::Zumbi,
            "ogro" => Kind::Ogro,
            "encapuzado" => Kind::Encapuzado,
            _ => return None,
        })
    }

    /// O nome no pacote de monstros.
    fn sprite(self) -> &'static str {
        match self {
            Kind::Gosma => "slime",
            Kind::Goblin => "goblin",
            Kind::Esqueleto => "skeleton",
            Kind::Zumbi => "zombie",
            Kind::Ogro => "ogre",
            Kind::Encapuzado => "monster",
        }
    }

    fn stats(self) -> Stats {
        let s = |hp, damage, speed, reach, windup, dash, dash_time, aggro, heavy| Stats {
            hp,
            damage,
            speed,
            reach,
            windup,
            dash,
            dash_time,
            aggro,
            heavy,
        };
        match self {
            //                   vida dano vel  alcance tremor bote  tempo percebe pesado
            Kind::Gosma => s(2, 1, 80.0, 0.0, 0.0, 0.0, 0.0, 110.0, false),
            Kind::Goblin => s(2, 2, 70.0, 40.0, 0.28, 170.0, 0.2, 150.0, false),
            Kind::Esqueleto => s(3, 2, 46.0, 34.0, 0.4, 150.0, 0.22, 130.0, false),
            Kind::Zumbi => s(4, 2, 24.0, 26.0, 0.55, 110.0, 0.28, 200.0, true),
            Kind::Ogro => s(7, 4, 30.0, 110.0, 0.8, 215.0, 0.6, 90.0, true),
            Kind::Encapuzado => s(2, 2, 40.0, 80.0, 0.42, 240.0, 0.3, 150.0, false),
        }
    }

    /// O desenho do pacote nesta direção (índice em MOB_SPRITES).
    fn sprite_index(self, dir: u8) -> Option<usize> {
        let n = self.sprite();
        MOB_SPRITES.iter().position(|s| s.name == n && s.dir == dir)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum State {
    /// À toa perto de casa (andando devagar, parado, ou dormindo: o ogro).
    Idle,
    /// Gosma no meio do pulo.
    Hop,
    /// Indo atrás do gato (ou rodeando: o goblin; ficando de longe: o
    /// encapuzado).
    Chase,
    /// Tremendo antes do bote (o aviso para o jogador).
    Windup,
    Dash,
    /// Depois do bote: o goblin recua, o esqueleto chacoalha parado, o ogro
    /// que bateu fica tonto.
    Recover,
    /// Encapuzado sumido (vai aparecer do lado do gato).
    Vanish,
    /// Empurrado por um golpe.
    Knock,
    /// Goblin machucado fugindo.
    Flee,
    /// Sumindo (fumacinha).
    Dying,
}

#[derive(Clone, Debug)]
pub struct Mob {
    pub kind: Kind,
    /// Posição no chão (pés) e altura (pulo).
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub vx: f64,
    pub vy: f64,
    /// Vida em pontos (um golpe da espada tira 3).
    pub hp: f64,
    /// Preso (armadilha, choque): parado, sem atacar (segundos).
    pub stun: f64,
    pub home: (f64, f64),
    pub state: State,
    /// Tempo que falta no estado e quanto ele dura.
    pub t: f64,
    pub dur: f64,
    /// Piscando branco depois de apanhar, e sem apanhar de novo.
    pub flash: f64,
    pub inv: f64,
    /// Para onde olha (tamanho 1).
    pub look: (f64, f64),
    pub clock: f64,
    /// Para onde vai à toa, e o lado em que o goblin rodeia.
    wander: Option<(f64, f64)>,
    side: f64,
    /// Ogro: acordou.
    awake: bool,
    /// O bote acertou (para não acertar duas vezes no mesmo).
    pub struck: bool,
    /// Bateu de frente em algo no bote (o ogro fica tonto).
    bumped: bool,
    /// O último golpe de espada que pegou nele (um por golpe).
    pub last_swing: u32,
}

/// Longe de casa assim, desiste e volta.
const LEASH: f64 = 300.0;
/// A vida da tabela é em golpes de espada; cada golpe vale 3 pontos.
pub const HP_POR_GOLPE: f64 = 3.0;
const HOP_TIME: f64 = 0.42;

impl Mob {
    pub fn new(kind: Kind, x: f64, y: f64) -> Mob {
        Mob {
            kind,
            x,
            y,
            z: 0.0,
            vx: 0.0,
            vy: 0.0,
            hp: kind.stats().hp as f64 * HP_POR_GOLPE,
            stun: 0.0,
            home: (x, y),
            state: State::Idle,
            t: rnd_range(0.2, 1.5),
            dur: 1.0,
            flash: 0.0,
            inv: 0.0,
            look: (0.0, 1.0),
            clock: rnd() * 10.0,
            wander: None,
            side: if chance(0.5) { 1.0 } else { -1.0 },
            awake: kind != Kind::Ogro,
            struck: false,
            bumped: false,
            last_swing: 0,
        }
    }

    /// Quanto tira do gato (meias setas).
    pub fn damage(&self) -> u8 {
        self.kind.stats().damage
    }

    /// Pesado (o ogro): quase não é empurrado.
    pub fn heavy(&self) -> bool {
        self.kind.stats().heavy
    }

    pub fn alive(&self) -> bool {
        self.state != State::Dying
    }

    pub fn gone(&self) -> bool {
        self.state == State::Dying && self.t <= 0.0
    }

    fn set(&mut self, s: State, t: f64) {
        self.state = s;
        self.t = t;
        self.dur = t.max(1e-6);
    }

    /// Parte do estado que já passou (0 a 1).
    pub fn phase(&self) -> f64 {
        (1.0 - self.t / self.dur).clamp(0.0, 1.0)
    }

    fn face_to(&mut self, dx: f64, dy: f64) {
        let d = dx.hypot(dy);
        if d > 0.5 {
            self.look = (dx / d, dy / d);
        }
    }

    /// Anda sem entrar em parede, árvore ou móvel; escorrega na quina.
    /// Devolve se bateu.
    fn travel(&mut self, room: &Room, dx: f64, dy: f64) -> bool {
        let mut hit = false;
        let nx = self.x + dx;
        if room.open_at(nx.round() as i32, self.y.round() as i32) {
            self.x = nx;
        } else {
            hit = dx.abs() > 0.01;
        }
        let ny = self.y + dy;
        if room.open_at(self.x.round() as i32, ny.round() as i32) {
            self.y = ny;
        } else {
            hit |= dy.abs() > 0.01;
        }
        hit
    }

    /// Anda na direção de (tx, ty) com a velocidade dada.
    fn walk_to(&mut self, room: &Room, tx: f64, ty: f64, speed: f64, dt: f64) -> bool {
        let (dx, dy) = (tx - self.x, ty - self.y);
        let d = dx.hypot(dy);
        if d < 1.0 {
            self.vx = 0.0;
            self.vy = 0.0;
            return false;
        }
        let s = speed.min(d / dt.max(1e-6));
        self.vx = dx / d * s;
        self.vy = dy / d * s;
        self.face_to(dx, dy);
        let (mx, my) = (self.vx * dt, self.vy * dt);
        self.travel(room, mx, my)
    }

    /// Está andando (para o balancinho dos passos)?
    pub fn moving(&self) -> bool {
        self.vx.hypot(self.vy) > 4.0
    }

    /// Um passo. `cat`: onde está o gato (no chão), se ele está sendo
    /// jogado (senão os monstros ficam à toa).
    pub fn step(&mut self, room: &Room, cat: Option<(f64, f64)>, dt: f64) {
        self.clock += dt;
        self.t -= dt;
        self.flash = (self.flash - dt).max(0.0);
        self.inv = (self.inv - dt).max(0.0);
        if self.stun > 0.0 && self.alive() {
            // Preso: fica parado no lugar até soltar.
            self.stun = (self.stun - dt).max(0.0);
            self.vx = 0.0;
            self.vy = 0.0;
            self.z = 0.0;
            if self.stun <= 0.0 {
                self.set(State::Chase, 0.3);
            }
            return;
        }
        let st = self.kind.stats();
        // Percebe o gato perto; depois de perceber, só desiste se ele for
        // longe de casa demais.
        let target = cat.filter(|&(cx, cy)| {
            let d = (cx - self.x).hypot(cy - self.y);
            let from_home = (cx - self.home.0).hypot(cy - self.home.1);
            if self.state == State::Idle {
                d < st.aggro
            } else {
                from_home < LEASH || d < st.aggro
            }
        });
        match self.state {
            State::Dying => {
                self.z = (self.z - 40.0 * dt).max(0.0);
            }
            State::Knock => {
                let k = (-10.0 * dt).exp();
                self.vx *= k;
                self.vy *= k;
                let (dx, dy) = (self.vx * dt, self.vy * dt);
                self.travel(room, dx, dy);
                self.z = (self.z - 60.0 * dt).max(0.0);
                if self.t <= 0.0 {
                    self.vx = 0.0;
                    self.vy = 0.0;
                    // Goblin com pouca vida foge um pouco.
                    if self.kind == Kind::Goblin && self.hp <= HP_POR_GOLPE && chance(0.7) {
                        self.set(State::Flee, rnd_range(1.2, 2.0));
                    } else {
                        self.set(State::Chase, rnd_range(0.3, 0.8));
                    }
                }
            }
            _ => {
                if self.kind == Kind::Gosma {
                    self.step_gosma(room, target, dt);
                } else {
                    self.step_walker(room, target, &st, dt);
                }
            }
        }
    }

    /// À toa: anda devagar até um ponto perto de casa, para um pouco, e
    /// escolhe outro.
    fn idle_walk(&mut self, room: &Room, speed: f64, dt: f64) {
        if self.t > 0.0 && self.wander.is_none() {
            self.vx = 0.0;
            self.vy = 0.0;
            return;
        }
        let (hx, hy) = self.home;
        let (tx, ty) = *self.wander.get_or_insert_with(|| {
            let a = rnd() * PI * 2.0;
            let r = rnd_range(10.0, 46.0);
            (hx + a.cos() * r, hy + a.sin() * r * 0.7)
        });
        let blocked = self.walk_to(room, tx, ty, speed, dt);
        if blocked || (tx - self.x).hypot(ty - self.y) < 2.0 {
            self.wander = None;
            self.vx = 0.0;
            self.vy = 0.0;
            self.t = rnd_range(0.8, 2.6);
        }
    }

    fn step_gosma(&mut self, room: &Room, cat: Option<(f64, f64)>, dt: f64) {
        match self.state {
            State::Hop => {
                let (dx, dy) = (self.vx * dt, self.vy * dt);
                self.travel(room, dx, dy);
                self.z = (self.phase() * PI).sin() * 9.0;
                if self.t <= 0.0 {
                    self.z = 0.0;
                    self.vx = 0.0;
                    self.vy = 0.0;
                    // Perto do gato pula mais seguido; às vezes cansa.
                    let wait = match cat {
                        Some(_) if chance(0.15) => rnd_range(0.9, 1.4),
                        Some(_) => rnd_range(0.2, 0.5),
                        None => rnd_range(0.9, 2.2),
                    };
                    let s = if cat.is_some() {
                        State::Chase
                    } else {
                        State::Idle
                    };
                    self.set(s, wait);
                }
            }
            _ => {
                self.vx = 0.0;
                self.vy = 0.0;
                if self.t > 0.0 {
                    return;
                }
                // Pula para o gato (meio torto, gosma não mira bem), ou à
                // toa perto de casa.
                let (tx, ty, speed): (f64, f64, f64) = match cat {
                    Some((cx, cy)) => {
                        (cx + rnd_range(-14.0, 14.0), cy + rnd_range(-8.0, 8.0), 82.0)
                    }
                    None => {
                        let (hx, hy) = self.home;
                        let a = rnd() * PI * 2.0;
                        (hx + a.cos() * 30.0, hy + a.sin() * 22.0, 34.0)
                    }
                };
                let (dx, dy) = (tx - self.x, ty - self.y);
                let d = dx.hypot(dy).max(1e-6);
                let s = speed.min(d / HOP_TIME);
                self.vx = dx / d * s;
                self.vy = dy / d * s;
                self.face_to(dx, dy);
                self.set(State::Hop, HOP_TIME);
            }
        }
    }

    fn step_walker(&mut self, room: &Room, cat: Option<(f64, f64)>, st: &Stats, dt: f64) {
        match self.state {
            State::Idle => {
                if self.kind == Kind::Ogro && !self.awake {
                    // Dorme até o gato chegar bem perto (ou bater nele).
                    self.vx = 0.0;
                    self.vy = 0.0;
                    if let Some((cx, cy)) = cat {
                        if (cx - self.x).hypot(cy - self.y) < 60.0 {
                            self.awake = true;
                            self.face_to(cx - self.x, cy - self.y);
                            self.set(State::Recover, 0.8);
                        }
                    }
                    return;
                }
                let slow = match self.kind {
                    Kind::Zumbi => 12.0,
                    Kind::Esqueleto => 22.0,
                    _ => 26.0,
                };
                self.idle_walk(room, slow, dt);
                if cat.is_some() {
                    self.wander = None;
                    self.set(State::Chase, rnd_range(0.4, 1.0));
                }
            }
            State::Chase => {
                let Some((cx, cy)) = cat else {
                    // Perdeu o gato: volta para casa.
                    let (hx, hy) = self.home;
                    self.walk_to(room, hx, hy, st.speed * 0.6, dt);
                    if (hx - self.x).hypot(hy - self.y) < 6.0 || self.t < -6.0 {
                        self.set(State::Idle, rnd_range(1.0, 2.0));
                    }
                    return;
                };
                let (dx, dy) = (cx - self.x, cy - self.y);
                let d = dx.hypot(dy);
                match self.kind {
                    Kind::Goblin => {
                        // Rodeia o gato de perto e entra para o bote.
                        let a = dy.atan2(dx) + PI + self.side * 0.9;
                        let r = 46.0;
                        let (tx, ty) = (cx + a.cos() * r, cy + a.sin() * r * 0.75);
                        if self.walk_to(room, tx, ty, st.speed, dt) {
                            self.side = -self.side;
                        }
                        self.face_to(dx, dy);
                        if self.t <= 0.0 && d < st.reach + 20.0 {
                            self.vx = 0.0;
                            self.vy = 0.0;
                            self.set(State::Windup, st.windup);
                        }
                    }
                    Kind::Encapuzado => {
                        // Fica de longe; às vezes some e aparece do lado.
                        let want = 78.0;
                        let (tx, ty) = (cx - dx / d.max(1.0) * want, cy - dy / d.max(1.0) * want);
                        self.walk_to(room, tx, ty, st.speed, dt);
                        self.face_to(dx, dy);
                        if self.t <= 0.0 {
                            if chance(0.5) {
                                self.vx = 0.0;
                                self.vy = 0.0;
                                self.set(State::Vanish, 0.5);
                            } else {
                                self.vx = 0.0;
                                self.vy = 0.0;
                                self.set(State::Windup, st.windup);
                            }
                        }
                    }
                    _ => {
                        // Esqueleto, zumbi e ogro: vão reto (o zumbi meio
                        // cambaleando).
                        let wob = if self.kind == Kind::Zumbi {
                            (self.clock * 2.3).sin() * 10.0
                        } else {
                            0.0
                        };
                        self.walk_to(room, cx + wob, cy, st.speed, dt);
                        if d < st.reach && self.t <= 0.0 {
                            self.vx = 0.0;
                            self.vy = 0.0;
                            self.face_to(dx, dy);
                            self.set(State::Windup, st.windup);
                        }
                    }
                }
            }
            State::Windup => {
                self.vx = 0.0;
                self.vy = 0.0;
                if let Some((cx, cy)) = cat {
                    // Mira até a metade do tremor; depois não muda mais.
                    if self.phase() < 0.5 {
                        self.face_to(cx - self.x, cy - self.y);
                    }
                }
                if self.t <= 0.0 {
                    self.vx = self.look.0 * st.dash;
                    self.vy = self.look.1 * st.dash;
                    self.struck = false;
                    self.bumped = false;
                    self.set(State::Dash, st.dash_time);
                }
            }
            State::Dash => {
                let (dx, dy) = (self.vx * dt, self.vy * dt);
                if self.travel(room, dx, dy) {
                    self.bumped = true;
                    self.t = 0.0;
                }
                if self.t <= 0.0 {
                    self.vx = 0.0;
                    self.vy = 0.0;
                    let rest = match self.kind {
                        Kind::Ogro if self.bumped => 1.6, // tonto
                        Kind::Ogro => 0.7,
                        Kind::Esqueleto => 0.6, // chacoalhando
                        Kind::Goblin => 0.45,
                        Kind::Zumbi => 0.8,
                        _ => 0.4,
                    };
                    self.set(State::Recover, rest);
                }
            }
            State::Recover => {
                if self.kind == Kind::Goblin {
                    // Recua depois do bote.
                    if let Some((cx, cy)) = cat {
                        let (dx, dy) = (self.x - cx, self.y - cy);
                        let d = dx.hypot(dy).max(1.0);
                        let (tx, ty) = (self.x + dx / d * 30.0, self.y + dy / d * 30.0);
                        self.walk_to(room, tx, ty, st.speed * 0.8, dt);
                        self.face_to(-dx, -dy);
                    }
                } else {
                    self.vx = 0.0;
                    self.vy = 0.0;
                }
                if self.t <= 0.0 {
                    self.side = if chance(0.5) { 1.0 } else { -1.0 };
                    self.set(State::Chase, rnd_range(0.5, 1.4));
                }
            }
            State::Vanish => {
                if self.t <= 0.0 {
                    // Aparece de lado do gato, a uma distância de bote.
                    if let Some((cx, cy)) = cat {
                        for _ in 0..12 {
                            let a = rnd() * PI * 2.0;
                            let (nx, ny) = (cx + a.cos() * 58.0, cy + a.sin() * 40.0);
                            if room.open_at(nx.round() as i32, ny.round() as i32) {
                                self.x = nx;
                                self.y = ny;
                                break;
                            }
                        }
                        self.face_to(cx - self.x, cy - self.y);
                    }
                    self.inv = 0.0;
                    self.set(State::Windup, st.windup);
                }
            }
            State::Flee => {
                if let Some((cx, cy)) = cat {
                    let (dx, dy) = (self.x - cx, self.y - cy);
                    let d = dx.hypot(dy).max(1.0);
                    let (tx, ty) = (self.x + dx / d * 40.0, self.y + dy / d * 40.0);
                    self.walk_to(room, tx, ty, st.speed * 1.1, dt);
                }
                if self.t <= 0.0 {
                    self.set(State::Chase, rnd_range(0.8, 1.5));
                }
            }
            _ => self.set(State::Idle, 0.5),
        }
    }

    /// Meio tamanho do desenho (largura/2, altura), para golpes e contato.
    fn size(&self) -> (f64, f64) {
        match self.sprite_now() {
            Some(i) => {
                let s = &MOB_SPRITES[i];
                (s.w as f64 / 2.0 - 4.0, s.h as f64 - 4.0)
            }
            None => (8.0, 12.0),
        }
    }

    /// O corpo, para golpes (x0, y0, x1, y1 no mapa).
    pub fn body(&self) -> (f64, f64, f64, f64) {
        let (hw, h) = self.size();
        let top = self.y - self.z;
        (self.x - hw, top - h, self.x + hw, top)
    }

    /// Encosta no gato (pés em cx, cy)? Machuca. No bote acerta mais
    /// longe (vai com tudo); fora dele, só encostando.
    pub fn touches(&self, cx: f64, cy: f64) -> bool {
        if self.stun > 0.0
            || !self.alive()
            || matches!(self.state, State::Knock | State::Vanish | State::Dying)
        {
            return false;
        }
        if self.kind == Kind::Ogro && !self.awake {
            return false;
        }
        if self.kind == Kind::Gosma && self.z > 6.0 {
            return false;
        }
        let (hw, _) = self.size();
        let reach = if self.state == State::Dash { 6.0 } else { 0.0 };
        (cx - self.x).abs() < hw.min(12.0) + 5.0 + reach && (cy - self.y).abs() < 8.0 + reach
    }

    /// Apanhou de (fx, fy): perde vida, pisca e é empurrado para longe.
    /// Devolve se acertou (não estava piscando).
    pub fn hit(&mut self, fx: f64, fy: f64, push: f64) -> bool {
        self.hit_for(fx, fy, push, HP_POR_GOLPE)
    }

    /// Apanhou com `dano` pontos.
    pub fn hit_for(&mut self, fx: f64, fy: f64, push: f64, dano: f64) -> bool {
        if !self.alive() || self.inv > 0.0 || self.state == State::Vanish {
            return false;
        }
        self.hp -= dano;
        self.flash = 0.14;
        self.inv = 0.28;
        self.awake = true;
        let st = self.kind.stats();
        let push = if st.heavy { push * 0.3 } else { push };
        let (dx, dy) = (self.x - fx, self.y - fy);
        let d = dx.hypot(dy).max(1e-6);
        self.vx = dx / d * push;
        self.vy = dy / d * push;
        if self.hp <= 1e-9 {
            self.set(State::Dying, 0.4);
        } else if st.heavy && matches!(self.state, State::Windup | State::Dash) {
            // O pesado não para o bote por um golpe.
        } else {
            self.set(State::Knock, 0.24);
        }
        true
    }

    /// Prende no lugar por `t` segundos (armadilha, choque).
    pub fn prender(&mut self, t: f64) {
        if self.alive() {
            self.stun = self.stun.max(t);
            self.flash = self.flash.max(0.1);
        }
    }

    /// Provocado (o pãozinho do creme): acorda e vem atrás do gato.
    pub fn provocar(&mut self) {
        if self.alive() && self.stun <= 0.0 {
            self.awake = true;
            if self.state == State::Idle {
                self.set(State::Chase, 0.5);
            }
        }
    }

    /// Bateu no escudo (ou acabou de acertar o gato): volta empurrado.
    pub fn bounce(&mut self, fx: f64, fy: f64) {
        if !self.alive() {
            return;
        }
        let (dx, dy) = (self.x - fx, self.y - fy);
        let d = dx.hypot(dy).max(1e-6);
        let k = if self.kind.stats().heavy { 60.0 } else { 150.0 };
        self.vx = dx / d * k;
        self.vy = dy / d * k;
        self.inv = 0.15;
        self.set(State::Knock, 0.22);
    }

    /// Direção do desenho: 0 leste, 1 sudeste, 2 sul... (8 direções).
    fn dir8(&self) -> u8 {
        let a = self.look.1.atan2(self.look.0);
        (((a / (PI / 4.0)).round() as i32).rem_euclid(8)) as u8
    }

    fn sprite_now(&self) -> Option<usize> {
        self.kind.sprite_index(self.dir8())
    }

    /// Pixels do desenho, relativos aos pés: (x, y, cor, opacidade).
    pub fn pixels(&self) -> Vec<(i32, i32, u32, f64)> {
        let mut out = Vec::new();
        let (hw, _) = self.size();
        // Sombra no chão.
        let sw = (hw * 0.8).round().max(5.0) as i32;
        for dx in -sw..=sw {
            let edge = dx.abs() >= sw - 1;
            for dy in -1..=0 {
                if edge && dy == -1 {
                    continue;
                }
                out.push((dx, dy, 0x1c2a1e, 0.3));
            }
        }
        if self.state == State::Dying {
            // Fumacinha saindo do meio.
            let p = self.phase();
            let r = 2.0 + p * 12.0;
            let a = 0.85 * (1.0 - p);
            for k in 0..7 {
                let ang = k as f64 * PI * 2.0 / 7.0 + 0.4;
                let (cx, cy) = (ang.cos() * r, -10.0 - self.z + ang.sin() * r * 0.7);
                for (ox, oy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    out.push((cx.round() as i32 + ox, cy.round() as i32 + oy, 0xe8ecef, a));
                }
            }
            return out;
        }
        // Encapuzado sumindo e aparecendo: vai ficando transparente.
        let alpha = match self.state {
            State::Vanish => (1.0 - self.phase()).max(0.0),
            _ => 1.0,
        };
        if alpha <= 0.02 {
            return out;
        }
        // Tremendo antes do bote; balancinho andando; ogro dormindo respira.
        let shake = if self.state == State::Windup {
            if (self.clock * 30.0) as i64 % 2 == 0 {
                1
            } else {
                -1
            }
        } else {
            0
        };
        let bob = if self.moving() && self.state != State::Dash {
            -(((self.clock * 9.0) as i64 % 2) as i32)
        } else if self.kind == Kind::Ogro && !self.awake {
            -(((self.clock * 1.5) as i64 % 2) as i32)
        } else {
            0
        };
        let z = self.z.round() as i32;
        let tint = |c: u32| -> u32 {
            if self.flash > 0.0 {
                0xffffff
            } else if self.state == State::Windup && (self.clock * 12.0) as i64 % 2 == 0 {
                mix(c, 0xff4030, 0.45)
            } else if self.state == State::Recover && self.kind == Kind::Ogro && self.bumped {
                mix(c, 0xfff080, 0.25)
            } else {
                c
            }
        };
        if let Some(i) = self.sprite_now() {
            let s = &MOB_SPRITES[i];
            let px = &sprite_pixels()[i];
            for y in 0..s.h {
                for x in 0..s.w {
                    let p = px[(y * s.w + x) as usize];
                    if p == 0 {
                        continue;
                    }
                    out.push((
                        x - s.w / 2 + shake,
                        y - s.h - z + bob + 1,
                        tint(p & 0xff_ffff),
                        alpha,
                    ));
                }
            }
        } else {
            // Sem o pacote: uma bolota simples (cor por tipo).
            let col = match self.kind {
                Kind::Gosma => 0x6cc46a,
                Kind::Goblin => 0x8a9a4a,
                Kind::Esqueleto => 0xd8d4c4,
                Kind::Zumbi => 0x6a8a6a,
                Kind::Ogro => 0x7a8a5a,
                Kind::Encapuzado => 0x3a3a4a,
            };
            let rows = if self.state == State::Hop && self.z > 3.0 {
                &GOSMA_HOP[..]
            } else {
                &GOSMA_IDLE[..]
            };
            let h = rows.len() as i32;
            let w = rows[0].len() as i32;
            for (r, row) in rows.iter().enumerate() {
                for (c, ch) in row.bytes().enumerate() {
                    let base = match ch {
                        b'#' => col,
                        b'h' => mix(col, 0xffffff, 0.35),
                        b'o' => 0x24303a,
                        _ => continue,
                    };
                    let px = (c as i32 - w / 2) * 2 + shake;
                    let py = (r as i32 - h) * 2 - z + bob;
                    for (ox, oy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                        out.push((px + ox, py + oy, tint(base), alpha));
                    }
                }
            }
        }
        // Ogro dormindo: zzz.
        if self.kind == Kind::Ogro && !self.awake {
            let t = (self.clock * 0.8).fract();
            let (zx, zy) = (6 + (t * 6.0) as i32, -44 - (t * 10.0) as i32);
            for (dx, dy) in [(0, 0), (1, 0), (2, 0), (1, 1), (0, 2), (1, 2), (2, 2)] {
                out.push((zx + dx, zy + dy, 0xffffff, 0.8 * (1.0 - t)));
            }
        }
        out
    }
}

fn mix(a: u32, b: u32, t: f64) -> u32 {
    let ch = |s: u32| -> u32 {
        let x = ((a >> s) & 0xff) as f64;
        let y = ((b >> s) & 0xff) as f64;
        ((x + (y - x) * t).round() as u32) << s
    };
    ch(16) | ch(8) | ch(0)
}

const GOSMA_IDLE: [&str; 6] = [
    "..####..", ".#hh###.", "#h######", "##o##o##", "########", ".######.",
];
const GOSMA_HOP: [&str; 7] = [
    "..##..", ".#h##.", "#h####", "#o##o#", "######", ".####.", "..##..",
];
