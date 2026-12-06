// Monta as superfícies onde o gato pode pisar a partir dos monitores e das
// janelas abertas. Sem nada do sistema aqui, para dar para testar.

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Key {
    Ground(u64),
    Win(u64),
    Floor,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Ground,
    Window,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Display {
    pub id: u64,
    pub bounds: Rect,
    pub work: Rect,
}

/// Marca, na chave de uma `Win`, que ela é uma prateleira do próprio app:
/// fica na frente de tudo e não tem lateral para escalar.
pub const SHELF: u64 = 1 << 62;

/// Tamanho da prateleira, em pixels do desenho.
pub const SHELF_W: i32 = 36;
pub const SHELF_H: i32 = 5;

pub fn is_shelf(key: Key) -> bool {
    matches!(key, Key::Win(k) if k & SHELF != 0)
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Win {
    pub key: u64,
    pub rect: Rect,
}

/// Uma superfície: `ox` é a borda esquerda da dona (janela ou monitor), usada
/// para o gato acompanhar quando ela se move. Nas janelas vêm também as
/// laterais, para ele escalar: `wx1`/`wx2`, `wy2` (base) e `corner_l`/`corner_r`
/// (o canto de cima daquele lado está à vista).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Surface {
    pub key: Key,
    pub kind: Kind,
    pub ox: f64,
    pub x1: f64,
    pub x2: f64,
    pub y: f64,
    pub wx1: f64,
    pub wx2: f64,
    pub wy2: f64,
    pub corner_l: bool,
    pub corner_r: bool,
}

impl Surface {
    pub fn plain(key: Key, kind: Kind, x1: f64, x2: f64, y: f64) -> Self {
        Surface {
            key,
            kind,
            ox: x1,
            x1,
            x2,
            y,
            wx1: x1,
            wx2: x2,
            wy2: y,
            corner_l: false,
            corner_r: false,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Bounds {
    pub x1: f64,
    pub x2: f64,
    pub top: f64,
    pub bottom: f64,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Screen {
    pub id: u64,
    pub x1: f64,
    pub x2: f64,
    pub top: f64,
    pub bottom: f64,
    pub edge_l: bool,
    pub edge_r: bool,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Home {
    pub key: Key,
    pub x1: f64,
    pub x2: f64,
    pub y: f64,
}

#[derive(Clone, Debug, Default)]
pub struct World {
    pub surfaces: Vec<Surface>,
    pub bounds: Bounds,
    pub screens: Vec<Screen>,
    pub home: Option<Home>,
    pub cursor: Option<(f64, f64)>,
    /// O que o gato sabe do dono agora (mouse, teclado, vídeo tocando).
    pub aware: Aware,
}

/// O que o gato percebe do dono. Só horários e posições: nunca as teclas.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Aware {
    /// Onde o dono andou clicando nos últimos segundos (fora do gato).
    pub clicks: Vec<(f64, f64)>,
    /// Janela em que o dono está digitando agora.
    pub typing_in: Option<Key>,
    /// Janela em que o dono está trabalhando (a da frente).
    pub work: Option<Key>,
    /// Modo companheiro (Automático): o gato vem ficar onde o dono trabalha.
    pub follow: bool,
    /// Janelas de programas tocando som ou vídeo: o gato sai de cima delas.
    pub noisy: Vec<Key>,
    /// O dono está assistindo (tela cheia, ou a janela da frente toca som):
    /// o gato fica quietinho.
    pub quiet: bool,
    /// Segundos desde o último uso do mouse ou do teclado.
    pub idle: f64,
}

impl Aware {
    /// Lugar bom para o gato ficar: não em cima de janela tocando vídeo.
    pub fn ok(&self, key: Key) -> bool {
        !self.noisy.contains(&key)
    }

    /// Distância (na horizontal, com a altura pesando) até o clique mais
    /// perto, ou infinito se ninguém clicou.
    pub fn click_dist(&self, x: f64, y: f64) -> f64 {
        self.clicks
            .iter()
            .map(|&(cx, cy)| (cx - x).abs().max((cy - y).abs() * 1.5))
            .fold(f64::INFINITY, f64::min)
    }
}

/// Remove de [a,b] os trechos cobertos por `cuts`.
pub fn subtract(a: f64, b: f64, cuts: &[(f64, f64)]) -> Vec<(f64, f64)> {
    let mut parts = vec![(a, b)];
    for &(c1, c2) in cuts {
        let mut next = Vec::new();
        for &(p1, p2) in &parts {
            if c2 <= p1 || c1 >= p2 {
                next.push((p1, p2));
                continue;
            }
            if c1 > p1 {
                next.push((p1, c1));
            }
            if c2 < p2 {
                next.push((c2, p2));
            }
        }
        parts = next;
    }
    parts
}

/// `windows` em ordem de cima para baixo (a primeira é a que está na frente).
pub fn build_surfaces(
    displays: &[Display],
    windows: &[Win],
    min_width: f64,
    headroom: f64,
) -> Vec<Surface> {
    let mut out = Vec::new();
    for d in displays {
        let wa = d.work;
        out.push(Surface::plain(
            Key::Ground(d.id),
            Kind::Ground,
            wa.x,
            wa.x + wa.width,
            wa.y + wa.height,
        ));
    }
    for (i, w) in windows.iter().enumerate() {
        let r = w.rect;
        let y = r.y;
        let mid = r.x + r.width / 2.0;
        let Some(disp) = displays
            .iter()
            .find(|d| mid >= d.bounds.x && mid < d.bounds.x + d.bounds.width)
        else {
            continue;
        };
        let wa = disp.work;
        // Janela maximizada ou encostada no topo: não sobra espaço para o gato.
        if y - headroom < wa.y || y >= wa.y + wa.height - 4.0 {
            continue;
        }
        // Trechos da borda de cima escondidos por janelas que estão na frente.
        let cuts: Vec<(f64, f64)> = windows[..i]
            .iter()
            .filter(|o| o.rect.y <= y && o.rect.y + o.rect.height > y)
            .map(|o| (o.rect.x, o.rect.x + o.rect.width))
            .collect();
        let x1 = r.x.max(wa.x);
        let x2 = (r.x + r.width).min(wa.x + wa.width);
        // Prateleira: tábua fina, sem lateral para escalar.
        let shelf = w.key & SHELF != 0;
        for (p1, p2) in subtract(x1, x2, &cuts) {
            if p2 - p1 < min_width {
                continue;
            }
            out.push(Surface {
                key: Key::Win(w.key),
                kind: Kind::Window,
                ox: r.x,
                x1: p1,
                x2: p2,
                y,
                wx1: r.x,
                wx2: r.x + r.width,
                wy2: r.y + r.height,
                corner_l: !shelf && p1 == r.x,
                corner_r: !shelf && p2 == r.x + r.width,
            });
        }
    }
    out
}

/// Monta o mundo inteiro: superfícies, limites, laterais dos monitores e o
/// monitor "de casa" (onde está o mouse). Travado num monitor (`lock`), o
/// mundo é só ele e as duas laterais viram parede.
pub fn build_world(
    displays: &[Display],
    windows: &[Win],
    lock: Option<u64>,
    cursor: Option<(f64, f64)>,
    min_width: f64,
    headroom: f64,
) -> World {
    let locked = lock.and_then(|id| displays.iter().find(|d| d.id == id));
    let ds: Vec<&Display> = match locked {
        Some(d) => vec![d],
        None => displays.iter().collect(),
    };
    if ds.is_empty() {
        return World::default();
    }
    let bounds = Bounds {
        x1: ds.iter().map(|d| d.bounds.x).fold(f64::INFINITY, f64::min),
        x2: ds
            .iter()
            .map(|d| d.bounds.x + d.bounds.width)
            .fold(f64::NEG_INFINITY, f64::max),
        top: ds.iter().map(|d| d.work.y).fold(f64::INFINITY, f64::min),
        bottom: ds
            .iter()
            .map(|d| d.work.y + d.work.height)
            .fold(f64::NEG_INFINITY, f64::max),
    };
    let mut surfaces = build_surfaces(displays, windows, min_width, headroom);
    if locked.is_some() {
        surfaces = surfaces
            .into_iter()
            .map(|mut s| {
                s.x1 = s.x1.max(bounds.x1);
                s.x2 = s.x2.min(bounds.x2);
                s
            })
            .filter(|s| s.x2 - s.x1 >= min_width && s.y >= bounds.top && s.y <= bounds.bottom)
            .collect();
    }
    let overlaps_y = |a: &Display, b: &Display| {
        a.bounds.y < b.bounds.y + b.bounds.height && b.bounds.y < a.bounds.y + a.bounds.height
    };
    let screens = ds
        .iter()
        .map(|d| {
            let x1 = d.bounds.x;
            let x2 = d.bounds.x + d.bounds.width;
            // Uma lateral só é parede se não tiver outro monitor encostado nela.
            let free = |x: f64, left: bool| {
                locked.is_some()
                    || !displays.iter().any(|o| {
                        o.id != d.id
                            && overlaps_y(o, d)
                            && ((if left {
                                o.bounds.x + o.bounds.width
                            } else {
                                o.bounds.x
                            }) - x)
                                .abs()
                                <= 2.0
                    })
            };
            Screen {
                id: d.id,
                x1,
                x2,
                top: d.work.y,
                bottom: d.work.y + d.work.height,
                edge_l: free(x1, true),
                edge_r: free(x2, false),
            }
        })
        .collect();
    let mut home = None;
    if let (None, Some((cx, cy)), true) = (locked, cursor, displays.len() > 1) {
        if let Some(d) = displays.iter().find(|o| {
            cx >= o.bounds.x
                && cx < o.bounds.x + o.bounds.width
                && cy >= o.bounds.y
                && cy < o.bounds.y + o.bounds.height
        }) {
            let wa = d.work;
            home = Some(Home {
                key: Key::Ground(d.id),
                x1: wa.x,
                x2: wa.x + wa.width,
                y: wa.y + wa.height,
            });
        }
    }
    World {
        surfaces,
        bounds,
        screens,
        home,
        cursor,
        aware: Aware::default(),
    }
}
