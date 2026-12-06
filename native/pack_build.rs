// Skin detalhada: lê o pacote de gatos comprado (pasta cats_clipart, fora do
// Git) e monta os quadros de todas as animações no estilo dele. O resultado
// vai para dentro do exe; os desenhos nunca entram no repositório.
//
// O pacote traz 5 poses paradas por cor (de lado, sentado, de frente, deitado
// esparramado e enroladinho). Daqui saem os quadros de andar, correr, pular,
// cair, agachar, se limpar etc., mexendo nas patas e no rabo das poses.

use std::collections::HashMap;
use std::fmt::Write as _;
use std::path::Path;

/// Um quadro: índices na paleta da cor, `None` é transparente.
#[derive(Clone)]
pub struct Grid {
    pub w: i32,
    pub h: i32,
    pub px: Vec<Option<u8>>,
}

impl Grid {
    fn new(w: i32, h: i32) -> Grid {
        Grid {
            w,
            h,
            px: vec![None; (w * h) as usize],
        }
    }
    pub fn get(&self, x: i32, y: i32) -> Option<u8> {
        if x < 0 || y < 0 || x >= self.w || y >= self.h {
            return None;
        }
        self.px[(y * self.w + x) as usize]
    }
    fn set(&mut self, x: i32, y: i32, v: Option<u8>) {
        if x >= 0 && y >= 0 && x < self.w && y < self.h {
            self.px[(y * self.w + x) as usize] = v;
        }
    }
    /// Recorta as bordas vazias.
    fn trim(&self) -> Grid {
        let (mut x0, mut y0, mut x1, mut y1) = (self.w, self.h, -1, -1);
        for y in 0..self.h {
            for x in 0..self.w {
                if self.get(x, y).is_some() {
                    x0 = x0.min(x);
                    y0 = y0.min(y);
                    x1 = x1.max(x);
                    y1 = y1.max(y);
                }
            }
        }
        if x1 < 0 {
            return Grid::new(1, 1);
        }
        let mut g = Grid::new(x1 - x0 + 1, y1 - y0 + 1);
        for y in 0..g.h {
            for x in 0..g.w {
                g.set(x, y, self.get(x + x0, y + y0));
            }
        }
        g
    }
    /// Cópia com `n` linhas e colunas a mais em volta (para caber patas novas).
    fn pad(&self, l: i32, t: i32, r: i32, b: i32) -> Grid {
        let mut g = Grid::new(self.w + l + r, self.h + t + b);
        for y in 0..self.h {
            for x in 0..self.w {
                g.set(x + l, y + t, self.get(x, y));
            }
        }
        g
    }
}

fn decode(path: &Path) -> Option<(u32, u32, Vec<u8>)> {
    let f = std::fs::File::open(path).ok()?;
    let mut dec = png::Decoder::new(f);
    dec.set_transformations(png::Transformations::EXPAND | png::Transformations::ALPHA);
    let mut r = dec.read_info().ok()?;
    let mut buf = vec![0; r.output_buffer_size()];
    let info = r.next_frame(&mut buf).ok()?;
    let ch = info.color_type.samples();
    let mut rgba = Vec::with_capacity((info.width * info.height * 4) as usize);
    for i in 0..(info.width * info.height) as usize {
        let p = &buf[i * ch..i * ch + ch];
        match ch {
            4 => rgba.extend_from_slice(p),
            2 => rgba.extend_from_slice(&[p[0], p[0], p[0], p[1]]),
            3 => rgba.extend_from_slice(&[p[0], p[1], p[2], 255]),
            _ => rgba.extend_from_slice(&[p[0], p[0], p[0], 255]),
        }
    }
    Some((info.width, info.height, rgba))
}

/// Lê uma imagem do pacote (pixel art ampliada) de volta para os pixels
/// originais, juntando as cores na paleta `pal`.
fn load(path: &Path, cells: u32, pal: &mut Vec<u32>) -> Option<Grid> {
    let (w, h, rgba) = decode(path)?;
    let blk = w / cells;
    let n = cells as i32;
    let mut g = Grid::new(n, (h / blk) as i32);
    for y in 0..g.h {
        for x in 0..n {
            let (sx, sy) = (x as u32 * blk + blk / 2, y as u32 * blk + blk / 2);
            let i = ((sy * w + sx) * 4) as usize;
            if rgba[i + 3] < 128 {
                continue;
            }
            let c = (rgba[i] as u32) << 16 | (rgba[i + 1] as u32) << 8 | rgba[i + 2] as u32;
            let k = pal.iter().position(|&p| p == c).unwrap_or_else(|| {
                pal.push(c);
                pal.len() - 1
            });
            g.set(x, y, Some(k as u8));
        }
    }
    Some(g.trim())
}

fn lum(c: u32) -> u32 {
    (c >> 16 & 255) * 3 + (c >> 8 & 255) * 6 + (c & 255)
}

/// Uma perna: coluna do topo (rente à barriga) e do pé, e a cor.
#[derive(Clone, Copy)]
struct Leg {
    top: i32,
    foot: i32,
    col: u8,
}

/// Desenha um gato de lado com outras patas. `stand` é a pose de lado do
/// pacote; as 4 últimas linhas são as patas (2 linhas de perna, contorno).
struct Side {
    body: Grid, // até a linha da barriga (inclusive)
    legs: [Leg; 4],
    outline: u8,
}

fn side_parts(stand: &Grid, pal: &[u32]) -> Side {
    let h = stand.h;
    let belly = h - 4;
    let row = h - 3;
    // Pixels coloridos das pernas, da esquerda para a direita.
    let mut cols: Vec<(i32, u8)> = Vec::new();
    for x in 0..stand.w {
        if let Some(v) = stand.get(x, row) {
            if v != 0 {
                cols.push((x, v));
            }
        }
    }
    // Duas de trás, duas da frente (pela metade do corpo).
    let mid = stand.w / 2;
    let back: Vec<_> = cols.iter().filter(|c| c.0 < mid).copied().collect();
    let front: Vec<_> = cols.iter().filter(|c| c.0 >= mid).copied().collect();
    let pair = |v: &[(i32, u8)]| -> (Leg, Leg) {
        let a = v.first().copied().unwrap_or((mid - 4, 1));
        let b = v.last().copied().unwrap_or((a.0 + 2, a.1));
        let b = if b.0 == a.0 { (a.0 + 2, a.1) } else { b };
        // A mais clara é a do lado de cá.
        let (n, f) = if lum(pal[a.1 as usize]) >= lum(pal[b.1 as usize]) {
            (a, b)
        } else {
            (b, a)
        };
        (
            Leg {
                top: n.0,
                foot: n.0,
                col: n.1,
            },
            Leg {
                top: f.0,
                foot: f.0,
                col: f.1,
            },
        )
    };
    let (bn, bf) = pair(&back);
    let (fnn, ff) = pair(&front);
    let mut body = Grid::new(stand.w, belly + 1);
    for y in 0..=belly {
        for x in 0..stand.w {
            body.set(x, y, stand.get(x, y));
        }
    }
    // Na linha da barriga, o que era topo de perna vira contorno.
    for x in 0..stand.w {
        if let Some(v) = body.get(x, belly) {
            if v != 0 && cols.iter().any(|c| (c.0 - x).abs() <= 1) {
                body.set(x, belly, Some(0));
            }
        }
    }
    Side {
        body,
        legs: [bf, ff, bn, fnn],
        outline: 0,
    }
}

/// Monta o gato de lado com as pernas deslocadas: `d[i]` = (topo, pé) a mais
/// em cada perna (de trás longe, da frente longe, de trás perto, da frente
/// perto). `len` = linhas de perna (0 a 3).
fn side_with(s: &Side, d: [(i32, i32); 4], len: i32) -> Grid {
    let pad = 3;
    let mut g = s.body.pad(pad, 0, pad, len + 1);
    let belly = s.body.h - 1;
    // Primeiro as de lá, depois as de cá por cima.
    for (i, l) in s.legs.iter().enumerate() {
        let top = l.top + d[i].0 + pad;
        let foot = l.foot + d[i].1 + pad;
        let mut cells = vec![(top, belly)];
        for k in 1..=len {
            let x = if len <= 1 {
                foot
            } else {
                top + ((foot - top) * k + (len - 1) / 2) / len
            };
            cells.push((x, belly + k));
        }
        if len == 0 {
            cells.push((foot, belly));
        }
        for (x, y) in cells {
            g.set(x, y, Some(l.col));
        }
    }
    // Contorno em volta das pernas.
    let snapshot = g.clone();
    for y in belly..g.h {
        for x in 0..g.w {
            if snapshot.get(x, y).is_some() {
                continue;
            }
            let touch = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|(dx, dy)| {
                let (nx, ny) = (x + dx, y + dy);
                ny > belly && snapshot.get(nx, ny).map_or(false, |v| v != s.outline)
            });
            if touch {
                g.set(x, y, Some(s.outline));
            }
        }
    }
    g.trim()
}

/// Mexe a ponta do rabo (canto de cima à esquerda) uma coluna para o lado.
fn tail_flick(g: &Grid, rows: i32) -> Grid {
    let mut o = g.pad(1, 0, 0, 0);
    let cols = (g.w / 4).max(3);
    for y in 0..rows.min(g.h) {
        for x in 0..cols + 1 {
            o.set(x, y, None);
        }
        for x in 0..cols {
            o.set(x, y, g.get(x, y));
        }
    }
    o.trim()
}

/// Respirando: tira uma linha do meio do corpo.
fn squash(g: &Grid, row: i32) -> Grid {
    let mut o = Grid::new(g.w, g.h - 1);
    for y in 0..o.h {
        let sy = if y < row { y } else { y + 1 };
        for x in 0..g.w {
            o.set(x, y, g.get(x, sy));
        }
    }
    o
}

/// Sentado de frente, se limpando: uma patinha da frente sobe até a boca.
fn groom(sit: &Grid, pink: u8, step: i32) -> Grid {
    let mut g = sit.clone();
    let w = g.w;
    let cx = w / 2;
    // Linha da boca: a primeira linha (de cima para baixo) depois dos olhos
    // em que o centro é contorno, abaixo da metade da cabeça.
    let mouth = (5..g.h / 2 + 2)
        .find(|&y| g.get(cx, y) == Some(0) && g.get(cx, y - 1).map_or(false, |v| v != 0))
        .unwrap_or(7);
    // Perninha da frente do lado direito: some de baixo...
    let leg_x = cx + 2;
    let paw_col = g.get(leg_x, g.h - 5).filter(|&v| v != 0).unwrap_or(1);
    for y in mouth + 3..g.h - 2 {
        if g.get(leg_x, y).map_or(false, |v| v != 0) {
            g.set(leg_x, y, Some(paw_col.max(1)));
        }
    }
    // ...e aparece levantada na frente da boca.
    let py = mouth + 1 - step;
    for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
        g.set(cx + 1 + dx, py + dy, Some(paw_col));
    }
    for (dx, dy) in [
        (-1, 0),
        (-1, 1),
        (2, 0),
        (2, 1),
        (0, -1),
        (1, -1),
        (0, 2),
        (1, 2),
    ] {
        let (x, y) = (cx + 1 + dx, py + dy);
        if g.get(x, y).is_none() || g.get(x, y) == Some(paw_col) {
            continue;
        }
        g.set(x, y, Some(0));
    }
    if step == 1 {
        g.set(cx, mouth + 1, Some(pink)); // linguinha
    }
    g
}

/// Contorno em volta do que for cor (sem mexer no que já tem).
fn outline(g: &mut Grid) {
    let snap = g.clone();
    for y in 0..g.h {
        for x in 0..g.w {
            if snap.get(x, y).is_some() {
                continue;
            }
            let touch = [(1, 0), (-1, 0), (0, 1), (0, -1)]
                .iter()
                .any(|(dx, dy)| snap.get(x + dx, y + dy).is_some_and(|v| v != 0));
            if touch {
                g.set(x, y, Some(0));
            }
        }
    }
}

/// Pendurado pelo cangote: o sentado de frente, com as patinhas de trás
/// esticadas para baixo em vez de dobradas.
fn hang_from(sit: &Grid) -> Grid {
    let extra = 4;
    let mut g = sit.pad(0, 0, 0, extra);
    let h = sit.h;
    // As coxas ficam nas laterais: a primeira e a última coluna com cor
    // na linha das patas de trás (3 linhas acima do fim).
    let row = h - 4;
    let cols: Vec<i32> = (0..sit.w)
        .filter(|&x| sit.get(x, row).is_some_and(|v| v != 0))
        .collect();
    let (Some(&l), Some(&r)) = (cols.first(), cols.last()) else {
        return sit.clone();
    };
    let col_l = sit.get(l, row).unwrap();
    let col_r = sit.get(r, row).unwrap();
    // Apaga o pé dobrado das laterais (as linhas de baixo das coxas)...
    for y in row + 1..g.h {
        for x in [l - 1, l, r, r + 1] {
            g.set(x, y, None);
        }
    }
    // ...e desce cada perna, um pouco para dentro, até abaixo das da frente.
    let bottom = h - 1 + extra - 1;
    for y in row..bottom {
        let t = y - row;
        let (xl, xr) = if t < 2 { (l, r) } else { (l + 1, r - 1) };
        g.set(xl, y, Some(col_l));
        g.set(xr, y, Some(col_r));
    }
    outline(&mut g);
    g.trim()
}

pub struct Coat {
    pub id: &'static str,
    pub pal: Vec<u32>,
    pub frames: Vec<(String, Grid)>,
}

fn derive(id: &'static str, mut pal: Vec<u32>, poses: &HashMap<&str, Grid>) -> Coat {
    let side = &poses["side"];
    let sit = &poses["sit"];
    let front = &poses["front"];
    let lie = &poses["sleep_1"];
    let ball = &poses["sleep_2"];
    let pink = pal.len() as u8;
    pal.push(0xf47b9b);
    let s = side_parts(side, &pal);
    let walk = |d: [(i32, i32); 4]| side_with(&s, d, 2);
    let mut f: Vec<(String, Grid)> = Vec::new();
    let mut add = |n: &str, g: Grid| f.push((n.to_string(), g));
    // Ordem das pernas: trás longe, frente longe, trás perto, frente perto.
    add("walk1", walk([(0, 1), (0, -1), (0, -1), (0, 1)]));
    add("walk2", walk([(0, 0), (0, 0), (0, 0), (0, 0)]));
    add("walk3", walk([(0, -1), (0, 1), (0, 1), (0, -1)]));
    add("walk4", walk([(0, 0), (0, 0), (0, 0), (0, 0)]));
    add("run1", walk([(0, 2), (0, -2), (0, -2), (0, 2)]));
    add("run2", walk([(1, 1), (-1, -1), (1, 1), (-1, -1)]));
    add("run3", walk([(0, -2), (0, 2), (0, 2), (0, -2)]));
    add("run4", walk([(-1, -1), (1, 1), (-1, -1), (1, 1)]));
    add("leap", side_with(&s, [(0, -2), (0, 2), (0, -2), (0, 2)], 2));
    add("fall", side_with(&s, [(0, -1), (0, 1), (0, -1), (0, 1)], 2));
    let crouch = side_with(&s, [(0, 0), (0, 0), (0, 0), (0, 0)], 1);
    add("crouch1", crouch.clone());
    add("crouch2", tail_flick(&crouch, 3));
    add("rise", side.clone());
    add(
        "stretch",
        side_with(&s, [(0, -1), (0, 2), (0, -1), (0, 2)], 1),
    );
    add("sit_a", sit.clone());
    add("sit_b", sit.clone());
    add("beg1", front.clone());
    add("beg2", tail_flick(front, 3));
    add("hang", hang_from(sit));
    add("loaf", lie.clone());
    add("loaf2", tail_flick(lie, 4));
    add("sleep1", ball.clone());
    add("sleep2", squash(ball, 6));
    add("lie1", crouch.clone());
    add("lie2", side_with(&s, [(0, 0), (0, 0), (0, 0), (0, 0)], 0));
    add("lie3", lie.clone());
    add("lie4", tail_flick(lie, 4));
    add("groom1", groom(sit, pink, 0));
    add("groom2", groom(sit, pink, 1));
    add("groom3", groom(sit, pink, 2));
    Coat { id, pal, frames: f }
}

/// Tricolor: o gato branco com manchas pretas e marrons.
fn patched(white: &Coat, id: &'static str) -> Coat {
    let mut pal = white.pal.clone();
    let black = pal.len() as u8;
    pal.push(0x3a2c2e);
    let brown = pal.len() as u8;
    pal.push(0xc8702e);
    let main = 1u8;
    let frames = white
        .frames
        .iter()
        .map(|(n, g)| {
            let mut o = g.clone();
            let (w, h) = (g.w as f64, g.h as f64);
            for y in 0..g.h {
                for x in 0..g.w {
                    if g.get(x, y) != Some(main) {
                        continue;
                    }
                    let (fx, fy) = (x as f64 / w, y as f64 / h);
                    let a = (fx - 0.3).powi(2) + (fy - 0.45).powi(2) * 0.6;
                    let b = (fx - 0.72).powi(2) * 1.2 + (fy - 0.2).powi(2);
                    let c = (fx - 0.08).powi(2) + (fy - 0.1).powi(2);
                    if a < 0.04 || c < 0.02 {
                        o.set(x, y, Some(black));
                    } else if b < 0.03 {
                        o.set(x, y, Some(brown));
                    }
                }
            }
            (n.clone(), o)
        })
        .collect();
    Coat { id, pal, frames }
}

fn lighten(c: Coat, id: &'static str, t: f64) -> Coat {
    let pal = c
        .pal
        .iter()
        .enumerate()
        .map(|(i, &p)| {
            if i == 0 {
                return p; // contorno fica
            }
            let ch = |s: u32| {
                let v = (p >> s & 255) as f64;
                ((v + (255.0 - v) * t) as u32) << s
            };
            ch(16) | ch(8) | ch(0)
        })
        .collect();
    Coat { id, pal, ..c }
}

/// Quantas linhas do quadro ficam abaixo do chão. O pacote é desenhado
/// para um mundo visto de cima; de lado, sentado ou deitado ele pareceria
/// apoiado no rabo. Afundando um pouco na borda, fica sentado nela.
fn below(name: &str) -> i32 {
    match name {
        "sit_a" | "sit_b" | "groom1" | "groom2" | "groom3" => 3,
        "sleep1" | "sleep2" => 3,
        "loaf" | "loaf2" | "lie3" | "lie4" => 2,
        _ => 0,
    }
}

/// Gera o código Rust da skin detalhada. Sem a pasta, gera uma skin vazia.
pub fn generate(dir: &Path, out: &Path) {
    let mut coats: Vec<Coat> = Vec::new();
    let mut emotes: Vec<(String, Vec<u32>, Grid)> = Vec::new();
    let colors = [
        ("orange", "laranja"),
        ("grey", "cinza"),
        ("black", "preto"),
        ("white", "branco"),
        ("yellow", "amarelo"),
        ("purple", "roxo"),
    ];
    let mut ok = true;
    for (file, id) in colors {
        let mut pal = Vec::new();
        let mut poses = HashMap::new();
        for p in ["side", "sit", "front", "sleep_1", "sleep_2"] {
            match load(&dir.join(format!("{file}_cat_{p}.png")), 32, &mut pal) {
                Some(g) => {
                    poses.insert(p, g);
                }
                None => ok = false,
            }
        }
        if !ok {
            break;
        }
        coats.push(derive(id, pal, &poses));
    }
    if ok {
        for e in ["sleep", "happy", "heart"] {
            let mut pal = Vec::new();
            match load(&dir.join(format!("{e}_emote.png")), 16, &mut pal) {
                Some(g) => emotes.push((e.to_string(), pal, g)),
                None => ok = false,
            }
        }
    }
    if !ok {
        coats.clear();
        emotes.clear();
    } else {
        let white = coats.iter().find(|c| c.id == "branco").unwrap();
        let tri = patched(white, "tricolor");
        coats.push(tri);
        let yellow = coats.iter().find(|c| c.id == "amarelo").unwrap();
        let creme = lighten(
            Coat {
                id: "creme",
                pal: yellow.pal.clone(),
                frames: yellow.frames.clone(),
            },
            "creme",
            0.35,
        );
        coats.push(creme);
    }
    let mut s = String::new();
    s.push_str("// Gerado pelo build.rs a partir de cats_clipart. Não editar.\n");
    let grid = |g: &Grid| -> String {
        let mut t = String::from("&[");
        for y in 0..g.h {
            for x in 0..g.w {
                if let Some(v) = g.get(x, y) {
                    let _ = write!(t, "({x},{y},{v}),");
                }
            }
        }
        t.push(']');
        t
    };
    s.push_str("pub static COATS: &[PackCoat] = &[\n");
    for c in &coats {
        let _ = write!(
            s,
            "PackCoat {{ id: {:?}, pal: &{:?}, frames: &[\n",
            c.id, c.pal
        );
        for (n, g) in &c.frames {
            let _ = writeln!(s, "({:?}, {}, {}, {}, {}),", n, g.w, g.h, below(n), grid(g));
        }
        s.push_str("]},\n");
    }
    s.push_str("];\n");
    s.push_str("pub static EMOTES: &[(&str, &[u32], i32, i32, &[(i8, i8, u8)])] = &[\n");
    for (n, pal, g) in &emotes {
        let _ = writeln!(s, "({:?}, &{:?}, {}, {}, {}),", n, pal, g.w, g.h, grid(g));
    }
    s.push_str("];\n");
    std::fs::write(out, s).unwrap();
    if !coats.is_empty() {
        preview(&coats, &out.with_file_name("previa-detalhada.png"));
    }
}

/// Folha de prévia (para conferir os quadros).
fn preview(coats: &[Coat], path: &Path) {
    let cell = 34;
    let n = coats[0].frames.len() as u32;
    let (w, h) = (n * cell, coats.len() as u32 * cell);
    let mut buf = vec![0u8; (w * h * 4) as usize];
    for p in buf.chunks_mut(4) {
        p.copy_from_slice(&[236, 232, 222, 255]);
    }
    for (j, c) in coats.iter().enumerate() {
        for (i, (_, g)) in c.frames.iter().enumerate() {
            let ox = i as i32 * cell as i32 + 2;
            let oy = j as i32 * cell as i32 + (cell as i32 - 2 - g.h);
            for y in 0..g.h {
                for x in 0..g.w {
                    if let Some(v) = g.get(x, y) {
                        let col = c.pal[v as usize];
                        let k = (((oy + y) as u32 * w + (ox + x) as u32) * 4) as usize;
                        buf[k..k + 4].copy_from_slice(&[
                            (col >> 16) as u8,
                            (col >> 8) as u8,
                            col as u8,
                            255,
                        ]);
                    }
                }
            }
        }
    }
    let f = std::fs::File::create(path).unwrap();
    let mut e = png::Encoder::new(f, w, h);
    e.set_color(png::ColorType::Rgba);
    e.set_depth(png::BitDepth::Eight);
    e.write_header().unwrap().write_image_data(&buf).unwrap();
}
