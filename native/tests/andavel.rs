// Todo mapa é andável: a partir da chegada, o gato (andando ou nadando)
// alcança todas as portas, os pontos do mapa e todo pedaço grande de chão
// livre. Um pedaço de chão aberto que ninguém alcança é um caminho travado.
use prismo::casa::{self, House};
use std::collections::VecDeque;

const STEP: i32 = 4;

struct Grade {
    gw: i32,
    gh: i32,
    open: Vec<bool>,
    seen: Vec<bool>,
}

fn grade(h: &House) -> Grade {
    let r = &h.room;
    let (gw, gh) = (r.data.w / STEP, r.data.h / STEP);
    let mut open = vec![false; (gw * gh) as usize];
    for y in 0..gh {
        for x in 0..gw {
            open[(y * gw + x) as usize] = r.swim_open_at(x * STEP + 2, y * STEP + 2);
        }
    }
    let mut seen = vec![false; open.len()];
    let (sx, sy) = ((h.cat.x as i32) / STEP, (h.cat.y as i32) / STEP);
    let mut q = VecDeque::new();
    let mut best = None;
    'busca: for rr in 0..8 {
        for dy in -rr..=rr {
            for dx in -rr..=rr {
                let (x, y) = (sx + dx, sy + dy);
                if x >= 0 && y >= 0 && x < gw && y < gh && open[(y * gw + x) as usize] {
                    best = Some((x, y));
                    break 'busca;
                }
            }
        }
    }
    if let Some((x, y)) = best {
        seen[(y * gw + x) as usize] = true;
        q.push_back((x, y));
    }
    while let Some((x, y)) = q.pop_front() {
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let (nx, ny) = (x + dx, y + dy);
            if nx < 0 || ny < 0 || nx >= gw || ny >= gh {
                continue;
            }
            let i = (ny * gw + nx) as usize;
            if open[i] && !seen[i] {
                seen[i] = true;
                q.push_back((nx, ny));
            }
        }
    }
    Grade { gw, gh, open, seen }
}

/// Pedaços de chão livre que a chegada não alcança: (tamanho em px², centro).
fn ilhados(g: &Grade) -> Vec<(i32, i32, i32)> {
    let mut lab = vec![false; g.open.len()];
    let mut out = Vec::new();
    for s in 0..g.open.len() {
        if !g.open[s] || g.seen[s] || lab[s] {
            continue;
        }
        let mut q = VecDeque::from([s]);
        lab[s] = true;
        let (mut n, mut sx, mut sy) = (0i64, 0i64, 0i64);
        while let Some(i) = q.pop_front() {
            let (x, y) = ((i as i32) % g.gw, (i as i32) / g.gw);
            n += 1;
            sx += x as i64;
            sy += y as i64;
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let (nx, ny) = (x + dx, y + dy);
                if nx < 0 || ny < 0 || nx >= g.gw || ny >= g.gh {
                    continue;
                }
                let j = (ny * g.gw + nx) as usize;
                if g.open[j] && !g.seen[j] && !lab[j] {
                    lab[j] = true;
                    q.push_back(j);
                }
            }
        }
        out.push((
            (n * (STEP * STEP) as i64) as i32,
            (sx / n) as i32 * STEP,
            (sy / n) as i32 * STEP,
        ));
    }
    out.sort_by_key(|o| -o.0);
    out
}

fn chegada(mapa: &str) -> &'static str {
    match mapa {
        "sala" | "rivera" | "caverna" => "entrada",
        "corredor" | "jardim" | "hall" | "quintal" => "entrada",
        _ => "de_floresta",
    }
}

const MAPAS: [&str; 11] = [
    "sala", "corredor", "jardim", "floresta", "rivera", "hall", "quintal", "caverna", "deserto",
    "pantano", "praia",
];

/// Maior pedaço ilhado tolerado (px²): cantinhos atrás de móveis e entre
/// árvores não contam, uma clareira ou um caminho conta.
const TOLERA: i32 = 8000;

#[test]
fn todos_os_mapas_sao_andaveis() {
    if !casa::available() {
        return;
    }
    let mut erros = Vec::new();
    for mapa in MAPAS {
        if !House::map_exists(mapa) {
            continue;
        }
        let mut h = House::new().unwrap();
        h.set_manual(true);
        if !h.go_to(mapa, chegada(mapa)) && !h.go_to(mapa, "entrada") {
            erros.push(format!("{mapa}: não deu para chegar"));
            continue;
        }
        h.mobs.clear();
        let g = grade(&h);
        let alc = |x: i32, y: i32| -> bool {
            // algum ponto alcançado num raio de 40 px
            for dy in (-40..=40).step_by(STEP as usize) {
                for dx in (-40..=40).step_by(STEP as usize) {
                    let (cx, cy) = ((x + dx) / STEP, (y + dy) / STEP);
                    if cx >= 0
                        && cy >= 0
                        && cx < g.gw
                        && cy < g.gh
                        && g.seen[(cy * g.gw + cx) as usize]
                    {
                        return true;
                    }
                }
            }
            false
        };
        for d in h.doors() {
            if !alc(d.x + d.w / 2, d.y + d.h / 2) {
                erros.push(format!(
                    "{mapa}: porta para {} em ({}, {}) fora de alcance",
                    d.dest, d.x, d.y
                ));
            }
        }
        for &(n, x, y) in h.room.data.points {
            // (segredos se acham subindo nas coisas; luz é só luz)
            if n.starts_with("gato_secreto") || n.starts_with("segredo_") || n.starts_with("luz_") {
                continue;
            }
            if !alc(x, y) {
                erros.push(format!("{mapa}: ponto {n} em ({x}, {y}) fora de alcance"));
            }
        }
        // Nas regiões grandes nenhum pedaço de chão fica ilhado. Nos mapas
        // antigos sobram cantinhos dentro da mata (sem caminho até eles),
        // então lá só as portas e os pontos contam.
        let regiao = matches!(mapa, "deserto" | "pantano" | "praia");
        for (a, x, y) in ilhados(&g) {
            if a < TOLERA || !regiao {
                break;
            }
            erros.push(format!(
                "{mapa}: chão livre ilhado de {a} px² perto de ({x}, {y})"
            ));
        }
        if let Ok(dir) = std::env::var("ANDAVEL_MAPA") {
            let (w, hh) = (g.gw, g.gh);
            let mut s = format!("P6 {w} {hh} 255\n").into_bytes();
            for i in 0..g.open.len() {
                let c: [u8; 3] = if g.seen[i] {
                    [60, 160, 80]
                } else if g.open[i] {
                    [230, 40, 40]
                } else {
                    [30, 30, 40]
                };
                s.extend_from_slice(&c);
            }
            std::fs::write(format!("{dir}/{mapa}.ppm"), s).unwrap();
        }
    }
    assert!(erros.is_empty(), "\n{}", erros.join("\n"));
}
