//! A casinha: um cômodo visto de cima, montado no Tiled, com o gato vivendo
//! dentro. Aqui fica a parte que não depende do sistema (mapa, caminho, o que
//! o gato faz e o desenho em pixels); a janela do Windows fica em
//! `win/casa.rs`.

use crate::layout::{Mode, Pose, Table};
use crate::rng::{chance, rnd, rnd_range};
use std::collections::VecDeque;

pub struct RoomData {
    pub name: &'static str,
    pub w: i32,
    pub h: i32,
    pub tile: i32,
    pub cols: i32,
    pub rows: i32,
    pub pal: &'static [u32],
    pub bg: &'static [u8],
    pub solid: &'static [u8],
    pub objects: &'static [ObjData],
    pub points: &'static [(&'static str, i32, i32)],
}

pub struct ObjData {
    pub name: &'static str,
    pub kind: &'static str,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    /// Altura do pé (o que ocupa o chão) dita no mapa, ou -1.
    pub foot: i32,
    pub px: &'static [u8],
}

include!(concat!(env!("OUT_DIR"), "/casa.rs"));

/// O exe tem pelo menos um cômodo.
pub fn available() -> bool {
    !ROOMS.is_empty()
}

/// Pixel opaco: 0xFF_RRGGBB. Transparente: 0.
fn unpack(data: &[u8], pal: &[u32], n: usize) -> Vec<u32> {
    let mut out = Vec::with_capacity(n);
    for ch in data.chunks_exact(3) {
        let run = ch[0] as usize + 1;
        let i = u16::from_le_bytes([ch[1], ch[2]]) as usize;
        let v = if i == 0 { 0 } else { 0xff00_0000 | pal[i] };
        out.extend(std::iter::repeat(v).take(run));
    }
    out.resize(n, 0);
    out
}

/// Lado de cada célula da grade de caminhos, em pixels do mapa.
pub const CELL: i32 = 4;

pub struct Obj {
    pub data: &'static ObjData,
    pub px: Vec<u32>,
    /// Retângulo do chão que ele ocupa (x0, y0, x1, y1), se ocupa.
    pub foot: Option<(i32, i32, i32, i32)>,
    /// Linha usada para saber quem fica na frente.
    pub depth: i32,
}

pub struct Room {
    pub data: &'static RoomData,
    pub bg: Vec<u32>,
    pub objs: Vec<Obj>,
    pub gw: i32,
    pub gh: i32,
    pub free: Vec<bool>,
}

fn is_bed(name: &str) -> bool {
    name.starts_with("caminha")
}

impl Room {
    pub fn new(data: &'static RoomData) -> Room {
        let bg = unpack(data.bg, data.pal, (data.w * data.h) as usize);
        let objs: Vec<Obj> = data
            .objects
            .iter()
            .map(|o| {
                let px = unpack(o.px, data.pal, (o.w * o.h) as usize);
                let bed = is_bed(o.name);
                let foot = if bed || o.kind == "livre" {
                    None
                } else {
                    let f = if o.foot >= 0 {
                        o.foot
                    } else {
                        ((o.h as f64 * 0.42).round() as i32).clamp(6, o.h)
                    };
                    (f > 0).then_some((o.x + 1, o.y + o.h - f, o.x + o.w - 1, o.y + o.h))
                };
                // A caminha fica embaixo do gato quando ele deita nela.
                let depth = if bed { o.y + 2 } else { o.y + o.h };
                Obj {
                    data: o,
                    px,
                    foot,
                    depth,
                }
            })
            .collect();
        let (gw, gh) = (data.w / CELL, data.h / CELL);
        let mut room = Room {
            data,
            bg,
            objs,
            gw,
            gh,
            free: vec![false; (gw * gh) as usize],
        };
        for cy in 0..gh {
            for cx in 0..gw {
                let (x, y) = (cx * CELL + CELL / 2, cy * CELL + CELL / 2);
                room.free[(cy * gw + cx) as usize] = room.open_at(x, y);
            }
        }
        room
    }

    fn solid_tile(&self, x: i32, y: i32) -> bool {
        let d = self.data;
        if x < 0 || y < 0 || x >= d.w || y >= d.h {
            return true;
        }
        d.solid
            .get(((y / d.tile) * d.cols + x / d.tile) as usize)
            .map_or(true, |&s| s != 0)
    }

    /// Os pés do gato cabem em (x, y)? O corpo tem uns 10 px de largura.
    pub fn open_at(&self, x: i32, y: i32) -> bool {
        const HALF: i32 = 5;
        if x < HALF + 1 || x >= self.data.w - HALF - 1 || y >= self.data.h - 1 {
            return false;
        }
        for (dx, dy) in [(-HALF, 0), (HALF, 0), (0, 0), (0, -3)] {
            if self.solid_tile(x + dx, y + dy) {
                return false;
            }
        }
        !self.objs.iter().any(|o| {
            o.foot.map_or(false, |(x0, y0, x1, y1)| {
                x + HALF > x0 && x - HALF < x1 && y + 1 > y0 && y - 2 < y1
            })
        })
    }

    fn cell(&self, x: f64, y: f64) -> (i32, i32) {
        (
            (x as i32 / CELL).clamp(0, self.gw - 1),
            (y as i32 / CELL).clamp(0, self.gh - 1),
        )
    }

    fn is_free(&self, c: (i32, i32)) -> bool {
        c.0 >= 0
            && c.1 >= 0
            && c.0 < self.gw
            && c.1 < self.gh
            && self.free[(c.1 * self.gw + c.0) as usize]
    }

    fn center(c: (i32, i32)) -> (f64, f64) {
        (
            (c.0 * CELL + CELL / 2) as f64,
            (c.1 * CELL + CELL / 2) as f64,
        )
    }

    /// Célula livre mais perto de (x, y).
    pub fn nearest_free(&self, x: f64, y: f64) -> Option<(i32, i32)> {
        let start = self.cell(x, y);
        let mut best: Option<((i32, i32), i32)> = None;
        for cy in 0..self.gh {
            for cx in 0..self.gw {
                if self.is_free((cx, cy)) {
                    let d = (cx - start.0).pow(2) + (cy - start.1).pow(2);
                    if best.map_or(true, |b| d < b.1) {
                        best = Some(((cx, cy), d));
                    }
                }
            }
        }
        best.map(|b| b.0)
    }

    /// Caminho (busca em largura, 8 vizinhos) de (x, y) até a célula `goal`,
    /// já como pontos do mapa, sem o ponto de partida.
    pub fn path(&self, x: f64, y: f64, goal: (i32, i32)) -> Option<Vec<(f64, f64)>> {
        let start = self.nearest_free(x, y)?;
        if !self.is_free(goal) {
            return None;
        }
        let idx = |c: (i32, i32)| (c.1 * self.gw + c.0) as usize;
        let mut prev = vec![usize::MAX; self.free.len()];
        prev[idx(start)] = idx(start);
        let mut q = VecDeque::from([start]);
        while let Some(c) = q.pop_front() {
            if c == goal {
                break;
            }
            for (dx, dy) in [
                (1, 0),
                (-1, 0),
                (0, 1),
                (0, -1),
                (1, 1),
                (1, -1),
                (-1, 1),
                (-1, -1),
            ] {
                let n = (c.0 + dx, c.1 + dy);
                // Na diagonal, sem cortar quina.
                if !self.is_free(n)
                    || (dx != 0
                        && dy != 0
                        && (!self.is_free((c.0 + dx, c.1)) || !self.is_free((c.0, c.1 + dy))))
                {
                    continue;
                }
                if prev[idx(n)] == usize::MAX {
                    prev[idx(n)] = idx(c);
                    q.push_back(n);
                }
            }
        }
        if prev[idx(goal)] == usize::MAX {
            return None;
        }
        let mut cells = vec![goal];
        let mut i = idx(goal);
        while i != idx(start) {
            i = prev[i];
            cells.push(((i as i32) % self.gw, (i as i32) / self.gw));
        }
        cells.reverse();
        let mut pts: Vec<(f64, f64)> = cells.into_iter().map(Room::center).collect();
        // Tira os pontos do meio de trechos retos (anda mais solto).
        let mut out: Vec<(f64, f64)> = Vec::new();
        for (k, p) in pts.drain(..).enumerate() {
            if out.len() >= 2 && k > 0 {
                let a = out[out.len() - 2];
                let b = out[out.len() - 1];
                let (d1, d2) = ((b.0 - a.0, b.1 - a.1), (p.0 - b.0, p.1 - b.1));
                if (d1.0 * d2.1 - d1.1 * d2.0).abs() < 1e-6 && d1.0 * d2.0 + d1.1 * d2.1 > 0.0 {
                    out.pop();
                }
            }
            out.push(p);
        }
        if out.len() > 1 {
            out.remove(0);
        }
        Some(out)
    }

    pub fn point(&self, name: &str) -> Option<(f64, f64)> {
        self.data
            .points
            .iter()
            .find(|p| p.0 == name)
            .map(|p| (p.1 as f64, p.2 as f64))
    }

    /// Onde o gato deita na caminha: o meio dela, um pouco abaixo.
    pub fn bed_spot(&self) -> Option<(f64, f64)> {
        self.objs.iter().find(|o| is_bed(o.data.name)).map(|o| {
            let d = o.data;
            (d.x as f64 + d.w as f64 / 2.0, (d.y + d.h) as f64 - 3.0)
        })
    }

    /// Pontos ao lado dos móveis, onde o gato gosta de ficar.
    fn spots_near_furniture(&self) -> Vec<(i32, i32)> {
        let mut out = Vec::new();
        for o in &self.objs {
            let Some((x0, _, x1, y1)) = o.foot else {
                continue;
            };
            for (x, y) in [((x0 + x1) / 2, y1 + 4), (x0 - 7, y1 - 2), (x1 + 7, y1 - 2)] {
                let c = (x / CELL, y / CELL);
                if self.is_free(c) {
                    out.push(c);
                }
            }
        }
        out
    }

    fn random_free(&self) -> Option<(i32, i32)> {
        for _ in 0..200 {
            let c = (
                (rnd() * self.gw as f64) as i32,
                (rnd() * self.gh as f64) as i32,
            );
            if self.is_free(c) {
                return Some(c);
            }
        }
        None
    }
}

// --- O gato na casinha ---------------------------------------------------

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Act {
    Idle,
    Sit,
    Groom,
    Loaf,
    Lie,
    Sleep,
}

#[derive(Clone, Debug)]
pub struct Cat {
    pub x: f64,
    pub y: f64,
    pub face: i32,
    pub path: Vec<(f64, f64)>,
    /// O que fazer quando chegar (ou agora, se não está andando).
    pub act: Act,
    pub then: Act,
    pub left: f64,
    pub clock: f64,
    /// Indo para a caminha (para deitar em cima dela no fim).
    pub to_bed: bool,
    /// Andando pelo controle do jogador neste quadro (e correndo).
    pub moving: bool,
    pub running: bool,
    /// Parado sem comando há quanto tempo (no modo controle).
    pub still: f64,
}

/// Comandos do jogador num quadro: direção (-1 a 1 em cada eixo), correr, e
/// o botão de ação (só no quadro em que foi apertado).
#[derive(Clone, Copy, Default, Debug)]
pub struct Input {
    pub dx: f64,
    pub dy: f64,
    pub run: bool,
    pub action: bool,
}

const WALK_SPEED: f64 = 30.0;
/// Controlado pelo jogador: andando e correndo (pixels do mapa por segundo).
const PLAYER_WALK: f64 = 42.0;
const PLAYER_RUN: f64 = 80.0;

impl Cat {
    pub fn new(room: &Room) -> Cat {
        let (x, y) = room
            .point("entrada")
            .and_then(|(x, y)| room.nearest_free(x, y))
            .or_else(|| room.random_free())
            .map(Room::center)
            .unwrap_or((room.data.w as f64 / 2.0, room.data.h as f64 - 8.0));
        Cat {
            x,
            y,
            face: 1,
            path: Vec::new(),
            act: Act::Sit,
            then: Act::Idle,
            left: 1.5,
            clock: 0.0,
            to_bed: false,
            moving: false,
            running: false,
            still: 0.0,
        }
    }

    pub fn walking(&self) -> bool {
        !self.path.is_empty()
    }

    fn go(&mut self, room: &Room, goal: (i32, i32), then: Act) -> bool {
        match room.path(self.x, self.y, goal) {
            Some(p) if !p.is_empty() => {
                self.path = p;
                self.then = then;
                true
            }
            _ => false,
        }
    }

    fn rest(&mut self, act: Act, secs: f64) {
        self.path.clear();
        self.act = act;
        self.left = secs;
    }

    /// Escolhe a próxima coisa a fazer.
    fn decide(&mut self, room: &Room) {
        self.to_bed = false;
        let r = rnd();
        if r < 0.18 {
            if let Some((bx, by)) = room.bed_spot() {
                // Vai até a beira da caminha e entra nela.
                if let Some(c) = room.nearest_free(bx, by) {
                    if self.go(room, c, Act::Sleep) {
                        self.to_bed = true;
                        return;
                    }
                }
            }
        }
        if r < 0.40 {
            let spots = room.spots_near_furniture();
            if !spots.is_empty() {
                let c = spots[(rnd() * spots.len() as f64) as usize % spots.len()];
                let then = if chance(0.5) {
                    Act::Sit
                } else if chance(0.5) {
                    Act::Loaf
                } else {
                    Act::Groom
                };
                if self.go(room, c, then) {
                    return;
                }
            }
        }
        if r < 0.75 {
            if let Some(c) = room.random_free() {
                let then = if chance(0.4) {
                    Act::Idle
                } else if chance(0.5) {
                    Act::Sit
                } else {
                    Act::Lie
                };
                if self.go(room, c, then) {
                    return;
                }
            }
        }
        let a = [Act::Sit, Act::Groom, Act::Loaf, Act::Lie][(rnd() * 4.0) as usize % 4];
        self.rest(a, rnd_range(3.0, 7.0));
    }

    /// Sai da caminha pela beira (antes de andar para outro lugar).
    fn leave_bed(&mut self, room: &Room) {
        if self.to_bed && !self.walking() {
            if let Some(c) = room.nearest_free(self.x, self.y) {
                let (x, y) = Room::center(c);
                self.x = x;
                self.y = y;
            }
        }
        self.to_bed = false;
    }

    /// Manda o gato andar até (x, y) do mapa e sentar lá.
    pub fn walk_to(&mut self, room: &Room, x: f64, y: f64) {
        self.leave_bed(room);
        if let Some(c) = room.nearest_free(x, y) {
            if self.go(room, c, Act::Sit) {
                self.still = 0.0;
            }
        }
    }

    /// Um passo no modo controle: o jogador manda, o gato não decide nada
    /// sozinho (só descansa se ficar muito tempo parado).
    pub fn step_player(&mut self, room: &Room, inp: &Input, dt: f64) {
        self.clock += dt;
        self.moving = false;
        let mag = inp.dx.hypot(inp.dy);
        if inp.action {
            self.still = 0.0;
            if matches!(self.act, Act::Sleep | Act::Loaf | Act::Lie) && !self.walking() {
                // Levanta.
                self.leave_bed(room);
                self.act = Act::Sit;
            } else if let Some((bx, by)) = room
                .bed_spot()
                .filter(|b| (b.0 - self.x).hypot(b.1 - self.y) < 22.0)
            {
                // Perto da caminha: deita nela e dorme.
                self.path.clear();
                self.x = bx;
                self.y = by;
                self.to_bed = true;
                self.act = Act::Sleep;
            } else {
                self.path.clear();
                self.act = Act::Loaf;
            }
            return;
        }
        if mag > 0.2 {
            self.leave_bed(room);
            self.path.clear();
            self.still = 0.0;
            self.act = Act::Idle;
            let speed = if inp.run { PLAYER_RUN } else { PLAYER_WALK } * mag.min(1.0);
            let (ux, uy) = (inp.dx / mag, inp.dy / mag);
            if ux.abs() > 0.15 {
                self.face = if ux > 0.0 { 1 } else { -1 };
            }
            // Anda em x e em y separados: encostando num móvel, escorrega
            // pelo lado em vez de travar.
            let (nx, ny) = (self.x + ux * speed * dt, self.y + uy * speed * dt);
            let mut moved = false;
            if room.open_at(nx.round() as i32, self.y.round() as i32) {
                self.x = nx;
                moved = true;
            }
            if room.open_at(self.x.round() as i32, ny.round() as i32) {
                self.y = ny;
                moved = true;
            }
            self.moving = moved;
            self.running = inp.run && moved;
            return;
        }
        if self.walking() {
            // Indo até onde o jogador clicou.
            let to_bed = self.to_bed;
            self.step(room, dt);
            self.clock -= dt;
            self.to_bed = to_bed && self.to_bed;
            self.left = f64::INFINITY;
            return;
        }
        self.still += dt;
        match self.act {
            Act::Idle if self.still > 0.4 => self.act = Act::Sit,
            Act::Sit if self.still > 30.0 => self.act = Act::Loaf,
            Act::Loaf if self.still > 70.0 => self.act = Act::Sleep,
            _ => {}
        }
    }

    pub fn step(&mut self, room: &Room, dt: f64) {
        self.clock += dt;
        self.moving = false;
        if let Some(&(tx, ty)) = self.path.first() {
            let (dx, dy) = (tx - self.x, ty - self.y);
            let d = (dx * dx + dy * dy).sqrt();
            let mv = WALK_SPEED * dt;
            if dx.abs() > 0.5 {
                self.face = if dx > 0.0 { 1 } else { -1 };
            }
            if d <= mv {
                self.x = tx;
                self.y = ty;
                self.path.remove(0);
                if self.path.is_empty() {
                    if self.to_bed {
                        if let Some((bx, by)) = room.bed_spot() {
                            self.x = bx;
                            self.y = by;
                        }
                    }
                    let secs = match self.then {
                        Act::Sleep => rnd_range(20.0, 45.0),
                        Act::Idle => rnd_range(0.6, 2.0),
                        _ => rnd_range(3.0, 8.0),
                    };
                    self.act = self.then;
                    self.left = secs;
                }
            } else {
                self.x += dx / d * mv;
                self.y += dy / d * mv;
            }
            return;
        }
        self.left -= dt;
        if self.left <= 0.0 {
            if self.to_bed {
                // Sai da caminha pela beira antes de ir para outro lugar.
                if let Some(c) = room.nearest_free(self.x, self.y) {
                    let (x, y) = Room::center(c);
                    self.x = x;
                    self.y = y;
                }
            }
            self.decide(room);
        }
    }

    /// Nome do quadro da skin detalhada para agora.
    pub fn frame(&self) -> &'static str {
        if self.moving && self.running {
            return ["run1", "run2", "run3", "run4"][((self.clock * 12.0) as usize) % 4];
        }
        if self.walking() || self.moving {
            return ["walk1", "walk2", "walk3", "walk4"][((self.clock * 8.0) as usize) % 4];
        }
        let t = self.clock;
        match self.act {
            Act::Idle | Act::Sit => {
                if (t % 5.0) < 0.4 {
                    "sit_b"
                } else {
                    "sit_a"
                }
            }
            Act::Groom => ["groom1", "groom2", "groom3", "groom2"][((t * 5.0) as usize) % 4],
            Act::Loaf => {
                if (t % 4.0) < 0.5 {
                    "loaf2"
                } else {
                    "loaf"
                }
            }
            Act::Lie => {
                if (t % 4.0) < 0.5 {
                    "lie4"
                } else {
                    "lie3"
                }
            }
            Act::Sleep => {
                if (t % 2.4) < 1.2 {
                    "sleep1"
                } else {
                    "sleep2"
                }
            }
        }
    }
}

// --- Desenho -------------------------------------------------------------

/// Como o gato é desenhado na casinha: os quadros de uma skin, as cores e
/// quantos pixels do mapa vale cada pixel do quadro.
pub struct Look<'a> {
    pub table: &'a Table,
    pub pal: &'a [u32],
    pub scale: i32,
}

impl Look<'_> {
    /// Pixels do quadro em volta dos pés: (dx, dy, cor), com dy <= 0 na
    /// linha dos pés. O quadro vem dos mesmos desenhos do gato da tela.
    pub fn pixels(&self, frame: &'static str, face: i32) -> Vec<(i32, i32, u32)> {
        let pose = Pose {
            frame,
            face,
            mode: Mode::Stand,
            shear: 0.0,
            zzz: -1,
        };
        let t = self.table;
        let px = t.pixels(&pose);
        let Some(bottom) = px.iter().map(|p| p.1).max() else {
            return Vec::new();
        };
        let cx = (t.anchor(&pose).0 * t.k as f64).round() as i32;
        let s = self.scale.max(1);
        let mut out = Vec::with_capacity(px.len() * (s * s) as usize);
        for (x, y, v) in px {
            let c = self.pal[v as usize % self.pal.len().max(1)];
            for yy in 0..s {
                for xx in 0..s {
                    out.push(((x - cx) * s + xx, (y - bottom) * s + yy - (s - 1), c));
                }
            }
        }
        out
    }
}

/// Desenha o cômodo com o gato em `out` (0xRRGGBB, w x h do mapa).
pub fn render(room: &Room, cat: Option<&Cat>, look: &Look, out: &mut Vec<u32>) {
    let (w, h) = (room.data.w, room.data.h);
    out.clear();
    out.extend(room.bg.iter().map(|&p| p & 0xff_ffff));
    let put = |out: &mut Vec<u32>, x: i32, y: i32, c: u32| {
        if x >= 0 && y >= 0 && x < w && y < h {
            out[(y * w + x) as usize] = c;
        }
    };
    let feet = cat.map_or(i32::MAX, |c| c.y.round() as i32);
    let mut cat_drawn = cat.is_none();
    let draw_cat = |out: &mut Vec<u32>| {
        if let Some(cat) = cat {
            let (x0, y0) = (cat.x.round() as i32, feet);
            for (dx, dy, c) in look.pixels(cat.frame(), cat.face) {
                put(out, x0 + dx, y0 + dy, c);
            }
        }
    };
    let mut order: Vec<&Obj> = room.objs.iter().collect();
    order.sort_by_key(|o| o.depth);
    for o in order {
        if !cat_drawn && feet < o.depth {
            draw_cat(out);
            cat_drawn = true;
        }
        let d = o.data;
        for y in 0..d.h {
            for x in 0..d.w {
                let p = o.px[(y * d.w + x) as usize];
                if p != 0 {
                    put(out, d.x + x, d.y + y, p & 0xff_ffff);
                }
            }
        }
    }
    if !cat_drawn {
        draw_cat(out);
    }
}

/// Uma casinha aberta: o cômodo e o gato.
pub struct House {
    pub room: Room,
    pub cat: Cat,
    /// O jogador está controlando o gato.
    pub manual: bool,
}

impl House {
    pub fn new() -> Option<House> {
        let data = ROOMS.iter().find(|r| r.name == "sala").or(ROOMS.first())?;
        let room = Room::new(data);
        let cat = Cat::new(&room);
        Some(House {
            room,
            cat,
            manual: false,
        })
    }

    pub fn step(&mut self, mut dt: f64, inp: &Input) {
        let mut inp = *inp;
        while dt > 1e-6 {
            let d = dt.min(0.05);
            if self.manual {
                self.cat.step_player(&self.room, &inp, d);
                inp.action = false;
            } else {
                self.cat.step(&self.room, d);
            }
            dt -= d;
        }
    }

    /// Liga ou desliga o controle. Soltando, ele volta a viver sozinho.
    pub fn set_manual(&mut self, on: bool) {
        self.manual = on;
        self.cat.still = 0.0;
        self.cat.moving = false;
        if on {
            self.cat.path.clear();
            if !matches!(self.cat.act, Act::Sleep | Act::Loaf | Act::Lie) {
                self.cat.act = Act::Sit;
            }
            self.cat.left = f64::INFINITY;
        } else {
            self.cat.left = rnd_range(2.0, 5.0);
        }
    }
}

/// Retângulo do gato no mapa (x0, y0, x1, y1), para pegar com o mouse.
pub fn cat_box(cat: &Cat, look: &Look) -> (i32, i32, i32, i32) {
    let px = look.pixels(cat.frame(), cat.face);
    let (x, y) = (cat.x.round() as i32, cat.y.round() as i32);
    let f = |g: fn(&(i32, i32, u32)) -> i32, min: bool| {
        let it = px.iter().map(g);
        if min { it.min() } else { it.max() }.unwrap_or(0)
    };
    (
        x + f(|p| p.0, true),
        y + f(|p| p.1, true),
        x + f(|p| p.0, false),
        y + f(|p| p.1, false),
    )
}

impl House {
    /// Põe o gato na casinha perto do ponto (x, y) do mapa.
    pub fn put_cat(&mut self, x: f64, y: f64) {
        let mut c = Cat::new(&self.room);
        if let Some(cell) = self.room.nearest_free(x, y) {
            let (cx, cy) = Room::center(cell);
            c.x = cx;
            c.y = cy;
        }
        c.face = self.cat.face;
        c.left = if self.manual {
            f64::INFINITY
        } else {
            rnd_range(1.0, 2.5)
        };
        self.cat = c;
    }
}
