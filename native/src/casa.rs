//! A casinha: um cômodo visto de cima, montado no Tiled, com o gato vivendo
//! dentro. Aqui fica a parte que não depende do sistema (mapa, caminho, o que
//! o gato faz e o desenho em pixels); a janela do Windows fica em
//! `win/casa.rs`.

use crate::classes::{self, Classe};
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
    /// Largura da câmera (pixels do mapa) dita no mapa, ou 0.
    pub camera: i32,
    pub pal: &'static [u32],
    /// Quadradinhos diferentes do fundo (RLE) e qual vai em cada lugar.
    pub bg: &'static [u8],
    pub bg_map: &'static [u16],
    pub solid: &'static [u8],
    pub objects: &'static [ObjData],
    pub points: &'static [(&'static str, i32, i32)],
    /// Passagens para outros mapas.
    pub doors: &'static [DoorData],
    /// Coisas altas desenhadas no chão (árvores da mata): x, y, largura e
    /// altura. O gato sobe nelas como nos móveis altos.
    pub highs: &'static [(i32, i32, i32, i32)],
}

/// Uma passagem: andando para dentro do retângulo, o gato vai para o mapa
/// `dest` e aparece no ponto `arrive` de lá.
#[derive(Clone, Copy, Debug)]
pub struct DoorData {
    pub dest: &'static str,
    pub arrive: &'static str,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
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

/// O exe tem pelo menos um cômodo (ou, no exe de teste, a pasta de mapas).
pub fn available() -> bool {
    #[cfg(feature = "mapas-ao-vivo")]
    if ao_vivo::folder().is_some() {
        return true;
    }
    !ROOMS.is_empty()
}

#[cfg(feature = "mapas-ao-vivo")]
#[allow(dead_code, clippy::all)]
#[path = "../casa_build.rs"]
mod leitor;

/// Exe de teste: os mapas vêm da pasta pixelartpack/mapas na hora, e
/// recarregam quando algum arquivo deles muda.
#[cfg(feature = "mapas-ao-vivo")]
pub mod ao_vivo {
    use super::{leitor, DoorData, ObjData, RoomData};
    use std::path::PathBuf;
    use std::time::SystemTime;

    /// A pasta dos mapas: `PRISMO_MAPAS`, ou pixelartpack/mapas ao lado
    /// do exe ou umas pastas acima (o exe de teste fica em release/nativo).
    pub fn folder() -> Option<PathBuf> {
        if let Some(d) = std::env::var_os("PRISMO_MAPAS") {
            return Some(PathBuf::from(d));
        }
        let exe = std::env::current_exe().ok()?;
        let mut dir = exe.parent()?.to_path_buf();
        for _ in 0..4 {
            let c = dir.join("pixelartpack").join("mapas");
            if c.join("sala.tmx").exists()
                || std::fs::read_dir(&c).map_or(false, |mut r| {
                    r.any(|e| {
                        e.map_or(false, |e| {
                            e.path().extension().map_or(false, |x| x == "tmx")
                        })
                    })
                })
            {
                return Some(c);
            }
            dir = dir.parent()?.to_path_buf();
        }
        None
    }

    pub struct Watch {
        files: Vec<(PathBuf, Option<SystemTime>)>,
    }

    fn stamp(p: &PathBuf) -> Option<SystemTime> {
        std::fs::metadata(p).and_then(|m| m.modified()).ok()
    }

    impl Watch {
        pub fn changed(&self) -> bool {
            self.files.iter().any(|(p, t)| stamp(p) != *t)
        }
    }

    fn leak<T>(v: Vec<T>) -> &'static [T] {
        Box::leak(v.into_boxed_slice())
    }

    /// A pasta tem o mapa `name`?
    pub fn exists(name: &str) -> bool {
        folder().map_or(false, |d| d.join(format!("{name}.tmx")).exists())
    }

    /// Lê o mapa `name` da pasta. Cada leitura fica na memória até o fim
    /// (é só para testar mapas).
    pub fn load(name: &str) -> Option<(&'static RoomData, Watch)> {
        let dir = folder()?;
        let mut path = dir.join(format!("{name}.tmx"));
        if !path.exists() {
            let mut all: Vec<PathBuf> = std::fs::read_dir(&dir)
                .ok()?
                .flatten()
                .map(|e| e.path())
                .filter(|p| p.extension().map_or(false, |x| x == "tmx"))
                .collect();
            all.sort();
            path = all.into_iter().next()?;
        }
        let mut deps = Vec::new();
        let m = leitor::read_map(&path, &mut deps)?;
        let s = |t: String| -> &'static str { Box::leak(t.into_boxed_str()) };
        let objects: Vec<ObjData> = m
            .objs
            .into_iter()
            .map(|o| ObjData {
                name: s(o.0),
                kind: s(o.1),
                x: o.2,
                y: o.3,
                w: o.4,
                h: o.5,
                foot: o.6,
                px: leak(o.7),
            })
            .collect();
        let room = Box::leak(Box::new(RoomData {
            name: s(m.name),
            w: m.w,
            h: m.h,
            tile: m.tile,
            cols: m.cols,
            rows: m.rows,
            camera: m.camera,
            pal: leak(m.pal),
            bg: leak(m.bg),
            bg_map: leak(m.bg_map),
            solid: leak(m.solid),
            objects: leak(objects),
            points: leak(m.points.into_iter().map(|(n, x, y)| (s(n), x, y)).collect()),
            doors: leak(
                m.doors
                    .into_iter()
                    .map(|(d, a, x, y, w, h)| DoorData {
                        dest: s(d),
                        arrive: s(a),
                        x,
                        y,
                        w,
                        h,
                    })
                    .collect(),
            ),
            highs: leak(m.highs),
        }));
        let files = deps
            .into_iter()
            .map(|p| {
                let t = stamp(&p);
                (p, t)
            })
            .collect();
        Some((room, Watch { files }))
    }
}

/// Pixel opaco: 0xFF_RRGGBB. Transparente: 0.
pub fn unpack(data: &[u8], pal: &[u32], n: usize) -> Vec<u32> {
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

/// Lado dos quadradinhos do fundo (o mesmo do build).
pub const BLOCK: i32 = 16;

/// O fundo do mapa em quadradinhos: cada um diferente fica uma vez só na
/// memória (a cidade tem milhões de pixels, mas pouca coisa diferente).
pub struct Bg {
    pub w: i32,
    pub h: i32,
    bw: i32,
    map: &'static [u16],
    px: Vec<u32>,
}

impl Bg {
    pub fn new(data: &RoomData) -> Bg {
        let n = data
            .bg_map
            .iter()
            .map(|&i| i as usize + 1)
            .max()
            .unwrap_or(0);
        let raw = miniz_oxide::inflate::decompress_to_vec(data.bg).unwrap_or_default();
        let px = unpack(&raw, data.pal, n * (BLOCK * BLOCK) as usize);
        Bg {
            w: data.w,
            h: data.h,
            bw: (data.w + BLOCK - 1) / BLOCK,
            map: data.bg_map,
            px,
        }
    }

    /// Pixel do fundo (0xFF_RRGGBB, ou 0 vazio).
    pub fn at(&self, x: i32, y: i32) -> u32 {
        if x < 0 || y < 0 || x >= self.w || y >= self.h {
            return 0;
        }
        let b = self.map[((y / BLOCK) * self.bw + x / BLOCK) as usize] as usize;
        self.px[b * (BLOCK * BLOCK) as usize + ((y % BLOCK) * BLOCK + x % BLOCK) as usize]
    }

    /// Copia uma linha do fundo (de x0, n pixels) para `out`, sem o alfa.
    fn row(&self, x0: i32, y: i32, out: &mut [u32]) {
        let n = out.len() as i32;
        if y < 0 || y >= self.h {
            out.fill(0);
            return;
        }
        let mut x = x0;
        while x < x0 + n {
            let i = (x - x0) as usize;
            if x < 0 || x >= self.w {
                out[i] = 0;
                x += 1;
                continue;
            }
            let b = self.map[((y / BLOCK) * self.bw + x / BLOCK) as usize] as usize;
            let base = b * (BLOCK * BLOCK) as usize + ((y % BLOCK) * BLOCK) as usize;
            let k = (BLOCK - x % BLOCK).min(x0 + n - x);
            for j in 0..k {
                out[i + j as usize] = self.px[base + (x % BLOCK + j) as usize] & 0xff_ffff;
            }
            x += k;
        }
    }
}

/// Um móvel do editor (recorte de uma folha comprada).
pub struct PieceData {
    /// "folha:x:y", estável entre versões (é o que vai no arquivo salvo).
    pub key: &'static str,
    /// Categoria: B camas, S sofás, M mesas, A armários, C cozinha e
    /// banheiro, P plantas, D enfeites, T tapetes, W parede.
    pub cat: u8,
    pub w: i32,
    pub h: i32,
    pub start: usize,
    pub len: usize,
}

include!(concat!(env!("OUT_DIR"), "/moveis.rs"));

/// As categorias do editor, na ordem da barra.
pub const CATEGORIES: [(u8, &str); 9] = [
    (b'B', "Camas"),
    (b'S', "Sofás"),
    (b'M', "Mesas"),
    (b'A', "Armários"),
    (b'C', "Cozinha"),
    (b'P', "Plantas"),
    (b'D', "Enfeites"),
    (b'T', "Tapetes"),
    (b'W', "Parede"),
];

/// Pixels de um móvel do editor (0xFF_RRGGBB ou 0).
pub fn piece_pixels(i: usize) -> Vec<u32> {
    let p = &PIECES[i];
    let data = &PIECE_PX[p.start..p.start + p.len];
    let n = (p.w * p.h) as usize;
    let mut out = Vec::with_capacity(n);
    for ch in data.chunks_exact(3) {
        let run = ch[0] as usize + 1;
        let k = u16::from_le_bytes([ch[1], ch[2]]) as usize;
        let v = if k == 0 || k * 3 + 2 >= PIECE_PAL.len() {
            0
        } else {
            0xff00_0000
                | (PIECE_PAL[k * 3] as u32) << 16
                | (PIECE_PAL[k * 3 + 1] as u32) << 8
                | PIECE_PAL[k * 3 + 2] as u32
        };
        out.extend(std::iter::repeat(v).take(run));
    }
    out.resize(n, 0);
    out
}

pub fn piece_by_key(key: &str) -> Option<usize> {
    PIECES.iter().position(|p| p.key == key)
}

/// De onde vem um móvel do quarto: do mapa (índice do objeto) ou do editor.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Src {
    Map(usize),
    Piece(usize),
}

/// Um móvel no quarto, como o editor guarda: o que é, onde, se está
/// espelhado e o tamanho (em %, 100 = o tamanho da folha).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Placed {
    pub src: Src,
    pub x: i32,
    pub y: i32,
    pub flip: bool,
    pub size: u16,
}

/// Os tamanhos que o editor oferece (em %).
pub const SIZES: [u16; 10] = [50, 60, 75, 90, 100, 125, 150, 200, 250, 300];

/// O tamanho seguinte (ou anterior) da lista.
pub fn next_size(size: u16, up: bool) -> u16 {
    let i = SIZES
        .iter()
        .position(|&s| s >= size)
        .unwrap_or(SIZES.len() - 1);
    if up {
        if SIZES[i] > size {
            SIZES[i]
        } else {
            SIZES[(i + 1).min(SIZES.len() - 1)]
        }
    } else {
        SIZES[i.saturating_sub(1)]
    }
}

/// Largura e altura de um móvel em `size`%.
pub fn scaled(w: i32, h: i32, size: u16) -> (i32, i32) {
    let k = size as i32;
    (((w * k + 50) / 100).max(1), ((h * k + 50) / 100).max(1))
}

/// Os pixels de um móvel como ele fica no quarto (espelhado e no tamanho):
/// largura, altura e pixels.
pub fn placed_pixels(data: &RoomData, p: &Placed) -> (i32, i32, Vec<u32>) {
    let (w, h, mut px) = match p.src {
        Src::Map(i) => {
            let o = &data.objects[i];
            (o.w, o.h, unpack(o.px, data.pal, (o.w * o.h) as usize))
        }
        Src::Piece(i) => (PIECES[i].w, PIECES[i].h, piece_pixels(i)),
    };
    if p.flip {
        for row in px.chunks_mut(w.max(1) as usize) {
            row.reverse();
        }
    }
    if p.size == 100 || p.size == 0 {
        return (w, h, px);
    }
    // Pixel art: amplia e reduz pegando o pixel mais perto.
    let (nw, nh) = scaled(w, h, p.size);
    let mut out = Vec::with_capacity((nw * nh) as usize);
    for y in 0..nh {
        let sy = ((y * h) / nh).min(h - 1);
        for x in 0..nw {
            let sx = ((x * w) / nw).min(w - 1);
            out.push(px[(sy * w + sx) as usize]);
        }
    }
    (nw, nh, out)
}

/// A arrumação do quarto (a ordem é a ordem em que foram postos).
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Layout(pub Vec<Placed>);

impl Layout {
    /// Os móveis do mapa, onde o mapa põe.
    pub fn default_for(data: &RoomData) -> Layout {
        Layout(
            data.objects
                .iter()
                .enumerate()
                .map(|(i, o)| Placed {
                    src: Src::Map(i),
                    x: o.x,
                    y: o.y,
                    flip: false,
                    size: 100,
                })
                .collect(),
        )
    }

    /// Texto do arquivo salvo: uma linha por móvel.
    pub fn to_text(&self) -> String {
        let mut s = String::from("prismo-quarto 1\n");
        for p in &self.0 {
            let (f, z) = (p.flip as u8, p.size);
            match p.src {
                Src::Map(i) => s.push_str(&format!("m {i} {} {} {f} {z}\n", p.x, p.y)),
                Src::Piece(i) => {
                    s.push_str(&format!("p {} {} {} {f} {z}\n", PIECES[i].key, p.x, p.y))
                }
            }
        }
        s
    }

    /// Lê o arquivo salvo. Móveis que não existem mais ficam de fora.
    pub fn from_text(text: &str, data: &RoomData) -> Option<Layout> {
        let mut lines = text.lines();
        if !lines.next()?.starts_with("prismo-quarto") {
            return None;
        }
        let mut out = Vec::new();
        for l in lines {
            let f: Vec<&str> = l.split_whitespace().collect();
            if f.len() < 5 {
                continue;
            }
            let (Ok(x), Ok(y)) = (f[2].parse::<i32>(), f[3].parse::<i32>()) else {
                continue;
            };
            let src = match f[0] {
                "m" => match f[1].parse::<usize>() {
                    Ok(i) if i < data.objects.len() => Src::Map(i),
                    _ => continue,
                },
                "p" => match piece_by_key(f[1]) {
                    Some(i) => Src::Piece(i),
                    None => continue,
                },
                _ => continue,
            };
            out.push(Placed {
                src,
                x,
                y,
                flip: f[4] == "1",
                size: f
                    .get(5)
                    .and_then(|z| z.parse::<u16>().ok())
                    .unwrap_or(100)
                    .clamp(SIZES[0], SIZES[SIZES.len() - 1]),
            });
        }
        Some(Layout(out))
    }
}

pub struct Obj {
    pub src: Src,
    pub name: &'static str,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub flip: bool,
    pub size: u16,
    pub px: Vec<u32>,
    /// Retângulo do chão que ele ocupa (x0, y0, x1, y1), se ocupa.
    pub foot: Option<(i32, i32, i32, i32)>,
    /// Linha usada para saber quem fica na frente.
    pub depth: i32,
    /// Tapetes e coisas de parede: ficam no fundo, embaixo de tudo.
    pub flat: bool,
    /// Peça de cenário que balança (moita, flor, capim...).
    pub mexe: Option<crate::cenario::Mexe>,
}

impl Obj {
    /// O ponto (do mapa) cai num pixel desenhado do móvel?
    pub fn hit(&self, x: i32, y: i32) -> bool {
        x >= self.x
            && y >= self.y
            && x < self.x + self.w
            && y < self.y + self.h
            && self.px[((y - self.y) * self.w + x - self.x) as usize] != 0
    }
}

pub struct Room {
    pub data: &'static RoomData,
    pub bg: Bg,
    pub objs: Vec<Obj>,
    pub gw: i32,
    pub gh: i32,
    pub free: Vec<bool>,
    /// Móveis perto de cada pedaço de NEAR x NEAR pixels (para não olhar
    /// todos os objetos da cidade a cada passo).
    near: Vec<Vec<u32>>,
    nw: i32,
    /// Relógio das peças que balançam (segundos).
    pub t: f64,
}

/// Lado dos pedaços do índice de móveis.
const NEAR: i32 = 64;

fn is_bed(name: &str) -> bool {
    name.starts_with("caminha")
}

fn make_obj(data: &'static RoomData, p: &Placed) -> Obj {
    let (name, kind, w0, h0, map_foot, cat) = match p.src {
        Src::Map(i) => {
            let o = &data.objects[i];
            (o.name, o.kind, o.w, o.h, o.foot, 0u8)
        }
        Src::Piece(i) => {
            let d = &PIECES[i];
            let name = if d.cat == b'B' { "caminha" } else { "movel" };
            (name, "chao", d.w, d.h, -1, d.cat)
        }
    };
    let (w, h, px) = placed_pixels(data, p);
    let map_foot = if map_foot > 0 {
        ((map_foot * h + h0 / 2) / h0.max(1)).max(1)
    } else {
        map_foot
    };
    let (x, y) = (p.x, p.y);
    let bed = is_bed(name);
    let flat = cat == b'T' || cat == b'W' || kind == "plano";
    // Enfeite pequeno: não ocupa o chão (pode ir em cima da mesa).
    let small = matches!(cat, b'D' | b'P') && w0.max(h0) <= 20;
    // Moitas não ocupam o chão: o gato entra nelas para se esconder.
    let foot = if bed || flat || small || kind == "livre" || kind == "plano" || esconde(name) {
        None
    } else {
        let f = if map_foot >= 0 {
            map_foot
        } else {
            ((h as f64 * 0.42).round() as i32).clamp(6, h)
        };
        (f > 0).then_some((x + 1, y + h - f, x + w - 1, y + h))
    };
    // A caminha fica embaixo do gato quando ele deita nela.
    let depth = if flat {
        i32::MIN / 2
    } else if bed {
        y + 2
    } else {
        y + h
    };
    Obj {
        src: p.src,
        name,
        x,
        y,
        w,
        h,
        flip: p.flip,
        size: p.size,
        px,
        foot,
        depth,
        flat,
        mexe: match p.src {
            Src::Map(_) if !p.flip && p.size == 100 => {
                crate::cenario::arte(name, w, h).map(|a| crate::cenario::Mexe::new(a, x, y))
            }
            _ => None,
        },
    }
}

impl Room {
    pub fn new(data: &'static RoomData) -> Room {
        Room::with_layout(data, &Layout::default_for(data))
    }

    pub fn with_layout(data: &'static RoomData, layout: &Layout) -> Room {
        let bg = Bg::new(data);
        let (gw, gh) = (data.w / CELL, data.h / CELL);
        let mut room = Room {
            data,
            bg,
            objs: Vec::new(),
            gw,
            gh,
            free: Vec::new(),
            near: Vec::new(),
            nw: 1,
            t: 0.0,
        };
        room.set_layout(layout);
        room
    }

    /// Arruma o quarto de novo (o editor chama a cada mudança).
    pub fn set_layout(&mut self, layout: &Layout) {
        let n = self.data.objects.len();
        self.objs = layout
            .0
            .iter()
            .filter(|p| match p.src {
                Src::Map(i) => i < n,
                Src::Piece(i) => i < PIECES.len(),
            })
            .map(|p| make_obj(self.data, p))
            .collect();
        // Enfeite sem pé em cima de um móvel: fica na frente dele.
        let feet: Vec<(i32, i32, i32, i32, i32)> = self
            .objs
            .iter()
            .filter(|o| o.foot.is_some())
            .map(|o| (o.x, o.y, o.x + o.w, o.y + o.h, o.depth))
            .collect();
        for o in self.objs.iter_mut() {
            if o.foot.is_some() || o.flat || is_bed(o.name) {
                continue;
            }
            for &(x0, y0, x1, y1, d) in &feet {
                let over = o.x < x1 && o.x + o.w > x0 && o.y < y1 && o.y + o.h > y0;
                if over && o.depth <= d {
                    o.depth = d + 1;
                }
            }
        }
        // Índice dos móveis por pedaço do mapa (com uma folga em volta).
        self.nw = (self.data.w + NEAR - 1) / NEAR;
        let nh = (self.data.h + NEAR - 1) / NEAR;
        self.near = vec![Vec::new(); (self.nw * nh) as usize];
        for (i, o) in self.objs.iter().enumerate() {
            let (x0, y0) = ((o.x - 8).max(0) / NEAR, (o.y - 8).max(0) / NEAR);
            let x1 = ((o.x + o.w + 8) / NEAR).min(self.nw - 1);
            let y1 = ((o.y + o.h + 8) / NEAR).min(nh - 1);
            for cy in y0..=y1 {
                for cx in x0..=x1 {
                    self.near[(cy * self.nw + cx) as usize].push(i as u32);
                }
            }
        }
        self.free = vec![false; (self.gw * self.gh) as usize];
        for cy in 0..self.gh {
            for cx in 0..self.gw {
                let (x, y) = (cx * CELL + CELL / 2, cy * CELL + CELL / 2);
                self.free[(cy * self.gw + cx) as usize] = self.open_at(x, y);
            }
        }
    }

    /// A arrumação de agora.
    pub fn layout(&self) -> Layout {
        Layout(
            self.objs
                .iter()
                .map(|o| Placed {
                    src: o.src,
                    x: o.x,
                    y: o.y,
                    flip: o.flip,
                    size: o.size,
                })
                .collect(),
        )
    }

    /// Os móveis que podem estar em (x, y) (folga de 8 px).
    fn near(&self, x: i32, y: i32) -> impl Iterator<Item = &Obj> {
        let k = if x < 0 || y < 0 || x >= self.data.w || y >= self.data.h {
            usize::MAX
        } else {
            ((y / NEAR) * self.nw + x / NEAR) as usize
        };
        self.near
            .get(k)
            .map(|v| v.as_slice())
            .unwrap_or(&[])
            .iter()
            .map(move |&i| &self.objs[i as usize])
    }

    /// O móvel desenhado por cima no ponto (índice em `objs`).
    pub fn obj_at(&self, x: i32, y: i32) -> Option<usize> {
        let mut best: Option<(i32, usize)> = None;
        for (i, o) in self.objs.iter().enumerate() {
            if o.hit(x, y) && best.map_or(true, |(d, _)| o.depth >= d) {
                best = Some((o.depth, i));
            }
        }
        best.map(|b| b.1)
    }

    /// O que tem no bloco de (x, y): 0 chão, 1 parede, 2 água (fora do mapa
    /// conta como parede).
    fn tile_kind(&self, x: i32, y: i32) -> u8 {
        let d = self.data;
        if x < 0 || y < 0 || x >= d.w || y >= d.h {
            return 1;
        }
        d.solid
            .get(((y / d.tile) * d.cols + x / d.tile) as usize)
            .copied()
            .unwrap_or(1)
    }

    /// Não dá para andar: parede ou água (quem anda no chão não entra nela).
    fn solid_tile(&self, x: i32, y: i32) -> bool {
        self.tile_kind(x, y) != 0
    }

    /// Parede de verdade (a água deixa passar flecha e o gato nadando).
    fn wall_tile(&self, x: i32, y: i32) -> bool {
        self.tile_kind(x, y) == 1
    }

    /// Água em (x, y): o gato entra nadando.
    pub fn water_at(&self, x: f64, y: f64) -> bool {
        self.tile_kind(x.round() as i32, y.round() as i32) == 2
    }

    /// O mapa tem água onde se nada?
    pub fn has_water(&self) -> bool {
        self.data.solid.contains(&2)
    }

    /// Os pés do gato cabem em (x, y)? O corpo tem uns 10 px de largura.
    /// Um ponto que segura uma flecha: parede ou o pé de um móvel.
    pub fn blocks_point(&self, x: f64, y: f64) -> bool {
        let (x, y) = (x.round() as i32, y.round() as i32);
        self.wall_tile(x, y)
            || self.near(x, y).any(|o| {
                o.foot.map_or(false, |(x0, y0, x1, y1)| {
                    x >= x0 && x < x1 && y >= y0 && y < y1
                })
            })
    }

    /// Onde a bolinha não entra: parede ou qualquer parte de um móvel (assim
    /// ela nunca fica atrás ou em cima dele).
    pub fn blocks_ball(&self, x: f64, y: f64) -> bool {
        let (x, y) = (x.round() as i32, y.round() as i32);
        self.solid_tile(x, y)
            || self.near(x, y).any(|o| {
                o.foot.is_some() && x >= o.x && x < o.x + o.w && y >= o.y && y < o.y + o.h + 2
            })
    }

    /// O lugar alto mais perto de (x, y) onde o gato alcança subir: um
    /// móvel alto (árvore, poste, casa, prédio) ou uma árvore desenhada no
    /// chão (retângulo `alto` do mapa).
    pub fn high_near(&self, x: f64, y: f64) -> Option<HighSpot> {
        // Distância do ponto até o retângulo (0 dentro).
        let dist = |x0: f64, y0: f64, x1: f64, y1: f64| {
            let dx = (x0 - x).max(x - x1).max(0.0);
            let dy = (y0 - y).max(y - y1).max(0.0);
            dx.hypot(dy)
        };
        let near_pt = |x0: f64, y0: f64, x1: f64, y1: f64| (x.clamp(x0, x1), y.clamp(y0, y1));
        let mut best: Option<(f64, HighSpot)> = None;
        let mut offer = |d: f64, spot: HighSpot| {
            if d <= CLIMB_REACH && best.map_or(true, |(b, _)| d < b) {
                best = Some((d, spot));
            }
        };
        for o in &self.objs {
            if o.flat || o.h < CLIMB_MIN {
                continue;
            }
            let Some((x0, y0, x1, y1)) = o.foot else {
                continue;
            };
            let d = dist(x0 as f64, y0 as f64, x1 as f64, y1 as f64);
            if d > CLIMB_REACH {
                continue;
            }
            // O ponto mais alto do meio do desenho: lá vão os pés.
            let cx = o.w / 2;
            let mut top = o.h;
            let mut at = cx;
            for c in (cx - 3).max(0)..(cx + 4).min(o.w) {
                if let Some(r) = (0..o.h).find(|&r| o.px[(r * o.w + c) as usize] != 0) {
                    if r < top {
                        top = r;
                        at = c;
                    }
                }
            }
            if top >= o.h {
                continue;
            }
            let sink = (o.h as f64 * 0.1).clamp(3.0, 12.0);
            offer(
                d,
                HighSpot {
                    top: ((o.x + at) as f64 + 0.5, (o.y + top) as f64 + sink),
                    depth: o.depth + 1,
                    near: near_pt(x0 as f64, y0 as f64, x1 as f64, y1 as f64),
                    mid: ((x0 + x1) as f64 / 2.0, (y0 + y1) as f64 / 2.0),
                },
            );
        }
        for &(hx, hy, hw, hh) in self.data.highs {
            if hh < CLIMB_MIN {
                continue;
            }
            // A copa toda bloqueia: vale chegar perto de qualquer lado.
            let r = (
                (hx + 4) as f64,
                (hy + hh / 3) as f64,
                (hx + hw - 4) as f64,
                (hy + hh) as f64,
            );
            let d = dist(r.0, r.1, r.2, r.3);
            let sink = (hh as f64 * 0.18).clamp(6.0, 22.0);
            offer(
                d,
                HighSpot {
                    top: (hx as f64 + hw as f64 / 2.0, hy as f64 + sink),
                    depth: hy + hh + 1,
                    near: near_pt(r.0, r.1, r.2, r.3),
                    mid: ((r.0 + r.2) / 2.0, (r.1 + r.3) / 2.0),
                },
            );
        }
        best.map(|b| b.1)
    }

    /// O ponto livre para a bolinha mais perto de (x, y).
    pub fn free_for_ball(&self, x: f64, y: f64) -> (f64, f64) {
        for r in 0..40 {
            let r = r as f64 * 2.0;
            let n = ((r * 0.8) as i32).max(1) * 4;
            for k in 0..n {
                let a = k as f64 / n as f64 * std::f64::consts::TAU;
                let (px, py) = (x + r * a.cos(), y + r * a.sin());
                let ok = (6.0..self.data.w as f64 - 6.0).contains(&px)
                    && (6.0..self.data.h as f64 - 3.0).contains(&py)
                    && [(0.0, 0.0), (3.5, 0.0), (-3.5, 0.0), (0.0, 3.5), (0.0, -3.5)]
                        .iter()
                        .all(|d| !self.blocks_ball(px + d.0, py + d.1));
                if ok {
                    return (px, py);
                }
            }
        }
        (x, y)
    }

    pub fn open_at(&self, x: i32, y: i32) -> bool {
        self.fits(x, y, false)
    }

    /// Como `open_at`, mas a água também vale (o gato entra nadando).
    pub fn swim_open_at(&self, x: i32, y: i32) -> bool {
        self.fits(x, y, true)
    }

    fn fits(&self, x: i32, y: i32, swim: bool) -> bool {
        const HALF: i32 = 5;
        if x < HALF + 1 || x >= self.data.w - HALF - 1 || y >= self.data.h - 1 {
            return false;
        }
        for (dx, dy) in [(-HALF, 0), (HALF, 0), (0, 0), (0, -3)] {
            let k = self.tile_kind(x + dx, y + dy);
            if k == 1 || (k == 2 && !swim) {
                return false;
            }
        }
        !self.near(x, y).any(|o| {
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

    pub fn center(c: (i32, i32)) -> (f64, f64) {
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
        self.objs
            .iter()
            .find(|o| is_bed(o.name))
            .map(|o| (o.x as f64 + o.w as f64 / 2.0, (o.y + o.h) as f64 - 3.0))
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
//
// Movimento com peso: velocidade que acelera e freia, animação que anda no
// ritmo dos passos (a pata não escorrega), virada com um quadro de frente, e
// transições entre as poses (levantar, abaixar, deitar, espreguiçar).

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Act {
    Idle,
    Sit,
    Groom,
    Loaf,
    Lie,
    Sleep,
}

fn resting(a: Act) -> bool {
    matches!(a, Act::Loaf | Act::Lie | Act::Sleep)
}

#[derive(Clone, Debug)]
pub struct Cat {
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
    pub face: i32,
    pub path: Vec<(f64, f64)>,
    /// O que está fazendo parado (ou vai fazer quando chegar).
    pub act: Act,
    pub then: Act,
    pub left: f64,
    pub clock: f64,
    /// Indo para a caminha (para deitar em cima dela no fim).
    pub to_bed: bool,
    /// Tempo andando sem chegar mais perto do ponto (preso num canto).
    stuck: f64,
    stuck_d: f64,
    /// Andando neste quadro, e correndo.
    pub moving: bool,
    pub running: bool,
    /// Parado sem comando há quanto tempo (no modo controle).
    pub still: f64,
    /// Distância andada (em pixels do mapa): escolhe o quadro dos passos.
    pub stride: f64,
    /// Quadros de transição ainda por mostrar (nome, segundos).
    pub trans: Vec<(&'static str, f64)>,
    /// Corre neste trajeto (no modo livre).
    pub hurry: bool,
    /// Rolada: tempo que falta, direção, e a pausa antes da próxima.
    pub roll: f64,
    pub roll_dir: (f64, f64),
    pub roll_cool: f64,
    /// Golpe de espada: tempo que falta, e a pausa antes do próximo.
    pub atk: f64,
    pub atk_cool: f64,
    /// Direção do golpe (tamanho 1, y para baixo): qualquer ângulo.
    pub atk_dir: (f64, f64),
    /// Escudo levantado neste quadro.
    pub guarding: bool,
    /// Mirando: direção da mira (tamanho 1).
    pub aiming: Option<(f64, f64)>,
    /// Quadro da corda solta depois do tiro, e a pausa antes do próximo.
    pub shot: f64,
    pub shot_cool: f64,
    /// Flechas que acabaram de sair (a casinha pega e faz voar).
    pub shots: Vec<Arrow>,
    /// Olhando para o mouse: andar não vira o gato.
    pub looking: bool,
    /// Combo da espada: qual golpe da sequência (0, 1 ou 2), quanto dura o
    /// golpe atual, se o próximo já foi pedido, e quanto tempo depois do fim
    /// ainda dá para emendar.
    pub combo: u8,
    pub atk_len: f64,
    pub atk_queued: bool,
    pub combo_window: f64,
    /// Número do golpe (cada monstro apanha uma vez por golpe).
    pub swing: u32,
    /// A classe (a pelagem): que armas e habilidades usa.
    pub classe: Classe,
    /// Recarga da habilidade do F, e da defesa (segundos).
    pub f_cool: f64,
    pub def_cool: f64,
    /// Tempo segurando uma defesa que tem limite (runas, bolha, estático).
    pub def_on: f64,
    /// Arqueiro: carregando a flecha (segundos segurando).
    pub charge: Option<f64>,
    /// Botões no quadro anterior (para ver o aperto).
    prev_aim: bool,
    prev_guard: bool,
    /// Disparada curta (passo sombrio, salto, corrida trovão): tempo que
    /// falta, duração, direção, velocidade, invencível no começo, e qual.
    pub dash: f64,
    pub dash_len: f64,
    pub dash_dir: (f64, f64),
    pub dash_speed: f64,
    pub dash_inv: f64,
    pub dash_kind: Dash,
    /// Assassino: o próximo golpe é crítico (esquivou no último instante).
    pub crit_next: bool,
    /// Assassino: sumido na sombra (segundos), e o golpe forte ao sair.
    pub invis: f64,
    /// Dentro de uma moita (a casa liga a cada passo): fica meio apagado.
    pub na_moita: bool,
    pub shadow_strike: bool,
    /// Tanque: modo pãozinho (segundos), e a casca (armadura que volta).
    pub pao: f64,
    pub casca: u8,
    pub casca_t: f64,
    /// Curandeiro: barra de bênção (0 a 1).
    pub bencao: f64,
    /// Bruxo: gotas de sombra e o dano juntando para a próxima.
    pub gotas: u8,
    pub gotas_dano: f64,
    /// O que a casinha tem que fazer por causa do gato neste quadro
    /// (estrelas, chuva de flechas, bênção...).
    pub pedidos: Vec<Pedido>,
    /// Em cima de um lugar alto (árvore, poste, telhado), subindo ou
    /// descendo.
    pub perch: Option<Perch>,
    /// Nadando (os pés na água): mais devagar, sem bater nem rolar, e só a
    /// cabeça e as costas de fora.
    pub swim: bool,
}

/// O gato num lugar alto: subindo (t de 0 a 1), lá em cima, ou pulando de
/// volta para o chão.
#[derive(Clone, Copy, Debug)]
pub struct Perch {
    /// Onde os pés ficam lá em cima.
    pub top: (f64, f64),
    /// De onde subiu (desce para perto daqui).
    pub base: (f64, f64),
    /// Ordem de desenho: logo na frente do que ele subiu.
    pub depth: i32,
    /// Subindo: 0 a 1 (1 = lá em cima).
    pub t: f64,
    /// Tempo sentado lá em cima.
    pub sat: f64,
    /// Pulando para baixo: progresso (0 a 1) e onde cai.
    pub down: Option<(f64, (f64, f64))>,
}

/// Um lugar alto perto do gato: o ponto lá em cima e a ordem de desenho.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HighSpot {
    pub top: (f64, f64),
    pub depth: i32,
    /// Ponto mais perto do pé da coisa e o meio dele (para ver se o gato
    /// está correndo na direção dela).
    pub near: (f64, f64),
    pub mid: (f64, f64),
}

/// Altura mínima (pixels do mapa) de um móvel para o gato subir nele: umas
/// duas vezes o gato.
pub const CLIMB_MIN: i32 = 40;
/// Quão perto do pé da coisa o gato precisa estar para subir.
const CLIMB_REACH: f64 = 14.0;
/// Tempo subindo e pulando de volta (segundos).
pub const CLIMB_TIME: f64 = 0.45;
pub const DROP_TIME: f64 = 0.38;
/// Lá em cima, segurando Espaço: velocidade da câmera (pixels do mapa por
/// segundo) e até onde ela vai (em telas, para cada lado).
const LOOK_SPEED: f64 = 260.0;
const LOOK_REACH: f64 = 1.25;

/// Disparadas curtas das classes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Dash {
    Passo,
    Salto,
    Trovao,
}

/// Pedidos do gato para a casinha (efeitos no mundo).
#[derive(Clone, Copy, Debug)]
pub enum Pedido {
    /// Chuva de estrelas do mago nesse ponto.
    Estrelas(f64, f64),
    /// Chuva de flechas do arqueiro nesse ponto.
    ChuvaFlechas(f64, f64),
    /// Armadilha do arqueiro nesse ponto.
    Armadilha(f64, f64),
    /// Bênção do curandeiro (cura e empurra).
    Bencao,
    /// O pãozinho do creme começou (provoca) e acabou (onda de choque).
    Provocar,
    OndaPao,
    /// Gatinhos fantasmas do bruxo.
    Fantasmas,
    /// Passo sombrio: esquivou (a casinha vê se foi no último instante).
    Esquiva,
}

/// Faísca de um acerto: voa, cai e some.
#[derive(Clone, Copy, Debug)]
pub struct Spark {
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
    pub life: f64,
    pub max: f64,
    pub color: u32,
}

/// A espada num instante do golpe (veja `Cat::sword`).
#[derive(Clone, Copy, Debug)]
pub struct SwordNow {
    pub ox: f64,
    pub oy: f64,
    pub blade: f64,
    pub angle: f64,
    pub from: f64,
    pub p: f64,
}

/// Uma flecha voando (ou cravada na parede, com `stuck` > 0).
#[derive(Clone, Debug)]
pub struct Arrow {
    pub x: f64,
    pub y: f64,
    /// Altura acima do chão (sai da boca do gato).
    pub z: f64,
    pub vx: f64,
    pub vy: f64,
    pub life: f64,
    pub stuck: f64,
    /// Dano (pontos), atravessa monstros, e é faísca de magia (não crava).
    pub dano: f64,
    pub fura: bool,
    pub magia: bool,
}

/// Uma pedrinha cuspida pelo Seixo (ou rebatida pelo gato, `do_gato`).
#[derive(Clone, Debug)]
pub struct Pedra {
    pub x: f64,
    pub y: f64,
    /// Altura acima do chão.
    pub z: f64,
    pub vx: f64,
    pub vy: f64,
    pub life: f64,
    pub cor: (u32, u32),
    pub do_gato: bool,
    /// O último golpe de espada que rebateu (um por golpe).
    pub swing: u32,
}

/// Comandos do jogador num quadro: direção (-1 a 1 em cada eixo), correr, e
/// o botão de ação (só no quadro em que foi apertado).
#[derive(Clone, Copy, Default, Debug)]
pub struct Input {
    pub dx: f64,
    pub dy: f64,
    pub run: bool,
    pub action: bool,
    /// Rolar (só no quadro em que foi apertado).
    pub roll: bool,
    /// Bater com a espada, ou atirar se estiver mirando (só no quadro em
    /// que foi apertado).
    pub attack: bool,
    /// Segurando o escudo.
    pub guard: bool,
    /// Segurando a mira do arco, e para onde (relativo ao gato; None = para
    /// a frente ou para onde anda).
    pub aim: bool,
    pub aim_dir: Option<(f64, f64)>,
    /// Segurando o botão de bater (o arqueiro carrega a flecha).
    pub attack_held: bool,
    /// Para onde o mouse (ou o analógico direito) aponta, relativo ao gato:
    /// o gato olha para lá e bate para lá.
    pub look: Option<(f64, f64)>,
    /// Segurando Espaço (ou A): lá no alto, a direção move a câmera.
    pub look_hold: bool,
    /// Analógico direito do controle (lá no alto também move a câmera).
    pub stick2: Option<(f64, f64)>,
}

/// Velocidades (pixels do mapa por segundo) e quanto acelera e freia.
/// Rápido e responsivo (estilo roguelike): chega na velocidade máxima em
/// menos de um décimo de segundo e para quase na hora.
const WALK_SPEED: f64 = 40.0;
const PLAYER_WALK: f64 = 72.0;
const PLAYER_RUN: f64 = 124.0;
const ACCEL: f64 = 1400.0;
const BRAKE: f64 = 2200.0;
/// Quanto ele anda em um ciclo inteiro da animação.
const WALK_CYCLE: f64 = 42.0;
const RUN_CYCLE: f64 = 54.0;
/// Abaixo disso, conta como parado.
const STOPPED: f64 = 4.0;

/// Ciclos da folha de referência: o pulinho (s_cat 2 a 8) e a corrida.
const WALK: [&str; 7] = [
    "r_walk2", "r_walk3", "r_walk4", "r_walk5", "r_walk6", "r_walk7", "r_walk8",
];
const RUN: [&str; 6] = ["r_run1", "r_run2", "r_run3", "r_run4", "r_run5", "r_run6"];
/// Deitando para dormir (s_cat_sleep 1 a 8) e respirando dormindo.
const SLEEP_IN: [&str; 7] = [
    "r_sleep2", "r_sleep3", "r_sleep4", "r_sleep5", "r_sleep6", "r_sleep7", "r_sleep8",
];
const SLEEP_LOOP: [&str; 4] = ["r_sleep9", "r_sleep10", "r_sleep11", "r_sleep10"];
/// Rolada (estilo Dark Souls): rápida, perde velocidade no fim, e nos
/// primeiros instantes nada machuca o gato.
const ROLL_TIME: f64 = 0.38;
const ROLL_SPEED: f64 = 210.0;
const ROLL_IFRAMES: f64 = 0.30;
const ROLL_COOL: f64 = 0.12;
const ROLL: [&str; 8] = [
    "r_roll1", "r_roll2", "r_roll3", "r_roll4", "r_roll5", "r_roll6", "r_roll7", "r_roll8",
];
/// Espada: combo de três golpes. Os dois primeiros são cortes rápidos (um
/// de cima para baixo e o outro voltando), o terceiro é mais pesado: avança
/// mais, alcança mais longe e joga o monstro longe.
pub const ATK_TIMES: [f64; 3] = [0.26, 0.24, 0.36];
/// Pausa depois do último golpe do combo (antes de recomeçar).
const ATK_COOL: f64 = 0.06;
const COMBO_END_COOL: f64 = 0.22;
/// Depois de um golpe, quanto tempo ainda dá para emendar o próximo.
const COMBO_WINDOW: f64 = 0.28;
/// Apertou de novo no meio do golpe: a partir daqui guarda o pedido, e o
/// próximo golpe já sai nesta parte (corta a volta da espada).
const QUEUE_FROM: f64 = 0.3;
const CHAIN_AT: f64 = 0.72;
/// Empurrão no monstro: golpe normal e o último do combo.
pub const SWORD_PUSH: [f64; 3] = [180.0, 180.0, 300.0];
/// Escala do gato dentro da casinha (pixels do mapa por pixel do quadro).
pub const HOUSE_SCALE: i32 = 2;
/// Folga do acerto além da ponta da arma (pixels do mapa).
const REACH_PAD: f64 = 5.0;
/// Partes do golpe (fração do tempo): prepara até SWING_FROM, a espada
/// varre até SWING_TO, e depois volta.
const SWING_FROM: f64 = 0.25;
const SWING_TO: f64 = 0.6;
/// A partir daqui (seno do ângulo) o golpe é reto para cima ou para baixo.
const VERTICAL: f64 = 0.8;
/// Escudo: anda devagar com ele levantado.
const GUARD_SPEED: f64 = 28.0;
/// Nadando: mais devagar que andando (e um pouco mais rápido segurando o
/// botão de correr).
/// Os quadros do nado (a cabecinha boiando, de um lado para o outro).
const SWIM: [&str; 4] = ["r_swim1", "r_swim2", "r_swim3", "r_swim4"];
pub const SWIM_SPEED: f64 = 44.0;
pub const SWIM_FAST: f64 = 62.0;
/// Quanto do gato fica debaixo d'água (pixels do mapa acima dos pés).
const SWIM_SINK: i32 = 3;
/// Arco: velocidade da flecha e pausa entre tiros.
pub const ARROW_SPEED: f64 = 240.0;
const SHOT_COOL: f64 = 0.35;
/// Sentado parado (primeiro quadro da folha).
const SIT: &str = "r_walk1";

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
            vx: 0.0,
            vy: 0.0,
            face: 1,
            path: Vec::new(),
            act: Act::Sit,
            then: Act::Idle,
            left: 1.5,
            clock: 0.0,
            to_bed: false,
            stuck: 0.0,
            stuck_d: 1e9,
            moving: false,
            running: false,
            still: 0.0,
            stride: 0.0,
            trans: Vec::new(),
            hurry: false,
            roll: 0.0,
            roll_dir: (1.0, 0.0),
            roll_cool: 0.0,
            atk: 0.0,
            atk_cool: 0.0,
            atk_dir: (1.0, 0.0),
            guarding: false,
            aiming: None,
            shot: 0.0,
            shot_cool: 0.0,
            shots: Vec::new(),
            looking: false,
            combo: 0,
            atk_len: Classe::Guerreiro.arma().unwrap().tempos[0],
            atk_queued: false,
            combo_window: 0.0,
            swing: 0,
            classe: Classe::Guerreiro,
            f_cool: 0.0,
            def_cool: 0.0,
            def_on: 0.0,
            charge: None,
            prev_aim: false,
            prev_guard: false,
            dash: 0.0,
            dash_len: 1.0,
            dash_dir: (1.0, 0.0),
            dash_speed: 0.0,
            dash_inv: 0.0,
            dash_kind: Dash::Passo,
            crit_next: false,
            invis: 0.0,
            na_moita: false,
            shadow_strike: false,
            pao: 0.0,
            casca: 0,
            casca_t: 0.0,
            bencao: 0.0,
            gotas: 0,
            gotas_dano: 0.0,
            pedidos: Vec::new(),
            perch: None,
            swim: false,
        }
    }

    /// Troca a classe (a pelagem): zera recargas e o que era de outra.
    pub fn set_classe(&mut self, c: Classe) {
        self.classe = c;
        self.f_cool = 0.0;
        self.def_cool = 0.0;
        self.def_on = 0.0;
        self.charge = None;
        self.invis = 0.0;
        self.shadow_strike = false;
        self.crit_next = false;
        self.pao = 0.0;
        self.casca = if c == Classe::Tanque {
            classes::CASCA_MAX
        } else {
            0
        };
        self.casca_t = 0.0;
        self.bencao = 0.0;
        self.gotas = 0;
        self.gotas_dano = 0.0;
        self.atk = 0.0;
        self.combo = 0;
        self.dash = 0.0;
    }

    /// Um gato novo no lugar deste (outro mapa, outro ponto) continua da
    /// mesma classe, com as recargas e contadores.
    pub fn keep_class_of(&mut self, old: &Cat) {
        self.classe = old.classe;
        self.f_cool = old.f_cool;
        self.def_cool = old.def_cool;
        self.casca = old.casca;
        self.casca_t = old.casca_t;
        self.bencao = old.bencao;
        self.gotas = old.gotas;
        self.gotas_dano = old.gotas_dano;
    }

    /// A arma de corpo a corpo da classe (a espada para quem atira).
    pub fn arma(&self) -> &'static classes::Arma {
        self.classe
            .arma()
            .unwrap_or_else(|| Classe::Guerreiro.arma().unwrap())
    }

    pub fn walking(&self) -> bool {
        !self.path.is_empty()
    }

    pub fn speed(&self) -> f64 {
        self.vx.hypot(self.vy)
    }

    /// Muda o que ele faz parado, com os quadros do meio do caminho.
    fn set_act(&mut self, a: Act) {
        if a == self.act {
            return;
        }
        let t: &[(&'static str, f64)] = match (self.act, a) {
            (Act::Idle | Act::Sit | Act::Groom, Act::Loaf | Act::Lie) => &[("crouch1", 0.12)],
            (Act::Loaf | Act::Lie, Act::Sit | Act::Groom) => &[("crouch1", 0.1)],
            (Act::Loaf | Act::Lie, Act::Sleep) => &[("crouch1", 0.1)],
            _ => &[],
        };
        self.trans.extend_from_slice(t);
        // Dormir: a sequência inteira da folha, do sentado ao enroladinho.
        if a == Act::Sleep {
            self.trans.extend(SLEEP_IN.iter().map(|f| (*f, 0.11)));
        }
        if self.act == Act::Sleep {
            self.trans
                .extend(SLEEP_IN.iter().rev().skip(1).map(|f| (*f, 0.05)));
        }
        self.act = a;
    }

    /// Quadros antes de sair andando, conforme a pose em que estava.
    fn start_moving(&mut self, player: bool) {
        if self.act == Act::Idle {
            return;
        }
        // Interrompe o que estava no meio (deitando, por exemplo).
        self.trans.clear();
        match self.act {
            // Acordando no modo livre: levanta devagar e espreguiça.
            Act::Sleep if !player => {
                self.trans.extend(SLEEP_IN.iter().rev().map(|f| (*f, 0.08)));
                self.trans.push(("stretch", 0.45));
            }
            // No controle: levanta num piscar (a sequência ao contrário, rápida).
            Act::Sleep => self
                .trans
                .extend(SLEEP_IN.iter().rev().step_by(2).map(|f| (*f, 0.035))),
            Act::Loaf | Act::Lie => self.trans.push(("crouch1", 0.05)),
            _ => {}
        }
        self.act = Act::Idle;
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

    /// Acelera na direção (ux, uy) (tamanho até 1) até `top`, freia quando
    /// ela é zero, e anda sem atravessar nada.
    fn drive(&mut self, room: &Room, ux: f64, uy: f64, top: f64, dt: f64) {
        let (tx, ty) = (ux * top, uy * top);
        let (dx, dy) = (tx - self.vx, ty - self.vy);
        let d = dx.hypot(dy);
        // Freia mais forte do que acelera (gato para rápido).
        let along = self.vx * tx + self.vy * ty;
        let rate = if tx.hypot(ty) < 1.0 || along < 0.0 {
            BRAKE
        } else {
            ACCEL
        };
        let k = (rate * dt / d.max(1e-9)).min(1.0);
        self.vx += dx * k;
        self.vy += dy * k;
        // Vira na hora, sem perder o embalo (a não ser que olhe para o mouse).
        if !self.looking && ux.abs() > 0.3 && ux.signum() as i32 != self.face {
            self.face = ux.signum() as i32;
        }
        self.slide(room, dt);
    }

    /// Anda com a velocidade atual, sem atravessar nada.
    fn slide(&mut self, room: &Room, dt: f64) {
        let (nx, ny) = (self.x + self.vx * dt, self.y + self.vy * dt);
        let (x0, y0) = (self.x, self.y);
        if room.swim_open_at(nx.round() as i32, self.y.round() as i32) {
            self.x = nx;
        } else {
            self.vx = 0.0;
        }
        if room.swim_open_at(self.x.round() as i32, ny.round() as i32) {
            self.y = ny;
        } else {
            self.vy = 0.0;
        }
        self.swim = room.water_at(self.x, self.y);
        let moved = (self.x - x0).hypot(self.y - y0);
        // Saindo do parado: o ciclo começa do primeiro quadro (o impulso).
        if !self.moving {
            self.stride = 0.0;
        }
        self.stride += moved;
        self.moving = self.speed() > STOPPED;
        self.running = self.speed() > (PLAYER_WALK + PLAYER_RUN) / 2.0;
    }

    /// Mostra os quadros de transição. Devolve true enquanto tem algum.
    fn play_trans(&mut self, dt: f64) -> bool {
        let Some(t) = self.trans.first_mut() else {
            return false;
        };
        t.1 -= dt;
        if t.1 <= 0.0 {
            self.trans.remove(0);
        }
        true
    }

    /// Segue o caminho; devolve true quando chegou.
    fn follow(&mut self, room: &Room, top: f64, dt: f64) -> bool {
        while let Some(&(px, py)) = self.path.first() {
            if (px - self.x).hypot(py - self.y) < 2.0 && self.path.len() > 1 {
                self.path.remove(0);
            } else {
                break;
            }
        }
        let Some(&(px, py)) = self.path.first() else {
            return true;
        };
        let (dx, dy) = (px - self.x, py - self.y);
        let d = dx.hypot(dy);
        if self.path.len() == 1 && d < 1.0 {
            self.path.clear();
            self.vx = 0.0;
            self.vy = 0.0;
            self.moving = false;
            return true;
        }
        // Chegando no fim, vai freando (sem parar de supetão).
        let rest: f64 = d + self
            .path
            .windows(2)
            .map(|w| (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1))
            .sum::<f64>();
        // Preso (encostado num móvel ou na parede): desiste e fica onde está.
        if rest < self.stuck_d - 0.5 {
            self.stuck_d = rest;
            self.stuck = 0.0;
        } else {
            self.stuck += dt;
            if self.stuck > 1.2 {
                self.path.clear();
                self.vx = 0.0;
                self.vy = 0.0;
                self.moving = false;
                self.stuck = 0.0;
                self.stuck_d = 1e9;
                return true;
            }
        }
        let cap = (2.0 * BRAKE * 0.5 * rest).sqrt().max(10.0);
        let speed = top.min(cap);
        self.drive(room, dx / d, dy / d, speed, dt);
        false
    }

    fn go(&mut self, room: &Room, goal: (i32, i32), then: Act) -> bool {
        match room.path(self.x, self.y, goal) {
            Some(p) if !p.is_empty() => {
                self.path = p;
                self.stuck = 0.0;
                self.stuck_d = 1e9;
                self.then = then;
                true
            }
            _ => false,
        }
    }

    /// Manda o gato andar até (x, y) do mapa e sentar lá.
    pub fn walk_to(&mut self, room: &Room, x: f64, y: f64) {
        self.leave_bed(room);
        if let Some(c) = room.nearest_free(x, y) {
            if self.go(room, c, Act::Sit) {
                self.still = 0.0;
                self.start_moving(true);
            }
        }
    }

    /// Chegou onde ia: faz o que tinha planejado.
    fn arrive(&mut self, room: &Room) {
        if self.to_bed {
            if let Some((bx, by)) = room.bed_spot() {
                self.x = bx;
                self.y = by;
            }
        }
        self.set_act(self.then);
        self.left = match self.then {
            Act::Sleep => rnd_range(20.0, 45.0),
            Act::Idle => rnd_range(0.6, 2.0),
            _ => rnd_range(3.0, 8.0),
        };
    }

    /// Um passo no modo controle: o jogador manda, o gato não decide nada
    /// sozinho (só descansa se ficar muito tempo parado).
    pub fn step_player(&mut self, room: &Room, inp: &Input, dt: f64) {
        self.clock += dt;
        let mag = inp.dx.hypot(inp.dy);
        self.roll_cool = (self.roll_cool - dt).max(0.0);
        self.atk_cool = (self.atk_cool - dt).max(0.0);
        self.shot_cool = (self.shot_cool - dt).max(0.0);
        self.shot = (self.shot - dt).max(0.0);
        self.f_cool = (self.f_cool - dt).max(0.0);
        self.def_cool = (self.def_cool - dt).max(0.0);
        if self.invis > 0.0 {
            self.invis = (self.invis - dt).max(0.0);
            if self.invis <= 0.0 {
                // Saiu da sombra: o golpe forte ainda vale um instante.
                self.shadow_strike = false;
            }
        }
        if self.classe == Classe::Tanque && self.casca < classes::CASCA_MAX {
            self.casca_t += dt;
            if self.casca_t >= classes::CASCA_VOLTA {
                self.casca = classes::CASCA_MAX;
                self.casca_t = 0.0;
            }
        }
        self.guarding = false;
        let f_press = inp.aim && !self.prev_aim;
        let g_press = inp.guard && !self.prev_guard;
        self.prev_aim = inp.aim;
        self.prev_guard = inp.guard;
        if self.swim {
            self.step_swim(room, inp, mag, dt);
            return;
        }
        // O mouse só vira o gato no clique (bater ou atirar): andando, ele
        // olha para onde anda.
        let look = inp.look.filter(|l| l.0.abs() > 1.5);
        self.looking = false;
        if self.pao > 0.0 {
            // Pãozinho: parado e invulnerável; no fim, a onda de choque.
            self.pao = (self.pao - dt).max(0.0);
            self.brake(room, dt);
            if self.pao <= 0.0 {
                self.pedidos.push(Pedido::OndaPao);
            }
            return;
        }
        if self.dash > 0.0 {
            self.aiming = None;
            self.step_dash(room, dt);
            return;
        }
        if self.roll > 0.0 {
            self.aiming = None;
            self.step_roll(room, dt);
            return;
        }
        let can_roll = self.classe.rola();
        self.combo_window = (self.combo_window - dt).max(0.0);
        if self.atk > 0.0 {
            let p = 1.0 - self.atk / self.atk_len;
            if inp.attack && p >= QUEUE_FROM && self.combo < 2 && self.arma().combo {
                self.atk_queued = true;
            }
            if can_roll && inp.roll && p >= SWING_TO && self.roll_cool <= 0.0 {
                // Rolar corta a volta da espada (sair do golpe na hora).
                self.atk = 0.0;
                self.atk_queued = false;
                self.combo_window = 0.0;
                self.atk_cool = ATK_COOL;
            } else if self.atk_queued && p >= CHAIN_AT {
                // Emenda o próximo golpe do combo.
                self.atk_queued = false;
                self.start_attack(room, inp, mag, look, self.combo + 1);
                self.step_attack(room, dt);
                return;
            } else {
                self.step_attack(room, dt);
                return;
            }
        }
        if can_roll && inp.roll && self.roll_cool <= 0.0 {
            // Rola para onde está mandando, ou para a frente.
            self.roll_dir = if mag > 0.2 {
                (inp.dx / mag, inp.dy / mag)
            } else {
                (self.face as f64, 0.0)
            };
            if self.roll_dir.0.abs() > 0.3 {
                self.face = self.roll_dir.0.signum() as i32;
            }
            self.leave_bed(room);
            self.path.clear();
            self.trans.clear();
            self.act = Act::Idle;
            self.still = 0.0;
            self.roll = ROLL_TIME;
            self.aiming = None;
            self.step_roll(room, dt);
            return;
        }
        // F: o laranja mira o arco; os outros usam a habilidade.
        if self.classe != Classe::Guerreiro && f_press && self.especial(room, inp, mag) {
            return;
        }
        if self.classe == Classe::Guerreiro && inp.aim {
            // Mirando: fica firme, vira para a mira, e o botão de bater atira.
            self.ready(room);
            let d = inp
                .aim_dir
                .filter(|d| d.0.hypot(d.1) > 0.5)
                .or_else(|| (mag > 0.2).then(|| (inp.dx, inp.dy)))
                .or(self.aiming)
                .unwrap_or((self.face as f64, 0.0));
            let n = d.0.hypot(d.1).max(1e-9);
            let d = (d.0 / n, d.1 / n);
            if d.0.abs() > 0.2 {
                self.face = d.0.signum() as i32;
            }
            self.aiming = Some(d);
            self.brake(room, dt);
            if inp.attack && self.shot_cool <= 0.0 {
                self.fire(d, classes::ARCO_LARANJA, false, false);
                self.shot_cool = SHOT_COOL;
            }
            return;
        }
        // Arqueiro: segurando o clique, carrega; soltando, atira.
        if let Some(c) = self.charge {
            let d = self.aim_toward(inp, mag);
            if d.0.abs() > 0.2 {
                self.face = d.0.signum() as i32;
            }
            self.aiming = Some(d);
            self.brake(room, dt);
            if inp.attack_held {
                self.charge = Some(c + dt);
                return;
            }
            let full = c >= classes::CARGA_TEMPO;
            let dano = if full {
                classes::FLECHA_CARREGADA
            } else {
                classes::FLECHA_LEVE
            };
            self.fire(d, dano, full, false);
            self.charge = None;
            self.aiming = None;
            self.shot_cool = SHOT_COOL;
            return;
        }
        self.aiming = None;
        if inp.attack {
            match self.classe {
                Classe::Arqueiro if self.shot_cool <= 0.0 => {
                    self.ready(room);
                    self.charge = Some(0.0);
                    self.aiming = Some(self.aim_toward(inp, mag));
                    return;
                }
                Classe::Mago if self.shot_cool <= 0.0 => {
                    self.ready(room);
                    let d = self.aim_toward(inp, mag);
                    if d.0.abs() > 0.2 {
                        self.face = d.0.signum() as i32;
                    }
                    self.fire(d, classes::MAGIA_DANO, false, true);
                    self.shot_cool = classes::MAGIA_RECARGA;
                    self.brake(room, dt);
                    return;
                }
                Classe::Mago | Classe::Arqueiro => {}
                _ if self.atk_cool <= 0.0 => {
                    // Logo depois de um golpe, emenda o próximo do combo.
                    let next = if self.combo_window > 0.0 && self.combo < 2 && self.arma().combo {
                        self.combo + 1
                    } else {
                        0
                    };
                    self.start_attack(room, inp, mag, look, next);
                    self.step_attack(room, dt);
                    return;
                }
                _ => {}
            }
        }
        if self.defend(room, inp, g_press, mag, dt) {
            return;
        }
        if inp.action {
            self.still = 0.0;
            if resting(self.act) && !self.walking() {
                self.leave_bed(room);
                self.set_act(Act::Sit);
            } else if let Some((bx, by)) = room
                .bed_spot()
                .filter(|b| (b.0 - self.x).hypot(b.1 - self.y) < 22.0)
            {
                // Perto da caminha: deita nela e dorme.
                self.path.clear();
                self.vx = 0.0;
                self.vy = 0.0;
                self.x = bx;
                self.y = by;
                self.to_bed = true;
                self.set_act(Act::Sleep);
            } else {
                self.path.clear();
                self.set_act(Act::Loaf);
            }
            return;
        }
        if mag > 0.2 && self.act != Act::Idle {
            // Mandou andar parado ou deitado: levanta (interrompe o que for).
            self.path.clear();
            self.still = 0.0;
            self.leave_bed(room);
            self.start_moving(true);
            return;
        }
        if self.play_trans(dt) {
            self.moving = false;
            return;
        }
        if mag > 0.2 {
            self.path.clear();
            self.still = 0.0;
            let top = if inp.run { PLAYER_RUN } else { PLAYER_WALK }
                * mag.min(1.0)
                * self.classe.velocidade();
            self.drive(room, inp.dx / mag, inp.dy / mag, top, dt);
            return;
        }
        if self.walking() {
            // Indo até onde o jogador clicou.
            if self.follow(room, PLAYER_WALK, dt) {
                self.path.clear();
                self.arrive(room);
                self.left = f64::INFINITY;
            }
            return;
        }
        // Sem comando: freia e, parado, senta; muito tempo parado, deita.
        if self.speed() > 0.0 {
            self.drive(room, 0.0, 0.0, 0.0, dt);
            if self.moving {
                return;
            }
            self.vx = 0.0;
            self.vy = 0.0;
        }
        self.moving = false;
        self.still += dt;
        match self.act {
            Act::Idle if self.still > 0.35 => self.set_act(Act::Sit),
            Act::Sit if self.still > 30.0 => self.set_act(Act::Loaf),
            Act::Loaf if self.still > 70.0 => self.set_act(Act::Sleep),
            _ => {}
        }
    }

    /// Nadando: só anda (mais devagar), sem bater, atirar, rolar nem
    /// deitar. Saindo da água, volta tudo ao normal.
    fn step_swim(&mut self, room: &Room, inp: &Input, mag: f64, dt: f64) {
        self.atk = 0.0;
        self.atk_queued = false;
        self.roll = 0.0;
        self.dash = 0.0;
        self.pao = 0.0;
        self.charge = None;
        self.aiming = None;
        self.looking = false;
        self.path.clear();
        self.trans.clear();
        self.act = Act::Idle;
        self.still = 0.0;
        if mag > 0.2 {
            let top = if inp.run { SWIM_FAST } else { SWIM_SPEED } * mag.min(1.0);
            self.drive(room, inp.dx / mag, inp.dy / mag, top, dt);
        } else {
            self.brake(room, dt);
        }
        // Na água ninguém corre (a animação é a do passo).
        self.running = false;
    }

    fn step_roll(&mut self, room: &Room, dt: f64) {
        self.roll = (self.roll - dt).max(0.0);
        let p = 1.0 - self.roll / ROLL_TIME;
        let v = ROLL_SPEED * (1.0 - 0.6 * p * p);
        self.vx = self.roll_dir.0 * v;
        self.vy = self.roll_dir.1 * v;
        self.slide(room, dt);
        if self.roll <= 0.0 {
            // Sai da rolada já andando (o embalo continua).
            self.roll_cool = ROLL_COOL;
            self.vx = self.roll_dir.0 * PLAYER_WALK;
            self.vy = self.roll_dir.1 * PLAYER_WALK;
        }
    }

    /// Sai de qualquer pose de descanso para lutar (na hora).
    fn ready(&mut self, room: &Room) {
        if self.act != Act::Idle || !self.trans.is_empty() || self.walking() {
            self.leave_bed(room);
            self.path.clear();
            self.trans.clear();
            self.act = Act::Idle;
        }
        self.still = 0.0;
    }

    /// Para rápido (sem comando).
    fn brake(&mut self, room: &Room, dt: f64) {
        if self.speed() > 0.0 {
            self.drive(room, 0.0, 0.0, 0.0, dt);
            if !self.moving {
                self.vx = 0.0;
                self.vy = 0.0;
            }
        }
        self.moving = false;
    }

    /// Começa o golpe `combo` da sequência: bate para o mouse (medido da
    /// altura da boca), ou para onde anda, ou para a frente.
    fn start_attack(
        &mut self,
        room: &Room,
        inp: &Input,
        mag: f64,
        look: Option<(f64, f64)>,
        combo: u8,
    ) {
        self.ready(room);
        let d = look
            .or(inp.look)
            .map(|l| (l.0, l.1 + 12.0))
            .filter(|l| l.0.hypot(l.1) > 2.0)
            .or_else(|| (mag > 0.2).then(|| (inp.dx, inp.dy)))
            .unwrap_or((self.face as f64, 0.0));
        let n = d.0.hypot(d.1);
        self.atk_dir = (d.0 / n, d.1 / n);
        if self.atk_dir.0.abs() > 0.15 {
            self.face = self.atk_dir.0.signum() as i32;
        }
        self.combo = combo.min(2);
        self.atk_len = self.arma().tempos[self.combo as usize];
        self.atk = self.atk_len;
        self.atk_queued = false;
        self.combo_window = 0.0;
        self.swing = self.swing.wrapping_add(1);
    }

    fn step_attack(&mut self, room: &Room, dt: f64) {
        self.atk = (self.atk - dt).max(0.0);
        let p = 1.0 - self.atk / self.atk_len;
        // Passo para a frente no meio do golpe (maior no último do combo).
        let v = if (0.2..0.6).contains(&p) {
            self.arma().avanco[self.combo as usize]
        } else {
            0.0
        };
        self.vx = self.atk_dir.0 * v;
        self.vy = self.atk_dir.1 * v * 0.6;
        self.slide(room, dt);
        self.moving = false;
        if self.atk <= 0.0 {
            self.vx = 0.0;
            self.vy = 0.0;
            if self.combo < 2 {
                self.atk_cool = ATK_COOL;
                self.combo_window = COMBO_WINDOW;
            } else {
                self.atk_cool = COMBO_END_COOL;
                self.combo_window = 0.0;
            }
        }
    }

    /// Em que parte do golpe está (0 a 1), ou None se não está batendo.
    pub fn attack_phase(&self) -> Option<f64> {
        (self.atk > 0.0).then(|| 1.0 - self.atk / self.atk_len)
    }

    /// Para que lado a espada varre: o primeiro e o último golpe do combo
    /// descem pela frente, o do meio volta (de baixo para cima).
    pub fn arc_side(&self) -> f64 {
        let f = self.face as f64;
        if self.combo == 1 {
            -f
        } else {
            f
        }
    }

    /// A espada agora: ponto de onde sai (relativo aos pés, no mapa),
    /// comprimento da lâmina, ângulo agora e ângulo onde a varrida
    /// começou. É a mesma conta do desenho e do acerto.
    pub fn sword(&self) -> Option<SwordNow> {
        let p = self.attack_phase()?;
        let frame = self.frame();
        let (mx, my) = mouth_of(frame, self.face, HOUSE_SCALE)?;
        let theta = (-self.atk_dir.1).atan2(self.atk_dir.0);
        let side = self.arc_side();
        Some(SwordNow {
            ox: mx as f64,
            oy: my as f64,
            blade: self.arma().lamina[self.combo as usize] * HOUSE_SCALE as f64,
            angle: sword_angle(theta, side, p),
            from: sword_angle(theta, side, SWING_FROM),
            p,
        })
    }

    /// A espada está cortando agora (na varrida, não na preparação nem na
    /// volta)?
    pub fn sword_live(&self) -> bool {
        self.attack_phase()
            .map_or(false, |p| (SWING_FROM..SWING_TO + 0.06).contains(&p))
    }

    /// O ponto (x, y no mapa) está no caminho que a espada já varreu neste
    /// golpe? Um leque em volta da boca, do começo da varrida até onde a
    /// lâmina está, do tamanho da lâmina (mais a folga).
    pub fn sword_reaches(&self, x: f64, y: f64) -> bool {
        if !self.sword_live() {
            return false;
        }
        let Some(s) = self.sword() else { return false };
        let (px, py) = (self.x + s.ox, self.y + s.oy);
        let (dx, dy) = (x - px, py - y);
        let r = dx.hypot(dy);
        if r > s.blade + REACH_PAD {
            return false;
        }
        // Bem colado na boca conta sempre.
        if r < 5.0 {
            return true;
        }
        let (lo, hi) = if s.from < s.angle {
            (s.from, s.angle)
        } else {
            (s.angle, s.from)
        };
        // Folga de alguns graus nas pontas do leque.
        let (lo, hi) = (lo - 0.2, hi + 0.2);
        let a = dy.atan2(dx);
        (-2..=2).any(|k| {
            let b = a + k as f64 * std::f64::consts::TAU;
            b >= lo && b <= hi
        })
    }

    /// A espada acerta algo neste retângulo (x0, y0, x1, y1 no mapa)?
    /// Devolve o ponto do acerto (o mais perto da ponta da lâmina).
    pub fn sword_hits(&self, b: (f64, f64, f64, f64)) -> Option<(f64, f64)> {
        if !self.sword_live() {
            return None;
        }
        let s = self.sword()?;
        let tip = (
            self.x + s.ox + s.blade * s.angle.cos(),
            self.y + s.oy - s.blade * s.angle.sin(),
        );
        let (w, h) = (b.2 - b.0, b.3 - b.1);
        let nx = ((w / 3.0).ceil() as usize).clamp(1, 40);
        let ny = ((h / 3.0).ceil() as usize).clamp(1, 40);
        let mut best: Option<(f64, f64, f64)> = None;
        for i in 0..=nx {
            for j in 0..=ny {
                let x = b.0 + w * i as f64 / nx as f64;
                let y = b.1 + h * j as f64 / ny as f64;
                if self.sword_reaches(x, y) {
                    let d = (x - tip.0).hypot(y - tip.1);
                    if best.map_or(true, |b| d < b.2) {
                        best = Some((x, y, d));
                    }
                }
            }
        }
        best.map(|b| (b.0, b.1))
    }

    /// A área que a espada pode acertar neste golpe (x0, y0, x1, y1 no
    /// mapa), só na hora do corte: o retângulo em volta do leque.
    pub fn sword_box(&self) -> Option<(f64, f64, f64, f64)> {
        if !self.sword_live() {
            return None;
        }
        let s = self.sword()?;
        let (px, py) = (self.x + s.ox, self.y + s.oy);
        let r = s.blade + REACH_PAD;
        let (mut x0, mut y0, mut x1, mut y1) = (px, py, px, py);
        for k in 0..=12 {
            let a = s.from + (s.angle - s.from) * k as f64 / 12.0;
            let (x, y) = (px + r * a.cos(), py - r * a.sin());
            x0 = x0.min(x);
            y0 = y0.min(y);
            x1 = x1.max(x);
            y1 = y1.max(y);
        }
        Some((x0, y0, x1, y1))
    }

    /// Boca do gato (de onde sai a flecha): deslocamento em x e altura.
    pub fn mouth(&self) -> (f64, f64) {
        (self.face as f64 * 12.0, 12.0)
    }

    pub fn rolling(&self) -> bool {
        self.roll > 0.0
    }

    /// Nada machuca o gato no começo da rolada.
    pub fn invulnerable(&self) -> bool {
        self.perch.is_some()
            || (self.roll > 0.0 && ROLL_TIME - self.roll < ROLL_IFRAMES)
            || (self.dash > 0.0 && self.dash_len - self.dash < self.dash_inv)
            || self.pao > 0.0
    }

    /// Sumido na sombra (os monstros não veem).
    pub fn hidden(&self) -> bool {
        self.invis > 0.0
    }

    /// Em cima de algo (ou subindo/descendo): os monstros não alcançam.
    pub fn up_high(&self) -> bool {
        self.perch.is_some()
    }

    /// Linha usada para saber o que fica na frente do gato: os pés, ou a
    /// coisa alta em que ele está.
    pub fn draw_depth(&self) -> i32 {
        match self.perch {
            Some(p) => p.depth,
            None => self.y.round() as i32,
        }
    }

    /// Direção da mira: o mouse (da altura da boca), para onde anda, ou a
    /// frente.
    fn aim_toward(&self, inp: &Input, mag: f64) -> (f64, f64) {
        let (_, mz) = self.mouth();
        let d = inp
            .aim_dir
            .filter(|d| d.0.hypot(d.1) > 0.5)
            .or_else(|| inp.look.map(|l| (l.0, l.1 + mz)))
            .filter(|d| d.0.hypot(d.1) > 2.0)
            .or_else(|| (mag > 0.2).then(|| (inp.dx, inp.dy)))
            .unwrap_or((self.face as f64, 0.0));
        let n = d.0.hypot(d.1).max(1e-9);
        (d.0 / n, d.1 / n)
    }

    /// Onde o mouse está no chão (para as habilidades de área), ou um pouco
    /// à frente.
    fn target(&self, inp: &Input) -> (f64, f64) {
        match inp.look.filter(|l| l.0.hypot(l.1) > 2.0) {
            Some((dx, dy)) => (self.x + dx, self.y + dy),
            None => (self.x + self.face as f64 * 60.0, self.y),
        }
    }

    /// Solta um tiro da boca: flecha (`fura`: atravessa) ou faísca mágica.
    fn fire(&mut self, d: (f64, f64), dano: f64, fura: bool, magia: bool) {
        let (mx, mz) = self.mouth();
        let speed = if magia {
            classes::MAGIA_VEL
        } else {
            ARROW_SPEED
        };
        self.shots.push(Arrow {
            x: self.x + mx,
            y: self.y,
            z: mz,
            vx: d.0 * speed,
            vy: d.1 * speed,
            life: if magia {
                classes::MAGIA_ALCANCE / speed
            } else {
                2.0
            },
            stuck: 0.0,
            dano,
            fura,
            magia,
        });
        self.shot = 0.15;
    }

    /// Começa uma disparada curta.
    fn start_dash(
        &mut self,
        room: &Room,
        kind: Dash,
        dir: (f64, f64),
        dist: f64,
        time: f64,
        inv: f64,
    ) {
        self.ready(room);
        self.dash_kind = kind;
        self.dash_dir = dir;
        self.dash_len = time;
        self.dash = time;
        self.dash_speed = dist / time;
        self.dash_inv = inv;
        self.swing = self.swing.wrapping_add(1);
        if kind != Dash::Salto && dir.0.abs() > 0.2 {
            self.face = dir.0.signum() as i32;
        }
    }

    fn step_dash(&mut self, room: &Room, dt: f64) {
        self.dash = (self.dash - dt).max(0.0);
        self.vx = self.dash_dir.0 * self.dash_speed;
        self.vy = self.dash_dir.1 * self.dash_speed;
        self.slide(room, dt);
        self.moving = true;
        if self.dash <= 0.0 {
            self.vx = 0.0;
            self.vy = 0.0;
            self.moving = false;
        }
    }

    /// F: a habilidade da classe. Devolve se usou.
    fn especial(&mut self, room: &Room, inp: &Input, mag: f64) -> bool {
        let ready = self.f_cool <= 0.0 || (self.classe == Classe::Curandeiro && self.bencao >= 1.0);
        if !ready {
            return false;
        }
        let (tx, ty) = self.target(inp);
        // Toda habilidade sai virada para o mouse.
        self.face_look(inp);
        match self.classe {
            Classe::Guerreiro => return false,
            Classe::Mago => {
                self.ready(room);
                self.pedidos.push(Pedido::Estrelas(tx, ty));
                self.shot = 0.3;
            }
            Classe::Assassino => {
                self.invis = classes::SOMBRA_TEMPO;
                self.shadow_strike = true;
            }
            Classe::Curandeiro => {
                self.ready(room);
                self.bencao = 0.0;
                self.pedidos.push(Pedido::Bencao);
                self.shot = 0.3;
            }
            Classe::Tanque => {
                self.ready(room);
                self.pao = classes::PAO_TEMPO;
                self.vx = 0.0;
                self.vy = 0.0;
                self.pedidos.push(Pedido::Provocar);
            }
            Classe::Arqueiro => {
                self.ready(room);
                self.pedidos.push(Pedido::ChuvaFlechas(tx, ty));
                self.shot = 0.3;
            }
            Classe::Relampago => {
                let d = self.aim_toward(inp, mag);
                self.start_dash(
                    room,
                    Dash::Trovao,
                    d,
                    classes::TROVAO_DIST,
                    classes::TROVAO_TEMPO,
                    classes::TROVAO_TEMPO,
                );
            }
            Classe::Bruxo => {
                self.ready(room);
                self.pedidos.push(Pedido::Fantasmas);
                self.shot = 0.3;
            }
        }
        self.f_cool = self.classe.recarga_f();
        true
    }

    /// Botão direito: a defesa da classe. Devolve se está defendendo (o
    /// resto do quadro não anda normal).
    fn defend(&mut self, room: &Room, inp: &Input, g_press: bool, mag: f64, dt: f64) -> bool {
        match self.classe {
            Classe::Assassino => {
                if g_press && self.def_cool <= 0.0 {
                    // Passo para onde o mouse aponta (sem mouse, para onde
                    // anda).
                    let d = if inp.look.is_none() && mag > 0.2 {
                        (inp.dx / mag, inp.dy / mag)
                    } else {
                        self.aim_toward(inp, mag)
                    };
                    self.start_dash(
                        room,
                        Dash::Passo,
                        d,
                        classes::PASSO_DIST,
                        classes::PASSO_TEMPO,
                        classes::PASSO_INVENCIVEL,
                    );
                    self.def_cool = classes::PASSO_RECARGA;
                    self.pedidos.push(Pedido::Esquiva);
                    return true;
                }
                false
            }
            Classe::Arqueiro => {
                if g_press && self.def_cool <= 0.0 {
                    // Pula para trás (longe do mouse) e deixa a armadilha.
                    let d = self.aim_toward(inp, mag);
                    self.pedidos.push(Pedido::Armadilha(self.x, self.y));
                    self.start_dash(
                        room,
                        Dash::Salto,
                        (-d.0, -d.1),
                        classes::SALTO_DIST,
                        classes::SALTO_TEMPO,
                        0.15,
                    );
                    self.def_cool = classes::SALTO_RECARGA;
                    self.face_look(inp);
                    return true;
                }
                false
            }
            Classe::Guerreiro | Classe::Tanque | Classe::Bruxo => {
                if !inp.guard || (self.classe == Classe::Bruxo && self.gotas == 0) {
                    return false;
                }
                let speed = if self.classe == Classe::Tanque {
                    classes::ESCUDAO_VEL
                } else {
                    GUARD_SPEED
                };
                self.guard_move(room, inp, mag, speed, dt);
                true
            }
            Classe::Mago | Classe::Curandeiro | Classe::Relampago => {
                let (limit, cool) = self.classe.defesa_limite().unwrap_or((1.0, 1.0));
                if !inp.guard || self.def_cool > 0.0 {
                    if self.def_on > 0.0 {
                        // Soltou antes do fim: recarga do tanto que usou.
                        self.def_cool = cool * (self.def_on / limit).max(0.25);
                        self.def_on = 0.0;
                    }
                    return false;
                }
                self.def_on += dt;
                if self.def_on >= limit {
                    self.def_cool = cool;
                    self.def_on = 0.0;
                    return false;
                }
                // A bolha não deixa andar; runas e estático andam devagar.
                let speed = if self.classe == Classe::Curandeiro {
                    0.0
                } else {
                    GUARD_SPEED
                };
                self.guard_move(room, inp, mag, speed, dt);
                true
            }
        }
    }

    /// Defendendo: anda devagar (ou nada) e fica virado para o mouse (ou
    /// o analógico direito); sem mira, não vira andando.
    fn guard_move(&mut self, room: &Room, inp: &Input, mag: f64, speed: f64, dt: f64) {
        self.ready(room);
        self.guarding = true;
        self.face_look(inp);
        let face = self.face;
        if mag > 0.2 && speed > 0.0 {
            self.drive(room, inp.dx / mag, inp.dy / mag, speed, dt);
        } else {
            self.brake(room, dt);
        }
        self.face = face;
    }

    /// Vira na hora para o mouse (ou o analógico direito), se ele estiver
    /// de um lado do gato. Devolve se virou para ele.
    fn face_look(&mut self, inp: &Input) -> bool {
        match inp.look.filter(|l| l.0.abs() > 1.5) {
            Some(l) => {
                self.face = l.0.signum() as i32;
                true
            }
            None => false,
        }
    }

    /// O escudo (do laranja e do escudão) só segura o que vem da frente;
    /// as outras defesas (bolha, runas, casulo, estático) seguram tudo.
    pub fn covers(&self, from_x: f64) -> bool {
        match self.classe {
            Classe::Guerreiro | Classe::Tanque => (from_x - self.x) * self.face as f64 >= -3.0,
            _ => true,
        }
    }

    /// Escolhe a próxima coisa a fazer (modo livre).
    fn decide(&mut self, room: &Room) {
        self.to_bed = false;
        self.hurry = false;
        let r = rnd();
        let mut planned = false;
        if r < 0.18 {
            if let Some((bx, by)) = room.bed_spot() {
                if let Some(c) = room.nearest_free(bx, by) {
                    if self.go(room, c, Act::Sleep) {
                        self.to_bed = true;
                        planned = true;
                    }
                }
            }
        }
        if !planned && r < 0.40 {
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
                planned = self.go(room, c, then);
            }
        }
        if !planned && r < 0.80 {
            if let Some(c) = room.random_free() {
                let then = if chance(0.4) {
                    Act::Idle
                } else if chance(0.5) {
                    Act::Sit
                } else {
                    Act::Lie
                };
                planned = self.go(room, c, then);
                // Às vezes sai correndo (gato tem dessas).
                self.hurry = planned && chance(0.18);
            }
        }
        if planned {
            self.start_moving(false);
        } else {
            let a = [Act::Sit, Act::Groom, Act::Loaf, Act::Lie][(rnd() * 4.0) as usize % 4];
            self.set_act(a);
            self.left = rnd_range(3.0, 7.0);
        }
    }

    pub fn step(&mut self, room: &Room, dt: f64) {
        self.clock += dt;
        if self.play_trans(dt) {
            self.moving = false;
            return;
        }
        if self.walking() {
            let top = if self.hurry {
                PLAYER_RUN * 0.9
            } else {
                WALK_SPEED
            };
            if self.follow(room, top, dt) {
                self.path.clear();
                self.arrive(room);
            }
            return;
        }
        self.moving = false;
        self.left -= dt;
        if self.left <= 0.0 {
            if self.to_bed {
                self.leave_bed(room);
            }
            self.decide(room);
        }
    }

    /// Nome do quadro para agora.
    pub fn frame(&self) -> &'static str {
        if self.swim && self.perch.is_none() {
            // Remando: mais rápido quando anda, devagar boiando parado.
            let fps = if self.moving { 7.0 } else { 3.0 };
            return SWIM[((self.clock * fps) as usize) % 4];
        }
        if let Some(p) = self.perch {
            if let Some((k, _)) = p.down {
                return if k < 0.25 {
                    "r_run2"
                } else if k < 0.8 {
                    "r_run4"
                } else {
                    "r_run6"
                };
            }
            if p.t < 1.0 {
                return RUN[((p.t * 9.0) as usize) % 6];
            }
            if p.sat > 9.0 {
                return if (p.sat % 4.0) < 0.5 { "loaf2" } else { "loaf" };
            }
            return SIT;
        }
        if self.pao > 0.0 {
            return "loaf";
        }
        if self.dash > 0.0 {
            if self.dash_kind == Dash::Salto {
                return "r_roll3";
            }
            let i = ((self.dash_len - self.dash) / self.dash_len * 6.0) as usize;
            return RUN[i.min(5)];
        }
        if self.roll > 0.0 {
            let p = 1.0 - self.roll / ROLL_TIME;
            return ROLL[((p * 8.0) as usize).min(7)];
        }
        if let Some(p) = self.attack_phase() {
            // Pose pelo ângulo do golpe: para cima, de lado ou para baixo.
            let up = -self.atk_dir.1;
            // Sempre de lado: empinado para cima, abaixado para baixo.
            let set = if up > 0.38 {
                ["r_atkU1", "r_atkU2", "r_atk3"]
            } else if up < -0.38 {
                ["r_atkD1", "r_atkD2", "r_atk3"]
            } else {
                ["r_atk1", "r_atk2", "r_atk3"]
            };
            // O golpe do meio do combo volta de baixo: começa já no corte.
            let wind = if self.combo == 1 { 0.12 } else { SWING_FROM };
            return set[if p < wind {
                0
            } else if p < 0.7 {
                1
            } else {
                2
            }];
        }
        if self.aiming.is_some() {
            return if self.shot > 0.0 { "r_shoot" } else { "r_aim" };
        }
        if self.shot > 0.0 && !self.moving && self.classe != Classe::Guerreiro {
            return "r_shoot";
        }
        if self.guarding {
            return match self.classe {
                Classe::Guerreiro | Classe::Tanque => "r_guard",
                Classe::Mago => "r_aim",
                Classe::Bruxo => "loaf",
                _ => SIT,
            };
        }
        if let Some(t) = self.trans.first() {
            return t.0;
        }
        if self.moving {
            if self.running {
                let i = (self.stride / RUN_CYCLE * 6.0) as usize % 6;
                return RUN[i];
            }
            let i = (self.stride / WALK_CYCLE * 7.0) as usize % 7;
            return WALK[i];
        }
        let t = self.clock;
        match self.act {
            Act::Idle | Act::Sit => SIT,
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
            Act::Sleep => SLEEP_LOOP[((t / 0.7) as usize) % 4],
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
    render_view(room, cat, look, (0, 0, room.data.w, room.data.h), out);
}

/// Desenha só o pedaço `view` (x, y, largura, altura, em pixels do mapa)
/// do cômodo com o gato: é o que a câmera mostra num mapa grande.
pub fn render_view(
    room: &Room,
    cat: Option<&Cat>,
    look: &Look,
    view: (i32, i32, i32, i32),
    out: &mut Vec<u32>,
) {
    render_view_with(room, cat, look, view, &mut [], out);
}

/// Algo desenhado junto com os móveis, na ordem da profundidade (a linha
/// do chão): os monstros. Pixels já no lugar do mapa, com opacidade.
pub struct Sprite {
    pub depth: i32,
    pub px: Vec<(i32, i32, u32, f64)>,
}

/// O mundo como a câmera vê: o cômodo, o gato (piscando depois de
/// apanhar) e os monstros.
pub fn render_world(house: &House, look: &Look, out: &mut Vec<u32>) {
    let mut sprites: Vec<Sprite> = house
        .mobs
        .iter()
        .map(|m| {
            let (x, y) = (m.x.round() as i32, m.y.round() as i32);
            Sprite {
                depth: y,
                px: m
                    .pixels()
                    .into_iter()
                    .map(|(dx, dy, c, a)| (x + dx, y + dy, c, a))
                    .collect(),
            }
        })
        .collect();
    sprites.extend(povo_sprites(house, look.scale));
    let blink = house.hit_cool > 0.0 && (house.hit_cool * 14.0) as i64 % 2 == 1;
    let cat = (!blink).then_some(&house.cat);
    render_view_with(&house.room, cat, look, house.view(), &mut sprites, out);
}

/// O povo que aparece na câmera (NPCs e gatos), com o balãozinho de quem
/// está do lado do Prismo.
pub fn povo_sprites(house: &House, scale: i32) -> Vec<Sprite> {
    let (vx, vy, w, h) = house.view();
    let m = 40.0;
    house
        .povo
        .gente
        .iter()
        .filter(|p| {
            p.x > (vx as f64) - m
                && p.x < (vx + w) as f64 + m
                && p.y > (vy as f64) - m
                && p.y < (vy + h) as f64 + m * 2.0
        })
        .map(|p| {
            let (x, y) = (p.x.round() as i32, p.y.round() as i32);
            let mut px: Vec<(i32, i32, u32, f64)> = p
                .pixels(scale)
                .into_iter()
                .map(|(dx, dy, c)| (x + dx, y + dy, c, 1.0))
                .collect();
            // Sombrinha no chão.
            for dx in -4i32..=4 {
                px.insert(0, (x + dx, y + 1, 0x000000, 0.18));
            }
            if p.perto && !p.is_gato() {
                let top = y - p.altura(scale) - 3;
                balao(&mut px, x, top);
            }
            Sprite { depth: y, px }
        })
        .collect()
}

/// Balãozinho de fala com três pontinhos, com a ponta embaixo em (x, y).
fn balao(px: &mut Vec<(i32, i32, u32, f64)>, x: i32, y: i32) {
    const ROW: [&str; 8] = [
        ".#########.",
        "#.........#",
        "#.........#",
        "#..x.x.x..#",
        "#.........#",
        ".####.####.",
        "....#.#....",
        ".....#.....",
    ];
    let (x0, y0) = (x - 5, y - ROW.len() as i32);
    for (ry, row) in ROW.iter().enumerate() {
        for (rx, ch) in row.chars().enumerate() {
            let c = match ch {
                '#' => 0x2b2135,
                'x' => 0x2b2135,
                '.' if ry > 0 && ry < 5 && rx > 0 && rx < 10 => 0xfbf2e4,
                _ => continue,
            };
            px.push((x0 + rx as i32, y0 + ry as i32, c, 1.0));
        }
    }
}

pub fn render_view_with(
    room: &Room,
    cat: Option<&Cat>,
    look: &Look,
    view: (i32, i32, i32, i32),
    sprites: &mut [Sprite],
    out: &mut Vec<u32>,
) {
    sprites.sort_by_key(|s| s.depth);
    let mut next_sprite = 0;
    let (vx, vy, w, h) = view;
    let draw_sprite = |out: &mut Vec<u32>, s: &Sprite| {
        for &(x, y, c, a) in &s.px {
            let (x, y) = (x - vx, y - vy);
            if x >= 0 && y >= 0 && x < w && y < h {
                let i = (y * w + x) as usize;
                out[i] = if a >= 1.0 { c } else { blend(out[i], c, a) };
            }
        }
    };
    out.clear();
    out.resize((w * h) as usize, 0);
    for y in 0..h {
        room.bg.row(
            vx,
            vy + y,
            &mut out[(y * w) as usize..((y + 1) * w) as usize],
        );
    }
    let put = |out: &mut Vec<u32>, x: i32, y: i32, c: u32| {
        let (x, y) = (x - vx, y - vy);
        if x >= 0 && y >= 0 && x < w && y < h {
            out[(y * w + x) as usize] = c;
        }
    };
    let feet = cat.map_or(i32::MAX, |c| c.draw_depth());
    let mut cat_drawn = cat.is_none();
    let draw_cat = |out: &mut Vec<u32>| {
        if let Some(cat) = cat {
            let (x0, y0) = (cat.x.round() as i32, cat.y.round() as i32);
            let frame = cat.frame();
            // Sumido na sombra: só um vulto.
            let alpha = if cat.hidden() {
                0.3
            } else if cat.na_moita {
                0.55
            } else {
                1.0
            };
            let put_a = |out: &mut Vec<u32>, x: i32, y: i32, c: u32| {
                if alpha >= 1.0 {
                    put(out, x, y, c);
                } else {
                    let (x, y) = (x - vx, y - vy);
                    if x >= 0 && y >= 0 && x < w && y < h {
                        let i = (y * w + x) as usize;
                        out[i] = blend(out[i], c, alpha);
                    }
                }
            };
            if cat.swim && cat.perch.is_none() {
                // Nadando: os quadros da cabecinha; as patinhas que remam
                // ficam debaixo d'água (apagadas), e a marola em volta.
                let line = y0 - SWIM_SINK;
                let blend_at = |out: &mut Vec<u32>, x: i32, y: i32, c: u32, a: f64| {
                    let (x, y) = (x - vx, y - vy);
                    if x >= 0 && y >= 0 && x < w && y < h {
                        let i = (y * w + x) as usize;
                        out[i] = blend(out[i], c, a);
                    }
                };
                for (dx, dy, c) in look.pixels(frame, cat.face) {
                    let (x, y) = (x0 + dx, y0 + dy);
                    if y < line {
                        put_a(out, x, y, c);
                    } else {
                        blend_at(out, x, y, c, 0.45 * alpha);
                    }
                }
                for (x, y, a) in swim_ripple(cat) {
                    blend_at(out, x, y, 0xdff4ff, a * alpha);
                }
                return;
            }
            for (dx, dy, c) in look.pixels(frame, cat.face) {
                put_a(out, x0 + dx, y0 + dy, c);
            }
            if cat.classe.mostra_equipamento(frame) {
                for (dx, dy, c) in weapon_pixels(frame, cat.face, look.scale) {
                    put_a(out, x0 + dx, y0 + dy, c);
                }
            }
            for (dx, dy, c, a) in sword_pixels(cat, frame, look.scale) {
                let (x, y) = (x0 + dx - vx, y0 + dy - vy);
                if x >= 0 && y >= 0 && x < w && y < h {
                    let i = (y * w + x) as usize;
                    out[i] = blend(out[i], c, a);
                }
            }
        }
    };
    // Só o que aparece na câmera.
    let mut order: Vec<&Obj> = room
        .objs
        .iter()
        .filter(|o| o.x < vx + w && o.x + o.w > vx && o.y < vy + h && o.y + o.h > vy)
        .collect();
    order.sort_by_key(|o| o.depth);
    for o in order {
        while next_sprite < sprites.len() && sprites[next_sprite].depth < o.depth {
            if !cat_drawn && feet <= sprites[next_sprite].depth {
                draw_cat(out);
                cat_drawn = true;
            }
            draw_sprite(out, &sprites[next_sprite]);
            next_sprite += 1;
        }
        if !cat_drawn && feet < o.depth {
            draw_cat(out);
            cat_drawn = true;
        }
        let (ya, yb) = ((vy - o.y).max(0), (vy + h - o.y).min(o.h));
        let (xa, xb) = ((vx - o.x).max(0), (vx + w - o.x).min(o.w));
        let q = o.mexe.map(|m| m.quadro(room.t)).filter(|q| q.len() == (o.w * o.h) as usize);
        if let Some(q) = q {
            for y in ya..yb {
                for x in xa..xb {
                    let i = q[(y * o.w + x) as usize];
                    if i != 0 {
                        out[((o.y + y - vy) * w + o.x + x - vx) as usize] = crate::cenario::cor(i);
                    }
                }
            }
            continue;
        }
        for y in ya..yb {
            for x in xa..xb {
                let p = o.px[(y * o.w + x) as usize];
                if p != 0 {
                    out[((o.y + y - vy) * w + o.x + x - vx) as usize] = p & 0xff_ffff;
                }
            }
        }
    }
    while next_sprite < sprites.len() {
        if !cat_drawn && feet <= sprites[next_sprite].depth {
            draw_cat(out);
            cat_drawn = true;
        }
        draw_sprite(out, &sprites[next_sprite]);
        next_sprite += 1;
    }
    if !cat_drawn {
        draw_cat(out);
    }
}

/// A marola em volta do gato nadando: um anel claro na linha da água que
/// pulsa devagar, e um rastro atrás quando ele anda. Pontos do mapa e força.
pub fn swim_ripple(cat: &Cat) -> Vec<(i32, i32, f64)> {
    let (x0, y0) = (cat.x.round() as i32, cat.y.round() as i32);
    let line = y0 - SWIM_SINK + 1;
    let mut px = Vec::new();
    let pulse = (cat.clock * 2.4).fract();
    let rx = 9.0 + pulse * 4.0;
    let ry = 2.6 + pulse * 1.2;
    let fade = 0.75 * (1.0 - pulse);
    // Anel pontilhado (pixel art: só alguns pixels acesos).
    let steps = 28;
    for i in 0..steps {
        if i % 2 == 1 {
            continue;
        }
        let t = i as f64 / steps as f64 * std::f64::consts::TAU;
        let (x, y) = (x0 as f64 + t.cos() * rx, line as f64 + t.sin() * ry);
        px.push((x.round() as i32, y.round() as i32, fade));
    }
    // Linha da água encostada no corpo (fixa, mais forte).
    for dx in -7i32..=7 {
        if dx.abs() > 5 || (dx + (cat.clock * 6.0) as i32) % 3 != 0 {
            px.push((x0 + dx, line, 0.85));
        }
    }
    // Rastro: dois risquinhos que abrem para trás quando ele anda.
    if cat.speed() > 8.0 {
        let n = cat.speed().max(1.0);
        let (bx, by) = (-cat.vx / n, -cat.vy / n);
        for k in 1..5 {
            let d = 8.0 + k as f64 * 3.0;
            let side = 2.0 + k as f64 * 1.6;
            let a = 0.6 - k as f64 * 0.12;
            for s in [-1.0, 1.0] {
                let x = x0 as f64 + bx * d - by * side * s;
                let y = line as f64 + by * d * 0.5 + bx * side * s * 0.5;
                px.push((x.round() as i32, y.round() as i32, a));
            }
        }
    }
    px
}

/// Uma casinha aberta: o cômodo e o gato.
pub struct House {
    pub room: Room,
    pub cat: Cat,
    /// Exe de teste: os arquivos do mapa, para recarregar quando mudam.
    #[cfg(feature = "mapas-ao-vivo")]
    pub watch: Option<ao_vivo::Watch>,
    /// O jogador está controlando o gato.
    pub manual: bool,
    /// As setas do canto (vida e brilho).
    pub hud: Hud,
    /// Flechas voando ou cravadas.
    pub arrows: Vec<Arrow>,
    /// Pedrinhas do Seixo voando.
    pub pedras: Vec<Pedra>,
    /// A bolinha do quarto (se o dono pôs uma).
    pub ball: Option<RoomBall>,
    /// Barrinhas de humor do gato no quarto (as mesmas do gato da tela):
    /// brincar, curiosidade, carência e se limpar.
    pub needs: crate::mind::Needs,
    /// Nível de energia (1 a 5), o mesmo do gato da tela.
    pub energy: u8,
    /// Dono vendo vídeo/filme (o gato fica mais quieto).
    pub quiet: bool,
    /// O mouse dentro do quarto (no mapa), e quanto andou neste quadro.
    pub mouse: Option<(f64, f64)>,
    mouse_prev: Option<(f64, f64)>,
    mouse_speed: f64,
    /// Coraçãozinho em cima da cabeça depois de um carinho (segundos).
    pub heart: f64,
    /// Tempo acordado (dá sono) e pausa entre botes no ponteiro.
    awake_for: f64,
    pounce_cool: f64,
    /// Indo atrás da bolinha; tempo até refazer o caminho.
    pub chase: bool,
    replan: f64,
    /// Tamanho da janela da casinha em pixels do mapa (o quarto): a câmera
    /// de um mapa maior mostra um pedaço com essa proporção.
    pub screen: (i32, i32),
    /// Canto de cima da câmera no mapa.
    pub cam: (f64, f64),
    /// Fora de casa: o quarto guardado para voltar.
    parked: Option<Parked>,
    /// Monstros do mapa (os da região).
    pub mobs: Vec<crate::monstros::Mob>,
    /// O que os golpes dos monstros deixaram no gato.
    pub mal: MalDoGato,
    /// O povo do mapa: NPCs e outros gatos (os de Rivera).
    pub povo: crate::povo::Povo,
    /// Depois de apanhar, o gato pisca e não apanha de novo (segundos).
    pub hit_cool: f64,
    /// Aviso no meio da tela: texto e quanto tempo falta. "%n" vira o
    /// nome do gato.
    pub notice: Option<(String, f64)>,
    /// A tela escurece um pouco ao trocar de mapa (segundos que faltam).
    pub fade: f64,
    /// Golpe que acertou: o jogo congela um instantinho (segundos), a tela
    /// treme (pixels, diminuindo) e saem faíscas do ponto do acerto.
    pub hitstop: f64,
    pub shake: f64,
    pub sparks: Vec<Spark>,
    fx_clock: f64,
    /// Pausa depois de chegar num mapa, antes de outra passagem valer.
    door_cool: f64,
    /// O quarto (o primeiro mapa) e se existe o corredor que sai dele.
    home_name: &'static str,
    has_corridor: bool,
    has_back_hall: bool,
    /// Efeitos das habilidades no mundo.
    pub fx: Efeitos,
    /// Onde a aventura parou da última vez que o gato voltou para o quarto
    /// pelo menu (para voltar depois do mesmo ponto).
    pub save: Option<Save>,
    /// Lá no alto, olhando longe: quanto a câmera saiu de cima do gato.
    pub look_off: (f64, f64),
    /// Tem um lugar alto do lado (a setinha em cima do gato).
    pub climb_hint: bool,
    /// Botão de descer (direito do mouse ou B) no quadro anterior.
    prev_cancel: bool,
    /// Centelhas de luz que os monstros soltam ao morrer (a vida do gato).
    pub centelhas: Vec<Centelha>,
    /// Descendo a masmorra infinita (o nível de agora).
    pub masmorra: Option<Masmorra>,
    /// O nível mais fundo a que o gato já chegou na masmorra.
    pub recorde_masmorra: u32,
    /// Os sons deste passo (o app toca e esvazia).
    pub sons: Vec<crate::efeitos::Efeito>,
    /// O último quadro do gato (para os passinhos) e o recorde já tocado
    /// nesta descida.
    som_quadro: &'static str,
    som_recorde: bool,
    /// A vida (em meias setas) da última vez que soou: perder ou ganhar
    /// vida fora do passo (tecla de teste, cura do curandeiro) também soa.
    som_meias: Option<i32>,
}

/// Uma centelha de luz no chão: o que sobra de um monstro. Fica boiando
/// e brilhando até o gato pegar; cura `meias` meias setas (1, ou 2 dos
/// monstros fortes). Com a vida cheia, o gato passa por ela e ela fica.
#[derive(Clone, Copy, Debug)]
pub struct Centelha {
    pub x: f64,
    pub y: f64,
    /// Altura agora (sai do monstro pulando e assenta boiando).
    pub z: f64,
    pub vz: f64,
    pub meias: u8,
    /// Relógio dela (balanço e cintilar).
    pub t: f64,
}

/// Raio em que o gato pega a centelha.
pub const CENTELHA_PEGA: f64 = 11.0;

/// A descida na masmorra infinita: o nível, a sala sorteada e a escada.
#[derive(Clone, Debug)]
pub struct Masmorra {
    /// 1, 2, 3... (o contador do canto de cima).
    pub nivel: u32,
    /// O molde da sala (para não repetir o mesmo em seguida).
    pub molde: usize,
    /// Onde a escada nasce (o meio da sala).
    pub meio: (f64, f64),
    /// A peça da escada nos objetos do mapa.
    escada: usize,
    /// Segundos desde que a escada abriu (None: ainda tem monstro).
    pub aberta: Option<f64>,
}

/// O que as habilidades das classes deixam no mapa.
#[derive(Clone, Debug, Default)]
pub struct Efeitos {
    /// Chuvas (estrelas do mago, flechas do arqueiro).
    pub chuvas: Vec<Chuva>,
    /// Estrelas caindo agora (x, y no chão, altura).
    pub estrelas: Vec<(f64, f64, f64)>,
    /// Armadilhas do arqueiro (x, y, vida).
    pub armadilhas: Vec<(f64, f64, f64)>,
    /// Gatinhos fantasmas do bruxo.
    pub fantasmas: Vec<Fantasma>,
    /// Rastro de raio (x, y, vida) e raios entre monstros (de, para, vida).
    pub rastro: Vec<(f64, f64, f64)>,
    pub raios: Vec<((f64, f64), (f64, f64), f64)>,
    /// Ondas (x, y, raio final, vida, duração, cor): bênção, pãozinho.
    pub ondas: Vec<(f64, f64, f64, f64, f64, u32)>,
}

#[derive(Clone, Copy, Debug)]
pub struct Chuva {
    pub x: f64,
    pub y: f64,
    pub r: f64,
    /// Tempo que falta, até o próximo golpe, e o intervalo.
    pub t: f64,
    pub tick: f64,
    pub every: f64,
    pub dano: f64,
    pub estrelas: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct Fantasma {
    pub x: f64,
    pub y: f64,
    pub life: f64,
    pub tick: f64,
    pub phase: f64,
}

/// Um ponto salvo da aventura: o mapa e onde o gato estava nele.
#[derive(Clone, Debug, PartialEq)]
pub struct Save {
    pub map: String,
    pub x: f64,
    pub y: f64,
    pub face: i32,
}

impl Save {
    /// O texto do arquivo (aventura.txt): uma linha `chave=valor` por campo.
    pub fn to_text(&self) -> String {
        format!(
            "mapa={}\nx={:.1}\ny={:.1}\nlado={}\n",
            self.map, self.x, self.y, self.face
        )
    }

    pub fn from_text(text: &str) -> Option<Save> {
        let (mut map, mut x, mut y, mut face) = (None, None, None, 1);
        for line in text.lines() {
            let Some((k, v)) = line.split_once('=') else {
                continue;
            };
            let v = v.trim();
            match k.trim() {
                "mapa" if !v.is_empty() => map = Some(v.to_string()),
                "x" => x = v.parse::<f64>().ok().filter(|n| n.is_finite()),
                "y" => y = v.parse::<f64>().ok().filter(|n| n.is_finite()),
                "lado" => face = if v.trim() == "-1" { -1 } else { 1 },
                _ => {}
            }
        }
        Some(Save {
            map: map?,
            x: x?,
            y: y?,
            face,
        })
    }
}

/// O nome do mapa da cidade (pixelartpack/mapas/rivera.tmx).
pub const CITY: &str = "rivera";
/// O corredor que sai do quarto pela esquerda.
pub const CORRIDOR: &str = "corredor";
/// O hall de entrada dos fundos, que sai do quarto pela direita (e dá no
/// quintal).
pub const BACK_HALL: &str = "hall";
/// Para lá da grade da caverna (ainda trancada: falta a chave de Rivera).
pub const DEEP_CAVE: &str = "caverna_funda";
/// Quanto tempo o gato fica sem apanhar depois de um golpe.
pub const HIT_COOL: f64 = 1.1;

#[cfg(feature = "mapas-ao-vivo")]
type Watch = ao_vivo::Watch;
#[cfg(not(feature = "mapas-ao-vivo"))]
type Watch = ();

/// O quarto guardado enquanto o gato passeia.
struct Parked {
    room: Room,
    ball: Option<RoomBall>,
    #[allow(dead_code)]
    watch: Option<Watch>,
}

/// A bolinha no chão do quarto: posição no chão, altura (quando quica) e
/// velocidade. `carried`: na boca do gato.
#[derive(Clone, Debug)]
pub struct RoomBall {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub vx: f64,
    pub vy: f64,
    pub vz: f64,
    pub carried: bool,
}

impl RoomBall {
    pub fn speed(&self) -> f64 {
        self.vx.hypot(self.vy)
    }

    /// Rola, perde velocidade, quica no chão e bate nas paredes e móveis.
    fn step(&mut self, room: &Room, dt: f64) {
        if self.carried {
            return;
        }
        if self.z > 0.0 || self.vz > 0.0 {
            self.vz -= 420.0 * dt;
            self.z += self.vz * dt;
            if self.z <= 0.0 {
                self.z = 0.0;
                self.vz = if self.vz < -40.0 {
                    -self.vz * 0.45
                } else {
                    0.0
                };
            }
        }
        let k = (-1.4 * dt).exp();
        self.vx *= k;
        self.vy *= k;
        if self.speed() < 3.0 {
            self.vx = 0.0;
            self.vy = 0.0;
        }
        let r = 3.0;
        let nx = self.x + self.vx * dt;
        let side = nx + r * self.vx.signum();
        if room.blocks_ball(side, self.y) || !(4.0..room.data.w as f64 - 4.0).contains(&nx) {
            self.vx = -self.vx * 0.6;
        } else {
            self.x = nx;
        }
        let ny = self.y + self.vy * dt;
        let side = ny + r * self.vy.signum();
        if room.blocks_ball(self.x, side) || !(4.0..room.data.h as f64 - 2.0).contains(&ny) {
            self.vy = -self.vy * 0.6;
        } else {
            self.y = ny;
        }
    }
}

impl House {
    /// A casinha com a bolinha dela: o quarto do Prismo sempre tem uma.
    pub fn new() -> Option<House> {
        let mut h = Self::build()?;
        let (w, hh) = (h.room.data.w as f64, h.room.data.h as f64);
        let play = h.needs.play;
        h.drop_ball(w * 0.35, hh * 0.75);
        if let Some(b) = h.ball.as_mut() {
            b.z = 0.0;
            b.vx = 0.0;
            b.vy = 0.0;
        }
        h.needs.play = play;
        Some(h)
    }

    /// Os dados de um mapa pelo nome (no exe de teste, lidos da pasta).
    fn room_data(name: &str, exact: bool) -> Option<(&'static RoomData, Option<Watch>)> {
        #[cfg(feature = "mapas-ao-vivo")]
        if ao_vivo::folder().is_some() {
            if exact && !ao_vivo::exists(name) {
                return None;
            }
            if let Some((data, w)) = ao_vivo::load(name) {
                return Some((data, Some(w)));
            }
        }
        let data =
            ROOMS
                .iter()
                .find(|r| r.name == name)
                .or(if exact { None } else { ROOMS.first() })?;
        Some((data, None))
    }

    /// O exe tem o mapa `name`? (Sem ler o mapa.)
    pub fn map_exists(name: &str) -> bool {
        #[cfg(feature = "mapas-ao-vivo")]
        if ao_vivo::folder().is_some() {
            return ao_vivo::exists(name);
        }
        ROOMS.iter().any(|r| r.name == name)
    }

    fn build() -> Option<House> {
        let (data, _w) = Self::room_data("sala", false)?;
        let room = Room::new(data);
        let cat = Cat::new(&room);
        Some(House {
            screen: (room.data.w, room.data.h),
            cam: (0.0, 0.0),
            parked: None,
            mobs: Vec::new(),
            mal: MalDoGato::default(),
            povo: Default::default(),
            hit_cool: 0.0,
            notice: None,
            fade: 0.0,
            hitstop: 0.0,
            shake: 0.0,
            sparks: Vec::new(),
            fx_clock: 0.0,
            door_cool: 0.0,
            home_name: data.name,
            has_corridor: Self::map_exists(CORRIDOR),
            has_back_hall: Self::map_exists(BACK_HALL),
            fx: Efeitos::default(),
            save: None,
            look_off: (0.0, 0.0),
            climb_hint: false,
            prev_cancel: false,
            centelhas: Vec::new(),
            masmorra: None,
            recorde_masmorra: 0,
            sons: Vec::new(),
            som_quadro: "",
            som_recorde: false,
            som_meias: None,
            room,
            cat,
            manual: false,
            hud: Hud::default(),
            arrows: Vec::new(),
            pedras: Vec::new(),
            ball: None,
            needs: crate::mind::Needs::new(),
            energy: 3,
            quiet: false,
            mouse: None,
            mouse_prev: None,
            mouse_speed: 0.0,
            heart: 0.0,
            awake_for: 0.0,
            pounce_cool: 0.0,
            chase: false,
            replan: 0.0,
            #[cfg(feature = "mapas-ao-vivo")]
            watch: _w,
        })
    }

    // --- Câmera e cidade -------------------------------------------------

    /// O que a câmera mostra: (x, y, largura, altura) em pixels do mapa. Um
    /// mapa que cabe na janela aparece inteiro; um maior (a cidade) mostra
    /// um pedaço em volta do gato, do tamanho da janela da casinha (ou da
    /// largura `camera` dita no mapa, com a mesma proporção).
    pub fn view(&self) -> (i32, i32, i32, i32) {
        let (w, h) = self.view_size();
        if (w, h) == (self.room.data.w, self.room.data.h) {
            return (0, 0, w, h);
        }
        (self.cam.0.round() as i32, self.cam.1.round() as i32, w, h)
    }

    pub fn view_size(&self) -> (i32, i32) {
        let d = self.room.data;
        let (sw, sh) = self.screen;
        if d.camera <= 0 && d.w <= sw && d.h <= sh {
            return (d.w, d.h);
        }
        let vw = if d.camera > 0 { d.camera } else { sw };
        let vh = ((vw as f64) * sh as f64 / sw.max(1) as f64).round() as i32;
        (vw.min(d.w), vh.min(d.h))
    }

    /// Ponto da imagem mostrada (pixels da câmera) para o mapa.
    pub fn to_world(&self, x: f64, y: f64) -> (f64, f64) {
        let (vx, vy, _, _) = self.view();
        (x + vx as f64, y + vy as f64)
    }

    /// A câmera vai atrás do gato (suave), sem sair do mapa.
    fn follow_cam(&mut self, dt: f64, snap: bool) {
        let (tx, ty) = self.cam_target();
        if snap {
            self.cam = (tx, ty);
        } else {
            let k = 1.0 - (-dt * 8.0).exp();
            self.cam.0 += (tx - self.cam.0) * k;
            self.cam.1 += (ty - self.cam.1) * k;
        }
    }

    /// A câmera ainda está indo atrás do gato?
    pub fn cam_moving(&self) -> bool {
        let (vw, vh) = self.view_size();
        if (vw, vh) == (self.room.data.w, self.room.data.h) {
            return false;
        }
        let (tx, ty) = self.cam_target();
        (tx - self.cam.0).abs() + (ty - self.cam.1).abs() > 0.5
    }

    /// Onde a câmera quer ficar: em volta do gato, mais o quanto ele está
    /// olhando longe lá do alto, sem sair do mapa.
    fn cam_target(&self) -> (f64, f64) {
        let (vw, vh) = self.view_size();
        let d = self.room.data;
        let (ox, oy) = self.look_off;
        let tx = (self.cat.x + ox - vw as f64 / 2.0).clamp(0.0, (d.w - vw).max(0) as f64);
        let ty = (self.cat.y + oy - 10.0 - vh as f64 / 2.0).clamp(0.0, (d.h - vh).max(0) as f64);
        (tx, ty)
    }

    // --- Lugares altos ---------------------------------------------------

    /// Sobe no lugar alto do lado (se tiver e o gato estiver livre).
    pub fn climb(&mut self) -> bool {
        let c = &self.cat;
        if c.perch.is_some() || c.swim || c.roll > 0.0 || c.dash > 0.0 || c.pao > 0.0 || c.atk > 0.0 {
            return false;
        }
        let Some(spot) = self.room.high_near(c.x, c.y) else {
            return false;
        };
        let c = &mut self.cat;
        if (spot.top.0 - c.x).abs() > 1.0 {
            c.face = if spot.top.0 > c.x { 1 } else { -1 };
        }
        c.perch = Some(Perch {
            top: spot.top,
            base: (c.x, c.y),
            depth: spot.depth,
            t: 0.0,
            sat: 0.0,
            down: None,
        });
        c.vx = 0.0;
        c.vy = 0.0;
        c.moving = false;
        c.running = false;
        c.guarding = false;
        c.aiming = None;
        c.charge = None;
        c.path.clear();
        c.trans.clear();
        c.set_act(Act::Sit);
        true
    }

    /// Correndo de encontro a algo alto: sobe.
    fn run_climb(&mut self, inp: &Input) -> bool {
        let n = inp.dx.hypot(inp.dy);
        if !inp.run || n < 0.5 {
            return false;
        }
        let (dx, dy) = (inp.dx / n, inp.dy / n);
        let c = &self.cat;
        let Some(spot) = self.room.high_near(c.x, c.y) else {
            return false;
        };
        // Indo para o pé dela (ou, encostado, para o meio dela).
        let toward = |p: (f64, f64)| {
            let (vx, vy) = (p.0 - c.x, p.1 - c.y);
            let m = vx.hypot(vy);
            m > 0.5 && (vx * dx + vy * dy) / m > 0.4
        };
        if !(toward(spot.near) || toward(spot.mid) || toward(spot.top)) {
            return false;
        }
        self.climb()
    }

    /// Pula de volta para o chão, perto de onde subiu.
    pub fn climb_down(&mut self) {
        let Some(p) = self.cat.perch.as_mut() else {
            return;
        };
        if p.down.is_some() {
            return;
        }
        let land = self
            .room
            .nearest_free(p.base.0, p.base.1)
            .map(Room::center)
            .unwrap_or(p.base);
        // Ainda subindo: desce dali mesmo.
        p.top = (self.cat.x, self.cat.y);
        p.t = 1.0;
        p.down = Some((0.0, land));
        if (land.0 - self.cat.x).abs() > 1.0 {
            self.cat.face = if land.0 > self.cat.x { 1 } else { -1 };
        }
    }

    /// Desce na hora (largou o controle, trocou de mapa...).
    fn drop_now(&mut self) {
        if let Some(p) = self.cat.perch.take() {
            let land = self
                .room
                .nearest_free(p.base.0, p.base.1)
                .map(Room::center)
                .unwrap_or(p.base);
            self.cat.x = land.0;
            self.cat.y = land.1;
        }
    }

    /// Subindo, sentado lá em cima olhando longe, ou pulando para baixo.
    fn step_perch(&mut self, inp: &Input, dt: f64) {
        let Some(mut p) = self.cat.perch else {
            return;
        };
        self.cat.clock += dt;
        self.cat.moving = false;
        if let Some((k, land)) = p.down {
            let k = (k + dt / DROP_TIME).min(1.0);
            // Pulo em arco: sobe um pouquinho e cai.
            let e = k * k;
            self.cat.x = p.top.0 + (land.0 - p.top.0) * k;
            self.cat.y = p.top.1 + (land.1 - p.top.1) * e - (k * std::f64::consts::PI).sin() * 8.0;
            if k >= 1.0 {
                self.cat.perch = None;
                self.cat.x = land.0;
                self.cat.y = land.1;
                self.cat.still = 0.0;
                self.cat.set_act(Act::Sit);
                return;
            }
            p.down = Some((k, land));
            self.cat.perch = Some(p);
            return;
        }
        if p.t < 1.0 {
            p.t = (p.t + dt / CLIMB_TIME).min(1.0);
            // Sobe rápido no começo e assenta no fim.
            let e = 1.0 - (1.0 - p.t) * (1.0 - p.t);
            self.cat.x = p.base.0 + (p.top.0 - p.base.0) * e;
            self.cat.y =
                p.base.1 + (p.top.1 - p.base.1) * e - (p.t * std::f64::consts::PI).sin() * 6.0;
            self.cat.perch = Some(p);
            return;
        }
        self.cat.x = p.top.0;
        self.cat.y = p.top.1;
        // Segurando Espaço (ou A): a direção leva a câmera para longe. O
        // analógico direito também. Solto, a câmera volta para o gato.
        let mut dir = (0.0, 0.0);
        if inp.look_hold {
            dir = (inp.dx, inp.dy);
        }
        if let Some((sx, sy)) = inp.stick2 {
            dir.0 += sx;
            dir.1 += sy;
        }
        let n = dir.0.hypot(dir.1);
        if n > 1.0 {
            dir = (dir.0 / n, dir.1 / n);
        }
        if n > 0.05 {
            let (vw, vh) = self.view_size();
            let (mx, my) = (vw as f64 * LOOK_REACH, vh as f64 * LOOK_REACH);
            self.look_off.0 = (self.look_off.0 + dir.0 * LOOK_SPEED * dt).clamp(-mx, mx);
            self.look_off.1 = (self.look_off.1 + dir.1 * LOOK_SPEED * dt).clamp(-my, my);
            if dir.0.abs() > 0.3 {
                self.cat.face = if dir.0 > 0.0 { 1 } else { -1 };
            }
            p.sat = 0.0;
        } else if !inp.look_hold && inp.dx.abs() > 0.3 {
            // Sem Espaço, as setas só viram o gato lá em cima.
            self.cat.face = if inp.dx > 0.0 { 1 } else { -1 };
            p.sat = 0.0;
        } else {
            p.sat += dt;
        }
        self.cat.perch = Some(p);
    }

    /// A câmera volta para cima do gato quando ninguém está olhando longe.
    fn settle_look(&mut self, inp: &Input, dt: f64) {
        let looking = self
            .cat
            .perch
            .map_or(false, |p| p.t >= 1.0 && p.down.is_none())
            && (inp.look_hold || inp.stick2.is_some());
        if !looking {
            let k = 1.0 - (-dt * 4.0).exp();
            self.look_off.0 -= self.look_off.0 * k;
            self.look_off.1 -= self.look_off.1 * k;
            if self.look_off.0.abs() + self.look_off.1.abs() < 0.3 {
                self.look_off = (0.0, 0.0);
            }
        }
    }

    /// Está na cidade (fora de casa)?
    pub fn in_city(&self) -> bool {
        self.parked.is_some()
    }

    /// O exe tem a cidade de Rivera?
    pub fn has_city() -> bool {
        Self::map_exists(CITY)
    }

    /// Sai de casa e vai passear na cidade: o gato aparece na porta da casa
    /// dele lá, e o quarto (com a bolinha) fica guardado.
    pub fn go_city(&mut self) -> bool {
        self.go_to(CITY, "entrada")
    }

    /// Volta para casa (o quarto como estava). Fora de casa, guarda antes
    /// onde a aventura parou, para voltar depois do mesmo ponto.
    pub fn go_home(&mut self) {
        let home = self.home_name;
        if let Some(n) = self.nivel_masmorra() {
            self.go_to(home, "entrada");
            self.notice = Some((format!("Saiu da masmorra no nível {n}."), 2.6));
            return;
        }
        if let Some(s) = self.here() {
            self.save = Some(s);
        }
        self.go_to(home, "entrada");
        if self.save.is_some() {
            self.notice = Some(("Aventura salva.".to_string(), 2.2));
        }
    }

    /// Onde o gato está agora, se estiver fora de casa (para salvar).
    pub fn here(&self) -> Option<Save> {
        if self.parked.is_none()
            || self.room.data.name == self.home_name
            || self.masmorra.is_some()
        {
            return None;
        }
        Some(Save {
            map: self.room.data.name.to_string(),
            x: self.cat.x,
            y: self.cat.y,
            face: if self.cat.face < 0 { -1 } else { 1 },
        })
    }

    /// Tem aventura salva para voltar (e o mapa dela existe)?
    pub fn can_resume(&self) -> bool {
        self.parked.is_none()
            && self.save.as_ref().map_or(false, |s| {
                s.map != self.home_name && Self::map_exists(&s.map)
            })
    }

    /// Volta para a aventura: o gato aparece no mapa salvo, onde estava (ou
    /// no chão livre mais perto). Os monstros do mapa nascem de novo.
    pub fn resume(&mut self) -> bool {
        if !self.can_resume() {
            return false;
        }
        let Some(s) = self.save.clone() else {
            return false;
        };
        if !self.go_to(&s.map, "entrada") {
            return false;
        }
        if let Some(c) = self.room.nearest_free(s.x, s.y) {
            let (x, y) = Room::center(c);
            self.cat.x = x;
            self.cat.y = y;
        }
        self.cat.face = s.face;
        // Monstro em cima do ponto salvo vai um pouco para longe.
        let (cx, cy) = (self.cat.x, self.cat.y);
        self.mobs.retain(|m| (m.x - cx).hypot(m.y - cy) > 48.0);
        self.follow_cam(0.0, true);
        true
    }

    /// O nome do mapa onde o gato está.
    pub fn place(&self) -> &'static str {
        self.room.data.name
    }

    /// Vai para o mapa `dest` e aparece no ponto `arrive` de lá. Saindo de
    /// casa, o quarto (com a bolinha) fica guardado; voltando, ele volta
    /// como estava e as vidas enchem. Devolve se o mapa existe.
    pub fn go_to(&mut self, dest: &str, arrive: &str) -> bool {
        let home = self.home_name;
        if dest == crate::masmorra::NOME {
            self.entra_masmorra(1);
            return true;
        }
        self.masmorra = None;
        if dest == home || (dest == "sala" && self.parked.is_some()) {
            if let Some(p) = self.parked.take() {
                self.room = p.room;
                self.ball = p.ball;
                #[cfg(feature = "mapas-ao-vivo")]
                {
                    self.watch = p.watch;
                }
                #[cfg(not(feature = "mapas-ao-vivo"))]
                let _ = p.watch;
            }
            self.mobs.clear();
            self.pedras.clear();
            self.mal = MalDoGato::default();
            self.povo = Default::default();
            self.hud.refill();
            self.enter_at(arrive);
            self.arrived();
            return true;
        }
        if self.room.data.name == dest {
            self.enter_at(arrive);
            self.arrived();
            return true;
        }
        let Some((data, _w)) = Self::room_data(dest, true) else {
            return false;
        };
        let room = Room::new(data);
        let old = std::mem::replace(&mut self.room, room);
        #[cfg(feature = "mapas-ao-vivo")]
        let watch = std::mem::replace(&mut self.watch, _w);
        #[cfg(not(feature = "mapas-ao-vivo"))]
        let watch = _w;
        if self.parked.is_none() {
            let ball = self.ball.take();
            self.parked = Some(Parked {
                room: old,
                ball,
                watch,
            });
        }
        self.enter_at(arrive);
        self.spawn_mobs();
        self.povo = crate::povo::Povo::do_mapa(&self.room);
        self.arrived();
        true
    }

    /// Monstro que acabou de cair solta a centelha de luz dele (meia seta,
    /// ou uma inteira dos fortes).
    fn solta_centelhas(&mut self) {
        for m in &mut self.mobs {
            if m.alive() || m.deu_luz {
                continue;
            }
            m.deu_luz = true;
            self.centelhas.push(Centelha {
                x: m.x,
                y: m.y + 1.0,
                z: m.z + 8.0,
                vz: 70.0,
                meias: if m.kind.forte() { 2 } else { 1 },
                t: crate::rng::rnd() * 3.0,
            });
        }
    }

    /// As centelhas pulam, assentam boiando e o gato pega encostando
    /// (se estiver faltando vida).
    fn step_centelhas(&mut self, dt: f64) {
        if self.centelhas.is_empty() {
            return;
        }
        let (cx, cy) = (self.cat.x, self.cat.y);
        let mut pegas = Vec::new();
        for (i, c) in self.centelhas.iter_mut().enumerate() {
            c.t += dt;
            c.vz -= 260.0 * dt;
            c.z += c.vz * dt;
            if c.z < 5.0 {
                c.z = 5.0;
                c.vz = c.vz.abs() * 0.35;
                if c.vz < 12.0 {
                    c.vz = 0.0;
                }
            }
            // Puxada de leve quando o gato chega perto.
            let (dx, dy) = (cx - c.x, cy - c.y);
            let d = dx.hypot(dy);
            if d < 26.0 && self.manual && !self.hud.full() {
                let k = (1.0 - d / 26.0) * 90.0 * dt / d.max(1e-6);
                c.x += dx * k;
                c.y += dy * k;
            }
            if self.manual && d < CENTELHA_PEGA && !self.hud.full() && c.t > 0.35 {
                pegas.push(i);
            }
        }
        for i in pegas.into_iter().rev() {
            let c = self.centelhas.remove(i);
            self.hud.heal_halves(c.meias);
            self.burst(c.x, c.y - c.z, 0xfff6c8, 6 + 4 * c.meias as usize);
        }
    }

    /// Desce para o nível `nivel` da masmorra infinita: uma sala de caverna
    /// sorteada, com pedras e monstros sorteados. Quando o último monstro
    /// cai, a escada abre no meio da sala e leva ao próximo nível.
    pub fn entra_masmorra(&mut self, nivel: u32) {
        use crate::masmorra;
        let n = masmorra::moldes();
        let antes = self.masmorra.as_ref().map(|m| m.molde);
        let mut molde = (crate::rng::rnd() * n as f64) as usize % n;
        if Some(molde) == antes {
            molde = (molde + 1 + (crate::rng::rnd() * (n - 1) as f64) as usize) % n;
        }
        // Pedras demais podem fechar um caminho: tenta de novo com menos.
        let mut montada = None;
        for fartura in [1.0, 0.7, 0.4, 0.0] {
            let sala = masmorra::monta(molde, fartura);
            let mut layout = Layout::default_for(sala.data);
            layout.0.retain(|p| p.src != Src::Map(sala.escada));
            let room = Room::with_layout(sala.data, &layout);
            let ok = fartura == 0.0 || Self::masmorra_aberta(&room, sala.meio);
            montada = Some((sala, room));
            if ok {
                break;
            }
        }
        let Some((sala, room)) = montada else {
            return;
        };
        let old = std::mem::replace(&mut self.room, room);
        #[cfg(feature = "mapas-ao-vivo")]
        let watch = self.watch.take();
        #[cfg(not(feature = "mapas-ao-vivo"))]
        let watch: Option<Watch> = None;
        if self.parked.is_none() {
            let ball = self.ball.take();
            self.parked = Some(Parked {
                room: old,
                ball,
                watch,
            });
        }
        self.masmorra = Some(Masmorra {
            nivel,
            molde: sala.molde,
            meio: sala.meio,
            escada: sala.escada,
            aberta: None,
        });
        self.recorde_masmorra = self.recorde_masmorra.max(nivel);
        self.enter_at("entrada");
        self.arrows.clear();
        self.mal = MalDoGato::default();
        self.pedras.clear();
        self.povo = Default::default();
        self.masmorra_monstros(nivel);
        self.arrived();
        self.fade = 0.8;
        self.notice = Some((format!("Masmorra: nível {nivel}"), 2.2));
    }

    /// O botão "Masmorra" do menu: começa a descida do nível 1 (saindo
    /// de um passeio, o ponto da aventura fica salvo antes).
    pub fn comeca_masmorra(&mut self) {
        if let Some(s) = self.here() {
            self.save = Some(s);
        }
        self.entra_masmorra(1);
    }

    /// Dá para andar da chegada até o meio da sala e até quase todo o chão?
    fn masmorra_aberta(room: &Room, meio: (f64, f64)) -> bool {
        let Some((cx, cy)) = room.point("entrada") else {
            return false;
        };
        let Some(goal) = room.nearest_free(meio.0, meio.1) else {
            return false;
        };
        let g = Room::center(goal);
        if (g.0 - meio.0).hypot(g.1 - meio.1) > 14.0 {
            return false;
        }
        room.path(cx, cy, goal).is_some()
    }

    /// Os monstros do nível, no chão livre que o gato alcança, longe de
    /// onde ele chega e da escada.
    fn masmorra_monstros(&mut self, nivel: u32) {
        let kinds = crate::masmorra::monstros_do_nivel(nivel);
        let d = self.room.data;
        let (cx, cy) = (self.cat.x, self.cat.y);
        self.mobs.clear();
        let mut tries = 0;
        let mut i = 0;
        while i < kinds.len() && tries < 3000 {
            tries += 1;
            let x = crate::rng::rnd_range(16.0, d.w as f64 - 16.0);
            let y = crate::rng::rnd_range(16.0, d.h as f64 - 16.0);
            let perto = if tries < 1500 { 120.0 } else { 80.0 };
            if !self.room.open_at(x.round() as i32, y.round() as i32)
                || (x - cx).hypot(y - cy) < perto
                || self.mobs.iter().any(|m| (m.x - x).hypot(m.y - y) < 34.0)
            {
                continue;
            }
            let Some(c) = self.room.nearest_free(x, y) else {
                continue;
            };
            if self.room.path(cx, cy, c).is_none() {
                continue;
            }
            self.mobs.push(crate::monstros::Mob::new(kinds[i], x, y));
            i += 1;
        }
    }

    /// O nível da masmorra em que o gato está (para o contador).
    pub fn nivel_masmorra(&self) -> Option<u32> {
        self.masmorra.as_ref().map(|m| m.nivel)
    }

    /// Masmorra: acabaram os monstros? Abre a escada no meio (a sala treme
    /// e solta poeira). Na escada aberta, o gato desce para o próximo nível.
    fn step_masmorra(&mut self, dt: f64) {
        let Some(m) = self.masmorra.as_mut() else {
            return;
        };
        if self.room.data.name != crate::masmorra::NOME {
            self.masmorra = None;
            return;
        }
        match m.aberta.as_mut() {
            None => {
                if self.mobs.iter().any(|b| b.alive()) {
                    return;
                }
                m.aberta = Some(0.0);
                let (x, y) = m.meio;
                let esc = m.escada;
                let mut layout = self.room.layout();
                let o = &self.room.data.objects[esc];
                layout.0.push(Placed {
                    src: Src::Map(esc),
                    x: o.x,
                    y: o.y,
                    flip: false,
                    size: 100,
                });
                self.room.set_layout(&layout);
                // Se o gato estava bem em cima, sai de lado.
                if (self.cat.x - x).abs() < 22.0 && (self.cat.y - y).abs() < 18.0 {
                    self.door_cool = 1.0;
                }
                self.shake = self.shake.max(3.0);
                for k in 0..3 {
                    self.burst(x - 14.0 + k as f64 * 14.0, y, 0x8a8098, 6);
                }
                self.notice = Some(("Uma escada abriu no meio da sala.".to_string(), 2.4));
            }
            Some(t) => {
                *t += dt;
                let (x, y) = m.meio;
                if self.manual
                    && self.door_cool <= 0.0
                    && !self.cat.up_high()
                    && (self.cat.x - x).abs() < 11.0
                    && (self.cat.y - y).abs() < 9.0
                {
                    let prox = m.nivel + 1;
                    // Descendo, recupera meia seta.
                    self.hud.heal_halves(1);
                    self.entra_masmorra(prox);
                }
            }
        }
    }

    fn arrived(&mut self) {
        self.centelhas.clear();
        self.look_off = (0.0, 0.0);
        self.fade = 0.45;
        self.door_cool = 0.5;
        self.hit_cool = 0.0;
    }

    /// Os monstros nascem nos pontos `m_<tipo>` do mapa. Mapa de região
    /// (praia, pântano, deserto, caverna) sem pontos ganha os da região
    /// espalhados pelo chão livre, longe de onde o gato chega.
    fn spawn_mobs(&mut self) {
        use crate::monstros::Kind;
        let floresta = self.room.data.name == "floresta";
        let nome = self.room.data.name;
        self.mal = MalDoGato::default();
        self.pedras.clear();
        self.mobs = self
            .room
            .data
            .points
            .iter()
            .filter_map(|&(n, x, y)| {
                let k = Kind::from_point(n)
                    .or_else(|| (n == "m_seixo").then(|| Kind::seixo_do_mapa(nome)))
                    .filter(|k| !floresta || k.regiao() == "Floresta")
                    .or_else(|| Kind::da_floresta_antiga(n))?;
                // Nasce sempre em chão livre (o ponto do mapa pode cair
                // rente a uma árvore ou barranco).
                let (mut x, mut y) = (x as f64, y as f64);
                if k.is_seixo() {
                    let mut m = crate::monstros::Mob::new(k, x, y);
                    m.na_terra = !self.room.water_at(x, y);
                    return Some(m);
                }
                if !self.room.open_at(x.round() as i32, y.round() as i32) {
                    let c = self.room.nearest_free(x, y)?;
                    (x, y) = Room::center(c);
                }
                Some(crate::monstros::Mob::new(k, x, y))
            })
            .collect();
        let tinha_seixo = self.mobs.iter().any(|m| m.kind.is_seixo());
        if self.mobs.is_empty() {
            if let Some(kinds) = Kind::da_regiao(self.room.data.name) {
                self.espalha_monstros(&kinds);
            }
        }
        if !tinha_seixo && Self::tem_seixo(nome) {
            self.espalha_seixos(Kind::seixo_do_mapa(nome));
        }
    }

    /// Mapas onde o Seixo mora (na água que tiverem; o deserto sem água,
    /// na areia). Dentro de casa, não.
    fn tem_seixo(nome: &str) -> bool {
        ["floresta", "praia", "pantano", "deserto", "caverna", "rivera", "jardim", "quintal", "fundos"]
            .iter()
            .any(|p| nome.starts_with(p))
    }

    /// Põe Seixos na água rente à margem (onde o gato, em terra, alcança),
    /// longe de onde o gato chega e das portas. Um a cada tanto de margem.
    fn espalha_seixos(&mut self, kind: crate::monstros::Kind) {
        let d = self.room.data;
        let t = d.tile;
        let kind_at = |c: i32, r: i32| -> u8 {
            if c < 0 || r < 0 || c >= d.cols || r >= d.rows {
                return 1;
            }
            d.solid.get((r * d.cols + c) as usize).copied().unwrap_or(1)
        };
        // Água com chão a até 3 quadradinhos (de onde o gato atira).
        let mut beira = Vec::new();
        for r in 0..d.rows {
            for c in 0..d.cols {
                if kind_at(c, r) != 2 {
                    continue;
                }
                let perto_do_chao = (-3..=3).any(|dr| (-3..=3).any(|dc| kind_at(c + dc, r + dr) == 0));
                // E água em volta (um quadradinho para dentro da margem,
                // onde a água já aparece no desenho).
                let agua = (-1..=1).all(|dr| (-1..=1).all(|dc| kind_at(c + dc, r + dr) == 2));
                if perto_do_chao && agua {
                    beira.push(((c * t + t / 2) as f64, (r * t + t / 2) as f64));
                }
            }
        }
        let na_terra = beira.is_empty();
        if na_terra && !d.name.starts_with("deserto") {
            return;
        }
        let longe: Vec<(f64, f64)> = d
            .points
            .iter()
            .filter(|(p, _, _)| !p.starts_with("m_") && !p.starts_with("luz_"))
            .map(|&(_, x, y)| (x as f64, y as f64))
            .chain(d.doors.iter().map(|o| ((o.x + o.w / 2) as f64, (o.y + o.h / 2) as f64)))
            .chain(std::iter::once((self.cat.x, self.cat.y)))
            .collect();
        let n = if na_terra {
            (((d.w * d.h) as f64 / 250_000.0).round() as usize).clamp(2, 5)
        } else {
            (beira.len() / 90).clamp(1, 8)
        };
        let mut postos = 0;
        let mut tries = 0;
        while postos < n && tries < 3000 {
            tries += 1;
            let (x, y) = if na_terra {
                let x = crate::rng::rnd_range(16.0, d.w as f64 - 16.0);
                let y = crate::rng::rnd_range(16.0, d.h as f64 - 16.0);
                if !self.room.open_at(x.round() as i32, y.round() as i32) {
                    continue;
                }
                (x, y)
            } else {
                beira[(crate::rng::rnd() * beira.len() as f64) as usize % beira.len()]
            };
            if longe.iter().any(|&(px, py)| (px - x).hypot(py - y) < 120.0)
                || self.mobs.iter().any(|m| (m.x - x).hypot(m.y - y) < 70.0)
            {
                continue;
            }
            let mut m = crate::monstros::Mob::new(kind, x, y);
            m.na_terra = na_terra;
            self.mobs.push(m);
            postos += 1;
        }
    }

    /// As pedrinhas do Seixo: voam reto por cima da água, quebram na parede
    /// e machucam o gato. A espada (ou o escudo) rebate de volta, e a
    /// rebatida acerta o Seixo mesmo afundado.
    fn step_pedras(&mut self, dt: f64) {
        for m in &mut self.mobs {
            if let Some((x, y, z, (dx, dy))) = m.cuspe.take() {
                self.pedras.push(Pedra {
                    x,
                    y,
                    z,
                    vx: dx * crate::monstros::PEDRA_VEL,
                    vy: dy * crate::monstros::PEDRA_VEL,
                    life: crate::monstros::SEIXO_ALCANCE * 1.6 / crate::monstros::PEDRA_VEL,
                    cor: m.kind.cor_pedra(),
                    do_gato: false,
                    swing: 0,
                });
            }
        }
        if self.pedras.is_empty() {
            return;
        }
        let (cx, cy) = (self.cat.x, self.cat.y);
        let mut quebra: Vec<(f64, f64, u32)> = Vec::new();
        let mut i = 0;
        while i < self.pedras.len() {
            let p = &mut self.pedras[i];
            p.life -= dt;
            let (nx, ny) = (p.x + p.vx * dt, p.y + p.vy * dt);
            let mut fim = p.life <= 0.0;
            if self.room.blocks_point(nx, ny) {
                fim = true;
            } else {
                p.x = nx;
                p.y = ny;
            }
            if fim {
                quebra.push((p.x, p.y - p.z, p.cor.0));
                self.pedras.remove(i);
                continue;
            }
            let (px, py, pz) = (p.x, p.y, p.z);
            if !p.do_gato {
                // A espada rebate (uma vez por golpe).
                let rebate = self.cat.sword_live()
                    && p.swing != self.cat.swing
                    && self
                        .cat
                        .sword_hits((px - 4.0, py - pz - 4.0, px + 4.0, py - pz + 4.0))
                        .is_some();
                let perto = (px - cx).abs() < 7.0 && (py - cy).abs() < 6.0;
                // De onde a pedra vem (o escudo só segura de frente).
                let veio = px - self.pedras[i].vx.signum() * 8.0;
                if rebate || (perto && self.cat.guarding && self.cat.covers(veio)) {
                    let p = &mut self.pedras[i];
                    p.swing = self.cat.swing;
                    p.do_gato = true;
                    p.vx = -p.vx * 1.6;
                    p.vy = -p.vy * 1.6;
                    p.life = crate::monstros::SEIXO_ALCANCE * 1.6 / crate::monstros::PEDRA_VEL;
                    let dir = (p.vx, p.vy);
                    self.impact(px, py - pz, dir, false, false);
                    i += 1;
                    continue;
                }
                if perto && self.manual && !self.cat.swim {
                    let (vx, vy) = (self.pedras[i].vx, self.pedras[i].vy);
                    if self.hurt_from_at(1, false, Some(veio)) {
                        let n = vx.hypot(vy).max(1e-6);
                        self.cat.vx = vx / n * 110.0;
                        self.cat.vy = vy / n * 110.0;
                    }
                    let p = self.pedras.remove(i);
                    quebra.push((p.x, p.y - p.z, p.cor.0));
                    continue;
                }
            } else if let Some(j) = self.mobs.iter().position(|m| {
                m.alive() && (m.x - px).abs() < 10.0 && (m.y - py).abs() < 8.0
            }) {
                // Rebatida: acerta quem estiver no caminho (o Seixo, mesmo
                // afundado).
                let dano = 2.0 * crate::monstros::HP_POR_GOLPE / 2.0;
                let ok = if self.mobs[j].kind.is_seixo() {
                    self.mobs[j].pedrada(px, py, dano)
                } else {
                    self.mobs[j].inv = 0.0;
                    self.mobs[j].hit_for(px, py, 100.0, dano)
                };
                if ok {
                    let (mx, my) = (self.mobs[j].x, self.mobs[j].y);
                    let dir = (self.pedras[i].vx, self.pedras[i].vy);
                    let morto = !self.mobs[j].alive();
                    self.impact(mx, my - 10.0, dir, morto, false);
                }
                let p = self.pedras.remove(i);
                quebra.push((p.x, p.y - p.z, p.cor.0));
                continue;
            }
            i += 1;
        }
        for (x, y, c) in quebra {
            self.burst(x, y, c, 5);
        }
        self.mobs.retain(|m| !m.gone());
    }

    /// Espalha os monstros da região pelo chão livre do mapa: um a cada
    /// tanto de área, longe dos pontos de chegada e das portas.
    fn espalha_monstros(&mut self, kinds: &[crate::monstros::Kind; 4]) {
        let d = self.room.data;
        let area = (d.w * d.h) as f64;
        let n = ((area / 60_000.0).round() as usize).clamp(5, 18);
        let longe: Vec<(f64, f64)> = d
            .points
            .iter()
            .filter(|(p, _, _)| !p.starts_with("m_") && !p.starts_with("luz_"))
            .map(|&(_, x, y)| (x as f64, y as f64))
            .chain(d.doors.iter().map(|o| ((o.x + o.w / 2) as f64, (o.y + o.h / 2) as f64)))
            .chain(std::iter::once((self.cat.x, self.cat.y)))
            .collect();
        let mut tries = 0;
        while self.mobs.len() < n && tries < 4000 {
            tries += 1;
            let x = crate::rng::rnd_range(16.0, d.w as f64 - 16.0);
            let y = crate::rng::rnd_range(16.0, d.h as f64 - 16.0);
            if !self.room.open_at(x.round() as i32, y.round() as i32)
                || longe.iter().any(|&(px, py)| (px - x).hypot(py - y) < 110.0)
                || self.mobs.iter().any(|m| (m.x - x).hypot(m.y - y) < 40.0)
            {
                continue;
            }
            // O mais forte aparece menos.
            let r = crate::rng::rnd();
            let k = if r < 0.32 {
                kinds[0]
            } else if r < 0.6 {
                kinds[1]
            } else if r < 0.85 {
                kinds[2]
            } else {
                kinds[3]
            };
            self.mobs.push(crate::monstros::Mob::new(k, x, y));
        }
    }

    /// Põe o gato no ponto do mapa (ou no chão livre mais perto), parado.
    fn enter_at(&mut self, point: &str) {
        let manual = self.manual;
        let hud = std::mem::take(&mut self.hud);
        let face = self.cat.face;
        let old = std::mem::replace(&mut self.cat, Cat::new(&self.room));
        self.cat.keep_class_of(&old);
        let spot = self.room.point(point).or_else(|| {
            // O quarto não tem ponto para quem chega do corredor: entra
            // pela esquerda, no meio do chão.
            if self.room.data.name == self.home_name && point == "de_corredor" {
                Some((12.0, self.room.data.h as f64 * 0.62))
            } else if self.room.data.name == self.home_name && point == "de_hall" {
                Some((
                    self.room.data.w as f64 - 12.0,
                    self.room.data.h as f64 * 0.62,
                ))
            } else {
                self.room.point("entrada")
            }
        });
        if let Some((x, y)) = spot {
            if let Some(c) = self.room.nearest_free(x, y) {
                let (x, y) = Room::center(c);
                self.cat.x = x;
                self.cat.y = y;
            }
        }
        // Chegando pela esquerda olha para a direita, e vice-versa.
        self.cat.face = if self.cat.x < 40.0 {
            1
        } else if self.cat.x > self.room.data.w as f64 - 40.0 {
            -1
        } else {
            face
        };
        self.hud = hud;
        self.manual = manual;
        self.arrows.clear();
        self.fx = Efeitos::default();
        self.chase = false;
        self.follow_cam(0.0, true);
    }

    /// As passagens do mapa. O quarto ganha uma na parede da esquerda
    /// (para o corredor), sem precisar mexer no mapa dele.
    pub fn doors(&self) -> Vec<DoorData> {
        let mut v = self.room.data.doors.to_vec();
        if self.room.data.name == self.home_name
            && self.has_corridor
            && !v.iter().any(|d| d.dest == CORRIDOR)
        {
            v.push(DoorData {
                dest: CORRIDOR,
                arrive: "de_sala",
                x: 0,
                y: 0,
                w: 9,
                h: self.room.data.h,
            });
        }
        // E outra na da direita, para o hall dos fundos.
        if self.room.data.name == self.home_name
            && self.has_back_hall
            && !v.iter().any(|d| d.dest == BACK_HALL)
        {
            v.push(DoorData {
                dest: BACK_HALL,
                arrive: "de_sala",
                x: self.room.data.w - 9,
                y: 0,
                w: 9,
                h: self.room.data.h,
            });
        }
        v
    }

    /// O gato (controlado) entrou numa passagem: vai para o outro mapa. Se
    /// o caminho ainda não existe, avisa.
    fn check_doors(&mut self) {
        if !self.manual || self.door_cool > 0.0 || self.cat.up_high() {
            return;
        }
        let (x, y) = (self.cat.x, self.cat.y);
        let Some(d) = self.doors().into_iter().find(|d| {
            x >= d.x as f64 - 1.0
                && x <= (d.x + d.w) as f64 + 1.0
                && y >= d.y as f64 - 1.0
                && y <= (d.y + d.h) as f64 + 1.0
        }) else {
            return;
        };
        if !self.go_to(d.dest, d.arrive) {
            if d.dest == DEEP_CAVE {
                self.notice = Some((
                    "Uma grade de ferro, trancada. Precisa de uma chave.".to_string(),
                    3.0,
                ));
                self.door_cool = 2.5;
                return;
            }
            let place = match d.dest {
                "praia" => "a praia",
                "pantano" => "o pântano",
                "deserto" => "o deserto",
                _ => "lá",
            };
            self.notice = Some((format!("O caminho para {place} ainda está fechado."), 2.6));
            self.door_cool = 2.0;
        }
    }

    /// Monstros: andam, apanham da espada e das flechas, e machucam o gato
    /// que encostar neles. Sem vidas, o gato desmaia e acorda em casa.
    fn step_mobs(&mut self, dt: f64) {
        if self.mobs.is_empty() {
            return;
        }
        let (cx, cy) = (self.cat.x, self.cat.y);
        // Só vão atrás do gato quando alguém está jogando.
        let target = (self.manual && !self.cat.hidden() && !self.cat.up_high() && !self.escondido())
            .then_some((cx, cy));
        for m in &mut self.mobs {
            m.step(&self.room, target, dt);
        }
        if self.cat.sword_live() {
            let swing = self.cat.swing;
            let combo = self.cat.combo as usize;
            let dir = self.cat.atk_dir;
            let arma = self.cat.arma();
            let mut hits = Vec::new();
            for i in 0..self.mobs.len() {
                let m = &mut self.mobs[i];
                if !m.alive() || m.last_swing == swing {
                    continue;
                }
                let Some((hx, hy)) = self.cat.sword_hits(m.body()) else {
                    continue;
                };
                // Cada golpe pega uma vez em cada monstro, mesmo emendando
                // o combo rápido (sem esperar a piscada do golpe anterior).
                m.last_swing = swing;
                m.inv = 0.0;
                if self.strike(i, arma.dano[combo], cx, cy, arma.empurrao[combo], true) {
                    let m = &self.mobs[i];
                    hits.push((i, hx, hy, !m.alive(), m.heavy()));
                }
            }
            let chain = self.cat.classe == Classe::Relampago;
            // Água-viva: bater nela dá choque em quem bateu.
            let choque = hits
                .iter()
                .map(|h| self.mobs[h.0].espinhos())
                .max()
                .unwrap_or(0);
            if choque > 0 && self.hurt_by(choque) {
                self.burst(cx, cy - 8.0, 0xfff3a0, 6);
            }
            for (i, hx, hy, killed, heavy) in hits {
                self.impact(hx, hy, dir, combo == 2 || killed, heavy);
                if chain {
                    self.chain(i, arma.dano[combo]);
                }
            }
        }
        for k in 0..self.arrows.len() {
            let a = &self.arrows[k];
            if a.stuck > 0.0 || a.life <= 0.0 {
                continue;
            }
            let (ax, ay) = (a.x, a.y);
            let Some(i) = self.mobs.iter().position(|m| {
                m.alive() && m.inv <= 0.0 && (ax - m.x).abs() < 9.0 && (ay - m.y).abs() < 8.0
            }) else {
                continue;
            };
            if self.mobs[i].segura_tiro() {
                // Bateu na pedra das costas: a flecha cai (faísca some).
                self.arrows[k].life = 0.0;
                continue;
            }
            let a = &self.arrows[k];
            let (fx, fy, dano, fura, magia) = (
                a.x - a.vx * 0.05,
                a.y - a.vy * 0.05,
                a.dano,
                a.fura,
                a.magia,
            );
            let dano = if !magia
                && self.cat.classe == Classe::Arqueiro
                && crate::rng::chance(classes::SORTE)
            {
                dano * 2.0
            } else {
                dano
            };
            if self.strike(i, dano, fx, fy, 130.0, false) {
                if magia {
                    let (mx, my) = (self.mobs[i].x, self.mobs[i].y);
                    self.burst(mx, my - 8.0, 0x9fd0ff, 6);
                }
                if !fura {
                    self.arrows[k].life = 0.0;
                }
            }
        }
        // Corrida trovão: queima quem estiver no caminho (uma vez cada).
        if self.cat.dash > 0.0 && self.cat.dash_kind == Dash::Trovao {
            let swing = self.cat.swing;
            self.fx.rastro.push((cx, cy, 2.0));
            for i in 0..self.mobs.len() {
                let m = &self.mobs[i];
                if m.alive()
                    && m.last_swing != swing
                    && (m.x - cx).abs() < 14.0
                    && (m.y - cy).abs() < 12.0
                {
                    self.mobs[i].last_swing = swing;
                    self.mobs[i].inv = 0.0;
                    let (mx, my) = (self.mobs[i].x, self.mobs[i].y);
                    if self.strike(i, classes::TROVAO_DANO, cx, cy, 160.0, false) {
                        self.burst(mx, my - 8.0, 0xffe066, 8);
                    }
                }
            }
        }
        // Armadilhas: prendem quem pisar.
        let mut caught = Vec::new();
        self.fx.armadilhas.retain(|&(x, y, _)| {
            if let Some(i) = self.mobs.iter().position(|m| {
                m.alive() && m.stun <= 0.0 && (m.x - x).abs() < 10.0 && (m.y - y).abs() < 8.0
            }) {
                caught.push(i);
                return false;
            }
            true
        });
        for i in caught {
            self.mobs[i].prender(classes::ARMADILHA_PRENDE);
        }
        self.arrows.retain(|a| a.life > 0.0 || a.stuck > 0.0);
        if self.manual {
            if let Some(i) = self.mobs.iter().position(|m| m.touches(cx, cy)) {
                let (mx, my) = (self.mobs[i].x, self.mobs[i].y);
                let dmg = self.mobs[i].damage();
                let heavy = self.mobs[i].heavy();
                let blocked =
                    self.cat.guarding && self.cat.covers(mx) && self.hit_cool <= 0.0;
                if blocked {
                    // Defesas que devolvem: escudão e escudo estático.
                    match self.cat.classe {
                        Classe::Tanque => {
                            self.mobs[i].inv = 0.0;
                            self.mobs[i].hit_for(cx, cy, 120.0, classes::ESCUDAO_DEVOLVE);
                        }
                        Classe::Relampago => {
                            self.mobs[i].inv = 0.0;
                            self.mobs[i].hit_for(cx, cy, 60.0, classes::CHOQUE_DANO);
                            self.mobs[i].prender(classes::CHOQUE_PARALISA);
                            self.fx.raios.push(((cx, cy - 10.0), (mx, my - 8.0), 0.2));
                        }
                        _ => {}
                    }
                }
                if self.hurt_from_at(dmg, heavy, Some(mx)) {
                    let ef = self.mobs[i].efeito();
                    let (dx, dy) = (cx - mx, cy - my);
                    let d = dx.hypot(dy).max(1e-6);
                    if self.mobs[i].acertou_gato(cx, cy) {
                        // Empurrão para longe do monstro.
                        self.cat.vx = dx / d * 150.0;
                        self.cat.vy = dy / d * 150.0;
                    }
                    self.pega_mal(ef, mx, my);
                } else if self.cat.guarding && self.cat.covers(mx) {
                    self.mobs[i].bounce(cx, cy);
                }
            }
        }
        // Rolando ou correndo, a sanguessuga solta.
        if self.cat.invulnerable() {
            for m in &mut self.mobs {
                m.solta();
            }
        }
        self.mobs.retain(|m| !m.gone());
        if self.hud.lives == 0 {
            self.faint();
        }
    }

    /// O golpe do monstro deixou alguma coisa no gato (esporos, veneno,
    /// teia, língua).
    fn pega_mal(&mut self, ef: crate::monstros::Efeito, mx: f64, my: f64) {
        use crate::monstros::{Efeito, LENTO_TEMPO, PRESO_TEMPO, VENENO_GOLES};
        let (cx, cy) = (self.cat.x, self.cat.y);
        match ef {
            Efeito::Nada => {}
            Efeito::Lento => {
                self.mal.lento = LENTO_TEMPO;
                self.burst(cx, cy - 8.0, 0xd7cfa6, 8);
            }
            Efeito::Preso => {
                self.mal.preso = PRESO_TEMPO;
                self.burst(cx, cy - 6.0, 0xe8e0f0, 8);
            }
            Efeito::Veneno => {
                self.mal.veneno = VENENO_GOLES;
                self.mal.veneno_t = 1.2;
                self.burst(cx, cy - 8.0, 0x8fd06a, 6);
            }
            Efeito::Puxa => {
                // Puxado para perto da boca do sapo.
                self.mal.puxa = Some((mx, my));
                self.mal.puxa_t = 0.4;
            }
        }
    }

    /// Lento anda pela metade; preso não sai do lugar; veneno tira meia
    /// seta de tempos em tempos. `x0, y0`: onde o gato estava antes do
    /// passo.
    fn aplica_mal(&mut self, x0: f64, y0: f64, dt: f64) {
        let m = &mut self.mal;
        let pinga = |t: f64| ((t - dt) * 4.0).floor() != (t * 4.0).floor();
        let mut cor = None;
        if m.preso > 0.0 {
            if pinga(m.preso) {
                cor = Some(0xe8e0f0);
            }
            m.preso = (m.preso - dt).max(0.0);
            self.cat.x = x0;
            self.cat.y = y0;
        } else if m.lento > 0.0 {
            if pinga(m.lento) {
                cor = Some(0xd7cfa6);
            }
            m.lento = (m.lento - dt).max(0.0);
            self.cat.x = x0 + (self.cat.x - x0) * 0.5;
            self.cat.y = y0 + (self.cat.y - y0) * 0.5;
        }
        if let Some((tx, ty)) = m.puxa {
            m.puxa_t -= dt;
            let (dx, dy) = (tx - self.cat.x, ty - self.cat.y);
            let d = dx.hypot(dy);
            if m.puxa_t <= 0.0 || d < 14.0 {
                m.puxa = None;
            } else {
                let k = (170.0 * dt).min(d - 14.0);
                let (nx, ny) = (self.cat.x + dx / d * k, self.cat.y + dy / d * k);
                if self.room.swim_open_at(nx.round() as i32, ny.round() as i32) {
                    self.cat.x = nx;
                    self.cat.y = ny;
                    self.cat.swim = self.room.water_at(nx, ny);
                    self.cat.vx = 0.0;
                    self.cat.vy = 0.0;
                } else {
                    m.puxa = None;
                }
            }
        }
        let mut gole = false;
        if m.veneno > 0 {
            m.veneno_t -= dt;
            if m.veneno_t <= 0.0 {
                m.veneno -= 1;
                m.veneno_t = 1.2;
                gole = true;
            }
        }
        let (cx, cy) = (self.cat.x, self.cat.y);
        if let Some(c) = cor {
            self.burst(cx, cy - 8.0, c, 2);
        }
        if gole {
            self.hud.hurt_by(1);
            self.burst(cx, cy - 8.0, 0x8fd06a, 5);
        }
    }

    /// Um golpe que pegou: congela um instante, treme a tela e solta
    /// faíscas para o lado do golpe. `big`: último golpe do combo ou matou.
    fn impact(&mut self, x: f64, y: f64, dir: (f64, f64), big: bool, heavy: bool) {
        self.hitstop = self.hitstop.max(if big { 0.10 } else { 0.055 });
        self.shake = self.shake.max(if big {
            3.0
        } else if heavy {
            2.0
        } else {
            1.5
        });
        let n = if big { 12 } else { 7 };
        let base = dir.1.atan2(dir.0);
        for i in 0..n {
            let spread = (crate::rng::rnd() - 0.5) * 2.2;
            let a = base + spread;
            let v = 60.0 + crate::rng::rnd() * if big { 120.0 } else { 80.0 };
            let life = 0.16 + crate::rng::rnd() * 0.16;
            self.sparks.push(Spark {
                x,
                y,
                vx: a.cos() * v,
                vy: a.sin() * v - 30.0,
                life,
                max: life,
                color: if i % 3 == 0 { 0xffd34d } else { 0xffffff },
            });
        }
    }

    fn step_fx(&mut self, dt: f64) {
        self.fx_clock += dt;
        for s in &mut self.sparks {
            s.life -= dt;
            s.x += s.vx * dt;
            s.y += s.vy * dt;
            s.vy += 260.0 * dt;
            let k = (-6.0 * dt).exp();
            s.vx *= k;
        }
        self.sparks.retain(|s| s.life > 0.0);
        self.shake = (self.shake - dt * 22.0).max(0.0);
    }

    /// Tecla de ação do lado de alguém da cidade: ele fala (aviso em cima).
    fn talk(&mut self) -> bool {
        let Some(i) = self
            .povo
            .mais_perto(self.cat.x, self.cat.y, crate::povo::CONVERSA)
        else {
            return false;
        };
        let p = &self.povo.gente[i];
        self.notice = Some((format!("{}: {}", p.nome, p.fala), 4.5));
        true
    }

    /// Sem vidas: desmaia e acorda em casa, com as vidas cheias.
    fn faint(&mut self) {
        self.sons.push(crate::efeitos::Efeito::Desmaio);
        let home = self.home_name;
        let fundo = self.nivel_masmorra();
        self.go_to(home, "entrada");
        self.fade = 1.2;
        self.notice = Some(match fundo {
            Some(n) => (
                format!(
                    "%n desmaiou no nível {n} da masmorra (recorde: {}).",
                    self.recorde_masmorra
                ),
                4.5,
            ),
            None => ("%n desmaiou e acordou em casa.".to_string(), 3.5),
        });
    }

    /// Quanto a tela está deslocada pelo tremor agora (pixels).
    pub fn shake_offset(&self) -> (i32, i32) {
        if self.shake <= 0.0 {
            return (0, 0);
        }
        let t = self.fx_clock;
        (
            ((t * 97.0).sin() * self.shake).round() as i32,
            ((t * 71.0).cos() * self.shake * 0.7).round() as i32,
        )
    }

    /// Algo mexendo na tela sem o gato mexer (monstros, aviso, fade).
    pub fn animating(&self) -> bool {
        !self.mobs.is_empty()
            || !self.povo.is_empty()
            || self.fade > 0.0
            || self.shake > 0.0
            || self.hitstop > 0.0
            || !self.sparks.is_empty()
            || self.notice.is_some()
            || self.hit_cool > 0.0
            || self.dark()
    }

    /// Mapa ao ar livre (onde o dia e a noite aparecem): fora do quarto, do
    /// corredor e do hall, e fora da caverna (que já é escura).
    pub fn ao_ar_livre(&self) -> bool {
        let n = self.room.data.name;
        self.in_city() && !self.dark() && n != CORRIDOR && n != BACK_HALL
    }

    /// O gato está escondido dentro de uma moita (arbusto, mato,
    /// samambaia...)? Escondido, ninguém o vê: monstros perdem o alvo,
    /// o povo não repara nele e dá para virar o gato preto perto de gente.
    pub fn escondido(&self) -> bool {
        let (x, y) = (self.cat.x.round() as i32, self.cat.y.round() as i32);
        !self.cat.up_high()
            && self
                .room
                .objs
                .iter()
                .any(|o| esconde(o.name) && (o.hit(x, y - 3) || o.hit(x, y - 1)))
    }

    /// Tem humano acordado (não gato) a menos de `RAIO_HUMANOS` do Prismo?
    /// Perto de gente o gato preto não aparece (a não ser escondido).
    pub fn humanos_perto(&self) -> bool {
        if self.escondido() {
            return false;
        }
        let r2 = crate::quest::RAIO_HUMANOS * crate::quest::RAIO_HUMANOS;
        self.povo.gente.iter().any(|p| {
            let (dx, dy) = (p.x - self.cat.x, p.y - self.cat.y);
            !p.is_gato() && dx * dx + dy * dy <= r2
        })
    }

    /// Mapa escuro (a caverna): só clareia em volta do gato e das luzes.
    pub fn dark(&self) -> bool {
        self.room.data.name.starts_with("caverna")
    }

    /// As luzes do mapa escuro: (x, y, raio). O gato leva uma (tremendo um
    /// pouquinho, como olho acostumando) e os pontos `luz_<raio>` do mapa
    /// (a boca da caverna, cristais, cogumelos) têm a sua.
    pub fn lights(&self) -> Vec<(f64, f64, f64)> {
        let t = self.fx_clock;
        let mut v = vec![(
            self.cat.x,
            self.cat.y - 6.0,
            CAT_LIGHT + (t * 2.3).sin() * 1.5 + (t * 5.1).sin() * 0.8,
        )];
        for &(n, x, y) in self.room.data.points {
            if let Some(r) = n.strip_prefix("luz_").and_then(|r| r.parse::<f64>().ok()) {
                let pulse = 1.0 + 0.05 * (t * 1.7 + x as f64 * 0.13).sin();
                v.push((x as f64, y as f64, r * pulse));
            }
        }
        // As centelhas de luz no chão.
        for c in &self.centelhas {
            let r = if c.meias >= 2 { 24.0 } else { 17.0 };
            v.push((c.x, c.y - c.z, r * (1.0 + 0.1 * (c.t * 4.0).sin())));
        }
        // A escada aberta da masmorra solta uma luz fraca lá de baixo.
        if let Some(Masmorra {
            meio,
            aberta: Some(a),
            ..
        }) = &self.masmorra
        {
            let r = 34.0 * (a / 0.8).min(1.0) * (1.0 + 0.06 * (t * 2.6).sin());
            v.push((meio.0, meio.1, r));
        }
        // Quem brilha (golem, fogo-fátuo, água-viva) clareia em volta.
        for m in &self.mobs {
            if let Some(r) = m.luz() {
                let pulse = 1.0 + 0.08 * (t * 2.1 + m.x * 0.1).sin();
                v.push((m.x, m.y - 10.0, r * pulse));
            }
        }
        v
    }

    /// Exe de teste: se o mapa mudou no disco, lê de novo, e o gato fica
    /// onde estava (ou no chão livre mais perto). Devolve se recarregou.
    pub fn reload_if_changed(&mut self) -> bool {
        #[cfg(feature = "mapas-ao-vivo")]
        {
            if !self.watch.as_ref().map_or(false, |w| w.changed()) {
                return false;
            }
            let Some((data, w)) = ao_vivo::load(self.room.data.name) else {
                return false;
            };
            self.watch = Some(w);
            let layout = self.room.layout();
            self.room = Room::with_layout(data, &layout);
            self.settle_cat();
            return true;
        }
        #[allow(unreachable_code)]
        false
    }

    /// Arruma o quarto do jeito dado (editor ou arquivo salvo). O gato e a
    /// bolinha saem de dentro dos móveis.
    pub fn set_layout(&mut self, layout: &Layout) {
        self.room.set_layout(layout);
        self.settle_cat();
        if let Some(b) = self.ball.as_mut() {
            if !b.carried {
                let (x, y) = self.room.free_for_ball(b.x, b.y);
                b.x = x;
                b.y = y;
            }
        }
    }

    /// Depois de mudar o quarto: o gato para e, se ficou dentro de um
    /// móvel, vai para o chão livre mais perto.
    fn settle_cat(&mut self) {
        {
            let c = &mut self.cat;
            c.path.clear();
            c.vx = 0.0;
            c.vy = 0.0;
            if !c.to_bed && !self.room.swim_open_at(c.x.round() as i32, c.y.round() as i32) {
                if let Some(cell) = self.room.nearest_free(c.x, c.y) {
                    let (x, y) = Room::center(cell);
                    c.x = x;
                    c.y = y;
                }
            }
            if c.to_bed {
                if let Some((x, y)) = self.room.bed_spot() {
                    c.x = x;
                    c.y = y;
                } else {
                    // Tiraram a caminha de baixo dele.
                    c.to_bed = false;
                    if let Some(cell) = self.room.nearest_free(c.x, c.y) {
                        let (x, y) = Room::center(cell);
                        c.x = x;
                        c.y = y;
                    }
                }
            }
        }
    }

    pub fn step(&mut self, dt: f64, inp: &Input) {
        let antes = self.escuta();
        self.step_sem_som(dt, inp);
        self.soa_mudancas(antes, inp);
    }

    fn step_sem_som(&mut self, mut dt: f64, inp: &Input) {
        let mut inp = *inp;
        let (recarga, cor, combate) = {
            let c = &self.cat;
            let total = c.classe.recarga_f();
            let mut r = if total > 0.0 { 1.0 - c.f_cool / total } else { 1.0 };
            if c.classe == Classe::Curandeiro {
                r = r.max(c.bencao);
            }
            let luta = c.atk > 0.0
                || c.shot > 0.0
                || c.guarding
                || c.aiming.is_some()
                || c.charge.is_some();
            let (cx, cy) = (c.x, c.y);
            let ameaca = self.mobs.iter().any(|m| {
                m.alive()
                    && matches!(
                        m.state,
                        crate::monstros::State::Chase
                            | crate::monstros::State::Windup
                            | crate::monstros::State::Dash
                            | crate::monstros::State::Recover
                    )
                    && (m.x - cx).hypot(m.y - cy) < 160.0
            });
            (r, c.classe.cor_rgb(), self.manual && (luta || ameaca))
        };
        self.hud.tick(dt, recarga, cor, combate);
        if !self.manual {
            let c = &mut self.cat;
            c.roll = 0.0;
            c.atk = 0.0;
            c.guarding = false;
            c.aiming = None;
        }
        if self.manual && inp.action && self.talk() {
            inp.action = false;
        }
        // Lugares altos: correndo (Shift, ou RT) na direção de algo alto,
        // o gato sobe; botão direito (ou B) desce.
        let cancel = inp.guard && !self.prev_cancel;
        self.prev_cancel = inp.guard;
        if self.manual {
            if self.cat.perch.is_some() {
                if cancel {
                    self.climb_down();
                }
                inp.action = false;
                inp.guard = false;
                inp.attack = false;
                inp.roll = false;
            } else if self.run_climb(&inp) {
                inp.action = false;
                inp.roll = false;
                inp.attack = false;
            }
        }
        self.climb_hint = self.manual
            && self.cat.perch.is_none()
            && self.cat.roll <= 0.0
            && self.room.high_near(self.cat.x, self.cat.y).is_some();
        // Congelado pelo acerto: só a tela treme e as faíscas voam.
        if self.hitstop > 0.0 {
            let d = dt.min(self.hitstop);
            self.hitstop -= d;
            self.step_fx(d);
            dt -= d;
        }
        while dt > 1e-6 {
            let d = dt.min(0.05);
            if self.hitstop > 0.0 {
                // Acertou no meio deste passo: o resto vira a pausa.
                let k = d.min(self.hitstop);
                self.hitstop -= k;
                self.step_fx(k);
                dt -= k;
                continue;
            }
            self.step_fx(d);
            if self.manual && self.cat.perch.is_some() {
                self.step_perch(&inp, d);
            } else if self.manual {
                let (x0, y0) = (self.cat.x, self.cat.y);
                self.cat.step_player(&self.room, &inp, d);
                self.aplica_mal(x0, y0, d);
                inp.action = false;
                inp.roll = false;
                inp.attack = false;
            } else {
                self.mood(d);
                self.ball_mind(d);
                self.cat.step(&self.room, d);
            }
            if let Some(a) = self.cat.shots.first() {
                self.sons.push(if a.magia {
                    crate::efeitos::Efeito::Magia
                } else {
                    crate::efeitos::Efeito::Flecha
                });
            }
            self.arrows.append(&mut self.cat.shots);
            self.do_pedidos();
            self.step_arrows(d);
            self.solta_centelhas();
            self.step_efeitos(d);
            self.solta_centelhas();
            self.step_ball(d);
            self.step_mobs(d);
            self.solta_centelhas();
            self.step_pedras(d);
            self.solta_centelhas();
            self.step_centelhas(d);
            self.step_masmorra(d);
            self.step_cenario(d);
            self.cat.na_moita = self.escondido();
            let visto = (!self.cat.na_moita).then_some((self.cat.x, self.cat.y));
            self.povo.step(&self.room, visto, d);
            self.check_doors();
            self.settle_look(&inp, d);
            self.follow_cam(d, false);
            self.hit_cool = (self.hit_cool - d).max(0.0);
            self.door_cool = (self.door_cool - d).max(0.0);
            self.fade = (self.fade - d).max(0.0);
            if let Some((_, t)) = self.notice.as_mut() {
                *t -= d;
                if *t <= 0.0 {
                    self.notice = None;
                }
            }
            dt -= d;
        }
    }

    /// Moitas, flores e capim: o relógio do vento anda, e quem passa
    /// encostando (o gato ou um monstro andando) sacode a peça.
    fn step_cenario(&mut self, dt: f64) {
        self.room.t += dt;
        let t = self.room.t;
        let c = &self.cat;
        let mut quem: Vec<(f64, f64, f64)> = Vec::with_capacity(1 + self.mobs.len());
        let rolando = c.roll > 0.0;
        if c.vx.hypot(c.vy) > 12.0 || rolando {
            quem.push((c.x, c.y, c.vx));
        }
        for m in &self.mobs {
            if m.hp > 0.0 && m.vx.hypot(m.vy) > 8.0 {
                quem.push((m.x, m.y, m.vx));
            }
        }
        if quem.is_empty() {
            return;
        }
        for o in self.room.objs.iter_mut() {
            let Some(mx) = o.mexe.as_mut() else { continue };
            for &(x, y, vx) in &quem {
                let (x0, x1) = (o.x as f64 - 2.0, (o.x + o.w) as f64 + 2.0);
                let (y0, y1) = (o.y as f64 + o.h as f64 * 0.45, (o.y + o.h) as f64 + 5.0);
                if x >= x0 && x <= x1 && y >= y0 && y <= y1 {
                    let lado = if vx.abs() > 4.0 {
                        vx.signum()
                    } else {
                        (x - (o.x as f64 + o.w as f64 / 2.0)).signum() * -1.0
                    };
                    mx.empurra(t, lado as i8);
                }
            }
        }
    }

    /// Põe a bolinha no quarto (ou larga onde o dono clicou): cai do alto e
    /// quica, e o gato fica com vontade de brincar.
    pub fn drop_ball(&mut self, x: f64, y: f64) {
        let (x, y) = self
            .room
            .nearest_free(x, y)
            .map(Room::center)
            .unwrap_or((self.room.data.w as f64 / 2.0, self.room.data.h as f64 / 2.0));
        let (x, y) = self.room.free_for_ball(x, y);
        self.ball = Some(RoomBall {
            x,
            y,
            z: 30.0,
            vx: rnd_range(-20.0, 20.0),
            vy: rnd_range(-10.0, 10.0),
            vz: 0.0,
            carried: false,
        });
        self.needs.play = (self.needs.play + 0.45).min(1.0);
    }

    /// O dono clicou no gato (sem arrastar): carinho. Ele acorda se
    /// estiver dormindo, senta, olha para o mouse e mostra um coração; a
    /// carência passa.
    pub fn pet(&mut self) {
        let c = &mut self.cat;
        crate::mind::Needs::ease(&mut self.needs.attention, 0.6);
        crate::mind::Needs::bump(&mut self.needs.groom, 0.15);
        self.heart = 1.6;
        self.chase = false;
        if !c.walking() {
            if c.act == Act::Sleep {
                c.set_act(Act::Sit);
            } else if c.act != Act::Sit {
                c.set_act(Act::Sit);
            }
            c.left = rnd_range(3.0, 6.0);
        }
        if let Some((mx, _)) = self.mouse {
            if (mx - c.x).abs() > 2.0 {
                c.face = (mx - c.x).signum() as i32;
            }
        }
    }

    /// As barrinhas sobem com o tempo; o gato olha para o mouse, às vezes
    /// dá bote no ponteiro que passa rápido perto dele, e quando acaba o que
    /// estava fazendo escolhe a próxima coisa pelo humor.
    fn mood(&mut self, dt: f64) {
        let c = &self.cat;
        let sleeping = c.act == Act::Sleep;
        self.needs
            .grow(dt, self.energy, sleeping, false, self.quiet);
        self.heart = (self.heart - dt).max(0.0);
        self.pounce_cool = (self.pounce_cool - dt).max(0.0);
        self.awake_for = if sleeping {
            (self.awake_for - dt * 4.0).max(0.0)
        } else {
            self.awake_for + dt
        };
        // Velocidade do mouse (pixels do mapa por segundo).
        self.mouse_speed = match (self.mouse, self.mouse_prev) {
            (Some(a), Some(b)) => (a.0 - b.0).hypot(a.1 - b.1) / dt.max(1e-3),
            _ => 0.0,
        } * 0.3
            + self.mouse_speed * 0.7;
        self.mouse_prev = self.mouse;
        let c = &mut self.cat;
        // Parado e acordado: olha para o mouse.
        if let Some((mx, my)) = self.mouse {
            if !c.walking() && !sleeping && c.trans.is_empty() && (mx - c.x).abs() > 6.0 {
                c.face = (mx - c.x).signum() as i32;
            }
            // Ponteiro passando rápido perto: bote (com vontade de brincar).
            let near = (mx - c.x).hypot(my - c.y);
            if !self.chase
                && !sleeping
                && self.pounce_cool <= 0.0
                && near < 45.0
                && self.mouse_speed > 80.0
                && self.needs.play > 0.3
                && c.trans.is_empty()
            {
                self.pounce_cool = rnd_range(1.2, 2.5);
                if let Some(cell) = self.room.nearest_free(mx, my) {
                    if c.go(&self.room, cell, Act::Idle) {
                        c.hurry = true;
                        c.to_bed = false;
                        c.start_moving(false);
                        crate::mind::Needs::ease(&mut self.needs.play, 0.05);
                    }
                }
            }
        }
        // Acabou o que fazia: o humor decide o próximo (antes do cérebro
        // simples do gato).
        if !c.walking() && !self.chase && c.trans.is_empty() && c.left - dt <= 0.0 {
            if c.to_bed {
                c.leave_bed(&self.room);
            }
            self.decide_mood();
        }
    }

    /// Escolhe a próxima coisa pelo humor: dormir (com sono), ir ficar perto
    /// do dono (carente), explorar (curioso), se limpar, descansar perto dos
    /// móveis, ou só passear.
    fn decide_mood(&mut self) {
        #[derive(Clone, Copy, PartialEq)]
        enum Do {
            Sleep,
            Owner,
            Explore,
            Groom,
            Rest,
        }
        let n = self.needs;
        let sleepy = (self.awake_for / 240.0).min(1.0);
        let owner = self.mouse.is_some();
        let pick = crate::mind::weighted(&[
            (
                Do::Sleep,
                (0.08 + 0.6 * sleepy * sleepy + if self.quiet { 0.25 } else { 0.0 })
                    * if owner { 1.0 - 0.7 * n.attention } else { 1.0 },
            ),
            (Do::Owner, if owner { 0.1 + 0.7 * n.attention } else { 0.0 }),
            (Do::Explore, 0.1 + 0.5 * n.curiosity),
            (Do::Groom, 0.05 + 0.5 * n.groom),
            (Do::Rest, 0.2),
        ]);
        let room = &self.room;
        let c = &mut self.cat;
        c.to_bed = false;
        c.hurry = false;
        let planned = match pick {
            Some(Do::Sleep) => room
                .bed_spot()
                .and_then(|(bx, by)| room.nearest_free(bx, by))
                .map_or(false, |cell| {
                    let ok = c.go(room, cell, Act::Sleep);
                    c.to_bed = ok;
                    ok
                }),
            Some(Do::Owner) => {
                // Vai sentar perto do mouse (sem ficar em cima dele).
                let (mx, my) = self.mouse.unwrap();
                let side = if c.x < mx { -14.0 } else { 14.0 };
                let ok = room
                    .nearest_free(mx + side, my + 6.0)
                    .map_or(false, |cell| c.go(room, cell, Act::Sit));
                if ok {
                    crate::mind::Needs::ease(&mut self.needs.attention, 0.35);
                }
                ok
            }
            Some(Do::Explore) => {
                // Um lugar longe de onde está.
                let mut best = None;
                for _ in 0..8 {
                    if let Some(cell) = room.random_free() {
                        let (x, y) = Room::center(cell);
                        let d = (x - c.x).hypot(y - c.y);
                        if best.map_or(true, |(bd, _)| d > bd) {
                            best = Some((d, cell));
                        }
                    }
                }
                let then = if chance(0.5) { Act::Sit } else { Act::Idle };
                let ok = best.map_or(false, |(_, cell)| c.go(room, cell, then));
                c.hurry = ok && n.play > 0.5 && chance(0.4);
                if ok {
                    crate::mind::Needs::ease(&mut self.needs.curiosity, 0.3);
                }
                ok
            }
            Some(Do::Groom) => {
                c.set_act(Act::Groom);
                c.left = rnd_range(4.0, 8.0);
                crate::mind::Needs::ease(&mut self.needs.groom, 0.5);
                return;
            }
            Some(Do::Rest) => {
                let spots = room.spots_near_furniture();
                let then = if chance(0.5) { Act::Loaf } else { Act::Lie };
                !spots.is_empty()
                    && c.go(
                        room,
                        spots[(rnd() * spots.len() as f64) as usize % spots.len()],
                        then,
                    )
            }
            None => room
                .random_free()
                .map_or(false, |cell| c.go(room, cell, Act::Idle)),
        };
        if planned {
            c.start_moving(false);
        } else {
            c.set_act(if chance(0.5) { Act::Sit } else { Act::Loaf });
        }
        c.left = rnd_range(3.0, 7.0);
    }

    /// Tira a bolinha do quarto.
    /// A bolinha chegou de fora (jogada do PC para dentro da casinha) no
    /// ponto (x, y) do mapa, com velocidade em pixels do mapa por segundo.
    pub fn throw_ball_in(&mut self, x: f64, y: f64, vx: f64, vy: f64) {
        let (w, hh) = (self.room.data.w as f64, self.room.data.h as f64);
        let (x, y) = self
            .room
            .free_for_ball(x.clamp(2.0, w - 2.0), (y + 4.0).clamp(2.0, hh - 1.0));
        let lim = 260.0;
        self.ball = Some(RoomBall {
            x,
            y,
            z: 14.0,
            vx: vx.clamp(-lim, lim),
            vy: (vy * 0.6).clamp(-lim, lim),
            vz: 40.0,
            carried: false,
        });
        self.chase = false;
        crate::mind::Needs::bump(&mut self.needs.play, 0.3);
    }

    /// O ponto (x, y) do mapa está em cima da bolinha (para pegar com o
    /// mouse)? Na boca do gato não vale.
    pub fn ball_at(&self, x: f64, y: f64) -> bool {
        self.ball.as_ref().map_or(false, |b| {
            !b.carried && (x - b.x).hypot(y - (b.y - b.z - 2.5)) < 6.0
        })
    }

    pub fn take_ball(&mut self) {
        self.ball = None;
        self.chase = false;
    }

    /// Onde fica a boca do gato no mapa (para carregar a bolinha).
    fn mouth_point(&self) -> (f64, f64) {
        let c = &self.cat;
        let (mx, mz) = c.mouth();
        (c.x + mx * 0.9, c.y - mz * 0.45)
    }

    /// Física da bolinha e os toques do gato controlado nela (encostar
    /// empurra, a espada rebate, a flecha empurra).
    fn step_ball(&mut self, dt: f64) {
        let mouth = self.mouth_point();
        let Some(b) = self.ball.as_mut() else { return };
        if b.carried {
            b.x = mouth.0;
            b.y = self.cat.y + 1.0;
            b.z = self.cat.y - mouth.1;
            return;
        }
        b.step(&self.room, dt);
        if self.manual {
            let c = &self.cat;
            if c.sword_live() {
                let (bx, by) = (b.x, b.y - b.z - 3.0);
                if c.sword_hits((bx - 3.0, by - 3.0, bx + 3.0, by + 3.0))
                    .is_some()
                    && b.speed() < 150.0
                {
                    b.vx = c.atk_dir.0 * 210.0;
                    b.vy = c.atk_dir.1 * 210.0;
                    b.vz = 60.0;
                }
            } else if (b.x - c.x).abs() < 7.0 && (b.y - c.y).abs() < 4.0 && c.speed() > 10.0 {
                let n = c.speed().max(1.0);
                b.vx = c.vx / n * (c.speed() * 1.3 + 25.0);
                b.vy = c.vy / n * (c.speed() * 1.3 + 25.0);
                b.vz = 25.0;
            }
            for a in self.arrows.iter_mut().filter(|a| a.stuck <= 0.0) {
                if (a.x - b.x).abs() < 4.0 && (a.y - b.y).abs() < 4.0 {
                    b.vx += a.vx * 0.5;
                    b.vy += a.vy * 0.5;
                    a.life = 0.0;
                }
            }
        }
    }

    /// O gato sozinho com a bolinha no quarto: a vontade de brincar sobe com
    /// o tempo (e quando a bolinha passa rolando perto); com vontade, corre
    /// atrás, dá tapas e pulinhos; cansando, às vezes leva a bolinha na
    /// boca até a caminha e dorme com ela.
    fn ball_mind(&mut self, dt: f64) {
        let mouth = self.mouth_point();
        let Some(b) = self.ball.as_mut() else {
            self.chase = false;
            return;
        };
        let c = &mut self.cat;
        let awake = c.act != Act::Sleep;
        if awake {
            self.needs.play = (self.needs.play + dt * 0.012).min(1.0);
        }
        if b.carried {
            // Chegou na caminha (ou onde ia): larga a bolinha do lado.
            if !c.walking() && c.trans.is_empty() {
                b.carried = false;
                let (x, y) = self
                    .room
                    .free_for_ball(mouth.0 + c.face as f64 * 4.0, c.y + 2.0);
                b.x = x;
                b.y = y;
                b.z = 4.0;
            }
            return;
        }
        let (dx, dy) = (b.x - c.x, b.y - c.y);
        let near = dx.hypot(dy);
        let moving = b.speed() > 15.0;
        // Bolinha rolando perto acorda (às vezes) e dá vontade.
        if moving && near < 70.0 && !self.chase {
            self.needs.play = (self.needs.play + dt * 0.3).min(1.0);
            if !awake && chance(dt * 1.5) {
                c.left = 0.0;
                c.set_act(Act::Sit);
            }
        }
        if !self.chase {
            let want = self.needs.play > 0.55 || (moving && self.needs.play > 0.25);
            if want && awake && !c.walking() && c.trans.is_empty() {
                self.chase = true;
                self.replan = 0.0;
            }
            return;
        }
        if self.needs.play < 0.12 {
            // Cansou: às vezes leva a bolinha para a caminha.
            self.chase = false;
            if near < 10.0 && chance(0.45) {
                if let Some((bx, by)) = self.room.bed_spot() {
                    if let Some(cell) = self.room.nearest_free(bx, by) {
                        if c.go(&self.room, cell, Act::Sleep) {
                            c.to_bed = true;
                            c.hurry = false;
                            c.start_moving(false);
                            b.carried = true;
                        }
                    }
                }
            }
            if !b.carried {
                c.path.clear();
                c.set_act(if chance(0.5) { Act::Loaf } else { Act::Groom });
                c.left = rnd_range(4.0, 9.0);
            }
            return;
        }
        if near < 8.0 && c.trans.is_empty() {
            // Tapa: a bolinha sai para a frente, para um lado ou para o outro.
            c.path.clear();
            c.vx = 0.0;
            c.vy = 0.0;
            if dx.abs() > 1.0 {
                c.face = dx.signum() as i32;
            }
            c.act = Act::Idle;
            c.trans
                .extend_from_slice(&[("r_walk2", 0.06), ("r_walk3", 0.07), ("r_walk8", 0.08)]);
            let a = (dy).atan2(dx) + rnd_range(-0.9, 0.9);
            let v = rnd_range(60.0, 150.0) * (0.6 + 0.4 * self.needs.play);
            b.vx = a.cos() * v;
            b.vy = a.sin() * v * 0.8;
            b.vz = rnd_range(20.0, 70.0);
            self.needs.play -= rnd_range(0.04, 0.09);
            self.replan = rnd_range(0.25, 0.6);
            return;
        }
        self.replan -= dt;
        if self.replan <= 0.0 && c.trans.is_empty() {
            self.replan = 0.3;
            if let Some(cell) = self.room.nearest_free(b.x, b.y) {
                let was = c.act;
                if c.go(&self.room, cell, Act::Idle) {
                    c.hurry = moving || self.needs.play > 0.6;
                    c.to_bed = false;
                    if was != Act::Idle {
                        c.start_moving(false);
                    }
                    // A última parada é a própria bolinha (não o meio da célula).
                    if let Some(last) = c.path.last_mut() {
                        *last = (b.x - dx.signum() * 3.0, b.y);
                    }
                } else {
                    self.chase = false;
                }
            }
        }
    }

    /// Flechas voam reto e cravam na parede ou no móvel que acertam.
    fn step_arrows(&mut self, dt: f64) {
        let room = &self.room;
        self.arrows.retain_mut(|a| {
            if a.stuck > 0.0 {
                a.stuck -= dt;
                return a.stuck > 0.0;
            }
            a.life -= dt;
            let steps = ((a.vx.hypot(a.vy) * dt) / 2.0).ceil().max(1.0) as i32;
            for _ in 0..steps {
                let (nx, ny) = (
                    a.x + a.vx * dt / steps as f64,
                    a.y + a.vy * dt / steps as f64,
                );
                if room.blocks_point(nx, ny) {
                    if a.magia {
                        return false;
                    }
                    a.stuck = 1.2;
                    return true;
                }
                a.x = nx;
                a.y = ny;
            }
            a.life > 0.0
        });
    }

    /// Dano: tira uma vida, menos no meio da rolada ou com o escudo
    /// levantado. Devolve se machucou.
    pub fn hurt(&mut self) -> bool {
        self.hurt_by(2)
    }

    /// Dano de `halves` meias setas (a gosma tira meia, o ogro duas).
    pub fn hurt_by(&mut self, halves: u8) -> bool {
        self.hurt_from(halves, false)
    }

    /// Dano vindo de um monstro (`heavy`: forte, como o ogro). Cada classe
    /// tem o seu jeito de segurar: escudo, bolha, casca, gotas.
    pub fn hurt_from(&mut self, halves: u8, heavy: bool) -> bool {
        self.hurt_from_at(halves, heavy, None)
    }

    /// Como `hurt_from`, sabendo de onde veio o golpe (`from_x`): o escudo
    /// só segura o que vem da frente.
    pub fn hurt_from_at(&mut self, halves: u8, heavy: bool, from_x: Option<f64>) -> bool {
        if self.cat.invulnerable() || self.hit_cool > 0.0 {
            return false;
        }
        let costas = self.cat.guarding && from_x.is_some_and(|x| !self.cat.covers(x));
        let guard_was = self.cat.guarding;
        if costas {
            self.cat.guarding = false;
        }
        let r = self.hurt_inner(halves, heavy);
        self.cat.guarding = guard_was;
        r
    }

    fn hurt_inner(&mut self, halves: u8, heavy: bool) -> bool {
        let c = &mut self.cat;
        if c.guarding || (c.classe == Classe::Tanque && c.casca > 0) {
            self.sons.push(crate::efeitos::Efeito::Escudo);
        }
        let c = &mut self.cat;
        if c.guarding {
            if c.classe == Classe::Bruxo {
                // O casulo gasta uma gota por golpe segurado.
                c.gotas = c.gotas.saturating_sub(1);
                self.hit_cool = 0.4;
            }
            return false;
        }
        if c.classe == Classe::Tanque && c.casca > 0 {
            // A casca segura o golpe e volta depois de um tempo.
            c.casca -= 1;
            c.casca_t = 0.0;
            self.hit_cool = HIT_COOL;
            self.burst(self.cat.x, self.cat.y - 10.0, 0xe7c48e, 8);
            return false;
        }
        if c.classe == Classe::Bruxo && c.gotas >= classes::GOTAS_MAX {
            // Três gotas: o golpe que tiraria uma vida vira fumaça.
            c.gotas = 0;
            self.hit_cool = HIT_COOL;
            self.burst(self.cat.x, self.cat.y - 10.0, 0x9b59d0, 10);
            return false;
        }
        if c.classe == Classe::Tanque {
            c.casca_t = 0.0;
        }
        // O mago é frágil de perto: golpe forte tira o dobro.
        let halves = if c.classe == Classe::Mago && heavy {
            halves.saturating_mul(2)
        } else {
            halves
        };
        self.hud.hurt_by(halves);
        self.hit_cool = HIT_COOL;
        true
    }

    /// Troca a classe do gato (a pelagem do menu).
    pub fn set_classe(&mut self, c: Classe) {
        if self.cat.classe != c {
            self.cat.set_classe(c);
            self.fx.fantasmas.clear();
        }
    }

    /// O gato acertou o monstro `i` com `dano` pontos, vindo de (fx, fy).
    /// Aplica os passivos da classe: crítico pelas costas do assassino,
    /// golpe da sombra, bênção do curandeiro, gotas do bruxo.
    fn strike(&mut self, i: usize, dano: f64, fx: f64, fy: f64, push: f64, melee: bool) -> bool {
        let c = &mut self.cat;
        let m = &self.mobs[i];
        let mut dano = dano;
        if c.classe == Classe::Assassino {
            if c.shadow_strike {
                dano = classes::SOMBRA_GOLPE;
            } else {
                // Pelas costas: o monstro olha para o outro lado.
                let (dx, dy) = (c.x - m.x, c.y - m.y);
                let behind = m.look.0 * dx + m.look.1 * dy < 0.0;
                if behind || c.crit_next {
                    dano *= classes::CRITICO_COSTAS;
                }
            }
        }
        if !self.mobs[i].hit_for(fx, fy, push, dano) {
            return false;
        }
        let c = &mut self.cat;
        if c.classe == Classe::Assassino {
            if c.shadow_strike {
                // Saiu da sombra com tudo.
                c.shadow_strike = false;
                c.invis = 0.0;
                self.hitstop = self.hitstop.max(0.1);
                self.shake = self.shake.max(3.0);
            }
            c.crit_next = false;
        }
        if melee && c.classe == Classe::Curandeiro {
            c.bencao = (c.bencao + classes::BENCAO_POR_ACERTO).min(1.0);
        }
        if c.classe == Classe::Bruxo {
            c.gotas_dano += dano;
            while c.gotas_dano >= classes::GOTA_A_CADA {
                c.gotas_dano -= classes::GOTA_A_CADA;
                c.gotas = (c.gotas + 1).min(classes::GOTAS_MAX);
            }
        }
        true
    }

    /// A faísca do relâmpago pula do monstro `from` para outros perto.
    fn chain(&mut self, from: usize, dano: f64) {
        let mut at = from;
        let mut done = vec![from];
        for _ in 0..classes::PULOS {
            let (x, y) = (self.mobs[at].x, self.mobs[at].y);
            let next = (0..self.mobs.len())
                .filter(|j| !done.contains(j) && self.mobs[*j].alive())
                .map(|j| (j, (self.mobs[j].x - x).hypot(self.mobs[j].y - y)))
                .filter(|&(_, d)| d < classes::PULO_RAIO)
                .min_by(|a, b| a.1.total_cmp(&b.1));
            let Some((j, _)) = next else { break };
            let (tx, ty) = (self.mobs[j].x, self.mobs[j].y);
            self.fx.raios.push(((x, y - 8.0), (tx, ty - 8.0), 0.18));
            self.mobs[j].inv = 0.0;
            self.strike(j, dano, x, y, 60.0, false);
            done.push(j);
            at = j;
        }
    }

    /// Faíscas coloridas num ponto (efeito sem tremer a tela).
    fn burst(&mut self, x: f64, y: f64, color: u32, n: usize) {
        for _ in 0..n {
            let a = crate::rng::rnd() * std::f64::consts::TAU;
            let v = 40.0 + crate::rng::rnd() * 70.0;
            let life = 0.2 + crate::rng::rnd() * 0.2;
            self.sparks.push(Spark {
                x,
                y,
                vx: a.cos() * v,
                vy: a.sin() * v - 20.0,
                life,
                max: life,
                color,
            });
        }
    }

    /// Faz o que o gato pediu neste quadro (habilidades com efeito no mapa).
    fn do_pedidos(&mut self) {
        let pedidos = std::mem::take(&mut self.cat.pedidos);
        let (cx, cy) = (self.cat.x, self.cat.y);
        for p in pedidos {
            match p {
                Pedido::Estrelas(x, y) => self.fx.chuvas.push(Chuva {
                    x,
                    y,
                    r: classes::ESTRELAS_RAIO,
                    t: classes::ESTRELAS_TEMPO,
                    tick: 0.0,
                    every: classes::ESTRELAS_TEMPO / classes::ESTRELAS_N as f64,
                    dano: classes::ESTRELAS_DANO,
                    estrelas: true,
                }),
                Pedido::ChuvaFlechas(x, y) => self.fx.chuvas.push(Chuva {
                    x,
                    y,
                    r: classes::CHUVA_RAIO,
                    t: classes::CHUVA_TEMPO,
                    tick: 0.0,
                    every: 0.5,
                    dano: classes::CHUVA_DANO,
                    estrelas: false,
                }),
                Pedido::Armadilha(x, y) => self.fx.armadilhas.push((x, y, 20.0)),
                Pedido::Bencao => {
                    // Recupera uma vida inteira e empurra quem está perto.
                    self.hud.lives = (self.hud.lives + 1).min(MAX_LIVES);
                    self.fx
                        .ondas
                        .push((cx, cy - 6.0, classes::BENCAO_RAIO, 0.5, 0.5, 0xfff4b0));
                    for m in &mut self.mobs {
                        if (m.x - cx).hypot(m.y - cy) < classes::BENCAO_RAIO {
                            m.bounce(cx, cy);
                        }
                    }
                    self.heart = 1.6;
                }
                Pedido::Provocar => {
                    for m in &mut self.mobs {
                        if (m.x - cx).hypot(m.y - cy) < classes::PAO_ATRAI {
                            m.provocar();
                        }
                    }
                    self.fx
                        .ondas
                        .push((cx, cy - 6.0, classes::PAO_ATRAI, 0.6, 0.6, 0xe7c48e));
                }
                Pedido::OndaPao => {
                    self.fx.ondas.push((
                        cx,
                        cy - 4.0,
                        classes::PAO_ONDA_RAIO,
                        0.35,
                        0.35,
                        0xffe2a8,
                    ));
                    self.shake = self.shake.max(2.5);
                    for i in 0..self.mobs.len() {
                        let m = &self.mobs[i];
                        if m.alive() && (m.x - cx).hypot(m.y - cy) < classes::PAO_ONDA_RAIO {
                            self.mobs[i].inv = 0.0;
                            self.strike(i, classes::PAO_ONDA_DANO, cx, cy, 250.0, false);
                        }
                    }
                }
                Pedido::Fantasmas => {
                    self.fx.fantasmas.clear();
                    for k in 0..classes::FANTASMAS {
                        let a = k as f64 * std::f64::consts::TAU / classes::FANTASMAS as f64;
                        self.fx.fantasmas.push(Fantasma {
                            x: cx + a.cos() * 14.0,
                            y: cy + a.sin() * 8.0,
                            life: classes::FANTASMA_TEMPO,
                            tick: 0.0,
                            phase: a,
                        });
                    }
                }
                Pedido::Esquiva => {
                    // No último instante: um monstro dando o bote perto.
                    let close = self.mobs.iter().any(|m| {
                        m.alive()
                            && matches!(
                                m.state,
                                crate::monstros::State::Windup | crate::monstros::State::Dash
                            )
                            && (m.x - cx).hypot(m.y - cy) < 45.0
                    });
                    if close {
                        self.cat.crit_next = true;
                        self.burst(cx, cy - 8.0, 0xb9a6ff, 8);
                    }
                }
            }
        }
    }

    /// Chuvas, fantasmas, rastros e ondas andando no tempo.
    fn step_efeitos(&mut self, dt: f64) {
        // Chuvas: de tempo em tempo cai uma estrela (num ponto) ou uma leva
        // de flechas (na área toda).
        let mut chuvas = std::mem::take(&mut self.fx.chuvas);
        for ch in &mut chuvas {
            ch.t -= dt;
            ch.tick -= dt;
            while ch.tick <= 0.0 && ch.t > -1e-9 {
                ch.tick += ch.every;
                if ch.estrelas {
                    let a = crate::rng::rnd() * std::f64::consts::TAU;
                    let r = ch.r * crate::rng::rnd().sqrt();
                    let (x, y) = (ch.x + a.cos() * r, ch.y + a.sin() * r * 0.7);
                    self.fx.estrelas.push((x, y, 70.0));
                } else {
                    for i in 0..self.mobs.len() {
                        let m = &self.mobs[i];
                        if m.alive() && (m.x - ch.x).hypot((m.y - ch.y) / 0.7) < ch.r {
                            let (x, y) = (m.x, m.y - 2.0);
                            self.mobs[i].inv = 0.0;
                            self.strike(i, ch.dano, x, y, 20.0, false);
                        }
                    }
                }
            }
        }
        chuvas.retain(|c| c.t > 0.0);
        self.fx.chuvas = chuvas;
        // Estrelas caindo: no chão, acertam quem estiver perto.
        let mut landed = Vec::new();
        self.fx.estrelas.retain_mut(|e| {
            e.2 -= 220.0 * dt;
            if e.2 <= 0.0 {
                landed.push((e.0, e.1));
                return false;
            }
            true
        });
        for (x, y) in landed {
            self.burst(x, y - 2.0, 0xfff1a8, 6);
            for i in 0..self.mobs.len() {
                let m = &self.mobs[i];
                if m.alive() && (m.x - x).hypot(m.y - y) < 16.0 {
                    self.mobs[i].inv = 0.0;
                    self.strike(i, classes::ESTRELAS_DANO, x, y, 80.0, false);
                }
            }
        }
        // Fantasmas: voam até o monstro mais perto e mordem.
        let mut fant = std::mem::take(&mut self.fx.fantasmas);
        let (cx, cy) = (self.cat.x, self.cat.y);
        for f in &mut fant {
            f.life -= dt;
            f.tick -= dt;
            f.phase += dt * 3.0;
            let alvo = (0..self.mobs.len())
                .filter(|&i| self.mobs[i].alive())
                .map(|i| (i, (self.mobs[i].x - f.x).hypot(self.mobs[i].y - f.y)))
                .filter(|&(_, d)| d < 160.0)
                .min_by(|a, b| a.1.total_cmp(&b.1));
            let (tx, ty) = match alvo {
                Some((i, _)) => (self.mobs[i].x, self.mobs[i].y - 2.0),
                None => (cx + f.phase.cos() * 16.0, cy - 4.0 + f.phase.sin() * 6.0),
            };
            let (dx, dy) = (tx - f.x, ty - f.y);
            let d = dx.hypot(dy);
            if d > 1.0 {
                let v = classes::FANTASMA_VEL.min(d / dt.max(1e-6));
                f.x += dx / d * v * dt;
                f.y += dy / d * v * dt;
            }
            if let Some((i, d)) = alvo {
                if d < 10.0 && f.tick <= 0.0 {
                    f.tick = 0.5;
                    self.mobs[i].inv = 0.0;
                    let (fx, fy) = (f.x, f.y);
                    self.strike(i, classes::FANTASMA_DPS * 0.5, fx, fy, 30.0, false);
                }
            }
        }
        fant.retain(|f| f.life > 0.0);
        self.fx.fantasmas = fant;
        for r in &mut self.fx.rastro {
            r.2 -= dt;
        }
        self.fx.rastro.retain(|r| r.2 > 0.0);
        for r in &mut self.fx.raios {
            r.2 -= dt;
        }
        self.fx.raios.retain(|r| r.2 > 0.0);
        for o in &mut self.fx.ondas {
            o.3 -= dt;
        }
        self.fx.ondas.retain(|o| o.3 > 0.0);
        for a in &mut self.fx.armadilhas {
            a.2 -= dt;
        }
        self.fx.armadilhas.retain(|a| a.2 > 0.0);
    }

    /// Liga ou desliga o controle. Soltando, ele volta a viver sozinho.
    pub fn set_manual(&mut self, on: bool) {
        if !on {
            self.drop_now();
            self.look_off = (0.0, 0.0);
        }
        self.manual = on;
        self.cat.still = 0.0;
        self.cat.moving = false;
        if on {
            self.cat.path.clear();
            self.cat.hurry = false;
            if !resting(self.cat.act) {
                self.cat.set_act(Act::Sit);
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
        c.keep_class_of(&self.cat);
        c.left = if self.manual {
            f64::INFINITY
        } else {
            rnd_range(1.0, 2.5)
        };
        self.cat = c;
    }
}

// --- Gema (vida e recarga) -------------------------------------------------
//
// Uma gema facetada no canto de baixo à esquerda, sempre na tela, na cor da
// pelagem. Cada vida é um lado: hexágono, pentágono, losango, triângulo. Meia
// vida solta uma lasca que pisca. Quanto menos vida, mais cinza. A borda é a
// recarga da habilidade do F: vai acendendo em volta e, quando fecha, brilha
// nas cores da luz.

pub const MAX_LIVES: u8 = 4;
/// Raio da gema, em pixels da HUD (cada um vale HUD_PX pixels do mapa).
pub const GEMA_RAIO: f64 = 9.0;
/// Tamanho do pixel da HUD em pixels do mapa (o mesmo do gato) quando a
/// câmera tem HUD_BASE pixels de largura. Em mapas mostrados com outra
/// largura (o quarto), o pixel acompanha, para a gema ter o mesmo tamanho na
/// tela em todo lugar.
pub const HUD_PX: f64 = 2.0;
pub const HUD_BASE: f64 = 288.0;
/// Segundos depois do último golpe ou ameaça até a gema sumir.
pub const GEMA_SOME: f64 = 3.0;
/// Cores da luz (o brilho quando a habilidade fica pronta).
const LUZ: [u32; 4] = [0xff5a4e, 0xffd24a, 0x5fe08a, 0x5aa8ff];
const ESCURO: u32 = 0x1a1622;

#[derive(Clone, Copy, Debug)]
pub struct Lasca {
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
    pub t: f64,
    pub cor: u32,
}

#[derive(Clone, Debug)]
pub struct Hud {
    pub lives: u8,
    /// A próxima vida a cair já perdeu metade (dano de meia vida).
    pub cracked: bool,
    /// Relógio da HUD (segundos).
    pub t: f64,
    /// Tempo desde o último dano e a última cura.
    pub hurt_t: f64,
    pub heal_t: f64,
    /// Recarga do F, de 0 (acabou de usar) a 1 (pronta).
    pub recarga: f64,
    /// Tempo desde que a recarga encheu.
    pub ready_t: f64,
    /// Cor da pelagem.
    pub cor: u32,
    /// Estilhaços do lado que caiu (em pixels da HUD, relativos ao centro).
    pub lascas: Vec<Lasca>,
    /// Quanto a gema aparece (0 = escondida, 1 = inteira). Ela só aparece
    /// em combate: golpe, dano, cura, habilidade recarregando, monstro atrás.
    pub visivel: f64,
    /// Segundos desde o último sinal de combate.
    pub calmo: f64,
    last_halves: i32,
    seed: u32,
}

impl Default for Hud {
    fn default() -> Self {
        Hud {
            lives: MAX_LIVES,
            cracked: false,
            t: 0.0,
            hurt_t: 9.0,
            heal_t: 9.0,
            recarga: 1.0,
            ready_t: 9.0,
            cor: 0xe8893f,
            lascas: Vec::new(),
            visivel: 0.0,
            calmo: 99.0,
            last_halves: MAX_LIVES as i32 * 2,
            seed: 0x9e37_79b9,
        }
    }
}

impl Hud {
    pub fn hurt(&mut self) {
        self.hurt_by(2);
    }

    /// Perde `halves` meias vidas.
    pub fn hurt_by(&mut self, halves: u8) {
        let total = (self.lives as i32 * 2 - self.cracked as i32 - halves as i32).max(0);
        self.lives = ((total + 1) / 2) as u8;
        self.cracked = total % 2 == 1;
    }

    pub fn heal(&mut self) {
        if self.cracked {
            self.cracked = false;
        } else {
            self.lives = (self.lives + 1).min(MAX_LIVES);
        }
    }

    /// Ganha `halves` meias vidas (até encher).
    pub fn heal_halves(&mut self, halves: u8) {
        let total =
            (self.lives as i32 * 2 - self.cracked as i32 + halves as i32).min(MAX_LIVES as i32 * 2);
        self.lives = ((total + 1) / 2) as u8;
        self.cracked = total % 2 == 1;
    }

    /// Vida toda cheia.
    pub fn full(&self) -> bool {
        self.lives == MAX_LIVES && !self.cracked
    }

    /// Enche tudo.
    pub fn refill(&mut self) {
        self.lives = MAX_LIVES;
        self.cracked = false;
    }

    /// Meias vidas que restam.
    pub fn halves(&self) -> i32 {
        self.lives as i32 * 2 - self.cracked as i32
    }

    fn rnd(&mut self) -> f64 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed % 10_000) as f64 / 10_000.0
    }

    /// Anda o relógio: percebe dano e cura (estilhaços, clarão), a recarga
    /// (0 a 1) e a cor da pelagem.
    pub fn tick(&mut self, dt: f64, recarga: f64, cor: u32, combate: bool) {
        self.t += dt;
        self.calmo += dt;
        self.hurt_t += dt;
        self.heal_t += dt;
        self.ready_t += dt;
        let recarga = recarga.clamp(0.0, 1.0);
        if recarga >= 1.0 && self.recarga < 1.0 {
            self.ready_t = 0.0;
        }
        self.recarga = recarga;
        self.cor = cor;
        let h = self.halves();
        if h < self.last_halves {
            self.hurt_t = 0.0;
            if (h + 1) / 2 < (self.last_halves + 1) / 2 {
                let cor = cinzento(self.cor, self.lives.max(1));
                for _ in 0..8 {
                    let l = Lasca {
                        x: -4.0 + self.rnd() * 5.0,
                        y: -5.0 + self.rnd() * 4.0,
                        vx: -12.0 - self.rnd() * 20.0,
                        vy: -25.0 - self.rnd() * 20.0,
                        t: 0.0,
                        cor,
                    };
                    self.lascas.push(l);
                }
            }
        } else if h > self.last_halves {
            self.heal_t = 0.0;
        }
        self.last_halves = h;
        for l in &mut self.lascas {
            l.t += dt;
            l.vy += 120.0 * dt;
            l.x += l.vx * dt;
            l.y += l.vy * dt;
        }
        self.lascas.retain(|l| l.t < 0.9);
        if combate || self.recarga < 1.0 || self.hurt_t < 0.3 || self.heal_t < 0.4 {
            self.calmo = 0.0;
        }
        let alvo = if self.calmo < GEMA_SOME { 1.0 } else { 0.0 };
        let passo = dt / 0.3;
        self.visivel = if alvo > self.visivel {
            (self.visivel + passo).min(1.0)
        } else {
            (self.visivel - passo).max(0.0)
        };
    }

    /// A gema está se mexendo (precisa redesenhar todo quadro).
    pub fn animating(&self) -> bool {
        if self.visivel <= 0.0 {
            return !self.lascas.is_empty() || self.calmo < GEMA_SOME;
        }
        !self.lascas.is_empty()
            || self.visivel < 1.0
            || self.calmo < GEMA_SOME + 0.5
            || self.hurt_t < 0.3
            || self.heal_t < 0.4
            || self.ready_t < 0.7
            || self.cracked
            || self.lives == 1
            || (self.recarga >= 1.0 && self.t % 3.2 < 0.4)
    }

    /// Resumo do que está na tela (para só redesenhar quando muda).
    pub fn key(&self) -> u32 {
        let mut k = self.halves() as u32;
        k = k * 97 + (self.recarga * 64.0) as u32;
        k = k.wrapping_mul(31).wrapping_add(self.cor);
        k = k.wrapping_mul(17).wrapping_add((self.visivel * 16.0) as u32);
        if self.animating() {
            k = k.wrapping_mul(131).wrapping_add((self.t * 30.0) as u32);
        }
        k
    }
}

fn rgb(c: u32) -> [f64; 3] {
    [((c >> 16) & 255) as f64, ((c >> 8) & 255) as f64, (c & 255) as f64]
}

fn hex(c: [f64; 3]) -> u32 {
    let f = |v: f64| v.round().clamp(0.0, 255.0) as u32;
    (f(c[0]) << 16) | (f(c[1]) << 8) | f(c[2])
}

fn mix(a: u32, b: u32, k: f64) -> u32 {
    let (a, b) = (rgb(a), rgb(b));
    hex([
        a[0] + (b[0] - a[0]) * k,
        a[1] + (b[1] - a[1]) * k,
        a[2] + (b[2] - a[2]) * k,
    ])
}

/// A cor da gema com `lives` vidas: cheia = cor viva, 1 vida = cinza escuro.
pub fn cinzento(cor: u32, lives: u8) -> u32 {
    let m = [0.0, 0.0, 0.2, 0.5, 1.0][lives.min(4) as usize];
    let c = rgb(cor);
    let l = (c[0] * 0.3 + c[1] * 0.59 + c[2] * 0.11) * 0.7 + 18.0;
    hex([l + (c[0] - l) * m, l + (c[1] - l) * m, l + (c[2] - l) * m])
}

/// Pontas da gema com `n` lados (4 = losango), ponta para cima.
pub fn gema_pontas(n: usize, cx: f64, cy: f64, r: f64) -> Vec<(f64, f64)> {
    if n == 4 {
        return vec![(cx, cy - r), (cx + r * 0.78, cy), (cx, cy + r), (cx - r * 0.78, cy)];
    }
    (0..n)
        .map(|i| {
            let an = -std::f64::consts::FRAC_PI_2 + i as f64 / n as f64 * std::f64::consts::TAU;
            (cx + an.cos() * r, cy + an.sin() * r)
        })
        .collect()
}

fn dentro(x: f64, y: f64, p: &[(f64, f64)]) -> bool {
    let mut c = false;
    let mut j = p.len().wrapping_sub(1);
    for i in 0..p.len() {
        let (xi, yi) = p[i];
        let (xj, yj) = p[j];
        if (yi > y) != (yj > y) && x < (xj - xi) * (y - yi) / (yj - yi) + xi {
            c = !c;
        }
        j = i;
    }
    c
}

/// Pincel da HUD: cada pixel dela vale HUD_PX x HUD_PX pixels do mapa.
struct Pincel<'a> {
    out: &'a mut [u32],
    w: i32,
    h: i32,
    /// Pixels do mapa por pixel da HUD.
    s: f64,
    /// Transparência de tudo (a gema aparecendo ou sumindo).
    a: f64,
}

impl Pincel<'_> {
    fn px(&mut self, x: f64, y: f64, c: u32, a: f64) {
        if a <= 0.0 {
            return;
        }
        let a = (a * self.a).min(1.0);
        let (x, y) = (x.floor(), y.floor());
        let (x0, y0) = ((x * self.s).floor() as i32, (y * self.s).floor() as i32);
        let x1 = (((x + 1.0) * self.s).floor() as i32).max(x0 + 1);
        let y1 = (((y + 1.0) * self.s).floor() as i32).max(y0 + 1);
        for yy in y0..y1 {
            for xx in x0..x1 {
                if xx >= 0 && yy >= 0 && xx < self.w && yy < self.h {
                    let i = (yy * self.w + xx) as usize;
                    self.out[i] = blend(self.out[i], c, a);
                }
            }
        }
    }

    fn line(&mut self, x0: f64, y0: f64, x1: f64, y1: f64, c: u32, a: f64) {
        let (mut x0, mut y0) = (x0.floor() as i32, y0.floor() as i32);
        let (x1, y1) = (x1.floor() as i32, y1.floor() as i32);
        let (dx, dy) = ((x1 - x0).abs(), -(y1 - y0).abs());
        let (sx, sy) = (if x0 < x1 { 1 } else { -1 }, if y0 < y1 { 1 } else { -1 });
        let mut e = dx + dy;
        loop {
            self.px(x0 as f64, y0 as f64, c, a);
            if x0 == x1 && y0 == y1 {
                break;
            }
            let e2 = 2 * e;
            if e2 >= dy {
                e += dy;
                x0 += sx;
            }
            if e2 <= dx {
                e += dx;
                y0 += sy;
            }
        }
    }

    /// Pinta a gema: faces em leque a partir do centro, mesa clara no meio,
    /// luz vindo de cima à esquerda. `so` limita a área pintada.
    fn gema(&mut self, v: &[(f64, f64)], c0: (f64, f64), base: u32, a: f64, so: &[(f64, f64)]) {
        let n = v.len();
        let luz = -2.4f64;
        let mesa: Vec<(f64, f64)> = v
            .iter()
            .map(|&(x, y)| (c0.0 - 1.0 + (x - c0.0) * 0.42, c0.1 - 1.0 + (y - c0.1) * 0.42))
            .collect();
        let (mut x0, mut x1, mut y0, mut y1) = (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
        for &(x, y) in v {
            x0 = x0.min(x);
            x1 = x1.max(x);
            y0 = y0.min(y);
            y1 = y1.max(y);
        }
        for y in y0.floor() as i32..=y1.ceil() as i32 {
            for x in x0.floor() as i32..=x1.ceil() as i32 {
                let (fx, fy) = (x as f64 + 0.5, y as f64 + 0.5);
                if !dentro(fx, fy, so) {
                    continue;
                }
                let col = if dentro(fx, fy, &mesa) {
                    mix(base, 0xffffff, 0.28)
                } else {
                    let mut best = 0;
                    let mut bd = f64::MAX;
                    for i in 0..n {
                        let (p, q) = (v[i], v[(i + 1) % n]);
                        let d = (fx - (p.0 + q.0) / 2.0).hypot(fy - (p.1 + q.1) / 2.0);
                        if d < bd {
                            bd = d;
                            best = i;
                        }
                    }
                    let (p, q) = (v[best], v[(best + 1) % n]);
                    let th = ((p.1 + q.1) / 2.0 - c0.1).atan2((p.0 + q.0) / 2.0 - c0.0);
                    let k = (th - luz).cos();
                    if k > 0.0 {
                        mix(base, 0xffffff, 0.38 * k)
                    } else {
                        mix(base, ESCURO, 0.42 * -k)
                    }
                };
                self.px(x as f64, y as f64, col, a);
            }
        }
        let aresta = mix(base, 0xffffff, 0.18);
        for i in 0..n {
            self.line(mesa[i].0, mesa[i].1, v[i].0, v[i].1, aresta, 0.45 * a);
        }
        self.px(mesa[0].0 - 1.0, mesa[0].1 + 1.0, 0xffffff, 0.9 * a);
        self.px(mesa[0].0, mesa[0].1 + 1.0, 0xffffff, 0.5 * a);
    }
}

/// O que os golpes dos monstros deixaram no gato.
#[derive(Clone, Copy, Debug, Default)]
pub struct MalDoGato {
    /// Esporos: anda pela metade (segundos).
    pub lento: f64,
    /// Teia ou agarrão: não sai do lugar (segundos).
    pub preso: f64,
    /// Veneno: quantas meias setas ainda vai perder, e quando a próxima.
    pub veneno: u8,
    pub veneno_t: f64,
    /// Língua: puxado até (x, y) por um instante.
    pub puxa: Option<(f64, f64)>,
    pub puxa_t: f64,
}

/// Raio da luz em volta do gato num mapa escuro (pixels do mapa).
pub const CAT_LIGHT: f64 = 64.0;

/// Quanto de luz chega em (x, y): 1 perto de uma luz, 0 no escuro.
pub fn light_at(lights: &[(f64, f64, f64)], x: f64, y: f64) -> f64 {
    let mut best: f64 = 0.0;
    for &(lx, ly, r) in lights {
        let d = (x - lx).hypot((y - ly) * 1.15) / r;
        let l = if d < 0.5 {
            1.0
        } else {
            (1.0 - (d - 0.5) / 0.5).max(0.0)
        };
        best = best.max(l);
    }
    best
}

/// O dia e a noite pela hora do PC (só ao ar livre). A cena é multiplicada
/// pelo tom do céu; perto das luzes do mapa (`luz_<raio>`), das centelhas
/// e do próprio gato o tom clareia, em degraus pontilhados como na caverna.
pub fn render_noite(house: &House, hora: f64, out: &mut [u32]) {
    if !house.ao_ar_livre() {
        return;
    }
    let Some(tom) = crate::tempo::tom(hora) else {
        return;
    };
    const BAYER: [[f64; 4]; 4] = [
        [0.0, 8.0, 2.0, 10.0],
        [12.0, 4.0, 14.0, 6.0],
        [3.0, 11.0, 1.0, 9.0],
        [15.0, 7.0, 13.0, 5.0],
    ];
    const STEPS: f64 = 3.0;
    let escuro = crate::tempo::escuridao(hora);
    let (vx, vy, w, h) = house.view();
    let (vxf, vyf) = (vx as f64, vy as f64);
    // De noite o gato enxerga um pouquinho em volta (olho de gato). A
    // primeira luz de lights() é a do gato na caverna, grande demais aqui.
    let mut lights: Vec<(f64, f64, f64)> = house.lights().into_iter().skip(1).collect();
    lights.push((house.cat.x, house.cat.y - 6.0, NOITE_GATO));
    lights.retain(|&(x, y, r)| {
        x + r > vxf && x - r < vxf + w as f64 && y + r > vyf && y - r < vyf + h as f64
    });
    let mul = |c: u32, t: [f64; 3]| -> u32 {
        let ch = |s: u32, k: f64| (((c >> s) & 0xff) as f64 * k).round().min(255.0) as u32;
        (ch(16, t[0]) << 16) | (ch(8, t[1]) << 8) | ch(0, t[2])
    };
    for y in 0..h {
        for x in 0..w {
            let (mx, my) = (vx + x, vy + y);
            let i = (y * w + x) as usize;
            let mut t = tom;
            if escuro > 0.0 {
                let l = light_at(&lights, mx as f64, my as f64);
                if l > 0.0 {
                    let b = (BAYER[(my & 3) as usize][(mx & 3) as usize] + 0.5) / 16.0;
                    let q = ((l * STEPS + b - 0.5).round() / STEPS).clamp(0.0, 1.0) * escuro * 0.8;
                    t = [
                        t[0] + (1.0 - t[0]) * q,
                        t[1] + (1.0 - t[1]) * q,
                        t[2] + (1.0 - t[2]) * q,
                    ];
                }
            }
            out[i] = mul(out[i], t);
        }
    }
}

/// Peças do mapa que escondem o gato quando ele entra nelas: os arbustos e o
/// mato (da floresta e os de cada bioma, tools/cenario/moitas_bioma.py). As
/// moitas baixas (moita_c, moita_brejo) e as samambaias não cobrem o gato.
pub fn esconde(nome: &str) -> bool {
    const PREFIXOS: [&str; 2] = ["arbusto", "mato"];
    const MOITAS: [&str; 8] = [
        "moita_outono",
        "moita_restinga",
        "moita_capim_duna",
        "moita_junco",
        "moita_brejo_alta",
        "moita_seca",
        "moita_capim_seco",
        "moita_brejo_alta_v",
    ];
    PREFIXOS.iter().any(|m| nome.starts_with(m))
        || MOITAS.iter().any(|m| nome == *m || nome.strip_suffix("_v") == Some(m))
}

/// O raio que o gato enxerga em volta de si à noite.
pub const NOITE_GATO: f64 = 34.0;

/// O escuro da caverna, em degraus pontilhados (pixel art, nada de
/// degradê liso): bem perto da luz se vê tudo, longe quase nada.
pub fn render_dark(house: &House, out: &mut [u32]) {
    if !house.dark() {
        return;
    }
    const BAYER: [[f64; 4]; 4] = [
        [0.0, 8.0, 2.0, 10.0],
        [12.0, 4.0, 14.0, 6.0],
        [3.0, 11.0, 1.0, 9.0],
        [15.0, 7.0, 13.0, 5.0],
    ];
    const STEPS: f64 = 4.0;
    let (vx, vy, w, h) = house.view();
    let (vxf, vyf) = (vx as f64, vy as f64);
    let lights: Vec<_> = house
        .lights()
        .into_iter()
        .filter(|&(x, y, r)| {
            x + r > vxf && x - r < vxf + w as f64 && y + r > vyf && y - r < vyf + h as f64
        })
        .collect();
    for y in 0..h {
        for x in 0..w {
            let (mx, my) = (vx + x, vy + y);
            let l = light_at(&lights, mx as f64, my as f64);
            if l >= 1.0 {
                continue;
            }
            let b = (BAYER[(my & 3) as usize][(mx & 3) as usize] + 0.5) / 16.0;
            let q = ((l * STEPS + b - 0.5).round() / STEPS).clamp(0.0, 1.0);
            let a = (1.0 - q) * 0.94;
            let i = (y * w + x) as usize;
            out[i] = blend(out[i], 0x06050b, a);
        }
    }
}

fn blend(dst: u32, src: u32, a: f64) -> u32 {
    let ch = |s: u32| {
        let d = (dst >> s) & 0xff;
        let c = (src >> s) & 0xff;
        ((d as f64 + (c as f64 - d as f64) * a).round() as u32).min(255) << s
    };
    ch(16) | ch(8) | ch(0)
}

/// Desenha a gema por cima da cena (a imagem tem w x h pixels do mapa).
pub fn render_hud(hud: &Hud, w: i32, h: i32, out: &mut [u32]) {
    if out.len() < (w.max(0) * h.max(0)) as usize {
        return;
    }
    if hud.visivel <= 0.0 && hud.lascas.is_empty() {
        return;
    }
    let s = (HUD_PX * w as f64 / HUD_BASE).max(1.0);
    let mut p = Pincel {
        out,
        w,
        h,
        s,
        a: 1.0,
    };
    let r0 = GEMA_RAIO;
    let hh = h as f64 / s;
    let c0 = (r0 + 4.0, hh - 4.0 - r0);
    let t = hud.t;
    for l in &hud.lascas {
        p.px(c0.0 + l.x, c0.1 + l.y, l.cor, 1.0 - l.t / 0.9);
    }
    p.a = hud.visivel;
    if hud.lives == 0 || hud.visivel <= 0.0 {
        return;
    }
    let n = hud.lives as usize + 2;
    let r = if hud.hurt_t < 0.2 { r0 + 1.0 } else { r0 };
    let sh = if hud.lives == 1 { ((t * 24.0).sin() * 0.6).round() } else { 0.0 };
    let cx = c0.0 + sh;
    let v = gema_pontas(n, cx, c0.1, r);
    let base = cinzento(hud.cor, hud.lives);
    let main: Vec<(f64, f64)> = if hud.cracked && n > 3 {
        v.iter().enumerate().filter(|(i, _)| *i != n - 1).map(|(_, p)| *p).collect()
    } else {
        v.clone()
    };
    p.gema(&v, (cx, c0.1), base, 1.0, &main);
    if hud.cracked {
        // O pedaço que vai cair: solto, piscando, com a rachadura.
        let fl = if (t * 9.0).sin() > 0.0 { 0.9 } else { 0.45 };
        let sv: Vec<(f64, f64)> = v.iter().map(|&(x, y)| (x - 1.0, y - 1.0)).collect();
        let tri = [sv[n - 2], sv[n - 1], sv[0]];
        p.gema(&sv, (cx - 1.0, c0.1 - 1.0), mix(base, ESCURO, 0.2), fl, &tri);
        p.line(v[n - 2].0, v[n - 2].1, v[0].0, v[0].1, mix(base, ESCURO, 0.5), 0.9);
    }
    // A borda é a recarga da habilidade.
    let prog = hud.recarga;
    let edges: Vec<((f64, f64), (f64, f64), f64)> = (0..n)
        .map(|i| {
            let (a, b) = (v[i], v[(i + 1) % n]);
            (a, b, (b.0 - a.0).hypot(b.1 - a.1))
        })
        .collect();
    let tot: f64 = edges.iter().map(|e| e.2).sum();
    let apagada = mix(base, ESCURO, 0.35);
    for &(a, b, _) in &edges {
        p.line(a.0, a.1, b.0, b.1, apagada, 0.9);
    }
    let acesa = if prog >= 1.0 { 0xffffff } else { mix(base, 0xffffff, 0.75) };
    let mut left = prog * tot;
    for &(a, b, l) in &edges {
        if left <= 0.0 {
            break;
        }
        let f = (left / l).min(1.0);
        p.line(a.0, a.1, a.0 + (b.0 - a.0) * f, a.1 + (b.1 - a.1) * f, acesa, 1.0);
        left -= l;
    }
    if prog < 1.0 {
        // A ponta que está desenhando a borda.
        let mut l2 = prog * tot;
        for &(a, b, l) in &edges {
            if l2 <= l {
                p.px(a.0 + (b.0 - a.0) * l2 / l, a.1 + (b.1 - a.1) * l2 / l, 0xffffff, 1.0);
                break;
            }
            l2 -= l;
        }
    }
    let dr = hud.ready_t;
    if prog >= 1.0 && dr < 0.6 {
        // Ficou pronta: a borda brilha nas cores da luz e uma faixa de luz
        // atravessa a gema.
        let fade = 1.0 - dr / 0.6;
        for (i, &(a, b, _)) in edges.iter().enumerate() {
            p.line(a.0, a.1, b.0, b.1, LUZ[(i + (dr * 20.0) as usize) & 3], fade);
        }
        let sx = c0.0 - r + dr / 0.6 * 2.0 * r * 1.4;
        let ri = r as i32;
        for y in -ri..=ri {
            let x = (sx + y as f64 * 0.5).round();
            let yy = c0.1 + y as f64;
            if dentro(x + 0.5, yy + 0.5, &main) {
                p.px(x, yy, 0xffffff, 0.8);
            }
        }
    }
    let tw = t % 3.2;
    if prog >= 1.0 && tw < 0.35 {
        // Estrelinha na ponta de cima, de vez em quando.
        let k = 1.0 - (tw - 0.17).abs() / 0.17;
        let (sx, sy) = (v[0].0, v[0].1 - 1.0);
        p.px(sx, sy, 0xffffff, 1.0);
        if k > 0.4 {
            p.px(sx - 1.0, sy, 0xffffff, 0.7);
            p.px(sx + 1.0, sy, 0xffffff, 0.7);
            p.px(sx, sy - 1.0, 0xffffff, 0.7);
            p.px(sx, sy + 1.0, 0xffffff, 0.5);
        }
    }
    if hud.heal_t < 0.35 {
        // Cura: o lado volta com um clarão.
        let a = 0.55 * (1.0 - hud.heal_t / 0.35);
        let ri = r as i32;
        for y in -ri..=ri {
            for x in -ri..=ri {
                let (fx, fy) = (c0.0 + x as f64, c0.1 + y as f64);
                if dentro(fx + 0.5, fy + 0.5, &v) {
                    p.px(fx, fy, 0xffffff, a);
                }
            }
        }
    }
}

// --- Armas -----------------------------------------------------------------

/// Cor de cada letra de arma nos quadros de combate.
fn weapon_color(c: u8) -> Option<u32> {
    Some(match c {
        b's' | b'p' => 0xdfe6ee,
        b'h' => 0x7a4b25,
        b'g' => 0xe0b040,
        b'e' => 0xffffff,
        b'o' => 0x9aa3b5,
        b'i' => 0x4f7bd1,
        b'b' => 0x6b3d1c,
        b't' => 0xf0f0f0,
        b'a' => 0xcaa472,
        _ => return None,
    })
}

/// Pixels das armas do quadro, no mesmo lugar dos pixels do gato
/// (relativos aos pés, virados para onde ele olha).
pub fn weapon_pixels(frame: &str, face: i32, scale: i32) -> Vec<(i32, i32, u32)> {
    let Some((_, rows)) = crate::frames::FRAMES.iter().find(|f| f.0 == frame) else {
        return Vec::new();
    };
    let Some(bottom) = rows.iter().rposition(|r| r.contains('#')) else {
        return Vec::new();
    };
    let w = rows.iter().map(|r| r.len()).max().unwrap_or(0) as i32;
    let cx = w / 2;
    let s = scale.max(1);
    let mut out = Vec::new();
    for (y, r) in rows.iter().enumerate() {
        for (x, c) in r.bytes().enumerate() {
            let Some(col) = weapon_color(c) else { continue };
            let dx = if face < 0 {
                cx - x as i32
            } else {
                x as i32 - cx
            };
            let dy = y as i32 - bottom as i32;
            for yy in 0..s {
                for xx in 0..s {
                    let px = if face < 0 {
                        dx * s - xx + (s - 1)
                    } else {
                        dx * s + xx
                    };
                    out.push((px, dy * s + yy - (s - 1), col));
                }
            }
        }
    }
    out
}

/// Flechas e a mira, por cima da cena.
pub fn render_fx(house: &House, out: &mut [u32]) {
    render_ball(house, out);
    let (vx, vy, w, h) = house.view();
    let mut put = |x: i32, y: i32, c: u32, a: f64| {
        let (x, y) = (x - vx, y - vy);
        if x >= 0 && y >= 0 && x < w && y < h {
            let i = (y * w + x) as usize;
            out[i] = blend(out[i], c, a);
        }
    };
    // Flecha: haste de 8 px com 2 de espessura, ponta clara. Faísca de
    // magia: bolinha azul com brilho e um rastro curto.
    for a in house.arrows.iter().filter(|a| a.magia) {
        let n = a.vx.hypot(a.vy).max(1e-9);
        let (ux, uy) = (a.vx / n, a.vy / n);
        let (x, y) = (a.x, a.y - a.z);
        for k in 0..5 {
            let t = k as f64 * 2.0;
            let al = 0.6 - k as f64 * 0.11;
            put(
                (x - ux * t).floor() as i32,
                (y - uy * t).floor() as i32,
                0x9fd0ff,
                al,
            );
        }
        for (ox, oy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
            put(x.floor() as i32 + ox, y.floor() as i32 + oy, 0x6fa8ff, 1.0);
        }
        put(x.floor() as i32, y.floor() as i32, 0xffffff, 1.0);
    }
    render_efeitos(house, &mut put);
    // Pedrinhas do Seixo: sombra no chão e a pedra (4x4, sombra embaixo).
    for p in &house.pedras {
        let (x, y) = (p.x.floor() as i32, p.y.floor() as i32);
        for ox in -2..2 {
            put(x + ox, y, 0x1c2a1e, 0.3);
        }
        let top = (p.y - p.z).floor() as i32 - 2;
        for oy in 0..4 {
            for ox in -2..2 {
                let c = if oy >= 2 { p.cor.1 } else { p.cor.0 };
                put(x + ox, top + oy, c, 1.0);
            }
        }
        if p.do_gato {
            put(x - 2, top, 0xffffff, 0.8);
        }
    }
    for a in house.arrows.iter().filter(|a| !a.magia) {
        let n = a.vx.hypot(a.vy).max(1e-9);
        let (ux, uy) = (a.vx / n, a.vy / n);
        let fade = if a.stuck > 0.0 {
            (a.stuck / 0.4).min(1.0)
        } else {
            1.0
        };
        for i in 0..10 {
            let t = i as f64 - 8.0;
            let (x, y) = (a.x + ux * t, a.y - a.z + uy * t);
            let c = if i >= 8 {
                0xdfe6ee
            } else if i < 2 {
                0xffffff
            } else {
                0xcaa472
            };
            for (ox, oy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                put(x.floor() as i32 + ox, y.floor() as i32 + oy, c, fade);
            }
        }
    }
    // Coraçãozinho do carinho, subindo e sumindo em cima da cabeça.
    if house.heart > 0.0 {
        let c = &house.cat;
        let t = 1.6 - house.heart;
        let (hx, hy) = (
            (c.x - 5.0).round() as i32,
            (c.y - 26.0 - t * 6.0).round() as i32,
        );
        let a = house.heart.min(0.6) / 0.6;
        for (y, r) in [".#.#.", "#####", "#####", ".###.", "..#.."]
            .iter()
            .enumerate()
        {
            for (x, ch) in r.bytes().enumerate() {
                if ch == b'#' {
                    for (ox, oy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                        put(hx + x as i32 * 2 + ox, hy + y as i32 * 2 + oy, 0xff5c7a, a);
                    }
                }
            }
        }
    }
    // Dá para subir aqui: uma setinha para cima em cima da cabeça.
    if house.climb_hint && house.heart <= 0.0 {
        let c = &house.cat;
        let bob = ((house.fx_clock * 4.0).sin() * 1.5).round() as i32;
        let (hx, hy) = (
            (c.x - 5.0).round() as i32,
            (c.y - 30.0).round() as i32 + bob,
        );
        for (y, r) in ["..#..", ".###.", "##.##"].iter().enumerate() {
            for (x, ch) in r.bytes().enumerate() {
                if ch == b'#' {
                    for (ox, oy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                        put(
                            hx + x as i32 * 2 + ox,
                            hy + y as i32 * 2 + oy,
                            0xffffff,
                            0.8,
                        );
                    }
                }
            }
        }
    }
    // Mira: pontinhos saindo da boca do gato.
    let c = &house.cat;
    if let Some((dx, dy)) = c.aiming {
        let (mx, mz) = c.mouth();
        let (x0, y0) = (c.x + mx, c.y - mz);
        for k in 1..=6 {
            let t = 10.0 + k as f64 * 9.0;
            let (x, y) = (x0 + dx * t, y0 + dy * t);
            let a = 0.75 - k as f64 * 0.08;
            for (ox, oy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                put(x.floor() as i32 + ox, y.floor() as i32 + oy, 0xffffff, a);
            }
        }
    }
    // Faíscas dos acertos (2x2, as mais novas mais fortes).
    for s in &house.sparks {
        let a = (s.life / s.max).clamp(0.0, 1.0);
        let al = if a > 0.5 { 1.0 } else { 0.6 };
        let (x, y) = (s.x.floor() as i32, s.y.floor() as i32);
        put(x, y, s.color, al);
        if a > 0.35 {
            put(x + 1, y, s.color, al);
            put(x, y + 1, s.color, al);
            put(x + 1, y + 1, s.color, al);
        }
    }
    // Tela tremendo depois de um golpe forte.
    let (sx, sy) = house.shake_offset();
    if sx != 0 || sy != 0 {
        shift(out, w, h, sx, sy);
    }
    render_noite(house, crate::tempo::hora(), out);
    render_dark(house, out);
    render_centelhas(house, out);
    // Ao trocar de mapa a tela vem do escuro.
    if house.fade > 0.0 {
        let a = (house.fade / 0.45).min(1.0) * 0.9;
        for p in out.iter_mut() {
            *p = blend(*p, 0x0b0d12, a);
        }
    }
}

/// As centelhas de luz: um prisminha (losango) boiando para cima e para
/// baixo, com as cores do arco-íris passando devagar, miolo branco, um halo
/// fraco, a sombra no chão e, de vez em quando, uma estrelinha de brilho.
/// Desenhadas por cima do escuro (elas são luz).
pub fn render_centelhas(house: &House, out: &mut [u32]) {
    if house.centelhas.is_empty() {
        return;
    }
    let (vx, vy, w, h) = house.view();
    let (sx, sy) = house.shake_offset();
    let mut put = |x: i32, y: i32, c: u32, a: f64| {
        let (x, y) = (x - vx + sx, y - vy + sy);
        if x >= 0 && y >= 0 && x < w && y < h {
            let i = (y * w + x) as usize;
            out[i] = blend(out[i], c, a);
        }
    };
    // Cores do prisma, uma depois da outra.
    const PRISMA: [u32; 6] = [0xff8a8a, 0xffc070, 0xfff08a, 0x9cf0a0, 0x8ac8ff, 0xc49cff];
    for c in &house.centelhas {
        let big = c.meias >= 2;
        let bob = (c.t * 3.2).sin() * 2.5;
        let (x, gy) = (c.x.round() as i32, c.y.round() as i32);
        let y = (c.y - c.z - bob).round() as i32;
        // Sombra no chão (menor quando ela sobe).
        let sw = if big { 4 } else { 3 };
        for ox in -sw..=sw {
            put(x + ox, gy, 0x000000, 0.28);
        }
        // Halo.
        let hr = if big { 9 } else { 7 };
        for oy in -hr..=hr {
            for ox in -hr..=hr {
                let d = ((ox * ox + oy * oy) as f64).sqrt();
                if d <= hr as f64 && d > 1.5 {
                    put(
                        x + ox,
                        y + oy,
                        0xfff6d8,
                        0.34 * (1.0 - d / hr as f64) + 0.03,
                    );
                }
            }
        }
        // O prisminha: losango de raio 2 (ou 3), cor que passa.
        let r: i32 = if big { 4 } else { 3 };
        let k = ((c.t * 1.5) as usize) % PRISMA.len();
        for oy in -r..=r {
            let half = r - oy.abs();
            for ox in -half..=half {
                let col = PRISMA[(k + (ox + r) as usize / 2) % PRISMA.len()];
                put(x + ox, y + oy, col, 1.0);
            }
        }
        put(x, y, 0xffffff, 1.0);
        put(x - 1, y - 1, 0xffffff, 0.8);
        put(x + 1, y, 0xffffff, 0.7);
        put(x, y + 1, 0xffffff, 0.7);
        // Estrelinha de brilho piscando.
        let tw = (c.t * 2.3).fract();
        if tw < 0.18 {
            let a = 1.0 - tw / 0.18;
            let l = if big { 5 } else { 4 };
            for d in 1..=l {
                let al = a * (1.0 - d as f64 / (l + 1) as f64);
                put(x + r + d, y, 0xffffff, al);
                put(x - r - d, y, 0xffffff, al);
                put(x, y - r - d, 0xffffff, al);
                put(x, y + r + d, 0xffffff, al);
            }
        }
    }
}

/// Os efeitos das habilidades e as marcas da classe em cima do gato.
fn render_efeitos(house: &House, put: &mut impl FnMut(i32, i32, u32, f64)) {
    let fx = &house.fx;
    let t = house.fx_clock;
    let mut px2 = |x: f64, y: f64, c: u32, a: f64| {
        let (x, y) = (x.floor() as i32, y.floor() as i32);
        for (ox, oy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
            put(x + ox, y + oy, c, a);
        }
    };
    // Elipse no chão (área de uma chuva, uma onda).
    fn ring(
        x: f64,
        y: f64,
        r: f64,
        c: u32,
        a: f64,
        step: f64,
        f: &mut impl FnMut(f64, f64, u32, f64),
    ) {
        let n = ((r * std::f64::consts::TAU) / step).ceil().max(8.0) as i32;
        for k in 0..n {
            let ang = k as f64 / n as f64 * std::f64::consts::TAU;
            f(x + ang.cos() * r, y + ang.sin() * r * 0.7, c, a);
        }
    }
    for a in &fx.armadilhas {
        // Arapuca: quadradinho marrom com dentes claros.
        let (x, y) = (a.0 - 3.0, a.1 - 2.0);
        for i in 0..4 {
            px2(
                x + i as f64 * 2.0,
                y,
                if i % 2 == 0 { 0x6b3d1c } else { 0xdfe6ee },
                0.9,
            );
        }
    }
    for ch in &fx.chuvas {
        let c = if ch.estrelas { 0xfff1a8 } else { 0xcaa472 };
        ring(ch.x, ch.y, ch.r, c, 0.45, 5.0, &mut px2);
        if !ch.estrelas {
            // Flechas caindo na área.
            for k in 0..6 {
                let ph = (t * 3.0 + k as f64 * 0.37) % 1.0;
                let ang = k as f64 * 2.4 + (t * 0.7).floor();
                let r = ch.r * ((k as f64 * 0.61) % 1.0).sqrt();
                let (x, y) = (ch.x + ang.cos() * r, ch.y + ang.sin() * r * 0.7);
                let z = (1.0 - ph) * 50.0;
                for s in 0..4 {
                    px2(
                        x,
                        y - z - s as f64 * 2.0,
                        if s == 0 { 0xdfe6ee } else { 0xcaa472 },
                        0.9,
                    );
                }
            }
        }
    }
    for e in &fx.estrelas {
        // Estrela caindo: cruz amarela com rastro.
        let (x, y) = (e.0, e.1 - e.2);
        for s in 1..5 {
            px2(
                x - s as f64 * 1.5,
                y - s as f64 * 3.0,
                0xfff1a8,
                0.5 - s as f64 * 0.1,
            );
        }
        for (ox, oy) in [(0.0, 0.0), (-2.0, 0.0), (2.0, 0.0), (0.0, -2.0), (0.0, 2.0)] {
            px2(x + ox, y + oy, 0xffe066, 1.0);
        }
        px2(e.0, e.1, 0x000000, 0.25);
    }
    for r in &fx.rastro {
        let a = (r.2 / 2.0).clamp(0.0, 1.0);
        let jitter = ((r.0 * 7.0 + t * 40.0).sin() * 2.0).round();
        px2(r.0, r.1 - 6.0 + jitter, 0xffe066, 0.7 * a);
    }
    for r in &fx.raios {
        // Raio em zigue-zague entre dois pontos.
        let ((x0, y0), (x1, y1), _) = *r;
        let n = 8;
        for k in 0..=n {
            let f = k as f64 / n as f64;
            let off = if k % 2 == 0 { -2.0 } else { 2.0 };
            let (dx, dy) = (x1 - x0, y1 - y0);
            let d = dx.hypot(dy).max(1e-6);
            let (nx, ny) = (-dy / d, dx / d);
            let off = if k == 0 || k == n { 0.0 } else { off };
            px2(
                x0 + dx * f + nx * off,
                y0 + dy * f + ny * off,
                0xfff07a,
                1.0,
            );
        }
    }
    for o in &fx.ondas {
        let (x, y, rmax, life, dur, c) = *o;
        let p = 1.0 - life / dur;
        ring(
            x,
            y,
            rmax * (0.2 + 0.8 * p),
            c,
            0.8 * (1.0 - p),
            3.0,
            &mut px2,
        );
    }
    for f in &fx.fantasmas {
        // Gatinho fantasma: cabecinha com orelhas, branca e meio sumida.
        let bob = (f.phase * 2.0).sin() * 1.5;
        let (x, y) = (f.x - 4.0, f.y - 14.0 + bob);
        let a = if f.life < 1.0 { 0.35 * f.life } else { 0.55 };
        for (r, row) in ["#..#", "####", "#.##", "####", "#.#."].iter().enumerate() {
            for (c, ch) in row.bytes().enumerate() {
                if ch == b'#' {
                    px2(x + c as f64 * 2.0, y + r as f64 * 2.0, 0xe9dcff, a);
                }
            }
        }
    }
    // Em cima do gato: defesa ativa, a carga do arco e os contadores (a
    // recarga do F fica na borda da gema).
    let c = &house.cat;
    if !house.manual {
        return;
    }
    let (cx, cy) = (c.x, c.y);
    if c.guarding {
        let (col, r) = match c.classe {
            Classe::Mago => (0x6fa8ff, 14.0),
            Classe::Curandeiro => (0xfff4b0, 15.0),
            Classe::Relampago => (0xffe066, 13.0),
            Classe::Bruxo => (0x9b59d0, 13.0),
            _ => (0, 0.0),
        };
        if r > 0.0 {
            let n = 28;
            for k in 0..n {
                let ang = k as f64 / n as f64 * std::f64::consts::TAU + t * 1.5;
                let flick = c.classe != Classe::Relampago || (k + (t * 20.0) as i32) % 3 != 0;
                if flick {
                    px2(cx + ang.cos() * r, cy - 10.0 + ang.sin() * r, col, 0.65);
                }
            }
        }
    }
    if let Some(ch) = c.charge {
        // Arco carregando: a barrinha enche; cheia, pisca.
        let f = (ch / classes::CARGA_TEMPO).min(1.0);
        let full = f >= 1.0 && (t * 10.0) as i32 % 2 == 0;
        for k in 0..8 {
            let on = (k as f64) < f * 8.0;
            put(
                (cx - 8.0) as i32 + k * 2,
                (cy - 34.0) as i32,
                if full {
                    0xffffff
                } else if on {
                    0xffd34d
                } else {
                    0x333333
                },
                0.85,
            );
        }
    }
    let y = (cy - 31.0) as i32;
    // Contadores: casca do creme e gotas do roxo.
    let pips: Vec<u32> = match c.classe {
        Classe::Tanque => (0..classes::CASCA_MAX)
            .map(|k| if k < c.casca { 0xe7c48e } else { 0x4a4030 })
            .collect(),
        Classe::Bruxo => (0..classes::GOTAS_MAX)
            .map(|k| if k < c.gotas { 0xb57cf0 } else { 0x3b2150 })
            .collect(),
        _ => Vec::new(),
    };
    for (k, col) in pips.iter().enumerate() {
        let x = (cx - pips.len() as f64 * 2.0) as i32 + k as i32 * 4;
        for (ox, oy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
            put(x + ox, y - 4 + oy, *col, 0.9);
        }
    }
}

/// Desloca a imagem (w x h) em (sx, sy), repetindo a beirada.
fn shift(out: &mut [u32], w: i32, h: i32, sx: i32, sy: i32) {
    if w <= 0 || h <= 0 || out.len() < (w * h) as usize {
        return;
    }
    let src = out[..(w * h) as usize].to_vec();
    for y in 0..h {
        let yy = (y - sy).clamp(0, h - 1);
        for x in 0..w {
            let xx = (x - sx).clamp(0, w - 1);
            out[(y * w + x) as usize] = src[(yy * w + xx) as usize];
        }
    }
}

/// Boca do gato no quadro: logo na frente do focinho, duas linhas abaixo
/// das orelhas (relativa aos pés, em pixels do mapa).
pub fn mouth_of(frame: &str, face: i32, scale: i32) -> Option<(i32, i32)> {
    let (_, rows) = crate::frames::FRAMES.iter().find(|f| f.0 == frame)?;
    let bottom = rows.iter().rposition(|r| r.contains('#'))? as i32;
    let cx = rows.iter().map(|r| r.len()).max()? as i32 / 2;
    let b = |r: usize, c: usize| rows.get(r).and_then(|x| x.as_bytes().get(c)).copied();
    for r in 0..rows.len().saturating_sub(1) {
        for c in 0..rows[r].len() {
            let ears = b(r, c) == Some(b'#')
                && b(r, c + 1) == Some(b'.')
                && b(r, c + 2) == Some(b'.')
                && b(r, c + 3) == Some(b'#');
            let head = (0..4).all(|k| b(r + 1, c + k) == Some(b'#'));
            if ears && head {
                let s = scale.max(1);
                let dx = (c as i32 + 4 - cx) * face * s;
                let dy = (r as i32 + 2 - bottom) * s;
                return Some((dx, dy));
            }
        }
    }
    None
}

/// Ângulo da espada (radianos, y para cima) na parte `p` do golpe.
fn sword_angle(theta: f64, face: f64, p: f64) -> f64 {
    // De lado o golpe vem de cima da cabeça; reto para cima ou para baixo, o
    // corte é simétrico em volta da direção.
    let v = ((theta.sin().abs() - 0.38) / (VERTICAL - 0.38)).clamp(0.0, 1.0);
    let start = theta + face * (1.9 - 0.85 * v);
    let end = theta - face * (1.25 - 0.3 * v);
    if p < SWING_FROM {
        // Prepara: ergue um pouco mais para trás.
        start + face * 0.3 * (p / SWING_FROM)
    } else if p < SWING_TO {
        let t = (p - SWING_FROM) / (SWING_TO - SWING_FROM);
        let e = 1.0 - (1.0 - t).powi(3);
        start + face * 0.3 + (end - start - face * 0.3) * e
    } else {
        // Volta devagar para a direção do golpe.
        let t = (p - SWING_TO) / (1.0 - SWING_TO);
        end + (theta - end) * (0.4 + 0.6 * v) * t
    }
}

/// A espada e o rastro do golpe, em qualquer ângulo: (dx, dy, cor, opacidade)
/// relativos aos pés do gato. Usa a mesma conta do acerto (`Cat::sword`), e
/// o rastro cobre tudo o que a lâmina já varreu: o que brilha é o que pega.
pub fn sword_pixels(cat: &Cat, _frame: &str, scale: i32) -> Vec<(i32, i32, u32, f64)> {
    let Some(sw) = cat.sword() else {
        return Vec::new();
    };
    let k = scale.max(1) as f64 / HOUSE_SCALE as f64;
    let (ox, oy) = (sw.ox * k, sw.oy * k);
    let blade = sw.blade * k;
    let p = sw.p;
    let arma = cat.arma();
    let heavy = cat.combo == 2 && arma.combo;
    let mut out = Vec::new();
    let dot = |r: f64, a: f64, c: u32, al: f64, out: &mut Vec<(i32, i32, u32, f64)>| {
        let (x, y) = (ox + r * a.cos(), oy - r * a.sin());
        out.push((x.floor() as i32, y.floor() as i32, c, al));
    };
    // Rastro: um crescente do começo da varrida até a lâmina, mais forte
    // perto dela; some logo depois do corte.
    const TRAIL_END: f64 = 0.82;
    if (SWING_FROM..TRAIL_END).contains(&p) {
        let a1 = sw.angle;
        let a0 = sw.from;
        let n = (((a1 - a0).abs() * blade * 1.5) as i32).max(1);
        let fade = if p > SWING_TO {
            1.0 - (p - SWING_TO) / (TRAIL_END - SWING_TO)
        } else {
            1.0
        };
        let inner = if heavy { 0.4 } else { 0.5 };
        let tint = if heavy { 0xfff0b0 } else { arma.rastro };
        for i in 0..=n {
            let t = i as f64 / n as f64;
            let a = a0 + (a1 - a0) * t;
            let al = (0.12 + 0.7 * t * t) * fade;
            let mut r = blade * inner;
            while r <= blade + 2.0 {
                dot(
                    r,
                    a,
                    tint,
                    pixel_alpha(al * ((r / blade - inner + 0.05) * 2.4).clamp(0.0, 1.0)),
                    &mut out,
                );
                r += 0.7;
            }
        }
    }
    // A espada: cabo, guarda dourada atravessada e lâmina (2 px de grossura).
    let a = sw.angle;
    // Perpendicular à lâmina (na tela, y para baixo).
    let (nx, ny) = (a.sin(), a.cos());
    let mut r = -1.5;
    // A ponta da maça é uma cabeça grossa; a das outras, a última parte.
    let tip = if cat.classe == Classe::Tanque {
        3.5
    } else {
        1.2
    };
    while r <= blade {
        let at_tip = r > blade - tip;
        let c = if r < 0.8 {
            arma.cabo
        } else if at_tip {
            arma.ponta
        } else {
            arma.corpo
        };
        let thick = if at_tip && cat.classe == Classe::Tanque {
            3.2
        } else {
            arma.grossura
        };
        let mut w = -if thick > 1.5 { thick / 2.0 } else { 0.0 };
        let top = if thick > 1.5 { thick / 2.0 } else { thick };
        while w <= top + 1e-9 {
            let (x, y) = (ox + r * a.cos() + nx * w, oy - r * a.sin() + ny * w);
            out.push((x.floor() as i32, y.floor() as i32, c, 1.0));
            w += 0.9;
        }
        r += 0.5;
    }
    if let Some(gc) = arma.guarda {
        let s = scale.max(1) as f64;
        let mut g = -s * 1.5;
        while g <= s * 1.5 {
            let (x, y) = (ox + 1.2 * a.cos() + nx * g, oy - 1.2 * a.sin() + ny * g);
            out.push((x.floor() as i32, y.floor() as i32, gc, 1.0));
            g += 0.5;
        }
    }
    out
}

/// Opacidade em poucos degraus, para o rastro ficar com cara de pixel art.
fn pixel_alpha(a: f64) -> f64 {
    if a > 0.45 {
        0.9
    } else if a > 0.18 {
        0.5
    } else {
        0.0
    }
}

/// A bolinha do quarto: sombra no chão e a bolinha (vermelha, com brilho).
pub fn render_ball(house: &House, out: &mut [u32]) {
    let (vx, vy, w, h) = house.view();
    let mut put = |x: i32, y: i32, c: u32, a: f64| {
        let (x, y) = (x - vx, y - vy);
        if x >= 0 && y >= 0 && x < w && y < h {
            let i = (y * w + x) as usize;
            out[i] = blend(out[i], c, a);
        }
    };
    if let Some(b) = &house.ball {
        let (bx, by) = (b.x.round() as i32, b.y.round() as i32);
        if !b.carried {
            for dx in -2..=2 {
                put(bx + dx, by + 1, 0x000000, 0.25);
            }
        }
        let top = (b.y - b.z).round() as i32;
        const BALL: [&str; 6] = [".rrrr.", "rwrrrr", "rrrrrr", "rrrrrr", "drrrrd", ".dddd."];
        for (y, r) in BALL.iter().enumerate() {
            for (x, ch) in r.bytes().enumerate() {
                let c = match ch {
                    b'r' => 0xe0405a,
                    b'w' => 0xffd7dd,
                    b'd' => 0xa82840,
                    _ => continue,
                };
                put(bx - 3 + x as i32, top - 5 + y as i32, c, 1.0);
            }
        }
    }
}

// --- Sons ----------------------------------------------------------------

/// O que a casinha olha antes de um passo para saber o que soou nele.
pub struct Escuta {
    lugar: &'static str,
    meias: i32,
    swing: u32,
    rolando: bool,
    dash: bool,
    nadando: bool,
    no_alto: bool,
    act: Act,
    centelhas: usize,
    pedras: usize,
    rebatidas: usize,
    nivel: Option<u32>,
    aberta: bool,
    bola_z: f64,
    coracao: bool,
    mobs: Vec<(crate::monstros::Kind, (f64, f64), crate::monstros::State, f64, f64)>,
}

/// Que tema toca em cada mapa.
pub fn tema_do_mapa(nome: &str) -> crate::musica::Tema {
    use crate::musica::Tema;
    match nome {
        "jardim" | "floresta" | "fundos" => Tema::Floresta,
        "rivera" => Tema::Rivera,
        "praia" => Tema::Praia,
        "pantano" => Tema::Pantano,
        "deserto" => Tema::Deserto,
        n if n.starts_with("caverna") => Tema::Masmorra,
        _ => Tema::Casa,
    }
}

impl House {
    /// A música do lugar onde o gato está.
    pub fn tema(&self) -> crate::musica::Tema {
        tema_do_mapa(self.place())
    }

    fn meias(&self) -> i32 {
        self.hud.lives as i32 * 2 - self.hud.cracked as i32
    }

    pub fn escuta(&self) -> Escuta {
        Escuta {
            lugar: self.place(),
            meias: self.meias(),
            swing: self.cat.swing,
            rolando: self.cat.roll > 0.0,
            dash: self.cat.dash > 0.0,
            nadando: self.cat.swim,
            no_alto: self.cat.perch.is_some(),
            act: self.cat.act,
            centelhas: self.centelhas.len(),
            pedras: self.pedras.len(),
            rebatidas: self.pedras.iter().filter(|p| p.do_gato).count(),
            nivel: self.nivel_masmorra(),
            aberta: self.masmorra.as_ref().map_or(false, |m| m.aberta.is_some()),
            bola_z: self.ball.as_ref().map_or(0.0, |b| b.z),
            coracao: self.heart > 0.0,
            mobs: self.mobs.iter().map(|m| (m.kind, m.home, m.state, m.hp, m.clink)).collect(),
        }
    }

    /// Compara com o antes do passo e enfileira os sons do que mudou.
    fn soa_mudancas(&mut self, a: Escuta, inp: &Input) {
        use crate::efeitos::Efeito as E;
        use crate::monstros::State;
        let desmaiou = self.sons.contains(&E::Desmaio);
        let mut s = Vec::new();
        let lugar = self.place();
        if lugar != a.lugar && !desmaiou {
            let desceu = matches!((a.nivel, self.nivel_masmorra()), (Some(x), Some(y)) if y > x);
            s.push(if desceu { E::DescerEscada } else { E::Porta });
        }
        if a.nivel.is_none() && self.nivel_masmorra().is_some() {
            self.som_recorde = false;
        }
        if let (Some(x), Some(y)) = (a.nivel, self.nivel_masmorra()) {
            // Passou do recorde antigo nesta descida: toca uma vez só.
            if y > x && y == self.recorde_masmorra && y > 1 && !self.som_recorde {
                let antigo = y - 1;
                if antigo >= 2 {
                    s.push(E::Recorde);
                }
                self.som_recorde = true;
            }
        }
        let aberta = self.masmorra.as_ref().map_or(false, |m| m.aberta.is_some());
        if aberta && !a.aberta && lugar == a.lugar {
            s.push(E::EscadaAbre);
        }
        let m = self.meias();
        let antes = self.som_meias.unwrap_or(a.meias);
        if !desmaiou && lugar == a.lugar {
            if m < antes {
                s.push(E::Dano);
            } else if m > antes {
                s.push(E::Cura);
            }
        }
        self.som_meias = Some(m);
        let c = &self.cat;
        if c.swing != a.swing {
            s.push(match c.combo {
                0 => E::Golpe1,
                1 => E::Golpe2,
                _ => E::Golpe3,
            });
        }
        if c.roll > 0.0 && !a.rolando {
            s.push(E::Rolada);
        }
        if c.dash > 0.0 && !a.dash {
            s.push(E::Dash);
        }
        if c.swim && !a.nadando && lugar == a.lugar {
            s.push(E::Splash);
        }
        if c.perch.is_some() != a.no_alto {
            s.push(if a.no_alto { E::DescerAlto } else { E::Pulo });
        }
        if self.manual && inp.action && c.act != a.act && c.act == Act::Sit {
            s.push(E::Miado);
        }
        if self.heart > 0.0 && !a.coracao {
            s.push(E::Ronron);
        }
        // Passinhos: dois por ciclo do andar e da corrida; braçadas no nado.
        let q = c.frame();
        if q != self.som_quadro {
            let chao = match lugar {
                n if n.starts_with("caverna") || n == "rivera" || n == "deserto" => E::PassoPedra,
                "jardim" | "floresta" | "fundos" | "praia" | "pantano" => E::PassoGrama,
                _ => E::PassoMadeira,
            };
            match q {
                "r_walk3" | "r_walk6" | "r_run2" | "r_run5" if c.perch.is_none() => s.push(chao),
                "r_swim1" | "r_swim3" if c.moving => s.push(E::Nadar),
                _ => {}
            }
            self.som_quadro = q;
        }
        if self.centelhas.len() > a.centelhas {
            s.push(E::CentelhaSurge);
        }
        let rebatidas = self.pedras.iter().filter(|p| p.do_gato).count();
        if rebatidas > a.rebatidas {
            s.push(E::Acerto);
        }
        if self.pedras.len() > a.pedras {
            s.push(E::SeixoCospe);
        } else if self.pedras.len() < a.pedras {
            s.push(E::PedraBate);
        }
        if let Some(b) = &self.ball {
            if a.bola_z > 0.5 && b.z <= 0.0 {
                s.push(E::Bolinha);
            }
        }
        for m in &self.mobs {
            let Some(&(_, _, st, hp, clink)) = a
                .mobs
                .iter()
                .find(|o| o.0 == m.kind && (o.1 .0 - m.home.0).abs() < 0.5 && (o.1 .1 - m.home.1).abs() < 0.5)
            else {
                continue;
            };
            let morreu = matches!(m.state, State::Dying | State::Caido) && m.state != st;
            if morreu {
                s.push(E::MonstroMorre);
            } else if m.hp < hp {
                s.push(E::Acerto);
            }
            if m.clink > clink {
                s.push(E::Escudo);
            }
            if m.state != st && !morreu {
                match m.state {
                    State::Windup => s.push(E::MonstroAtaca),
                    State::Chase if st == State::Idle || st == State::Escondido || st == State::Surgindo => {
                        s.push(E::MonstroAlerta)
                    }
                    _ => {}
                }
            }
        }
        for e in s {
            if !self.sons.contains(&e) {
                self.sons.push(e);
            }
        }
    }
}
