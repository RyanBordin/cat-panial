// Monta a casinha a partir dos mapas do Tiled (pasta pixelartpack/mapas, que
// fica fora do Git junto com as folhas compradas). Cada mapa vira:
// - o fundo pronto (camadas de blocos + objetos de parede e tapete),
// - os móveis soltos (desenhados na ordem da profundidade, com o gato),
// - as paredes (blocos com a propriedade `solido`) e os pontos nomeados.
// As cores viram uma paleta por mapa e os pixels vão comprimidos (RLE), para
// o exe continuar pequeno.

use std::collections::HashMap;
#[allow(unused_imports)]
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

struct Img {
    w: u32,
    h: u32,
    rgba: Vec<u8>,
}

fn decode(path: &Path) -> Option<Img> {
    let f = std::fs::File::open(path).ok()?;
    let mut dec = png::Decoder::new(f);
    dec.set_transformations(png::Transformations::EXPAND | png::Transformations::ALPHA);
    let mut r = dec.read_info().ok()?;
    let mut buf = vec![0; r.output_buffer_size()];
    let info = r.next_frame(&mut buf).ok()?;
    let ch = info.color_type.samples();
    let n = (info.width * info.height) as usize;
    let mut rgba = Vec::with_capacity(n * 4);
    for i in 0..n {
        let p = &buf[i * ch..i * ch + ch];
        match ch {
            4 => rgba.extend_from_slice(p),
            2 => rgba.extend_from_slice(&[p[0], p[0], p[0], p[1]]),
            3 => rgba.extend_from_slice(&[p[0], p[1], p[2], 255]),
            _ => rgba.extend_from_slice(&[p[0], p[0], p[0], 255]),
        }
    }
    Some(Img {
        w: info.width,
        h: info.height,
        rgba,
    })
}

/// Um pedaço de folha: a imagem e o retângulo dentro dela.
#[derive(Clone)]
struct Piece {
    img: PathBuf,
    x: u32,
    y: u32,
    w: u32,
    h: u32,
}

struct Tileset {
    first: u32,
    /// Por id local.
    pieces: HashMap<u32, Piece>,
    solid: Vec<u32>,
}

fn attr<T: std::str::FromStr>(n: roxmltree::Node, a: &str) -> Option<T> {
    n.attribute(a)?.trim().parse().ok()
}

fn load_tileset(path: &Path, first: u32, deps: &mut Vec<PathBuf>) -> Option<Tileset> {
    deps.push(path.to_path_buf());
    let text = std::fs::read_to_string(path).ok()?;
    let doc = roxmltree::Document::parse(&text).ok()?;
    let ts = doc.root_element();
    let dir = path.parent()?;
    let tw: u32 = attr(ts, "tilewidth")?;
    let th: u32 = attr(ts, "tileheight")?;
    let mut pieces = HashMap::new();
    let mut solid = Vec::new();
    let spacing: u32 = attr(ts, "spacing").unwrap_or(0);
    let margin: u32 = attr(ts, "margin").unwrap_or(0);
    // Folha em grade.
    if let Some(im) = ts.children().find(|c| c.has_tag_name("image")) {
        let src = dir.join(im.attribute("source")?);
        let iw: u32 = attr(im, "width")?;
        let ih: u32 = attr(im, "height")?;
        let cols = attr(ts, "columns").unwrap_or((iw - margin + spacing) / (tw + spacing));
        let rows = (ih - margin + spacing) / (th + spacing);
        for i in 0..cols * rows {
            pieces.insert(
                i,
                Piece {
                    img: src.clone(),
                    x: margin + (i % cols) * (tw + spacing),
                    y: margin + (i / cols) * (th + spacing),
                    w: tw,
                    h: th,
                },
            );
        }
    }
    for t in ts.children().filter(|c| c.has_tag_name("tile")) {
        let id: u32 = attr(t, "id")?;
        if let Some(im) = t.children().find(|c| c.has_tag_name("image")) {
            // Coleção de imagens, talvez com um recorte da imagem.
            let src = dir.join(im.attribute("source")?);
            let iw: u32 = attr(im, "width").unwrap_or(0);
            let ih: u32 = attr(im, "height").unwrap_or(0);
            pieces.insert(
                id,
                Piece {
                    img: src,
                    x: attr(t, "x").unwrap_or(0),
                    y: attr(t, "y").unwrap_or(0),
                    w: attr(t, "width").unwrap_or(iw),
                    h: attr(t, "height").unwrap_or(ih),
                },
            );
        }
        let is_solid = t
            .descendants()
            .filter(|p| p.has_tag_name("property"))
            .any(|p| p.attribute("name") == Some("solido") && p.attribute("value") == Some("true"));
        if is_solid {
            solid.push(id);
        }
    }
    Some(Tileset {
        first,
        pieces,
        solid,
    })
}

/// Paleta do mapa: índice 0 é transparente.
struct Pal {
    colors: Vec<u32>,
    index: HashMap<u32, u8>,
}

impl Pal {
    fn new() -> Pal {
        Pal {
            colors: vec![0],
            index: HashMap::new(),
        }
    }
    fn add(&mut self, c: u32) {
        if !self.index.contains_key(&c) && self.colors.len() < 4096 {
            self.index.insert(c, 0);
            self.colors.push(c);
        }
    }
}

/// Imagem com transparência binária, em cores 0xRRGGBB (None = vazio).
type Layer = Vec<Option<u32>>;

fn rle(idx: &[u16]) -> Vec<u8> {
    // Pares (repetições - 1, índice em 2 bytes).
    let mut out = Vec::new();
    let mut i = 0;
    while i < idx.len() {
        let v = idx[i];
        let mut n = 1;
        while i + n < idx.len() && idx[i + n] == v && n < 256 {
            n += 1;
        }
        out.push((n - 1) as u8);
        out.extend_from_slice(&v.to_le_bytes());
        i += n;
    }
    out
}

struct Images(HashMap<PathBuf, Option<Img>>);

impl Images {
    fn get(&mut self, p: &Path, deps: &mut Vec<PathBuf>) -> Option<&Img> {
        if !self.0.contains_key(p) {
            deps.push(p.to_path_buf());
            self.0.insert(p.to_path_buf(), decode(p));
        }
        self.0.get(p).and_then(|o| o.as_ref())
    }
}

/// Copia um pedaço para a camada em (dx, dy), esticado para (dw, dh).
fn blit(
    layer: &mut Layer,
    lw: i32,
    lh: i32,
    img: &Img,
    pc: &Piece,
    dx: i32,
    dy: i32,
    dw: i32,
    dh: i32,
) {
    for y in 0..dh {
        for x in 0..dw {
            let (tx, ty) = (dx + x, dy + y);
            if tx < 0 || ty < 0 || tx >= lw || ty >= lh {
                continue;
            }
            let sx = pc.x + (x as u32 * pc.w / dw.max(1) as u32);
            let sy = pc.y + (y as u32 * pc.h / dh.max(1) as u32);
            if sx >= img.w || sy >= img.h {
                continue;
            }
            let k = ((sy * img.w + sx) * 4) as usize;
            if img.rgba[k + 3] < 128 {
                continue;
            }
            let c =
                (img.rgba[k] as u32) << 16 | (img.rgba[k + 1] as u32) << 8 | img.rgba[k + 2] as u32;
            layer[(ty * lw + tx) as usize] = Some(c);
        }
    }
}

struct Obj {
    name: String,
    kind: String,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    /// Altura do "pé" (a parte que ocupa o chão), se o mapa diz.
    foot: i32,
    px: Layer,
}

/// Um mapa lido, pronto para virar código (no build) ou ser usado na hora
/// (no exe de teste, lendo a pasta).
pub struct Built {
    pub name: String,
    pub w: i32,
    pub h: i32,
    pub tile: i32,
    pub cols: i32,
    pub rows: i32,
    /// Largura da câmera em pixels do mapa (propriedade `camera` do mapa),
    /// ou 0 (o mapa todo, se cabe na janela).
    pub camera: i32,
    pub pal: Vec<u32>,
    /// O fundo em quadradinhos de BLOCK x BLOCK: os diferentes, em RLE...
    pub bg: Vec<u8>,
    /// ... e qual deles vai em cada lugar (linha por linha).
    pub bg_map: Vec<u16>,
    pub solid: Vec<u8>,
    /// Nome, tipo, x, y, largura, altura, pé e pixels (RLE).
    pub objs: Vec<(String, String, i32, i32, i32, i32, i32, Vec<u8>)>,
    pub points: Vec<(String, i32, i32)>,
    /// Passagens para outro mapa: destino, ponto de chegada lá, x, y,
    /// largura e altura (retângulos do tipo `porta`).
    pub doors: Vec<(String, String, i32, i32, i32, i32)>,
    /// Coisas altas desenhadas no chão (árvores da mata): retângulos do
    /// tipo `alto` (x, y, largura, altura), onde o gato pode subir.
    pub highs: Vec<(i32, i32, i32, i32)>,
}

/// Lado dos quadradinhos do fundo. Mapas grandes (a cidade) repetem muito
/// o mesmo chão e o mesmo prédio: cada quadradinho diferente vai uma vez só.
pub const BLOCK: i32 = 16;

/// Separa o fundo em quadradinhos iguais: (os diferentes, um atrás do outro,
/// e o índice de cada lugar).
fn blocks(idx: &[u16], w: i32, h: i32) -> (Vec<u16>, Vec<u16>) {
    let (bw, bh) = ((w + BLOCK - 1) / BLOCK, (h + BLOCK - 1) / BLOCK);
    let mut uniq: Vec<u16> = Vec::new();
    let mut seen: HashMap<Vec<u16>, u16> = HashMap::new();
    let mut map = Vec::with_capacity((bw * bh) as usize);
    for by in 0..bh {
        for bx in 0..bw {
            let mut b = Vec::with_capacity((BLOCK * BLOCK) as usize);
            for y in 0..BLOCK {
                for x in 0..BLOCK {
                    let (px, py) = (bx * BLOCK + x, by * BLOCK + y);
                    b.push(if px < w && py < h {
                        idx[(py * w + px) as usize]
                    } else {
                        0
                    });
                }
            }
            let n = seen.len().min(u16::MAX as usize) as u16;
            let k = *seen.entry(b.clone()).or_insert_with(|| {
                uniq.extend_from_slice(&b);
                n
            });
            map.push(k);
        }
    }
    (uniq, map)
}

/// Lê um mapa do Tiled (e os arquivos que ele usa). Usado pelo exe de teste.
#[allow(dead_code)]
pub fn read_map(path: &Path, deps: &mut Vec<PathBuf>) -> Option<Built> {
    let mut images = Images(HashMap::new());
    build_map(path, deps, &mut images)
}

fn build_map(path: &Path, deps: &mut Vec<PathBuf>, images: &mut Images) -> Option<Built> {
    deps.push(path.to_path_buf());
    let text = std::fs::read_to_string(path).ok()?;
    let doc = roxmltree::Document::parse(&text).ok()?;
    let map = doc.root_element();
    let dir = path.parent()?;
    let (mw, mh): (i32, i32) = (attr(map, "width")?, attr(map, "height")?);
    let camera: i32 = map
        .children()
        .filter(|c| c.has_tag_name("properties"))
        .flat_map(|c| c.children())
        .find(|p| p.has_tag_name("property") && p.attribute("name") == Some("camera"))
        .and_then(|p| p.attribute("value")?.trim().parse().ok())
        .unwrap_or(0);
    let (tw, th): (i32, i32) = (attr(map, "tilewidth")?, attr(map, "tileheight")?);
    let (w, h) = (mw * tw, mh * th);
    let mut sets = Vec::new();
    for t in map.children().filter(|c| c.has_tag_name("tileset")) {
        let first: u32 = attr(t, "firstgid")?;
        let src = dir.join(t.attribute("source")?);
        sets.push(load_tileset(&src, first, deps)?);
    }
    sets.sort_by_key(|s| s.first);
    let find = |gid: u32| -> Option<(&Tileset, u32)> {
        let gid = gid & 0x0fff_ffff; // sem os bits de espelhar
        let s = sets.iter().rev().find(|s| s.first <= gid)?;
        Some((s, gid - s.first))
    };

    let mut bg: Layer = vec![None; (w * h) as usize];
    let mut solid = vec![0u8; (mw * mh) as usize];
    let mut objs: Vec<Obj> = Vec::new();
    let mut points: Vec<(String, i32, i32)> = Vec::new();
    let mut doors: Vec<(String, String, i32, i32, i32, i32)> = Vec::new();
    let mut highs: Vec<(i32, i32, i32, i32)> = Vec::new();
    for layer in map.children() {
        if attr::<u32>(layer, "visible") == Some(0) {
            continue;
        }
        if layer.has_tag_name("layer") {
            let data = layer.children().find(|c| c.has_tag_name("data"))?;
            if data.attribute("encoding") != Some("csv") {
                println!(
                    "cargo:warning=casinha: {} precisa salvar a camada em CSV",
                    path.display()
                );
                return None;
            }
            let gids: Vec<u32> = data
                .text()?
                .split(',')
                .filter_map(|s| s.trim().parse().ok())
                .collect();
            for (i, &gid) in gids.iter().enumerate().take((mw * mh) as usize) {
                if gid == 0 {
                    continue;
                }
                let Some((ts, local)) = find(gid) else {
                    continue;
                };
                if ts.solid.contains(&local) {
                    solid[i] = 1;
                }
                let Some(pc) = ts.pieces.get(&local).cloned() else {
                    continue;
                };
                let Some(img) = images.get(&pc.img, deps) else {
                    continue;
                };
                let (tx, ty) = ((i as i32 % mw) * tw, (i as i32 / mw) * th);
                // Peça maior que o bloco: fica presa embaixo, como no Tiled.
                blit(
                    &mut bg,
                    w,
                    h,
                    img,
                    &pc,
                    tx,
                    ty + th - pc.h as i32,
                    pc.w as i32,
                    pc.h as i32,
                );
            }
        } else if layer.has_tag_name("objectgroup") {
            for o in layer.children().filter(|c| c.has_tag_name("object")) {
                let name = o.attribute("name").unwrap_or("").to_string();
                let kind = o
                    .attribute("type")
                    .or(o.attribute("class"))
                    .unwrap_or("chao")
                    .to_string();
                let x: f64 = attr(o, "x").unwrap_or(0.0);
                let y: f64 = attr(o, "y").unwrap_or(0.0);
                let Some(gid) = attr::<u32>(o, "gid") else {
                    if kind == "alto" {
                        let w: f64 = attr(o, "width").unwrap_or(16.0);
                        let h: f64 = attr(o, "height").unwrap_or(16.0);
                        highs.push((
                            x.round() as i32,
                            y.round() as i32,
                            w.round() as i32,
                            h.round() as i32,
                        ));
                    } else if kind == "porta" {
                        // Passagem: o nome é o mapa de destino.
                        let arrive = o
                            .descendants()
                            .filter(|p| p.has_tag_name("property"))
                            .find(|p| p.attribute("name") == Some("chegada"))
                            .and_then(|p| p.attribute("value"))
                            .unwrap_or("entrada")
                            .to_string();
                        let w: f64 = attr(o, "width").unwrap_or(16.0);
                        let h: f64 = attr(o, "height").unwrap_or(16.0);
                        doors.push((
                            name,
                            arrive,
                            x.round() as i32,
                            y.round() as i32,
                            w.round() as i32,
                            h.round() as i32,
                        ));
                    } else {
                        points.push((name, x.round() as i32, y.round() as i32));
                    }
                    continue;
                };
                let Some((ts, local)) = find(gid) else {
                    continue;
                };
                let Some(pc) = ts.pieces.get(&local).cloned() else {
                    continue;
                };
                let ow = attr::<f64>(o, "width").unwrap_or(pc.w as f64).round() as i32;
                let oh = attr::<f64>(o, "height").unwrap_or(pc.h as f64).round() as i32;
                // Objeto de bloco: (x, y) é o canto de baixo à esquerda.
                let (ox, oy) = (x.round() as i32, y.round() as i32 - oh);
                let foot = o
                    .descendants()
                    .filter(|p| p.has_tag_name("property"))
                    .find(|p| p.attribute("name") == Some("pe"))
                    .and_then(|p| p.attribute("value")?.parse().ok())
                    .unwrap_or(-1);
                let Some(img) = images.get(&pc.img, deps) else {
                    continue;
                };
                if kind == "parede" || kind == "tapete" {
                    blit(&mut bg, w, h, img, &pc, ox, oy, ow, oh);
                } else {
                    let mut px = vec![None; (ow * oh) as usize];
                    blit(&mut px, ow, oh, img, &pc, 0, 0, ow, oh);
                    objs.push(Obj {
                        name,
                        kind,
                        x: ox,
                        y: oy,
                        w: ow,
                        h: oh,
                        foot,
                        px,
                    });
                }
            }
        }
    }

    // Paleta e pixels comprimidos.
    let mut pal = Pal::new();
    for c in bg.iter().flatten() {
        pal.add(*c);
    }
    for o in &objs {
        for c in o.px.iter().flatten() {
            pal.add(*c);
        }
    }
    let index: HashMap<u32, u16> = pal
        .colors
        .iter()
        .enumerate()
        .skip(1)
        .map(|(i, &c)| (c, i as u16))
        .collect();
    let to_idx = |l: &Layer| -> Vec<u16> {
        l.iter()
            .map(|p| p.map_or(0, |c| index.get(&c).copied().unwrap_or(0)))
            .collect()
    };
    let enc = |l: &Layer| -> Vec<u8> { rle(&to_idx(l)) };
    let (uniq, bg_map) = blocks(&to_idx(&bg), w, h);
    let stem = path.file_stem()?.to_string_lossy().to_string();
    Some(Built {
        name: stem,
        w,
        h,
        tile: tw,
        cols: mw,
        rows: mh,
        camera,
        // Comprimido (deflate): o exe fica bem menor com mapas detalhados.
        bg: miniz_oxide::deflate::compress_to_vec(&rle(&uniq), 9),
        bg_map,
        objs: objs
            .iter()
            .map(|o| {
                (
                    o.name.clone(),
                    o.kind.clone(),
                    o.x,
                    o.y,
                    o.w,
                    o.h,
                    o.foot,
                    enc(&o.px),
                )
            })
            .collect(),
        pal: pal.colors,
        solid,
        points,
        doors,
        highs,
    })
}

/// Código Rust de um mapa (os pixels vão em arquivos ao lado).
fn code(m: &Built, out_dir: &Path) -> String {
    let stem = &m.name;
    let bin = |suffix: &str, data: &[u8]| -> String {
        let f = format!("casa_{stem}_{suffix}.bin");
        std::fs::write(out_dir.join(&f), data).unwrap();
        format!("include_bytes!(concat!(env!(\"OUT_DIR\"), \"/{f}\"))")
    };
    let mut s = String::new();
    let _ = write!(
        s,
        "RoomData {{ name: {stem:?}, w: {}, h: {}, tile: {}, cols: {}, rows: {}, camera: {}, pal: &{:?}, bg: {}, bg_map: &{:?}, solid: &{:?}, objects: &[",
        m.w, m.h, m.tile, m.cols, m.rows, m.camera,
        m.pal,
        bin("fundo", &m.bg),
        m.bg_map,
        m.solid
    );
    for (i, o) in m.objs.iter().enumerate() {
        let _ =
            write!(
            s,
            "ObjData {{ name: {:?}, kind: {:?}, x: {}, y: {}, w: {}, h: {}, foot: {}, px: {} }},",
            o.0, o.1, o.2, o.3, o.4, o.5, o.6,
            bin(&format!("obj{i}"), &o.7)
        );
    }
    s.push_str("], points: &[");
    for (n, x, y) in &m.points {
        let _ = write!(s, "({n:?}, {x}, {y}),");
    }
    s.push_str("], doors: &[");
    for (dest, arrive, x, y, w, h) in &m.doors {
        let _ = write!(
            s,
            "DoorData {{ dest: {dest:?}, arrive: {arrive:?}, x: {x}, y: {y}, w: {w}, h: {h} }},"
        );
    }
    s.push_str("], highs: &[");
    for (x, y, w, h) in &m.highs {
        let _ = write!(s, "({x}, {y}, {w}, {h}),");
    }
    s.push_str("] }");
    s
}

/// Gera `casa.rs` com todos os mapas da pasta. Sem a pasta, nenhum mapa.
pub fn generate(dir: &Path, out: &Path) -> Vec<PathBuf> {
    let mut deps = vec![dir.to_path_buf()];
    let mut images = Images(HashMap::new());
    let mut rooms = Vec::new();
    if let Ok(rd) = std::fs::read_dir(dir) {
        let mut files: Vec<PathBuf> = rd
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().map_or(false, |e| e == "tmx"))
            .collect();
        files.sort();
        for f in files {
            match build_map(&f, &mut deps, &mut images) {
                Some(m) => rooms.push(code(&m, out.parent().unwrap())),
                None => println!("cargo:warning=casinha: não consegui ler {}", f.display()),
            }
        }
    }
    let mut s =
        String::from("// Gerado pelo build.rs a partir de pixelartpack/mapas. Não editar.\n");
    s.push_str("pub static ROOMS: &[RoomData] = &[\n");
    for r in rooms {
        s.push_str(&r);
        s.push_str(",\n");
    }
    s.push_str("];\n");
    std::fs::write(out, s).unwrap();
    deps
}

/// Os móveis do editor do quarto: cada linha de `moveis.txt` é um recorte de
/// uma folha da pasta pixelartpack. Gera `moveis.rs` com a lista e um
/// arquivo com os pixels (paleta única, RLE como nos mapas).
pub fn generate_pieces(list: &Path, sheets: &Path, out: &Path) -> Vec<PathBuf> {
    let mut deps = vec![list.to_path_buf()];
    let mut images = Images(HashMap::new());
    let text = std::fs::read_to_string(list).unwrap_or_default();
    let mut pal: Vec<u32> = vec![0];
    let mut index: HashMap<u32, u16> = HashMap::new();
    let mut px: Vec<u8> = Vec::new();
    let mut code = String::from(
        "// Gerado pelo build.rs a partir de moveis.txt e pixelartpack. Não editar.\n",
    );
    let mut items = String::new();
    let mut missing = 0;
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let f: Vec<&str> = line.split(';').collect();
        if f.len() < 6 {
            continue;
        }
        let num = |i: usize| f[i].trim().parse::<u32>().unwrap_or(0);
        let pc = Piece {
            img: sheets.join(f[0]),
            x: num(1),
            y: num(2),
            w: num(3),
            h: num(4),
        };
        let Some(img) = images.get(&pc.img, &mut deps) else {
            missing += 1;
            continue;
        };
        let (w, h) = (pc.w as i32, pc.h as i32);
        let mut layer: Layer = vec![None; (w * h) as usize];
        blit(&mut layer, w, h, img, &pc, 0, 0, w, h);
        let idx: Vec<u16> = layer
            .iter()
            .map(|p| match p {
                None => 0,
                Some(c) => *index.entry(*c).or_insert_with(|| {
                    pal.push(*c);
                    (pal.len() - 1).min(u16::MAX as usize) as u16
                }),
            })
            .collect();
        let data = rle(&idx);
        let stem = f[0].trim_end_matches(".png");
        let _ = writeln!(
            items,
            "PieceData {{ key: {:?}, cat: b'{}', w: {w}, h: {h}, start: {}, len: {} }},",
            format!("{stem}:{}:{}", pc.x, pc.y),
            f[5].trim().chars().next().unwrap_or('D'),
            px.len(),
            data.len()
        );
        px.extend_from_slice(&data);
    }
    if missing > 0 {
        println!("cargo:warning=móveis: {missing} recortes sem a folha (pasta pixelartpack)");
    }
    let dir = out.parent().unwrap();
    let pal_bytes: Vec<u8> = pal
        .iter()
        .flat_map(|c| [(c >> 16) as u8, (c >> 8) as u8, *c as u8])
        .collect();
    std::fs::write(dir.join("moveis_pal.bin"), pal_bytes).unwrap();
    std::fs::write(dir.join("moveis_px.bin"), &px).unwrap();
    code.push_str(
        "pub static PIECE_PAL: &[u8] = include_bytes!(concat!(env!(\"OUT_DIR\"), \"/moveis_pal.bin\"));\n\
         pub static PIECE_PX: &[u8] = include_bytes!(concat!(env!(\"OUT_DIR\"), \"/moveis_px.bin\"));\n\
         pub static PIECES: &[PieceData] = &[\n",
    );
    code.push_str(&items);
    code.push_str("];\n");
    std::fs::write(out, code).unwrap();
    deps
}

/// Os monstros comprados (pixelartpack/Monsters/Monsters/<nome>/rotations,
/// uma imagem para cada uma das 8 direções). Cada um é cortado no menor
/// retângulo que cabe todas as direções, com os pés embaixo no meio. Gera
/// `monstros.rs` (paleta única e RLE, como os móveis). Sem a pasta, nenhum.
pub fn generate_mobs(dir: &Path, out: &Path) -> Vec<PathBuf> {
    const NAMES: [&str; 6] = ["slime", "goblin", "skeleton", "zombie", "ogre", "monster"];
    const DIRS: [&str; 8] = [
        "east",
        "south-east",
        "south",
        "south-west",
        "west",
        "north-west",
        "north",
        "north-east",
    ];
    let mut deps = vec![dir.to_path_buf()];
    let mut pal: Vec<u32> = vec![0];
    let mut index: HashMap<u32, u16> = HashMap::new();
    let mut px: Vec<u8> = Vec::new();
    let mut items = String::new();
    for name in NAMES {
        let imgs: Vec<Option<Img>> = DIRS
            .iter()
            .map(|d| {
                let p = dir.join(name).join("rotations").join(format!("{d}.png"));
                deps.push(p.clone());
                decode(&p)
            })
            .collect();
        if imgs.iter().any(|i| i.is_none()) {
            continue;
        }
        let imgs: Vec<Img> = imgs.into_iter().flatten().collect();
        // Retângulo que cabe todas as direções.
        let (mut x0, mut y0, mut x1, mut y1) = (u32::MAX, u32::MAX, 0, 0);
        for im in &imgs {
            for y in 0..im.h {
                for x in 0..im.w {
                    if im.rgba[((y * im.w + x) * 4 + 3) as usize] >= 128 {
                        x0 = x0.min(x);
                        y0 = y0.min(y);
                        x1 = x1.max(x);
                        y1 = y1.max(y);
                    }
                }
            }
        }
        if x1 < x0 {
            continue;
        }
        let (w, h) = (x1 - x0 + 1, y1 - y0 + 1);
        for (k, im) in imgs.iter().enumerate() {
            let mut idx = Vec::with_capacity((w * h) as usize);
            for y in y0..=y1 {
                for x in x0..=x1 {
                    let i = ((y * im.w + x) * 4) as usize;
                    let p = &im.rgba[i..i + 4];
                    idx.push(if p[3] < 128 {
                        0
                    } else {
                        let c = (p[0] as u32) << 16 | (p[1] as u32) << 8 | p[2] as u32;
                        *index.entry(c).or_insert_with(|| {
                            pal.push(c);
                            (pal.len() - 1).min(u16::MAX as usize) as u16
                        })
                    });
                }
            }
            let data = rle(&idx);
            let _ = writeln!(
                items,
                "MobSprite {{ name: {name:?}, dir: {k}, w: {w}, h: {h}, start: {}, len: {} }},",
                px.len(),
                data.len()
            );
            px.extend_from_slice(&data);
        }
    }
    let dirp = out.parent().unwrap();
    let pal_bytes: Vec<u8> = pal
        .iter()
        .flat_map(|c| [(c >> 16) as u8, (c >> 8) as u8, *c as u8])
        .collect();
    std::fs::write(dirp.join("monstros_pal.bin"), pal_bytes).unwrap();
    std::fs::write(dirp.join("monstros_px.bin"), &px).unwrap();
    let mut code =
        String::from("// Gerado pelo build.rs a partir de pixelartpack/Monsters. Não editar.\n");
    code.push_str(
        "pub static MOB_PAL: &[u8] = include_bytes!(concat!(env!(\"OUT_DIR\"), \"/monstros_pal.bin\"));\n\
         pub static MOB_PX: &[u8] = include_bytes!(concat!(env!(\"OUT_DIR\"), \"/monstros_px.bin\"));\n\
         pub static MOB_SPRITES: &[MobSprite] = &[\n",
    );
    code.push_str(&items);
    code.push_str("];\n");
    std::fs::write(out, code).unwrap();
    deps
}
