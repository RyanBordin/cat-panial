//! A masmorra infinita acessada pelo menu: cada nível é uma sala pequena de
//! caverna, sorteada entre os 50 moldes de `masmorra.bin` (gerados por
//! tools/masmorra/salas.py), com pedras, estalagmites, cristais, ossos e
//! teias espalhados na hora. Os monstros são postos pela casa (`House`),
//! que também abre a escada no meio quando o último cai.

use crate::casa::{ObjData, RoomData};
use crate::rng::{rnd, rnd_range};
use std::sync::OnceLock;

static BIN: &[u8] = include_bytes!("masmorra.bin");

/// O nome dos mapas da masmorra (começa com "caverna": é escuro).
pub const NOME: &str = "caverna_masmorra";
/// A peça da escada (o buraco que desce).
pub const ESCADA: &str = "escada";
/// Tamanho dos blocos de parede/água.
const T: i32 = 16;

pub struct Peca {
    pub nome: &'static str,
    pub w: i32,
    pub h: i32,
    /// Altura do pé (o que ocupa o chão); 0 = não ocupa; -1 = deita no chão.
    pub pe: i32,
    /// Raio da luz que solta no escuro (0 = nenhuma).
    pub luz: i32,
    /// Onde vai: p = rente à parede, m = no meio, c = canto escondido.
    pub onde: &'static str,
    pub peso: f64,
    /// Pixels (RLE de índices na paleta).
    pub px: &'static [u8],
}

pub struct Molde {
    pub w: i32,
    pub h: i32,
    pub meio: (i32, i32),
    pub chegada: (i32, i32),
    pub bg: &'static [u8],
    pub bg_map: &'static [u16],
    pub solid: &'static [u8],
}

pub struct Dados {
    pub pal: &'static [u32],
    pub pecas: Vec<Peca>,
    pub moldes: Vec<Molde>,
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

/// Os moldes e as peças (lidos uma vez).
pub fn dados() -> &'static Dados {
    static D: OnceLock<Dados> = OnceLock::new();
    D.get_or_init(|| {
        let mut r = Leitor { i: 4 };
        assert_eq!(&BIN[..4], b"MSM1");
        let n = r.u16() as usize;
        let pal: Vec<u32> = (0..n).map(|_| r.u32()).collect();
        let np = r.u16() as usize;
        let mut pecas = Vec::with_capacity(np);
        for _ in 0..np {
            let nome = r.texto();
            let (w, h, pe, luz) = (
                r.u16() as i32,
                r.u16() as i32,
                r.i16() as i32,
                r.u8() as i32,
            );
            let onde = r.texto();
            let peso = r.u8() as f64 / 10.0;
            let len = r.u32() as usize;
            let px = r.bytes(len);
            pecas.push(Peca {
                nome,
                w,
                h,
                pe,
                luz,
                onde,
                peso,
                px,
            });
        }
        let nm = r.u16() as usize;
        let mut moldes = Vec::with_capacity(nm);
        for _ in 0..nm {
            let (w, h) = (r.u16() as i32, r.u16() as i32);
            let meio = (r.u16() as i32, r.u16() as i32);
            let chegada = (r.u16() as i32, r.u16() as i32);
            let len = r.u32() as usize;
            let bg = r.bytes(len);
            let (cols, rows) = (w / T, h / T);
            let bg_map: Vec<u16> = (0..cols * rows).map(|_| r.u16()).collect();
            let solid = r.bytes((cols * rows) as usize);
            moldes.push(Molde {
                w,
                h,
                meio,
                chegada,
                bg,
                bg_map: Box::leak(bg_map.into_boxed_slice()),
                solid,
            });
        }
        Dados {
            pal: Box::leak(pal.into_boxed_slice()),
            pecas,
            moldes,
        }
    })
}

/// Quantos moldes de sala existem.
pub fn moldes() -> usize {
    dados().moldes.len()
}

/// Uma sala montada: os dados do mapa e onde ficam a escada e a chegada.
pub struct Sala {
    pub data: &'static RoomData,
    pub molde: usize,
    /// Índice da escada em `data.objects` (fica fora do mapa até abrir).
    pub escada: usize,
    pub meio: (f64, f64),
}

fn leak<T>(v: Vec<T>) -> &'static [T] {
    Box::leak(v.into_boxed_slice())
}

/// Monta a sala `molde` com os enfeites sorteados. `fartura` (0 a 1) é
/// quanto das pedras que ocupam o chão entram (a casa tenta de novo com
/// menos quando alguma fecha um caminho).
pub fn monta(molde: usize, fartura: f64) -> Sala {
    let d = dados();
    let m = &d.moldes[molde % d.moldes.len()];
    let (cols, rows) = (m.w / T, m.h / T);
    let solid = |c: i32, r: i32| -> u8 {
        if c < 0 || r < 0 || c >= cols || r >= rows {
            1
        } else {
            m.solid[(r * cols + c) as usize]
        }
    };
    // Distância (em blocos) de cada chão até a parede mais perto.
    let mut dist = vec![i32::MAX; (cols * rows) as usize];
    let mut fila = std::collections::VecDeque::new();
    for r in 0..rows {
        for c in 0..cols {
            if solid(c, r) != 0 {
                dist[(r * cols + c) as usize] = 0;
                fila.push_back((c, r));
            }
        }
    }
    while let Some((c, r)) = fila.pop_front() {
        let k = dist[(r * cols + c) as usize];
        for (dc, dr) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let (nc, nr) = (c + dc, r + dr);
            if nc < 0 || nr < 0 || nc >= cols || nr >= rows {
                continue;
            }
            let j = (nr * cols + nc) as usize;
            if dist[j] > k + 1 {
                dist[j] = k + 1;
                fila.push_back((nc, nr));
            }
        }
    }
    let paredes_em_volta = |c: i32, r: i32| -> i32 {
        let mut n = 0;
        for dr in -1..=1 {
            for dc in -1..=1 {
                n += (solid(c + dc, r + dr) == 1) as i32;
            }
        }
        n
    };
    let meio = (m.meio.0 as f64, m.meio.1 as f64);
    let chegada = (m.chegada.0 as f64, m.chegada.1 as f64);
    let mut objs: Vec<ObjData> = Vec::new();
    let mut postos: Vec<(f64, f64)> = Vec::new();
    let mut luzes: Vec<(&'static str, i32, i32)> = Vec::new();
    let chao: i32 = m.solid.iter().filter(|&&s| s == 0).count() as i32;
    let quer = ((chao as f64 / 5.5) * rnd_range(0.8, 1.2)) as usize;
    // Peças sorteadas pelo peso, cada uma no lugar que combina com ela.
    let total: f64 = d.pecas.iter().map(|p| p.peso).sum();
    let mut tries = 0;
    while objs.len() < quer && tries < quer * 40 {
        tries += 1;
        let mut k = rnd() * total;
        let Some(p) = d.pecas.iter().find(|p| {
            k -= p.peso;
            k < 0.0 && p.peso > 0.0
        }) else {
            continue;
        };
        if p.pe > 0 && rnd() > fartura {
            continue;
        }
        let c = (rnd() * cols as f64) as i32;
        let r = (rnd() * rows as f64) as i32;
        if solid(c, r) != 0 {
            continue;
        }
        let dd = dist[(r * cols + c) as usize];
        let pw = paredes_em_volta(c, r);
        let ok = p.onde.chars().any(|o| match o {
            'p' => dd == 1,
            'c' => dd == 1 && pw >= 4,
            'm' => dd >= 3,
            _ => false,
        });
        if !ok {
            continue;
        }
        // Pé no chão do bloco, com um tremidinho.
        let fx = (c * T) as f64 + rnd_range(2.0, T as f64 - 2.0);
        let fy = (r * T) as f64 + rnd_range(4.0, T as f64);
        let longe_meio = if p.pe > 0 { 52.0 } else { 34.0 };
        if (fx - meio.0).hypot((fy - meio.1) * 1.2) < longe_meio
            || (fx - chegada.0).hypot(fy - chegada.1) < 36.0
            || postos
                .iter()
                .any(|&(x, y)| (x - fx).hypot(y - fy) < if p.pe > 0 { 22.0 } else { 14.0 })
        {
            continue;
        }
        let (x, y) = ((fx - p.w as f64 / 2.0) as i32, (fy - p.h as f64) as i32);
        if x < 0 || y < 0 || x + p.w > m.w || y + p.h > m.h {
            continue;
        }
        // Peça alta rente à parede de cima: não pode subir na rocha (o pé
        // fica no chão, o corpo pode cobrir a parede, como na caverna).
        postos.push((fx, fy));
        objs.push(obj(p, x, y));
        if p.luz > 0 {
            luzes.push((luz_nome(p.luz), x + p.w / 2, y + p.h - 6));
        }
        // Estalagmites em touceira.
        if p.nome.starts_with("estalagmite") && rnd() < 0.4 {
            if let Some(q) = d.pecas.iter().find(|q| q.nome == "estalagmite2") {
                let (qx, qy) = (fx + if rnd() < 0.5 { -9.0 } else { 9.0 }, fy + 3.0);
                let (x, y) = ((qx - q.w as f64 / 2.0) as i32, (qy - q.h as f64) as i32);
                let (qc, qr) = ((qx as i32) / T, (qy as i32) / T);
                if solid(qc, qr) == 0 && x >= 0 && y >= 0 && x + q.w <= m.w && y + q.h <= m.h {
                    postos.push((qx, qy));
                    objs.push(obj(q, x, y));
                }
            }
        }
    }
    // A escada, por último (a casa só põe no mapa quando abre).
    let esc = d.pecas.iter().find(|p| p.nome == ESCADA).expect("escada");
    let escada = objs.len();
    objs.push(obj(esc, m.meio.0 - esc.w / 2, m.meio.1 - esc.h / 2));
    let mut points: Vec<(&'static str, i32, i32)> = vec![
        ("entrada", m.chegada.0, m.chegada.1),
        // A luz de cima, de onde o gato desceu.
        ("luz_44", m.chegada.0, m.chegada.1 - 8),
    ];
    points.extend(luzes);
    let data = Box::leak(Box::new(RoomData {
        name: NOME,
        w: m.w,
        h: m.h,
        tile: T,
        cols,
        rows,
        camera: 288,
        pal: d.pal,
        bg: m.bg,
        bg_map: m.bg_map,
        solid: m.solid,
        objects: leak(objs),
        points: leak(points),
        doors: &[],
        highs: &[],
    }));
    Sala {
        data,
        molde: molde % d.moldes.len(),
        escada,
        meio,
    }
}

fn obj(p: &Peca, x: i32, y: i32) -> ObjData {
    ObjData {
        name: p.nome,
        kind: match p.pe {
            -1 => "plano",
            0 => "livre",
            _ => "chao",
        },
        x,
        y,
        w: p.w,
        h: p.h,
        foot: p.pe.max(0),
        px: p.px,
    }
}

fn luz_nome(r: i32) -> &'static str {
    match r {
        ..=20 => "luz_20",
        21..=22 => "luz_22",
        23..=26 => "luz_26",
        _ => "luz_28",
    }
}

/// Quantos monstros e de que tipo descem no nível `n` (1, 2, 3...).
/// Começa com morcegos e aranhas; esqueleto do 2 em diante; golem do 4.
pub fn monstros_do_nivel(n: u32) -> Vec<crate::monstros::Kind> {
    use crate::monstros::Kind;
    let qtd = (2 + n as usize + (n as usize / 3)).min(12);
    let mut v = Vec::with_capacity(qtd);
    for _ in 0..qtd {
        let r = rnd();
        let k = if n >= 4 && r < (0.06 + n as f64 * 0.01).min(0.2) {
            Kind::Golem
        } else if n >= 2 && r < 0.42 {
            Kind::Esqueleto
        } else if r < 0.72 {
            Kind::Morcego
        } else {
            Kind::Aranha
        };
        v.push(k);
    }
    v
}
