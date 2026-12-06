// O "cérebro" do gato: física, decisões, pulos, escaladas e brincadeira.
// Tradução direta de src/cat/brain.js, para o gato se comportar igual.

use crate::activity::AWAY_AFTER_SECS;
use crate::ball::{Ball, BallSt};
use crate::layout::{js_round, Mode, Pose};
use crate::mind::{weighted, Needs};
use crate::rng::{chance, rnd, rnd_range};
use crate::world::{Bounds, Key, Kind, Screen, Surface, World};

pub struct Tuning {
    pub walk_speed: f64, // pixels do gato por segundo
    pub run_speed: f64,
    pub gravity: f64,
    pub jump_arc: f64, // altura extra do arco do pulo, acima do ponto mais alto
    pub hop_arc: f64,  // bote em cima da mesma superfície
    pub max_jump_up: f64,
    pub max_jump_side: f64,
    pub edge_margin: f64, // distância mínima da beirada ao parar ou pousar
    pub headroom: f64,    // espaço livre exigido acima de uma superfície
    pub max_throw: f64,   // velocidade máxima ao ser arremessado
    pub climb_speed: f64,
    pub min_climb: f64, // só escala se o topo estiver mais alto que isso
}

pub const TUNING: Tuning = Tuning {
    walk_speed: 13.0,
    run_speed: 42.0,
    gravity: 420.0,
    jump_arc: 10.0,
    hop_arc: 6.0,
    max_jump_up: 90.0,
    max_jump_side: 130.0,
    edge_margin: 6.0,
    headroom: 12.0,
    max_throw: 900.0,
    climb_speed: 34.0,
    min_climb: 24.0,
};

/// Níveis de energia, de 1 (preguiçoso) a 5 (elétrico).
pub struct Energy {
    pub label: &'static str,
    pub speed: f64,
    pub run: f64,
    pub rest: f64,
    pub play: f64,
    pub jump: f64,
    pub spree: f64,
    pub climb: f64,
    pub wall: f64,
    pub sit: (f64, f64),
    pub awake: f64,
    pub sleep_full: f64,
    pub react: f64,
    pub chase_run: bool,
    pub hunt: bool,
    pub bat: f64,
    pub bat_power: f64,
    pub nap: f64,
}

pub const ENERGY: [Energy; 5] = [
    // 1 Preguiçoso: passeia devagar e dorme muito.
    Energy {
        label: "Preguiçoso",
        speed: 0.7,
        run: 0.0,
        rest: 0.25,
        play: 0.02,
        jump: 0.06,
        spree: 1.0,
        climb: 0.0,
        wall: 0.0,
        sit: (5.0, 12.0),
        awake: 120.0,
        sleep_full: 150.0,
        react: 2.5,
        chase_run: false,
        hunt: false,
        bat: 0.2,
        bat_power: 0.35,
        nap: 0.7,
    },
    // 2 Calmo: anda bastante, sobe numa janela de vez em quando.
    Energy {
        label: "Calmo",
        speed: 0.85,
        run: 0.08,
        rest: 0.15,
        play: 0.05,
        jump: 0.22,
        spree: 1.0,
        climb: 0.3,
        wall: 0.0,
        sit: (3.0, 8.0),
        awake: 200.0,
        sleep_full: 100.0,
        react: 1.5,
        chase_run: false,
        hunt: false,
        bat: 0.35,
        bat_power: 0.55,
        nap: 0.4,
    },
    // 3 Normal: metade do tempo passeando, metade explorando. Caça a bolinha.
    Energy {
        label: "Normal",
        speed: 1.0,
        run: 0.2,
        rest: 0.07,
        play: 0.1,
        jump: 0.45,
        spree: 2.0,
        climb: 1.0,
        wall: 0.0,
        sit: (1.5, 5.0),
        awake: 360.0,
        sleep_full: 60.0,
        react: 0.8,
        chase_run: true,
        hunt: true,
        bat: 0.5,
        bat_power: 0.8,
        nap: 0.1,
    },
    // 4 Brincalhão: pula bastante e sobe pelas paredes.
    Energy {
        label: "Brincalhão",
        speed: 1.0,
        run: 0.35,
        rest: 0.04,
        play: 0.14,
        jump: 0.7,
        spree: 3.0,
        climb: 1.4,
        wall: 4.0,
        sit: (1.0, 3.5),
        awake: 540.0,
        sleep_full: 40.0,
        react: 0.5,
        chase_run: true,
        hunt: true,
        bat: 0.6,
        bat_power: 1.0,
        nap: 0.03,
    },
    // 5 Elétrico: pula de janela em janela e vive subindo pelas paredes.
    Energy {
        label: "Elétrico",
        speed: 1.15,
        run: 0.5,
        rest: 0.02,
        play: 0.14,
        jump: 0.85,
        spree: 5.0,
        climb: 1.8,
        wall: 8.0,
        sit: (0.6, 2.5),
        awake: 900.0,
        sleep_full: 25.0,
        react: 0.35,
        chase_run: true,
        hunt: true,
        bat: 0.8,
        bat_power: 1.25,
        nap: 0.0,
    },
];

const CLIMB_H: f64 = 14.0; // altura do gato escalando, em pixels do desenho

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum St {
    Air,
    Held,
    Climb,
    Ceiling,
    Sit,
    Rise,
    Move,
    Stop,
    Crouch,
    Land,
    Loaf,
    Sleep,
    Swat,
    Wake,
    Stretch,
    /// Em pé nas patas de trás, tentando pegar a bolinha na mão do dono.
    Beg,
    /// Sentadinho se limpando: patinha na boca, lambe, lambe.
    Groom,
    /// Deitado esparramado de lado, mexendo o rabo.
    Sprawl,
}

impl St {
    /// Estados em que ele não está apoiado numa superfície.
    pub fn busy(self) -> bool {
        matches!(self, St::Air | St::Held | St::Climb | St::Ceiling)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum By {
    Scruff,
    Tail,
}

#[derive(Clone, Copy, Debug)]
pub struct Hold {
    pub by: By,
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
    pub shear: f64,
    pub px: Option<f64>,
    pub py: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Land {
    pub x: f64,
    pub y: f64,
    pub key: Option<Key>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Jump {
    pub x: f64,
    pub y: f64,
    pub key: Key,
    pub arc: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Climb {
    pub key: Option<Key>,
    pub screen: Option<u64>,
    pub side: f64,
    pub gap: f64,
}

/// Um pulo ou escalada possível a partir da superfície atual.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Opt {
    pub x: f64,
    pub w: f64,
    pub land: Land,
    pub jump: Option<Jump>,
    pub climb: Option<Climb>,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Target {
    pub x: f64,
    pub jump: Option<Jump>,
    pub climb: Option<Climb>,
    pub pounce: bool,
    pub bat: bool,
    pub soft: bool,
    pub ball: bool,
    pub trap: bool,
    pub hop_to: Option<f64>,
    pub arc: f64,
}

impl Target {
    fn at(x: f64) -> Self {
        Target {
            x,
            ..Default::default()
        }
    }
}

impl From<Opt> for Target {
    fn from(o: Opt) -> Self {
        Target {
            x: o.x,
            jump: o.jump,
            climb: o.climb,
            ..Default::default()
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Wall {
    pub key: Option<Key>,
    pub screen: Option<u64>,
    pub side: f64,
    pub cling_at: Option<f64>,
}

#[derive(Clone, Copy, Debug)]
pub struct Ceil {
    pub screen: u64,
    pub x: f64,
    pub laps: i32,
}

/// O que ele faz quando chega no alto, levando (ou não) a bolinha.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Then {
    Sleep,
    Play,
    /// Fica de esfinge ao lado da bolinha, sem dormir.
    Rest,
}

/// Uma ida até o lugar mais alto: buscar a bolinha (se `fetch`), levar na
/// boca e, lá em cima, dormir ou brincar.
#[derive(Clone, Copy, Debug)]
pub struct Trip {
    pub fetch: bool,
    pub carrying: bool,
    pub then: Then,
    pub steps: i32,
    /// Para onde vai; sem destino, vai pro lugar mais alto.
    pub goal: Option<Key>,
}

#[derive(Clone, Debug)]
pub struct Cat {
    pub scale: f64,
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
    pub face: f64,
    pub st: St,
    pub t: f64,
    pub dur: f64,
    pub frame: &'static str,
    pub dist: f64,
    pub surf_key: Option<Key>,
    pub surf_x1: f64,
    pub run: bool,
    pub target: Option<Target>,
    pub play: i32,
    pub spree: i32,
    pub hold: Option<Hold>,
    pub climb: bool,
    pub wall: Option<Wall>,
    pub ceil: Option<Ceil>,
    pub energy: u8,
    pub tired: f64,
    pub to_sleep: bool,
    pub sleep_from: f64,
    pub pouncing: bool,
    pub trap: bool,
    /// Ida até o alto em andamento.
    pub trip: Option<Trip>,
    /// Pediu para soltar a bolinha da boca neste passo.
    pub drop_ball: bool,
    /// O dono está longe do computador (só no modo Automático).
    pub away: bool,
    /// Apoiado em cima de uma janela (o rabo pode pender na frente dela).
    pub on_window: bool,
    /// Deitado com o rabo pendurado na frente da janela (às vezes).
    pub tail_down: bool,
    /// Fica de esfinge enquanto o dono estiver longe.
    pub stay: bool,
    /// Onde estava quando foi pego (para voltar se for jogado longe).
    pub grabbed_from: Option<GoBack>,
    /// Foi jogado: corre de volta para onde estava.
    pub go_back: Option<GoBack>,
    /// Necessidades: brincar, explorar, atenção e se limpar.
    pub needs: Needs,
    /// Relógio do gato (segundos desde que nasceu).
    pub clock: f64,
    /// Janela nova que ele quer ir ver, e até quando.
    pub inspect: Option<(Key, f64)>,
    /// Próxima olhada em volta (dono clicando ou digitando perto, vídeo).
    pub look_at: f64,
    /// Carente, indo ficar perto do mouse até esse horário.
    pub seek_until: f64,
}

/// Um lugar para voltar: a superfície e a distância até a borda esquerda da
/// dona dela (assim acompanha se a janela andar).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GoBack {
    pub key: Key,
    pub dx: f64,
    pub steps: i32,
}

impl Cat {
    pub fn new(x: f64, y: f64, scale: f64) -> Self {
        Cat {
            scale,
            x,
            y,
            vx: 0.0,
            vy: 0.0,
            face: 1.0,
            st: St::Air, // começa caindo até achar onde pousar
            t: 0.0,
            dur: 0.0,
            frame: "fall",
            dist: 0.0,
            surf_key: None,
            surf_x1: 0.0,
            run: false,
            target: None,
            play: 0,
            spree: 0,
            hold: None,
            climb: true,
            wall: None,
            ceil: None,
            energy: 5,
            tired: rnd() * 0.5,
            to_sleep: false,
            sleep_from: 0.0,
            pouncing: false,
            trap: false,
            trip: None,
            drop_ball: false,
            away: false,
            on_window: false,
            tail_down: false,
            stay: false,
            grabbed_from: None,
            go_back: None,
            needs: Needs::new(),
            clock: 0.0,
            inspect: None,
            look_at: 0.0,
            seek_until: 0.0,
        }
    }

    fn e(&self) -> &'static Energy {
        &ENERGY[(self.energy.clamp(1, 5) - 1) as usize]
    }

    fn go(&mut self, st: St, dur: f64) {
        if st != St::Loaf {
            self.stay = false;
        }
        self.st = st;
        self.t = 0.0;
        self.dur = dur;
    }

    /// Superfície onde o gato está apoiado, se ainda existir.
    fn current_surface(&self, surfaces: &[Surface]) -> Option<Surface> {
        let key = self.surf_key?;
        let tol = 2.0 * self.scale;
        let mut best: Option<Surface> = None;
        for s in surfaces {
            if s.key != key {
                continue;
            }
            // Se a dona da superfície andou, testa a posição já deslocada junto.
            let shift = s.ox - self.surf_x1;
            let x = self.x + if shift.abs() < 400.0 { shift } else { 0.0 };
            if x < s.x1 - tol || x > s.x2 + tol {
                continue;
            }
            if best.map_or(true, |b| (s.y - self.y).abs() < (b.y - self.y).abs()) {
                best = Some(*s);
            }
        }
        best
    }

    fn launch(&mut self, x1: f64, y1: f64, arc: f64) -> Ballistic {
        let g = TUNING.gravity * self.scale;
        let b = ballistic(self.x, self.y, x1, y1, arc, g);
        self.vx = b.vx;
        self.vy = b.vy;
        if b.vx.abs() > 1.0 {
            self.face = if b.vx > 0.0 { 1.0 } else { -1.0 };
        }
        self.surf_key = None;
        self.go(St::Air, 1.0);
        b
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Ballistic {
    pub vx: f64,
    pub vy: f64,
    pub t: f64,
}

/// Velocidade inicial para ir de (x0,y0) até (x1,y1) num arco.
pub fn ballistic(x0: f64, y0: f64, x1: f64, y1: f64, arc: f64, g: f64) -> Ballistic {
    let apex = y0.min(y1) - arc;
    let vy = -(2.0 * g * (y0 - apex)).sqrt();
    let t = -vy / g + ((2.0 * (y1 - apex)) / g).sqrt();
    Ballistic {
        vx: (x1 - x0) / t,
        vy,
        t,
    }
}

fn sign(v: f64) -> f64 {
    if v > 0.0 {
        1.0
    } else if v < 0.0 {
        -1.0
    } else {
        0.0
    }
}

struct WallInfo {
    top: f64,
    wy2: f64,
    x: f64,
    screen: Option<Screen>,
}

/// Lateral da janela (ou do monitor) que o gato está escalando.
fn wall_of(key: Option<Key>, screen: Option<u64>, side: f64, world: &World) -> Option<WallInfo> {
    if let Some(id) = screen {
        let sc = world.screens.iter().find(|o| o.id == id)?;
        return Some(WallInfo {
            top: sc.top,
            wy2: sc.bottom,
            x: if side > 0.0 { sc.x2 } else { sc.x1 },
            screen: Some(*sc),
        });
    }
    let s = world
        .surfaces
        .iter()
        .find(|o| Some(o.key) == key && if side > 0.0 { o.corner_l } else { o.corner_r })?;
    Some(WallInfo {
        top: s.y,
        wy2: s.wy2,
        x: if side > 0.0 { s.wx1 } else { s.wx2 },
        screen: None,
    })
}

/// Escaladas pela lateral do próprio monitor (níveis 4 e 5).
fn screen_climb_options(cat: &Cat, cur: &Surface, screens: &[Screen]) -> Vec<Opt> {
    let s = cat.scale;
    let e = cat.e();
    let mut opts = Vec::new();
    if e.wall == 0.0 || cur.kind != Kind::Ground {
        return opts;
    }
    for sc in screens {
        if (cur.y - sc.bottom).abs() > 2.0 {
            continue;
        }
        for (side, x, ok) in [(-1.0, sc.x1, sc.edge_l), (1.0, sc.x2, sc.edge_r)] {
            if !ok {
                continue;
            }
            let foot = x - side * 5.0 * s;
            if foot < cur.x1 + s || foot > cur.x2 - s {
                continue;
            }
            opts.push(Opt {
                x: foot,
                w: e.wall,
                land: Land {
                    x: x - side * 20.0 * s,
                    y: sc.top,
                    key: None,
                },
                jump: None,
                climb: Some(Climb {
                    key: None,
                    screen: Some(sc.id),
                    side,
                    gap: 0.0,
                }),
            });
        }
    }
    opts
}

/// Escaladas pela lateral de uma janela mais alta. side = 1 é a lateral
/// esquerda (o gato sobe olhando para a direita).
fn climb_options(cat: &Cat, cur: &Surface, surfaces: &[Surface], bounds: &Bounds) -> Vec<Opt> {
    let s = cat.scale;
    let mut opts = Vec::new();
    for w in surfaces {
        if w.kind != Kind::Window || w.key == cur.key {
            continue;
        }
        let up = cur.y - w.y;
        if up < TUNING.min_climb * s {
            continue;
        }
        if w.y - TUNING.headroom * s < bounds.top {
            continue;
        }
        for side in [1.0, -1.0] {
            if !(if side > 0.0 { w.corner_l } else { w.corner_r }) {
                continue;
            }
            let edge = if side > 0.0 { w.wx1 } else { w.wx2 };
            let foot = edge - side * 5.0 * s;
            if foot < cur.x1 + 2.0 * s || foot > cur.x2 - 2.0 * s {
                continue;
            }
            if foot < bounds.x1 + 6.0 * s || foot > bounds.x2 - 6.0 * s {
                continue;
            }
            // A janela não chega até o chão do gato: ele pula e se agarra na base.
            let gap = (cur.y - w.wy2).max(0.0);
            if gap > TUNING.max_jump_up * s {
                continue;
            }
            opts.push(Opt {
                x: foot,
                // Quanto mais alta a janela, mais ele quer escalar.
                w: (if up > TUNING.max_jump_up * s {
                    6.0
                } else {
                    3.0
                }) * cat.e().climb,
                land: Land {
                    x: edge + side * 9.0 * s,
                    y: w.y,
                    key: Some(w.key),
                },
                jump: None,
                climb: Some(Climb {
                    key: Some(w.key),
                    screen: None,
                    side,
                    gap,
                }),
            });
        }
    }
    opts
}

fn start_climb(cat: &mut Cat, c: Climb, world: &World) {
    let s = cat.scale;
    let Some(w) = wall_of(c.key, c.screen, c.side, world) else {
        cat.go(St::Sit, 1.0);
        return;
    };
    cat.face = c.side;
    cat.surf_key = None;
    cat.dist = 0.0;
    if c.gap <= 2.0 * s {
        cat.wall = Some(Wall {
            key: c.key,
            screen: c.screen,
            side: c.side,
            cling_at: None,
        });
        cat.x = w.x;
        cat.go(St::Climb, 1.0);
        return;
    }
    // Pulinho até a base da janela, e de lá agarra na lateral.
    let y = w.wy2 + 2.0 * s;
    let b = cat.launch(w.x, y, 5.0 * s);
    cat.wall = Some(Wall {
        key: c.key,
        screen: None,
        side: c.side,
        cling_at: Some(b.t),
    });
}

fn climb_step(cat: &mut Cat, dt: f64, world: &World) {
    let s = cat.scale;
    let wall = cat.wall.unwrap();
    let w = wall_of(wall.key, wall.screen, wall.side, world);
    let Some(w) = w.filter(|w| (w.x - cat.x).abs() <= 400.0) else {
        // A janela sumiu ou foi coberta: solta e cai.
        cat.wall = None;
        cat.vx = -wall.side * 25.0 * s;
        cat.vy = 0.0;
        cat.go(St::Air, 1.0);
        return;
    };
    cat.x = w.x;
    // Sobe em arrancadas, como gato de verdade escalando.
    let burst = 0.55 + 0.45 * (cat.t * 5.0).sin().abs();
    let mv = TUNING.climb_speed * s * burst * cat.e().speed * dt;
    cat.y -= mv;
    cat.dist += mv / s;
    cat.frame = ["climb1", "climb2", "climb3", "climb4"][((cat.dist / 2.4).floor() as usize) % 4];
    if cat.y > w.wy2 + 4.0 * s {
        cat.y = w.wy2 + 4.0 * s; // a janela subiu
    }
    if cat.y - CLIMB_H * s <= w.top {
        let side = wall.side;
        cat.wall = None;
        if let Some(sc) = w.screen {
            // No alto do monitor: vira de ponta-cabeça e anda pelo teto.
            cat.ceil = Some(Ceil {
                screen: sc.id,
                x: w.x - side * rnd_range(60.0, 160.0) * s,
                laps: rnd_range(1.0, 3.0).floor() as i32,
            });
            cat.y = sc.top;
            cat.x = w.x;
            cat.face = -side;
            cat.dist = 0.0;
            cat.go(St::Ceiling, 1.0);
            return;
        }
        // Chegou no topo: impulso para cima e para dentro da janela.
        cat.launch(w.x + side * 9.0 * s, w.top, 3.0 * s);
    }
}

/// Andando de ponta-cabeça no teto do monitor; depois se solta e cai.
fn ceiling_step(cat: &mut Cat, dt: f64, world: &World) {
    let s = cat.scale;
    let mut c = cat.ceil.unwrap();
    let Some(sc) = world.screens.iter().find(|o| o.id == c.screen) else {
        cat.ceil = None;
        cat.go(St::Air, 1.0);
        return;
    };
    cat.y = sc.top;
    let tx = c.x.clamp(sc.x1 + 8.0 * s, sc.x2 - 8.0 * s);
    let dx = tx - cat.x;
    if dx.abs() > 0.5 {
        cat.face = if dx > 0.0 { 1.0 } else { -1.0 };
    }
    let mv = dx
        .abs()
        .min(TUNING.walk_speed * 1.6 * s * cat.e().speed * dt);
    cat.x += sign(dx) * mv;
    cat.dist += mv / s;
    cat.frame = ["walk1", "walk2", "walk3", "walk4"][((cat.dist / 2.2).floor() as usize) % 4];
    if (tx - cat.x).abs() < 0.5 {
        c.laps -= 1;
        if c.laps > 0 {
            c.x = cat.x + (if chance(0.5) { 1.0 } else { -1.0 }) * rnd_range(40.0, 120.0) * s;
        } else {
            // Se solta e cai de pé no que tiver embaixo.
            cat.ceil = None;
            cat.vx = 0.0;
            cat.vy = 0.0;
            cat.y += 2.0 * s;
            cat.go(St::Air, 1.0);
            return;
        }
    }
    cat.ceil = Some(c);
}

/// Pulos e escaladas possíveis a partir da superfície atual.
fn jump_options(
    cat: &Cat,
    cur: &Surface,
    surfaces: &[Surface],
    bounds: &Bounds,
    screens: &[Screen],
) -> Vec<Opt> {
    let s = cat.scale;
    let m = TUNING.edge_margin * s;
    let mut opts = Vec::new();
    for o in surfaces {
        if o == cur || o.x2 - o.x1 < 2.0 * m {
            continue;
        }
        if o.key == cur.key && (o.y - cur.y).abs() < 2.0 {
            continue;
        }
        if o.y - TUNING.headroom * s < bounds.top {
            continue;
        }
        let up = cur.y - o.y;
        // Entre o chão de um monitor e o do outro ele pula mais alto.
        let reach = (if o.kind == Kind::Ground && cur.kind == Kind::Ground {
            2.5
        } else {
            1.0
        }) * TUNING.max_jump_up
            * s;
        if up > reach {
            continue;
        }
        if up < 0.0 && o.kind != Kind::Ground && -up < 8.0 * s {
            continue;
        }
        let (lx, tx, arc);
        if up >= 0.0 {
            // Subindo: pousa no ponto da superfície mais perto do gato.
            lx = cat.x.clamp(o.x1 + m, o.x2 - m);
            let dir = if lx >= cat.x { 1.0 } else { -1.0 };
            tx = (lx - dir * 16.0 * s).clamp(cur.x1 + m, cur.x2 - m);
            arc = TUNING.jump_arc * s;
        } else {
            // Descendo: sai da beirada da superfície atual, com um arco baixo.
            let sides: Vec<(f64, f64)> = [
                (cur.x1 - 14.0 * s, cur.x1 + 2.0 * s),
                (cur.x2 + 14.0 * s, cur.x2 - 2.0 * s),
            ]
            .into_iter()
            .filter(|&(lx, _)| lx >= o.x1 + m && lx <= o.x2 - m)
            .collect();
            if sides.is_empty() {
                continue;
            }
            let mut best = sides[0];
            for &b in &sides[1..] {
                if (b.1 - cat.x).abs() < (best.1 - cat.x).abs() {
                    best = b;
                }
            }
            lx = best.0;
            tx = best.1;
            arc = 3.0 * s;
        }
        let dx = (lx - tx).abs();
        if dx > TUNING.max_jump_side * s {
            continue;
        }
        if dx < 4.0 * s && up > 0.0 && cur.y - up - TUNING.jump_arc * s < bounds.top {
            // Pulo quase vertical: só se houver espaço para o arco.
            continue;
        }
        opts.push(Opt {
            x: tx,
            w: if o.kind == Kind::Window { 3.0 } else { 1.0 },
            land: Land {
                x: lx,
                y: o.y,
                key: Some(o.key),
            },
            jump: Some(Jump {
                x: lx,
                y: o.y,
                key: o.key,
                arc,
            }),
            climb: None,
        });
    }
    if cat.climb {
        opts.extend(climb_options(cat, cur, surfaces, bounds));
        opts.extend(screen_climb_options(cat, cur, screens));
    }
    opts
}

/// Escolhe um pulo ou escalada possível a partir da superfície atual.
pub fn pick_jump(
    cat: &Cat,
    cur: &Surface,
    surfaces: &[Surface],
    bounds: &Bounds,
    screens: &[Screen],
) -> Option<Opt> {
    let opts: Vec<Opt> = jump_options(cat, cur, surfaces, bounds, screens)
        .into_iter()
        .filter(|o| o.w > 0.0)
        .collect();
    if opts.is_empty() {
        return None;
    }
    // Prefere janelas a voltar para o chão.
    let mut r = rnd() * opts.iter().map(|o| o.w).sum::<f64>();
    for o in &opts {
        r -= o.w;
        if r <= 0.0 {
            return Some(*o);
        }
    }
    opts.last().copied()
}

fn random_spot(cat: &Cat, cur: &Surface) -> f64 {
    let m = TUNING.edge_margin * cat.scale;
    if cur.x2 - cur.x1 <= 2.0 * m {
        return cat.x;
    }
    rnd_range(cur.x1 + m, cur.x2 - m)
}

fn ball_on(b: Option<&Ball>, cur: &Surface) -> bool {
    match b {
        Some(b) => {
            b.hold.is_none()
                && b.key == Some(cur.key)
                && (b.y - cur.y).abs() < 2.0
                && b.x >= cur.x1 - 2.0
                && b.x <= cur.x2 + 2.0
        }
        None => false,
    }
}

/// Brincando de bolinha: vai atrás dela pelo caminho que der e, quando chega
/// perto, dá um tapa nela.
fn chase_ball(cat: &mut Cat, cur: &Surface, world: &World, b: &Ball) {
    let s = cat.scale;
    let e = cat.e();
    cat.spree = 0;
    cat.play = 0;
    if ball_on(Some(b), cur) {
        let dx = b.x - cat.x;
        let dir = if sign(dx) != 0.0 { sign(dx) } else { cat.face };
        let dist = dx.abs();
        let m = TUNING.edge_margin * s;
        if !e.hunt {
            // Níveis 1 e 2: vai até ela com calma, dá um tapinha ou se deita junto.
            if dist < 11.0 * s {
                cat.face = dir;
                if cur.kind == Kind::Window && would_fall(cat, cur, b, dir, false) && !chance(0.2) {
                    // Em cima da janela, não bate se for derrubar.
                    return cat.go(St::Sit, rnd_range(1.0, 3.0));
                }
                if chance(e.nap) {
                    let sleepy = cat.tired > 0.3;
                    if sleepy && chance(CARRY_TO_SLEEP) {
                        // Vai dormir: leva a bolinha na boca lá pro alto.
                        return start_trip(cat, cur, world, Some(b), true, Then::Sleep, None);
                    }
                    return lie_down(cat, sleepy);
                }
                if chance(e.bat) {
                    cat.target = Some(Target {
                        x: cat.x,
                        bat: true,
                        soft: true,
                        ..Default::default()
                    });
                    return cat.go(St::Crouch, rnd_range(0.3, 0.6));
                }
                return cat.go(St::Sit, rnd_range(1.5, 4.0));
            }
            cat.target = Some(Target {
                x: b.x - dir * 8.0 * s,
                ball: true,
                ..Default::default()
            });
            cat.run = false;
            return cat.go(St::Rise, 0.1);
        }
        // Nível 3 pra cima: caça de verdade.
        if dist > 30.0 * s {
            cat.target = Some(Target {
                x: b.x - dir * 22.0 * s,
                ball: true,
                ..Default::default()
            });
            cat.run = true;
            return cat.go(St::Rise, 0.08);
        }
        cat.face = dir;
        if dist > 12.0 * s {
            let over = b.x + dir * rnd_range(10.0, 16.0) * s;
            if over > cur.x1 + m && over < cur.x2 - m && chance(0.7) {
                cat.target = Some(Target {
                    hop_to: Some(over),
                    arc: rnd_range(12.0, 18.0) * s,
                    ..Default::default()
                });
            } else {
                cat.target = Some(Target {
                    hop_to: Some(b.x),
                    arc: rnd_range(7.0, 11.0) * s,
                    trap: true,
                    ..Default::default()
                });
            }
            return cat.go(St::Crouch, rnd_range(0.6, 1.3) / e.speed);
        }
        // Pertinho: tapa. Nos níveis mais altos, às vezes um tapa forte com bote.
        let strong = chance((e.bat_power - 0.8) * 0.6);
        if keep_ball_up(cat, cur, b, dir, strong) {
            return;
        }
        cat.target = Some(if strong {
            Target {
                x: cat.x,
                pounce: true,
                bat: true,
                ..Default::default()
            }
        } else {
            Target {
                x: cat.x,
                bat: true,
                soft: true,
                ..Default::default()
            }
        });
        return cat.go(St::Crouch, rnd_range(0.15, 0.35));
    }
    let goal = Goal {
        key: b.key,
        x: b.x,
        y: b.y,
    };
    if route_to(cat, cur, world, goal) {
        return;
    }
    cat.face = if b.x >= cat.x { 1.0 } else { -1.0 };
    cat.go(St::Sit, rnd_range(1.0, 2.0));
}

#[derive(Clone, Copy)]
struct Goal {
    key: Option<Key>,
    x: f64,
    y: f64,
}

/// Vai na direção de um ponto pelo melhor caminho de um passo: pulo, escalada
/// ou andando. Devolve false se já está o mais perto que dá.
fn route_to(cat: &mut Cat, cur: &Surface, world: &World, goal: Goal) -> bool {
    let s = cat.scale;
    let score = |y: f64, x: f64| (y - goal.y).abs() + 0.5 * (x - goal.x).abs();
    let here = score(cur.y, goal.x.clamp(cur.x1, cur.x2));
    let mut best: Option<Opt> = None;
    let mut best_score = f64::INFINITY;
    for o in jump_options(cat, cur, &world.surfaces, &world.bounds, &[]) {
        let sc = if o.land.key.is_some() && o.land.key == goal.key {
            -1e9 + (o.land.x - goal.x).abs()
        } else {
            score(o.land.y, o.land.x)
        };
        if sc < best_score {
            best = Some(o);
            best_score = sc;
        }
    }
    if let Some(b) = best {
        if (b.land.key.is_some() && b.land.key == goal.key) || best_score < here - 10.0 * s {
            cat.target = Some(b.into());
            cat.run = cat.e().chase_run;
            cat.go(St::Rise, 0.08);
            return true;
        }
    }
    // Sem caminho melhor: chega o mais perto que dá andando.
    let m = TUNING.edge_margin * s;
    let tx = goal.x.clamp(cur.x1 + m, cur.x2 - m);
    if (tx - cat.x).abs() > 4.0 * s {
        cat.target = Some(Target::at(tx));
        cat.run = cat.e().chase_run;
        cat.go(St::Rise, 0.08);
        return true;
    }
    false
}

/// Tapa na bolinha: ela sai rolando (ou voando, se for forte).
fn bat_ball(cat: &mut Cat, b: Option<&mut Ball>, soft: bool) {
    // Brincar de bolinha resolve a vontade de brincar e a carência.
    Needs::ease(&mut cat.needs.play, 0.1);
    Needs::ease(&mut cat.needs.attention, 0.1);
    let Some(b) = b else { return };
    if b.hold.is_some() || (b.x - cat.x).abs() > 16.0 * cat.scale {
        return;
    }
    let p = cat.e().bat_power;
    b.vx = cat.face
        * (if soft {
            rnd_range(140.0, 260.0)
        } else {
            rnd_range(160.0, 340.0)
        })
        * p;
    b.vy = -(if soft {
        rnd_range(20.0, 90.0)
    } else {
        rnd_range(120.0, 300.0)
    }) * p;
    b.key = None;
    b.st = BallSt::Air;
}

/// Deita (enroladinho). Com sono, dorme em seguida; sem sono, só descansa.
fn lie_down(cat: &mut Cat, sleepy: bool) {
    cat.to_sleep = sleepy;
    cat.tail_down = chance(TAIL_DOWN);
    cat.frame = "loaf";
    cat.target = None;
    cat.spree = 0;
    cat.go(
        St::Loaf,
        if sleepy {
            rnd_range(0.6, 2.0)
        } else {
            rnd_range(4.0, 15.0)
        },
    );
}

/// Chance de levar a bolinha junto quando vai dormir: 90% no Automático com
/// o dono parado, 80% nos outros casos.
const CARRY_TO_SLEEP: f64 = 0.8;
const CARRY_TO_SLEEP_AWAY: f64 = 0.9;
/// Do nível 3 pra cima, a cada decisão brincando, chance de levar a bolinha
/// lá pro alto para brincar em cima das janelas.
const CARRY_TO_PLAY: f64 = 0.1;
/// Brincando em cima de uma janela: chance de levar a bolinha na boca para
/// outra janela do alto.
const CARRY_AROUND: f64 = 0.025;
/// No Automático, quando o dono para: chance de, em vez de dormir, levar a
/// bolinha lá pro alto e ficar de esfinge ao lado dela.
const REST_AWAY: f64 = 0.4;
/// Descansando: chance de deitar esparramado em vez de esfinge.
const SPRAWL: f64 = 0.45;
/// A cada decisão (sem nada pra fazer), chance de parar e se limpar.
const GROOM: f64 = 0.1;
/// Deitado em cima de uma janela: chance de deixar o rabo pendurado na frente.
const TAIL_DOWN: f64 = 0.5;

/// A superfície mais alta de todas (de todos os monitores, se estiver solto).
fn highest(world: &World, s: f64) -> Option<Surface> {
    world
        .surfaces
        .iter()
        .filter(|o| o.kind == Kind::Window && o.x2 - o.x1 >= 24.0 * s && world.aware.ok(o.key))
        .min_by(|a, b| a.y.total_cmp(&b.y))
        .copied()
}

fn ball_free(b: Option<&Ball>) -> bool {
    b.is_some_and(|b| b.hold.is_none() && b.key.is_some() && b.st != BallSt::Carried)
}

/// Primeiro pulo (ou escalada) do caminho mais curto até a superfície `goal`,
/// passando por quantas janelas e chãos forem precisos.
fn first_hop(cat: &Cat, cur: &Surface, world: &World, goal: Key) -> Option<Opt> {
    let sf = &world.surfaces;
    let start = sf.iter().position(|o| o == cur)?;
    let n = sf.len();
    let mut dist = vec![f64::INFINITY; n];
    let mut pos = vec![0.0; n];
    let mut first: Vec<Option<Opt>> = vec![None; n];
    let mut done = vec![false; n];
    dist[start] = 0.0;
    pos[start] = cat.x;
    loop {
        let Some(u) = (0..n)
            .filter(|&i| !done[i] && dist[i].is_finite())
            .min_by(|&a, &b| dist[a].total_cmp(&dist[b]))
        else {
            return None;
        };
        done[u] = true;
        if sf[u].key == goal && u != start {
            return first[u];
        }
        let mut c = cat.clone();
        c.x = pos[u];
        c.y = sf[u].y;
        for o in jump_options(&c, &sf[u], sf, &world.bounds, &[]) {
            let Some(k) = o.land.key else { continue };
            let Some(v) = sf.iter().position(|t| {
                t.key == k
                    && (t.y - o.land.y).abs() < 1.0
                    && o.land.x >= t.x1 - 1.0
                    && o.land.x <= t.x2 + 1.0
            }) else {
                continue;
            };
            let cost = dist[u] + 1.0 + (o.x - pos[u]).abs() / (300.0 * cat.scale);
            if cost < dist[v] {
                dist[v] = cost;
                pos[v] = o.land.x;
                first[v] = if u == start { Some(o) } else { first[u] };
            }
        }
    }
}

/// Segue o caminho até `goal`. Devolve false se não tem como chegar.
fn go_toward(cat: &mut Cat, cur: &Surface, world: &World, goal: Key) -> bool {
    let Some(o) = first_hop(cat, cur, world, goal) else {
        return false;
    };
    cat.target = Some(o.into());
    cat.run = cat.e().chase_run;
    cat.go(St::Rise, 0.08);
    true
}

/// Começa uma ida até o alto.
fn start_trip(
    cat: &mut Cat,
    cur: &Surface,
    world: &World,
    ball: Option<&Ball>,
    fetch: bool,
    then: Then,
    goal: Option<Key>,
) {
    cat.spree = 0;
    cat.play = 0;
    cat.trip = Some(Trip {
        fetch: fetch && ball_free(ball),
        carrying: false,
        then,
        steps: 0,
        goal,
    });
    trip_step(cat, cur, world, ball);
}

/// Chegou (ou não dá para subir mais): solta a bolinha e dorme ou brinca.
fn finish_trip(cat: &mut Cat) {
    let Some(t) = cat.trip.take() else { return };
    if t.carrying {
        cat.drop_ball = true;
    }
    match t.then {
        Then::Sleep => lie_down(cat, true),
        Then::Play => cat.go(St::Sit, 0.6),
        Then::Rest => {
            lie_down(cat, false);
            cat.stay = true;
        }
    }
}

/// Um passo da ida até o alto: buscar a bolinha, depois subir.
fn trip_step(cat: &mut Cat, cur: &Surface, world: &World, ball: Option<&Ball>) {
    let s = cat.scale;
    let mut t = cat.trip.unwrap();
    t.steps += 1;
    cat.trip = Some(t);
    if t.steps > 40 {
        // Não achou caminho: fica onde está.
        return finish_trip(cat);
    }
    if t.fetch && !t.carrying {
        let Some(b) = ball.filter(|b| ball_free(Some(b))) else {
            // A bolinha sumiu ou está na mão de alguém: vai sem ela.
            cat.trip = Some(Trip { fetch: false, ..t });
            return trip_step(cat, cur, world, ball);
        };
        if ball_on(Some(b), cur) {
            let dx = b.x - cat.x;
            if dx.abs() < 8.0 * s {
                // Pega a bolinha na boca.
                cat.face = if sign(dx) != 0.0 { sign(dx) } else { cat.face };
                cat.trip = Some(Trip {
                    carrying: true,
                    ..t
                });
                return cat.go(St::Sit, 0.35);
            }
            cat.target = Some(Target::at(b.x - sign(dx) * 4.0 * s));
            cat.run = dx.abs() > 60.0 * s && cat.e().run > 0.0;
            return cat.go(St::Rise, 0.08);
        }
        if !go_toward(cat, cur, world, b.key.unwrap()) {
            // Não dá para chegar na bolinha: vai sem ela.
            cat.trip = Some(Trip { fetch: false, ..t });
            return trip_step(cat, cur, world, ball);
        }
        return;
    }
    let goal = t
        .goal
        .and_then(|k| world.surfaces.iter().find(|o| o.key == k).copied());
    let Some(top) = goal.or_else(|| highest(world, s)) else {
        return finish_trip(cat);
    };
    if cur.key == top.key || (t.goal.is_none() && cur.y <= top.y + 2.0) {
        return finish_trip(cat);
    }
    if !go_toward(cat, cur, world, top.key) {
        finish_trip(cat);
    }
}

/// Segurando a bolinha no ar: acompanha, fica em pé tentando pegar e, nos
/// níveis 4 e 5, às vezes pula atrás dela.
fn tease(cat: &mut Cat, cur: &Surface, b: &Ball) {
    let s = cat.scale;
    let dx = b.x - cat.x;
    let dir = if sign(dx) != 0.0 { sign(dx) } else { cat.face };
    cat.face = dir;
    // O dono brincando com ele: carência resolvida.
    Needs::ease(&mut cat.needs.attention, 0.05);
    if dx.abs() > 14.0 * s {
        cat.target = Some(Target::at(b.x - dir * 6.0 * s));
        cat.run = dx.abs() > 60.0 * s;
        return cat.go(St::Rise, 0.05);
    }
    let above = cat.y - b.y; // altura da bolinha (de baixo) acima dos pés
    if above > 16.0 * s && above < 50.0 * s && chance(cat.e().wall * 0.055) {
        let m = TUNING.edge_margin * s;
        let x1 = (cat.x + dx * 0.6).clamp(cur.x1 + m, cur.x2 - m);
        cat.launch(x1, cur.y, (above - 4.0 * s).clamp(6.0 * s, 46.0 * s));
        return;
    }
    cat.go(St::Beg, rnd_range(0.5, 1.2));
}

/// Para onde a bolinha iria com o próximo tapa: ela cairia da beirada?
fn would_fall(cat: &Cat, cur: &Surface, b: &Ball, dir: f64, strong: bool) -> bool {
    let p = cat.e().bat_power;
    // O tapa mais forte possível (ele é cuidadoso).
    let (vx, vy) = if strong {
        (340.0 * p, 300.0 * p)
    } else {
        (260.0 * p, 90.0 * p)
    };
    let air = 2.0 * vy / (TUNING.gravity * b.scale);
    let travel = vx * (air + 1.0 / 2.5);
    let land = b.x + dir * travel;
    land < cur.x1 || land > cur.x2
}

/// Em cima de uma janela, antes de bater: se a bolinha fosse cair, 80% das
/// vezes ele passa para o outro lado dela e bate para dentro. Devolve true
/// se já decidiu o que fazer.
fn keep_ball_up(cat: &mut Cat, cur: &Surface, b: &Ball, dir: f64, strong: bool) -> bool {
    if cur.kind != Kind::Window || !would_fall(cat, cur, b, dir, strong) || chance(0.2) {
        return false; // no chão joga livre; 20% das vezes ele "erra"
    }
    let s = cat.scale;
    let side = (b.x + dir * rnd_range(7.0, 10.0) * s).clamp(cur.x1 + s, cur.x2 - s);
    if (side - cat.x).abs() < 2.0 * s || sign(side - b.x) != dir {
        // Sem espaço do outro lado: só fica de olho.
        cat.face = dir;
        cat.go(St::Sit, rnd_range(0.3, 0.7));
        return true;
    }
    cat.target = Some(Target {
        hop_to: Some(side),
        arc: rnd_range(10.0, 14.0) * s,
        ..Default::default()
    });
    cat.go(St::Crouch, rnd_range(0.25, 0.5));
    true
}

fn decide(cat: &mut Cat, cur: &Surface, world: &World, ball: Option<&Ball>) {
    if cat.go_back.is_some() && go_back_step(cat, cur, world) {
        return;
    }
    if cat.trip.is_some() {
        return trip_step(cat, cur, world, ball);
    }
    let spree = cat.spree > 0;
    let sleepy = cat.tired >= 1.0 || (cat.tired > 0.55 && chance((cat.tired - 0.55) * 0.8));
    // Dono parado (modo Automático): vai dormir no lugar mais alto, quase
    // sempre levando a bolinha junto.
    // Às vezes não dorme: leva a bolinha e fica de esfinge do lado dela.
    if cat.away {
        if chance(REST_AWAY) {
            return start_trip(cat, cur, world, ball, true, Then::Rest, None);
        }
        return start_trip(
            cat,
            cur,
            world,
            ball,
            chance(CARRY_TO_SLEEP_AWAY),
            Then::Sleep,
            None,
        );
    }
    if let Some(b) = ball {
        if b.hold.is_some() {
            // Bolinha na mão do dono: do nível 3 pra cima ele tenta pegar;
            // os preguiçosos só olham.
            if cat.e().hunt {
                return tease(cat, cur, b);
            }
            return cat.go(St::Sit, 0.5);
        }
        if b.key.is_some() && b.st != BallSt::Carried {
            if sleepy {
                return start_trip(
                    cat,
                    cur,
                    world,
                    ball,
                    chance(CARRY_TO_SLEEP),
                    Then::Sleep,
                    None,
                );
            }
            // Companheiro: leva a bolinha pra janela onde o dono trabalha.
            if let Some(k) = work_surface(world).map(|o| o.key) {
                if b.key != Some(k) && chance(FOLLOW_BALL) {
                    return start_trip(cat, cur, world, ball, true, Then::Play, Some(k));
                }
            }
            // Do chão (ou de uma janela baixa) leva mais; de janela em janela, menos.
            let p = if cur.kind == Kind::Window {
                CARRY_AROUND
            } else {
                CARRY_TO_PLAY
            };
            if cat.e().hunt && chance(p) {
                // Leva na boca pra brincar numa janela mais alta que a
                // bolinha (qualquer uma, não só a mais alta de todas).
                let ups: Vec<Surface> = world
                    .surfaces
                    .iter()
                    .filter(|o| {
                        let s = cat.scale;
                        // Do chão, sobe; de uma janela, também passeia com
                        // ela até outra janela do alto.
                        let up = o.y < b.y - 24.0 * s
                            || cur.kind == Kind::Window && o.y < b.y + 40.0 * s;
                        o.kind == Kind::Window
                            && o.x2 - o.x1 >= 24.0 * s
                            && Some(o.key) != b.key
                            && up
                    })
                    .copied()
                    .collect();
                if !ups.is_empty() {
                    let goal = ups[(rnd() * ups.len() as f64) as usize % ups.len()];
                    return start_trip(cat, cur, world, ball, true, Then::Play, Some(goal.key));
                }
            }
            // Bolinha em jogo: vai atrás dela.
            return chase_ball(cat, cur, world, b);
        }
        // Voando: fica olhando.
        return cat.go(St::Sit, 0.3);
    }
    if cat.play > 0 {
        return start_play_move(cat, cur, world);
    }
    let e = cat.e();
    let aw = &world.aware;
    let quiet = aw.quiet;
    // Sono: quanto mais cansado, maior a chance de deitar para dormir. Gato
    // gosta de dormir no alto: os calmos quase sempre sobem antes.
    if !spree && sleepy {
        return go_to_sleep(cat, cur, world);
    }
    // Abriu uma janela nova: vai ver o que é.
    if !spree && inspect_step(cat, cur, world) {
        return;
    }
    // Carente, com o dono ali mas parado (lendo, pensando): vem ficar perto
    // do mouse. Uma vez decidido, vai até lá.
    let want_company = cat.clock < cat.seek_until
        || (cat.needs.attention > 0.6 && chance(0.4) && {
            cat.seek_until = cat.clock + 30.0;
            true
        });
    if !spree
        && !quiet
        && aw.idle > SEEK_IDLE
        && aw.idle < AWAY_AFTER_SECS
        && want_company
        && seek_cursor(cat, cur, world)
    {
        return;
    }
    cat.seek_until = 0.0;
    // Companheiro: vem pra janela onde o dono está trabalhando, igual gato
    // que sobe na mesa. Digitando, vem com mais vontade.
    let work = work_surface(world);
    let mut spree = spree;
    if work.is_some_and(|w| w.key == cur.key) && spree {
        // Chegou na janela do dono: para de pular de janela em janela.
        cat.spree = 0;
        spree = false;
    }
    if let Some(wk) = work {
        let p = if aw.typing_in == Some(wk.key) {
            0.8
        } else {
            0.6
        };
        if !spree && cur.key != wk.key && chance(p) && go_toward(cat, cur, world, wk.key) {
            cat.run = cat.run && !quiet;
            return;
        }
    }
    // Acabou de ser pego no colo (ou acordou): se limpa.
    if !spree && cat.needs.groom > 0.8 && chance(0.6) {
        return groom(cat);
    }
    // Solto, ele prefere ficar no monitor onde está o mouse.
    let h = world.home;
    if let Some(h) = h {
        if !spree
            && (cat.x < h.x1 || cat.x > h.x2)
            && chance(0.85)
            && route_to(
                cat,
                cur,
                world,
                Goal {
                    key: Some(h.key),
                    x: (h.x1 + h.x2) / 2.0,
                    y: h.y,
                },
            )
        {
            return;
        }
    }
    // O resto é sorteado, mas com peso pelas necessidades: entediado ele
    // explora, com vontade de brincar ele brinca, cansado ele descansa.
    // Com o dono assistindo alguma coisa, fica quietinho.
    #[derive(Clone, Copy)]
    enum Do {
        Rest,
        Groom,
        Play,
        Explore,
    }
    let n = cat.needs;
    let pick = if spree {
        Some(Do::Explore)
    } else {
        weighted(&[
            (
                Do::Rest,
                if quiet {
                    0.45
                } else {
                    e.rest * (0.5 + 1.5 * cat.tired)
                },
            ),
            (Do::Groom, GROOM * (0.3 + 2.0 * n.groom)),
            (
                Do::Play,
                if quiet {
                    0.0
                } else {
                    e.play * (0.3 + 1.7 * n.play)
                },
            ),
            (
                Do::Explore,
                if cat.climb {
                    e.jump
                        * (0.4 + 1.2 * n.curiosity)
                        * if quiet { 0.15 } else { 1.0 }
                        // Já na janela do dono, quase não sai dela.
                        * if work.is_some_and(|w| w.key == cur.key) { 0.1 } else { 1.0 }
                } else {
                    0.0
                },
            ),
        ])
    };
    match pick {
        Some(Do::Rest) => {
            // Só deita um pouco para descansar, sem dormir: de esfinge ou
            // esparramado.
            if chance(SPRAWL) {
                cat.target = None;
                return cat.go(St::Sprawl, rnd_range(5.0, 12.0));
            }
            // Com o dono vendo filme, um pouco cansado já cochila.
            return lie_down(cat, quiet && cat.tired > 0.35);
        }
        Some(Do::Groom) => return groom(cat),
        Some(Do::Play) => {
            cat.play = rnd_range(3.0, 7.0).floor() as i32;
            return start_play_move(cat, cur, world);
        }
        Some(Do::Explore) => {
            // Numa sequência de pulos ele emenda um no outro, de janela em janela.
            let mut j = smart_jump(cat, cur, world);
            // No monitor do mouse, não pula para fora dele.
            if let (Some(jj), Some(h)) = (j, h) {
                if cat.x >= h.x1 && cat.x <= h.x2 && (jj.land.x < h.x1 || jj.land.x > h.x2) {
                    j = None;
                }
            }
            if let Some(j) = j {
                cat.spree = if spree {
                    cat.spree - 1
                } else {
                    rnd_range(0.0, e.spree).floor() as i32
                };
                Needs::ease(&mut cat.needs.curiosity, 0.12);
                cat.target = Some(j.into());
                cat.run = !quiet && (spree || (j.x - cat.x).abs() > 40.0 * cat.scale);
                return cat.go(St::Rise, if spree { 0.08 } else { 0.16 });
            }
        }
        None => {}
    }
    cat.spree = 0;
    if quiet && chance(0.75) {
        // Assistindo junto: fica sentadinho.
        cat.target = None;
        return cat.go(St::Sit, rnd_range(8.0, 20.0));
    }
    cat.target = Some(Target::at(calm_spot(cat, cur, world)));
    cat.run = !quiet && chance(e.run);
    cat.go(St::Rise, 0.16);
}

/// No modo companheiro, a superfície em cima da janela onde o dono está
/// trabalhando (se ela tiver espaço em cima e não estiver tocando vídeo).
fn work_surface(world: &World) -> Option<Surface> {
    let aw = &world.aware;
    let k = aw.work.filter(|_| aw.follow)?;
    if !aw.ok(k) {
        return None;
    }
    world
        .surfaces
        .iter()
        .filter(|o| o.key == k)
        .max_by(|a, b| (a.x2 - a.x1).total_cmp(&(b.x2 - b.x1)))
        .copied()
}

/// Companheiro: chance, a cada decisão com a bolinha parada fora da janela
/// do dono, de levar ela na boca pra lá.
const FOLLOW_BALL: f64 = 0.2;

fn groom(cat: &mut Cat) {
    cat.target = None;
    cat.needs.groom = 0.0;
    cat.go(St::Groom, rnd_range(2.5, 4.5));
}

/// Depois de quantos segundos parado o dono "está ali, mas quieto" e o gato
/// carente pode vir ficar perto do mouse.
const SEEK_IDLE: f64 = 3.0;
/// Raio (em pixels do desenho) em volta de onde o dono clicou que o gato evita.
const CLICK_ZONE: f64 = 45.0;
/// Com sono, chance de subir pro lugar mais alto antes de dormir, do nível 1
/// ao 5: os calmos quase sempre, os agitados às vezes (cochilam onde estão).
const HIGH_SLEEP: [f64; 5] = [0.9, 0.85, 0.6, 0.45, 0.35];
/// Chance de ir ver uma janela que acabou de abrir, do nível 1 ao 5.
const INSPECT: [f64; 5] = [0.25, 0.45, 0.65, 0.8, 0.9];

fn level(cat: &Cat) -> usize {
    (cat.energy.clamp(1, 5) - 1) as usize
}

/// Com sono: às vezes sobe pro lugar mais alto (do monitor onde está) e só
/// então dorme.
fn go_to_sleep(cat: &mut Cat, cur: &Surface, world: &World) {
    let s = cat.scale;
    if chance(HIGH_SLEEP[level(cat)]) {
        let inside = |x: f64| world.home.map_or(true, |h| x >= h.x1 && x <= h.x2);
        let here = inside(cat.x);
        let top = world
            .surfaces
            .iter()
            .filter(|o| {
                o.kind == Kind::Window
                    && o.x2 - o.x1 >= 24.0 * s
                    && world.aware.ok(o.key)
                    && (!here || inside((o.x1 + o.x2) / 2.0))
            })
            .min_by(|a, b| a.y.total_cmp(&b.y))
            .copied();
        if let Some(top) = top {
            if top.y < cur.y - 8.0 * s && top.key != cur.key {
                return start_trip(cat, cur, world, None, false, Then::Sleep, Some(top.key));
            }
        }
    }
    lie_down(cat, true)
}

/// Um pulo ou escalada para um lugar bom: nada de janela tocando vídeo, da
/// janela em que o dono digita, nem de perto de onde ele está clicando.
fn smart_jump(cat: &Cat, cur: &Surface, world: &World) -> Option<Opt> {
    let s = cat.scale;
    let aw = &world.aware;
    let opts: Vec<(Opt, f64)> =
        jump_options(cat, cur, &world.surfaces, &world.bounds, &world.screens)
            .into_iter()
            .filter(|o| o.w > 0.0 && o.land.key.map_or(true, |k| aw.ok(k)))
            .map(|o| {
                let near = aw.click_dist(o.land.x, o.land.y) < CLICK_ZONE * s;
                (o, if near { o.w * 0.1 } else { o.w })
            })
            .collect();
    let total: f64 = opts.iter().map(|o| o.1).sum();
    if opts.is_empty() || total <= 0.0 {
        return None;
    }
    let mut r = rnd() * total;
    for (o, w) in &opts {
        r -= w;
        if r <= 0.0 {
            return Some(*o);
        }
    }
    opts.last().map(|o| o.0)
}

/// Um lugar para passear na superfície atual, longe dos cliques do dono.
fn calm_spot(cat: &Cat, cur: &Surface, world: &World) -> f64 {
    let aw = &world.aware;
    let mut best = random_spot(cat, cur);
    if aw.clicks.is_empty() {
        return best;
    }
    let mut far = aw.click_dist(best, cur.y);
    for _ in 0..5 {
        if far >= CLICK_ZONE * cat.scale {
            break;
        }
        let x = random_spot(cat, cur);
        let d = aw.click_dist(x, cur.y);
        if d > far {
            best = x;
            far = d;
        }
    }
    best
}

/// Abriu uma janela: o gato pode ficar curioso e ir ver. Dormindo, sendo
/// carregado ou com o dono longe, nem liga.
pub fn notice(cat: &mut Cat, key: Key) {
    if cat.away || matches!(cat.st, St::Sleep | St::Loaf | St::Held) {
        return;
    }
    let p = INSPECT[level(cat)] * (0.6 + 0.6 * cat.needs.curiosity).min(1.0);
    if !chance(p) {
        return;
    }
    Needs::bump(&mut cat.needs.curiosity, 0.2);
    cat.inspect = Some((key, cat.clock + 30.0));
    // Para o que está fazendo (sentado, se limpando) para ir logo.
    if matches!(cat.st, St::Sit | St::Groom | St::Sprawl) && cat.dur - cat.t > 1.2 {
        cat.dur = cat.t + rnd_range(0.3, 1.2);
    }
}

/// Indo ver a janela nova. Devolve false se não tem nada para ver.
fn inspect_step(cat: &mut Cat, cur: &Surface, world: &World) -> bool {
    let Some((k, until)) = cat.inspect else {
        return false;
    };
    if cat.clock > until || !world.aware.ok(k) {
        cat.inspect = None;
        return false;
    }
    if cur.key == k {
        // Chegou: dá uma volta farejando em cima dela.
        cat.inspect = None;
        Needs::ease(&mut cat.needs.curiosity, 0.4);
        cat.target = Some(Target::at(random_spot(cat, cur)));
        cat.run = false;
        cat.go(St::Rise, 0.1);
        return true;
    }
    if go_toward(cat, cur, world, k) {
        return true;
    }
    cat.inspect = None;
    false
}

/// Carente: vai até a superfície logo abaixo do mouse e senta do lado.
fn seek_cursor(cat: &mut Cat, cur: &Surface, world: &World) -> bool {
    let Some((cx, cy)) = world.cursor else {
        return false;
    };
    let s = cat.scale;
    let below = world
        .surfaces
        .iter()
        .filter(|o| {
            cx >= o.x1
                && cx <= o.x2
                && o.y >= cy - 4.0 * s
                && o.y - cy < 260.0 * s
                && world.aware.ok(o.key)
        })
        .min_by(|a, b| a.y.total_cmp(&b.y))
        .copied();
    let Some(b) = below else {
        return false;
    };
    if b.key == cur.key && (b.y - cur.y).abs() < 2.0 {
        let side = if cat.x < cx { -1.0 } else { 1.0 };
        let m = TUNING.edge_margin * s;
        let tx = (cx + side * 12.0 * s).clamp(cur.x1 + m, cur.x2 - m);
        if (tx - cat.x).abs() < 6.0 * s {
            // Chegou: senta (ou deita) do lado, olhando pro mouse.
            Needs::ease(&mut cat.needs.attention, 0.5);
            cat.seek_until = 0.0;
            if sign(cx - cat.x) != 0.0 {
                cat.face = sign(cx - cat.x);
            }
            cat.target = None;
            if chance(0.4) {
                return {
                    lie_down(cat, false);
                    true
                };
            }
            cat.go(St::Sit, rnd_range(6.0, 14.0));
            return true;
        }
        cat.target = Some(Target::at(tx));
        cat.run = false;
        cat.go(St::Rise, 0.12);
        return true;
    }
    go_toward(cat, cur, world, b.key)
}

/// De meio em meio segundo, parado, ele olha em volta: janela tocando vídeo
/// embaixo dele ou o dono clicando do lado. Se incomoda, sai.
fn look_around(cat: &mut Cat, cur: &Surface, world: &World) -> bool {
    cat.look_at = cat.clock + 0.5;
    if cat.trip.is_some() || cat.go_back.is_some() || cat.stay {
        return false;
    }
    let s = cat.scale;
    let aw = &world.aware;
    let noisy = aw.noisy.contains(&cur.key);
    if matches!(cat.st, St::Sleep | St::Loaf) {
        // Dormindo, só o vídeo embaixo dele acorda (digitar e clicar não).
        if noisy {
            cat.go(St::Wake, 0.4);
            return true;
        }
        return false;
    }
    let clicks = aw.click_dist(cat.x, cat.y - 6.0 * s) < CLICK_ZONE * 0.7 * s;
    if !(noisy || clicks) {
        return false;
    }
    cat.play = 0;
    cat.spree = 0;
    cat.seek_until = 0.0;
    if noisy || chance(0.5) {
        if let Some(j) = smart_jump(cat, cur, world) {
            cat.target = Some(j.into());
            cat.run = false;
            cat.go(St::Rise, 0.2);
            return true;
        }
    }
    let x = calm_spot(cat, cur, world);
    if (x - cat.x).abs() < 4.0 * s {
        return false;
    }
    cat.target = Some(Target::at(x));
    cat.run = false;
    cat.go(St::Rise, 0.2);
    true
}

fn start_play_move(cat: &mut Cat, cur: &Surface, world: &World) {
    let s = cat.scale;
    // Às vezes ele "caça" o ponteiro do mouse, se estiver por perto.
    let x = match world.cursor {
        Some((cx, cy))
            if chance(0.5)
                && (cy - (cur.y - 6.0 * s)).abs() < 30.0 * s
                && cx > cur.x1
                && cx < cur.x2 =>
        {
            cx.clamp(cur.x1 + 6.0 * s, cur.x2 - 6.0 * s)
        }
        _ => random_spot(cat, cur),
    };
    cat.target = Some(Target {
        x,
        pounce: true,
        ..Default::default()
    });
    cat.run = true;
    cat.go(St::Rise, 0.12);
}

/// Bote: pulinho para frente na mesma superfície.
fn pounce(cat: &mut Cat, cur: &Surface) {
    let s = cat.scale;
    let m = TUNING.edge_margin * s;
    let x1 = (cat.x + cat.face * rnd_range(14.0, 24.0) * s).clamp(cur.x1 + m, cur.x2 - m);
    cat.play = (cat.play - 1).max(0);
    Needs::ease(&mut cat.needs.play, 0.1);
    cat.launch(x1, cur.y, TUNING.hop_arc * s);
    cat.pouncing = true;
}

pub fn grab(cat: &mut Cat, by: By) {
    // Pego parado numa superfície: lembra de onde. Pego no meio de um
    // arremesso, continua querendo voltar para o lugar de antes.
    cat.grabbed_from = match cat.surf_key {
        Some(key) if !cat.st.busy() => Some(GoBack {
            key,
            dx: cat.x - cat.surf_x1,
            steps: 0,
        }),
        _ => cat.go_back.or(cat.grabbed_from),
    };
    cat.go_back = None;
    // Colo: matou a saudade, mas agora precisa se ajeitar.
    cat.needs.attention = 0.0;
    Needs::bump(&mut cat.needs.groom, 0.9);
    cat.seek_until = 0.0;
    cat.inspect = None;
    cat.hold = Some(Hold {
        by,
        x: cat.x,
        y: cat.y,
        vx: 0.0,
        vy: 0.0,
        shear: 0.0,
        px: None,
        py: 0.0,
    });
    cat.surf_key = None;
    cat.target = None;
    cat.wall = None;
    cat.ceil = None;
    cat.play = 0;
    cat.spree = 0;
    cat.trip = None;
    cat.go(St::Held, 1.0);
}

pub fn release(cat: &mut Cat) {
    let Some(h) = cat.hold.take() else { return };
    let lim = TUNING.max_throw;
    cat.vx = h.vx.clamp(-lim, lim);
    cat.vy = h.vy.clamp(-lim, lim * 0.5);
    // Solto pelo cangote, os pés ficam uns pixels abaixo da mão.
    cat.x = h.x;
    cat.y = h.y + (if h.by == By::Scruff { 10.0 } else { 3.0 }) * cat.scale;
    // Jogado (e não só colocado em outro lugar): volta correndo para onde
    // estava, como gato brincando na cama.
    let thrown = cat.vx.hypot(cat.vy) > THROWN * cat.scale;
    cat.go_back = if thrown {
        cat.grabbed_from.take()
    } else {
        None
    };
    cat.grabbed_from = None;
    cat.go(St::Air, 1.0);
}

/// Velocidade (pixels do desenho por segundo) a partir da qual soltar o gato
/// conta como jogar.
pub const THROWN: f64 = 70.0;

/// Um passo da volta depois de ser jogado. Devolve false se não tem mais o
/// que fazer (chegou, ou não tem como chegar).
fn go_back_step(cat: &mut Cat, cur: &Surface, world: &World) -> bool {
    let s = cat.scale;
    let Some(mut g) = cat.go_back else {
        return false;
    };
    g.steps += 1;
    cat.go_back = Some(g);
    if g.steps > 30 {
        cat.go_back = None;
        return false;
    }
    if cur.key == g.key {
        cat.go_back = None;
        let m = TUNING.edge_margin * s;
        let x = (cur.ox + g.dx).clamp(cur.x1 + m, cur.x2 - m);
        if (x - cat.x).abs() < 4.0 * s {
            return false;
        }
        cat.target = Some(Target::at(x));
        cat.run = true;
        cat.go(St::Rise, 0.05);
        return true;
    }
    if !go_toward(cat, cur, world, g.key) {
        cat.go_back = None;
        return false;
    }
    cat.run = true;
    true
}

/// Toque rápido no gato (sem arrastar).
pub fn poke(cat: &mut Cat) {
    Needs::ease(&mut cat.needs.attention, 0.3);
    if matches!(cat.st, St::Sleep | St::Loaf) {
        return cat.go(St::Wake, 0.3);
    }
    if cat.st.busy() {
        return;
    }
    // Susto: pulinho no lugar.
    let (x, y) = (cat.x, cat.y);
    cat.launch(x, y, 5.0 * cat.scale);
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Command {
    Ball,
    Play,
    Sleep,
}

pub fn command(cat: &mut Cat, what: Command) {
    if cat.st.busy() {
        return;
    }
    match what {
        Command::Ball => {
            cat.play = 0;
            cat.target = None;
            cat.go(St::Sit, 0.3);
        }
        Command::Play => {
            cat.play = rnd_range(4.0, 8.0).floor() as i32;
            cat.go(St::Sit, 0.0);
        }
        Command::Sleep => {
            cat.play = 0;
            cat.tired = cat.tired.max(0.8);
            lie_down(cat, true);
        }
    }
}

/// Avança a simulação. A bolinha, quando existe, vem separada do mundo porque
/// o gato mexe nela (tapas, botes).
pub fn step(cat: &mut Cat, dt: f64, world: &World, mut ball: Option<&mut Ball>) {
    step_inner(cat, dt, world, ball.as_deref_mut());
    carry(cat, world, ball);
}

/// A bolinha na boca: pega, leva junto e solta.
fn carry(cat: &mut Cat, world: &World, ball: Option<&mut Ball>) {
    let s = cat.scale;
    let Some(b) = ball else {
        if cat.trip.is_some_and(|t| t.fetch) {
            cat.trip = Some(Trip {
                fetch: false,
                carrying: false,
                ..cat.trip.unwrap()
            });
        }
        cat.drop_ball = false;
        return;
    };
    let carrying = cat.trip.is_some_and(|t| t.carrying);
    if carrying && b.st != BallSt::Carried {
        if b.hold.is_some() || b.key.is_none() && b.st != BallSt::Roll {
            // Pegaram a bolinha dele: desiste de levar.
            cat.trip = Some(Trip {
                fetch: false,
                carrying: false,
                ..cat.trip.unwrap()
            });
        } else {
            b.st = BallSt::Carried;
            b.key = None;
            b.vx = 0.0;
            b.vy = 0.0;
        }
    }
    if b.st != BallSt::Carried {
        cat.drop_ball = false;
        return;
    }
    let dropping = cat.drop_ball || cat.st == St::Held || !cat.trip.is_some_and(|t| t.carrying);
    // Na boca: a bolinha fica por cima do focinho, meio dentro da cabeça
    // (ou acima dela, escalando). `b.y` é a base da bolinha.
    let r = 2.5 * b.scale;
    let (mx, my) = match cat.st {
        St::Climb => (cat.x - cat.face * 2.5 * s, cat.y - 12.5 * s + r),
        St::Ceiling => (cat.x + cat.face * 5.0 * s, cat.y + 5.5 * s + r),
        _ => (cat.x + cat.face * 5.0 * s, cat.y - 5.5 * s + r),
    };
    b.x = mx;
    b.y = my;
    if dropping {
        cat.drop_ball = false;
        if let Some(sf) = cat
            .surf_key
            .and_then(|k| world.surfaces.iter().find(|o| o.key == k))
        {
            b.x = b.x.clamp(sf.x1 + 3.0 * s, sf.x2 - 3.0 * s);
            b.y = sf.y - 1.0 * s;
        }
        b.st = BallSt::Air;
        b.gentle = true;
        b.vx = 0.0;
        b.vy = 0.0;
        b.key = None;
    }
}

/// Modo Automático: o dono saiu de perto (ou voltou).
pub fn set_away(cat: &mut Cat, away: bool) {
    if cat.away && !away && cat.st == St::Sleep {
        // Voltou: acorda daqui a pouco.
        cat.dur = cat.dur.min(cat.t + rnd_range(2.0, 8.0));
    }
    if cat.away && !away && cat.stay {
        // Estava de esfinge esperando: levanta daqui a pouco.
        cat.stay = false;
        cat.dur = cat.dur.min(cat.t + rnd_range(1.0, 4.0));
    }
    cat.away = away;
}

fn step_inner(cat: &mut Cat, dt: f64, world: &World, mut ball: Option<&mut Ball>) {
    let s = cat.scale;
    let g = TUNING.gravity * s;
    cat.t += dt;
    cat.clock += dt;
    cat.needs.grow(
        dt,
        cat.energy,
        cat.st == St::Sleep,
        cat.away,
        world.aware.quiet,
    );
    if !matches!(cat.st, St::Sleep | St::Loaf) {
        // Acordado, vai cansando; correndo, pulando e escalando cansa mais.
        let busy = if cat.run || matches!(cat.st, St::Air | St::Climb | St::Ceiling | St::Crouch) {
            1.6
        } else {
            1.0
        };
        cat.tired = (cat.tired + (busy * dt) / cat.e().awake).min(1.2);
    }

    if cat.st == St::Held {
        let t = cat.t;
        let h = cat.hold.as_mut().unwrap();
        if let Some(px) = h.px {
            let ivx = (h.x - px) / dt.max(1e-3);
            let ivy = (h.y - h.py) / dt.max(1e-3);
            h.vx = h.vx * 0.6 + ivx * 0.4;
            h.vy = h.vy * 0.6 + ivy * 0.4;
        }
        h.px = Some(h.x);
        h.py = h.y;
        // As pernas e o rabo ficam para trás quando o mouse mexe, e balançam.
        let want = (-h.vx / (60.0 * s)).clamp(-3.0, 3.0) + (t * 3.0).sin() * 0.4;
        h.shear += (want - h.shear) * (dt * 10.0).min(1.0);
        let (x, y) = (h.x, h.y);
        cat.x = x;
        cat.y = y;
        cat.frame = "hang";
        return;
    }

    if cat.st == St::Air {
        let py = cat.y;
        cat.vy += g * dt;
        cat.x += cat.vx * dt;
        cat.y += cat.vy * dt;
        let b = world.bounds;
        if cat.x < b.x1 + 4.0 * s || cat.x > b.x2 - 4.0 * s {
            cat.x = cat.x.clamp(b.x1 + 4.0 * s, b.x2 - 4.0 * s);
            cat.vx = -cat.vx * 0.3;
        }
        if cat.vx.abs() > 5.0 {
            cat.face = if cat.vx > 0.0 { 1.0 } else { -1.0 };
        }
        cat.frame = if cat.vy < 0.0 { "leap" } else { "fall" };
        if let Some(wall) = cat.wall {
            if let Some(at) = wall.cling_at {
                if cat.t >= at {
                    // Agarrou na lateral da janela.
                    if let Some(w) = wall_of(wall.key, wall.screen, wall.side, world) {
                        cat.wall = Some(Wall {
                            cling_at: None,
                            ..wall
                        });
                        cat.x = w.x;
                        cat.face = wall.side;
                        cat.vx = 0.0;
                        cat.vy = 0.0;
                        cat.dist = 0.0;
                        cat.go(St::Climb, 1.0);
                        return;
                    }
                    cat.wall = None;
                }
            }
        }
        if cat.vy > 0.0 {
            // Pousa na primeira superfície que cruzou de cima para baixo.
            let mut land: Option<Surface> = None;
            for sf in &world.surfaces {
                if cat.x < sf.x1 || cat.x > sf.x2 {
                    continue;
                }
                if sf.y < py - 0.5 || sf.y > cat.y {
                    continue;
                }
                if land.map_or(true, |l| sf.y < l.y) {
                    land = Some(*sf);
                }
            }
            if land.is_none() && cat.y >= b.bottom {
                land = Some(Surface::plain(
                    Key::Floor,
                    Kind::Ground,
                    b.x1,
                    b.x2,
                    b.bottom,
                ));
            }
            if let Some(l) = land {
                cat.wall = None;
                if let Some(bl) = ball.as_deref_mut() {
                    if bl.hold.is_none()
                        && bl.key == Some(l.key)
                        && (bl.x - cat.x).abs() < 6.0 * cat.scale
                    {
                        if cat.trap {
                            // Bote certeiro: prende a bolinha com as patas.
                            bl.vx = 0.0;
                        } else {
                            // Caiu de mau jeito em cima dela: ela escapa rolando.
                            bl.vx = (if bl.x >= cat.x { 1.0 } else { -1.0 })
                                * rnd_range(40.0, 120.0)
                                * cat.e().bat_power;
                        }
                    }
                }
                cat.trap = false;
                cat.y = l.y;
                cat.surf_key = Some(l.key);
                cat.surf_x1 = l.ox;
                cat.vx = 0.0;
                cat.vy = 0.0;
                if cat.pouncing {
                    cat.pouncing = false;
                    cat.go(St::Land, 0.18);
                } else {
                    cat.go(St::Land, 0.3);
                }
            }
        }
        return;
    }

    if cat.st == St::Climb {
        if cat.wall.is_none() {
            cat.go(St::Air, 1.0);
        } else {
            climb_step(cat, dt, world);
        }
        return;
    }

    if cat.st == St::Ceiling {
        if cat.ceil.is_none() {
            cat.go(St::Air, 1.0);
        } else {
            ceiling_step(cat, dt, world);
        }
        return;
    }

    // Daqui para baixo o gato está apoiado em alguma superfície.
    let Some(cur) = cat.current_surface(&world.surfaces) else {
        // A janela sumiu, minimizou ou saiu de baixo dele: cai.
        cat.surf_key = None;
        cat.vx = 0.0;
        cat.vy = 0.0;
        cat.go(St::Air, 1.0);
        return;
    };
    // Anda junto com a janela.
    if cur.ox != cat.surf_x1 {
        let d = cur.ox - cat.surf_x1;
        if d.abs() < 400.0 {
            cat.x += d;
        }
        cat.surf_x1 = cur.ox;
    }
    cat.y = cur.y;
    cat.x = cat.x.clamp(cur.x1, cur.x2);
    cat.on_window = cur.kind == Kind::Window;

    // Parado, de vez em quando olha em volta: vídeo, teclado, cliques.
    // (Brincando de bolinha com o dono, ele não liga.)
    if cat.clock >= cat.look_at
        && ball.is_none()
        && matches!(
            cat.st,
            St::Sit | St::Groom | St::Sprawl | St::Loaf | St::Sleep | St::Stretch
        )
        && look_around(cat, &cur, world)
    {
        return;
    }

    match cat.st {
        St::Sit => {
            cat.frame = if (cat.t * 1.3).floor() as i64 % 5 == 4 {
                "sit_b"
            } else {
                "sit_a"
            };
            let mut now = cat.t > cat.dur;
            if let Some(b) = ball.as_deref() {
                // Fica de olho na bolinha (também na mão do dono).
                if b.st != BallSt::Carried && (b.x - cat.x).abs() > 2.0 * s {
                    cat.face = if b.x > cat.x { 1.0 } else { -1.0 };
                }
                if b.hold.is_some() {
                    // Do nível 3 pra cima ele não aguenta ficar só olhando.
                    now |= cat.e().hunt && cat.t > 0.15;
                } else if b.key.is_some() && !ball_on(Some(b), &cur) && cat.t > cat.e().react {
                    now = true;
                }
            }
            if now {
                decide(cat, &cur, world, ball.as_deref());
            }
        }
        St::Beg => {
            let Some(b) = ball.as_deref().filter(|b| b.hold.is_some()) else {
                // Soltaram a bolinha: volta a ser gato normal.
                cat.go(St::Sit, 0.1);
                return;
            };
            let dx = b.x - cat.x;
            if dx.abs() > 2.0 * s {
                cat.face = sign(dx);
            }
            // Bolinha ao alcance: tapinhas no ar.
            let reach = cat.y - b.y < 40.0 * s;
            cat.frame = if reach && (cat.t * 7.0).floor() as i64 % 2 == 1 {
                "beg2"
            } else {
                "beg1"
            };
            if dx.abs() > 14.0 * s || cat.t > cat.dur {
                decide(cat, &cur, world, Some(b));
            }
        }
        St::Rise => {
            cat.frame = "rise";
            if cat.t > cat.dur {
                cat.go(St::Move, 1.0);
            }
        }
        St::Move => {
            let Some(mut tgt) = cat.target else {
                cat.go(St::Sit, rnd_range(2.0, 5.0));
                return;
            };
            if tgt.ball {
                let b = ball.as_deref();
                if !ball_on(b, &cur) {
                    cat.target = None;
                    cat.go(St::Sit, 0.2);
                    return;
                }
                let b = b.unwrap();
                // A bolinha rolou: corrige o rumo.
                tgt.x = b.x - (if b.x >= cat.x { 1.0 } else { -1.0 }) * 8.0 * s;
                cat.target = Some(tgt);
                if (b.x - cat.x).abs() < 11.0 * s {
                    cat.face = if b.x >= cat.x { 1.0 } else { -1.0 };
                    if cur.kind == Kind::Window {
                        // Em cima da janela ele pensa antes de bater.
                        cat.target = None;
                        cat.go(St::Sit, 0.05);
                        return;
                    }
                    cat.target = Some(Target {
                        x: cat.x,
                        pounce: true,
                        bat: true,
                        ..Default::default()
                    });
                    cat.go(St::Crouch, rnd_range(0.2, 0.45));
                    return;
                }
            }
            // Para pular ou escalar ele pode ir até a beirada.
            let m = if tgt.jump.is_some() || tgt.climb.is_some() {
                s
            } else {
                TUNING.edge_margin * s
            };
            let tx = tgt.x.clamp(cur.x1 + m, cur.x2 - m);
            let dx = tx - cat.x;
            if dx.abs() > 0.5 {
                cat.face = if dx > 0.0 { 1.0 } else { -1.0 };
            }
            let sp = (if cat.run {
                TUNING.run_speed
            } else {
                TUNING.walk_speed
            }) * s
                * cat.e().speed;
            let mv = dx.abs().min(sp * dt);
            cat.x += sign(dx) * mv;
            cat.dist += mv / s;
            cat.frame = if cat.run {
                ["run1", "run2", "run3", "run4"][((cat.dist / 3.4).floor() as usize) % 4]
            } else {
                ["walk1", "walk2", "walk3", "walk4"][((cat.dist / 2.2).floor() as usize) % 4]
            };
            if (tx - cat.x).abs() < 0.5 {
                if let Some(c) = tgt.climb {
                    cat.target = None;
                    cat.face = c.side;
                    if c.gap > 2.0 * s {
                        cat.target = Some(tgt);
                        cat.go(St::Crouch, rnd_range(0.3, 0.5));
                    } else {
                        start_climb(cat, c, world);
                    }
                } else if let Some(j) = tgt.jump {
                    cat.face = if j.x >= cat.x { 1.0 } else { -1.0 };
                    cat.go(St::Crouch, rnd_range(0.35, 0.6));
                } else if tgt.pounce {
                    cat.go(St::Crouch, rnd_range(0.3, 0.55));
                } else if cat.trip.is_some() || ball.as_deref().is_some_and(|b| b.hold.is_some()) {
                    // Indo para o alto, ou atrás da bolinha na mão do dono.
                    cat.target = None;
                    cat.go(St::Sit, 0.12);
                } else {
                    cat.target = None;
                    let run = cat.run;
                    let sit = cat.e().sit;
                    cat.go(
                        if run { St::Stop } else { St::Sit },
                        if run { 0.22 } else { rnd_range(sit.0, sit.1) },
                    );
                }
            }
        }
        St::Stop => {
            cat.frame = if cat.t < 0.1 { "run4" } else { "rise" };
            if cat.t > cat.dur {
                let sit = cat.e().sit;
                cat.go(St::Sit, rnd_range(sit.0, sit.1));
            }
        }
        St::Crouch => {
            // Rebola o bumbum antes de pular.
            cat.frame = if (cat.t * 9.0).floor() as i64 % 2 != 0 {
                "crouch1"
            } else {
                "crouch2"
            };
            if cat.t > cat.dur {
                let tgt = cat.target.take();
                match tgt {
                    Some(t) if t.hop_to.is_some() => {
                        cat.launch(t.hop_to.unwrap(), cur.y, t.arc);
                        cat.pouncing = true;
                        cat.trap = t.trap;
                    }
                    Some(t) if t.climb.is_some() => start_climb(cat, t.climb.unwrap(), world),
                    Some(t) if t.jump.is_some() => {
                        let j = t.jump.unwrap();
                        cat.launch(j.x, j.y, j.arc);
                    }
                    Some(t) if t.soft => {
                        bat_ball(cat, ball.as_deref_mut(), true);
                        cat.go(St::Swat, 0.28);
                    }
                    _ => {
                        if tgt.map_or(false, |t| t.bat) {
                            bat_ball(cat, ball.as_deref_mut(), false);
                        }
                        pounce(cat, &cur);
                    }
                }
            }
        }
        St::Land => {
            cat.frame = if cat.t < cat.dur * 0.4 {
                "fall"
            } else {
                "run4"
            };
            if cat.t > cat.dur {
                if cat.trip.is_some()
                    || cat.go_back.is_some()
                    || ball.as_deref().is_some_and(|b| b.hold.is_some())
                {
                    cat.go(St::Sit, 0.12);
                } else if ball
                    .as_deref()
                    .map_or(false, |b| b.key.is_some() && b.hold.is_none())
                {
                    cat.go(St::Sit, 0.2);
                } else if cat.play > 0 {
                    start_play_move(cat, &cur, world);
                } else {
                    let sit = cat.e().sit;
                    let d = if cat.spree > 0 {
                        rnd_range(0.25, 0.8)
                    } else {
                        rnd_range(sit.0, sit.1)
                    };
                    cat.go(St::Sit, d);
                }
            }
        }
        St::Loaf | St::Sleep => {
            // Bolinha voando ou na mão de alguém acorda o gato.
            // (A que ele mesmo soltou da boca não conta.)
            if ball.as_deref().map_or(false, |b| {
                b.hold.is_some() || (b.st == BallSt::Air && !b.gentle)
            }) {
                cat.go(St::Wake, 0.25);
                return;
            }
            if cat.st == St::Sleep {
                cat.frame = if (cat.t * 0.9).floor() as i64 % 2 != 0 {
                    "sleep2"
                } else {
                    "sleep1"
                };
                // Dormindo, o cansaço vai embora até acordar descansado.
                cat.tired = (cat.tired - (cat.sleep_from / cat.dur.max(1.0)) * dt).max(0.0);
                // Com o dono longe, continua dormindo.
                if cat.t > cat.dur && !cat.away {
                    cat.go(St::Wake, 0.4);
                }
                return;
            }
            // De esfinge, de vez em quando mexe a pontinha do rabo.
            cat.frame = if (cat.t * 0.8).floor() as i64 % 6 == 5 {
                "loaf2"
            } else {
                "loaf"
            };
            if cat.stay && cat.away {
                return; // espera o dono voltar
            }
            if cat.t > cat.dur {
                if cat.to_sleep || cat.tired > 0.6 {
                    let e = cat.e();
                    cat.sleep_from = cat.tired.max(0.3);
                    let d = e.sleep_full * cat.sleep_from * rnd_range(0.7, 1.3);
                    cat.go(St::Sleep, d);
                } else {
                    cat.go(St::Stretch, 1.0);
                }
            }
        }
        St::Swat => {
            // Tapa rápido com a pata da frente.
            cat.frame = "stretch";
            if cat.t > cat.dur {
                cat.go(St::Sit, 0.15);
            }
        }
        St::Wake => {
            cat.frame = "loaf";
            if cat.t > cat.dur {
                // Acordou: daqui a pouco se limpa.
                Needs::bump(&mut cat.needs.groom, 0.35);
                cat.go(St::Stretch, 1.0);
            }
        }
        St::Groom | St::Sprawl => {
            // Bolinha voando ou na mão de alguém: para e presta atenção.
            if ball.as_deref().map_or(false, |b| {
                b.hold.is_some() || (b.st == BallSt::Air && !b.gentle)
            }) {
                cat.go(St::Sit, 0.2);
                return;
            }
            let left = cat.dur - cat.t;
            cat.frame = if cat.st == St::Groom {
                if cat.t < 0.3 || left < 0.3 {
                    "groom1"
                } else if (cat.t * 3.0).floor() as i64 % 2 == 0 {
                    "groom2"
                } else {
                    "groom3"
                }
            } else if cat.t < 0.15 || left < 0.15 {
                "lie1"
            } else if cat.t < 0.3 || left < 0.3 {
                "lie2"
            } else if (cat.t * 0.9).floor() as i64 % 4 == 3 {
                "lie4"
            } else {
                "lie3"
            };
            if cat.t > cat.dur {
                cat.go(St::Sit, rnd_range(1.0, 2.5));
            }
        }
        St::Stretch => {
            cat.frame = "stretch";
            if cat.t > cat.dur {
                cat.go(St::Sit, rnd_range(2.0, 4.0));
            }
        }
        _ => cat.go(St::Sit, 2.0),
    }
}

/// O que precisa para desenhar o quadro atual.
pub fn pose(cat: &Cat) -> Pose {
    let face = if cat.face < 0.0 { -1 } else { 1 };
    match cat.st {
        St::Held => {
            let h = cat.hold.unwrap();
            Pose {
                frame: "hang",
                face,
                mode: if h.by == By::Scruff {
                    Mode::Scruff
                } else {
                    Mode::Tail
                },
                shear: js_round(h.shear * 10.0) / 10.0,
                zzz: -1,
            }
        }
        St::Climb => Pose {
            frame: cat.frame,
            face,
            mode: Mode::Climb,
            shear: 0.0,
            zzz: -1,
        },
        St::Ceiling => Pose {
            frame: cat.frame,
            face,
            mode: Mode::Ceiling,
            shear: 0.0,
            zzz: -1,
        },
        _ => Pose {
            frame: edge_frame(cat),
            face,
            mode: Mode::Stand,
            shear: 0.0,
            zzz: if cat.st == St::Sleep {
                (cat.t * 1.6).floor() as i32 % 4
            } else {
                -1
            },
        },
    }
}

/// Em cima de uma janela, sentado um tempinho ou deitado (às vezes), o rabo
/// pende e dá uma voltinha na frente da borda dela.
fn edge_frame(cat: &Cat) -> &'static str {
    let down = cat.on_window
        && match cat.st {
            St::Sit => cat.dur >= 1.5 && cat.t > 0.5,
            St::Loaf | St::Sleep | St::Wake => cat.tail_down,
            _ => false,
        };
    if !down {
        return cat.frame;
    }
    match cat.frame {
        "sit_a" => "sit_a_edge",
        "sit_b" => "sit_b_edge",
        "loaf" => "loaf_edge",
        "loaf2" => "loaf2_edge",
        "sleep1" => "sleep1_edge",
        "sleep2" => "sleep2_edge",
        f => f,
    }
}
