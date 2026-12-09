//! O esgoto de Rivera: um mapa do tamanho da cidade e nas mesmas
//! coordenadas, gerado por tools/esgoto/gen.py em `esgoto.bin` (arte toda
//! nossa, vai dentro do exe). Galerias quadradas com canal no meio, que
//! abrem em cavernas: a Vila do Cano, o Esconderijo da gangue dos gatos, a
//! Toca do Rato-rei e outras.
//!
//! Rivera ganha aqui, na hora de carregar, as entradas: uma porta em cada
//! uma (tampa de bueiro, grade, janela do porão...) que desce para a saleta
//! com a escada de mão lá embaixo, e o ponto `esgoto_<n>` onde o gato
//! aparece quando sobe.

use crate::casa::{DoorData, ObjData, RoomData};
use std::sync::{Mutex, OnceLock};

static BIN: &[u8] = include_bytes!("esgoto.bin");

/// O nome do mapa (escuro, como a caverna).
pub const NOME: &str = "esgoto";
const T: i32 = 16;

pub struct Peca {
    pub nome: &'static str,
    pub w: i32,
    pub h: i32,
    pub pe: i32,
    pub px: &'static [u8],
}

/// Uma entrada: o número, onde fica em Rivera e o nome.
pub struct Entrada {
    pub n: u8,
    pub x: i32,
    pub y: i32,
    pub nome: &'static str,
}

pub struct Dados {
    pub pal: &'static [u32],
    pub pecas: Vec<Peca>,
    pub sala: &'static RoomData,
    pub entradas: Vec<Entrada>,
}

struct Leitor {
    i: usize,
}

impl Leitor {
    fn bytes(&mut self, n: usize) -> &'static [u8] {
        let s = &BIN[self.i..self.i + n];
        self.i += n;
        s
    }
    fn u8(&mut self) -> u8 {
        self.bytes(1)[0]
    }
    fn u16(&mut self) -> u16 {
        let b = self.bytes(2);
        u16::from_le_bytes([b[0], b[1]])
    }
    fn i16(&mut self) -> i16 {
        self.u16() as i16
    }
    fn u32(&mut self) -> u32 {
        let b = self.bytes(4);
        u32::from_le_bytes([b[0], b[1], b[2], b[3]])
    }
    fn texto(&mut self) -> &'static str {
        let n = self.u8() as usize;
        std::str::from_utf8(self.bytes(n)).unwrap_or("")
    }
}

fn leak<T>(v: Vec<T>) -> &'static [T] {
    Box::leak(v.into_boxed_slice())
}

fn kind_do_pe(pe: i32) -> &'static str {
    match pe {
        -1 => "plano",
        0 => "livre",
        _ => "chao",
    }
}

/// O mapa e as peças (lidos uma vez).
pub fn dados() -> &'static Dados {
    static D: OnceLock<Dados> = OnceLock::new();
    D.get_or_init(|| {
        assert_eq!(&BIN[..4], b"ESG1");
        let mut r = Leitor { i: 4 };
        let n = r.u16() as usize;
        let pal: &'static [u32] = leak((0..n).map(|_| r.u32()).collect());
        let np = r.u16() as usize;
        let mut pecas = Vec::with_capacity(np);
        for _ in 0..np {
            let nome = r.texto();
            let (w, h, pe, _luz) = (
                r.u16() as i32,
                r.u16() as i32,
                r.i16() as i32,
                r.u8() as i32,
            );
            let len = r.u32() as usize;
            let px = r.bytes(len);
            pecas.push(Peca { nome, w, h, pe, px });
        }
        let (w, h) = (r.u16() as i32, r.u16() as i32);
        let (cols, rows) = (w / T, h / T);
        let len = r.u32() as usize;
        let bg = r.bytes(len);
        let bg_map: Vec<u16> = (0..cols * rows).map(|_| r.u16()).collect();
        let solid = r.bytes((cols * rows) as usize);
        let no = r.u16() as usize;
        let mut objs = Vec::with_capacity(no);
        for _ in 0..no {
            let (i, x, y) = (r.u16() as usize, r.i16() as i32, r.i16() as i32);
            let p = &pecas[i];
            objs.push(ObjData {
                name: p.nome,
                kind: kind_do_pe(p.pe),
                x,
                y,
                w: p.w,
                h: p.h,
                foot: p.pe.max(0),
                px: p.px,
            });
        }
        let npt = r.u16() as usize;
        let points: Vec<(&'static str, i32, i32)> = (0..npt)
            .map(|_| {
                let n = r.texto();
                (n, r.u16() as i32, r.u16() as i32)
            })
            .collect();
        let nd = r.u16() as usize;
        let doors: Vec<DoorData> = (0..nd)
            .map(|_| {
                let dest = r.texto();
                let arrive = r.texto();
                DoorData {
                    dest,
                    arrive,
                    x: r.u16() as i32,
                    y: r.u16() as i32,
                    w: r.u16() as i32,
                    h: r.u16() as i32,
                }
            })
            .collect();
        let ne = r.u8() as usize;
        let entradas = (0..ne)
            .map(|_| {
                let n = r.u8();
                let (x, y) = (r.u16() as i32, r.u16() as i32);
                Entrada {
                    n,
                    x,
                    y,
                    nome: r.texto(),
                }
            })
            .collect();
        let sala = Box::leak(Box::new(RoomData {
            name: NOME,
            w,
            h,
            tile: T,
            cols,
            rows,
            camera: 288,
            pal,
            bg,
            bg_map: leak(bg_map),
            solid,
            objects: leak(objs),
            points: leak(points),
            doors: leak(doors),
            highs: &[],
        }));
        Dados {
            pal,
            pecas,
            sala,
            entradas,
        }
    })
}

/// O mapa do esgoto.
pub fn sala() -> &'static RoomData {
    dados().sala
}

/// Ponto de Rivera que já marca a entrada `n` (o gerador da cidade pôs lá
/// o alçapão, o poço, a lápide...). As outras são bueiros novos.
fn ponto_de_rivera(n: u8) -> Option<&'static str> {
    Some(match n {
        1 => "caverna_c2_esgoto",
        2 => "caverna_c3_cisterna",
        4 => "caverna_c5_poco_do_prefeito",
        5 => "caverna_c4_catacumba",
        6 => "caverna_c6_mina_velha",
        9 => "segredo_poco_dos_desejos",
        _ => return None,
    })
}

/// A peça desenhada em Rivera em cima da entrada `n` (quando a cidade não
/// tem nada lá).
fn tampa(n: u8) -> &'static str {
    match n {
        1 | 7 => "grade_bueiro",
        10 => "janela_porao",
        _ => "tampa_bueiro",
    }
}

/// Bloco livre de Rivera mais perto de (x, y), com o de baixo livre também
/// (o gato sobe do bueiro e precisa de chão para aparecer).
fn livre_perto(d: &RoomData, x: i32, y: i32) -> (i32, i32) {
    let solid = |c: i32, r: i32| -> bool {
        c < 1
            || r < 1
            || c >= d.cols - 1
            || r >= d.rows - 2
            || d.solid[(r * d.cols + c) as usize] != 0
    };
    let (c0, r0) = (x / d.tile, y / d.tile);
    for raio in 0i32..24 {
        for dr in -raio..=raio {
            for dc in -raio..=raio {
                if dr.abs() != raio && dc.abs() != raio {
                    continue;
                }
                let (c, r) = (c0 + dc, r0 + dr);
                if !solid(c, r) && !solid(c, r + 1) && !solid(c, r + 2) {
                    return (c * d.tile + d.tile / 2, r * d.tile + d.tile / 2);
                }
            }
        }
    }
    (x, y)
}

/// Rivera com as entradas do esgoto: as portas que descem, os pontos onde
/// o gato aparece quando sobe e as tampas desenhadas na rua. Guarda o
/// resultado (o mapa da cidade pode ser lido de novo no exe de teste).
pub fn com_entradas(city: &'static RoomData) -> &'static RoomData {
    static FEITOS: Mutex<Vec<(usize, &'static RoomData)>> = Mutex::new(Vec::new());
    let chave = city as *const RoomData as usize;
    let mut feitos = FEITOS.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(&(_, d)) = feitos.iter().find(|(k, _)| *k == chave) {
        return d;
    }
    let dd = dados();
    // As cores das tampas entram no fim da paleta da cidade.
    let mut pal = city.pal.to_vec();
    let mut novas: Vec<(u16, u16)> = Vec::new();
    let mut remapeia = |px: &[u8]| -> Vec<u8> {
        let mut out = Vec::with_capacity(px.len());
        for t in px.chunks_exact(3) {
            let i = u16::from_le_bytes([t[1], t[2]]);
            let j = if i == 0 {
                0
            } else if let Some(&(_, j)) = novas.iter().find(|(a, _)| *a == i) {
                j
            } else {
                let j = pal.len() as u16;
                pal.push(dd.pal[i as usize]);
                novas.push((i, j));
                j
            };
            out.push(t[0]);
            out.extend_from_slice(&j.to_le_bytes());
        }
        out
    };
    let mut objs = city.objects.to_vec();
    let mut doors = city.doors.to_vec();
    let mut points = city.points.to_vec();
    for e in &dd.entradas {
        let ja = ponto_de_rivera(e.n)
            .and_then(|p| city.points.iter().find(|q| q.0 == p).map(|q| (q.1, q.2)));
        let (x, y) = livre_perto(city, ja.map_or(e.x, |p| p.0), ja.map_or(e.y, |p| p.1));
        if ja.is_none() {
            if let Some(p) = dd.pecas.iter().find(|p| p.nome == tampa(e.n)) {
                objs.push(ObjData {
                    name: p.nome,
                    kind: "plano",
                    x: x - p.w / 2,
                    y: y - p.h / 2,
                    w: p.w,
                    h: p.h,
                    foot: 0,
                    px: leak(remapeia(p.px)),
                });
            }
        }
        let chega: &'static str = Box::leak(format!("de_rivera_{}", e.n).into_boxed_str());
        let sobe: &'static str = Box::leak(format!("esgoto_{}", e.n).into_boxed_str());
        doors.push(DoorData {
            dest: NOME,
            arrive: chega,
            x: x - 8,
            y: y - 6,
            w: 16,
            h: 12,
        });
        points.push((sobe, x, y + 26));
    }
    let nova = Box::leak(Box::new(RoomData {
        name: city.name,
        w: city.w,
        h: city.h,
        tile: city.tile,
        cols: city.cols,
        rows: city.rows,
        camera: city.camera,
        pal: leak(pal),
        bg: city.bg,
        bg_map: city.bg_map,
        solid: city.solid,
        objects: leak(objs),
        points: leak(points),
        doors: leak(doors),
        highs: city.highs,
    }));
    feitos.push((chave, nova));
    nova
}
