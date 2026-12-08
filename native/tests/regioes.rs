// As regiões grandes da bifurcação da floresta (deserto, e depois pântano e
// praia) e o nado: na água o gato entra nadando, mais devagar, sem bater.
use prismo::casa::{self, House};

fn input(dx: f64, dy: f64) -> casa::Input {
    casa::Input {
        dx,
        dy,
        ..Default::default()
    }
}

fn has(name: &str) -> bool {
    casa::available() && House::map_exists("floresta") && House::map_exists(name)
}

/// Anda até a passagem para `dest` pelo caminho livre (sem monstros).
fn walk_through(h: &mut House, dest: &str) {
    let from = h.place();
    let d = h
        .doors()
        .into_iter()
        .find(|d| d.dest == dest)
        .unwrap_or_else(|| panic!("{from} não tem passagem para {dest}"));
    let (tx, ty) = ((d.x + d.w / 2) as f64, (d.y + d.h / 2) as f64);
    let goal = h.room.nearest_free(tx, ty).unwrap();
    let mut pts = h
        .room
        .path(h.cat.x, h.cat.y, goal)
        .unwrap_or_else(|| panic!("sem caminho em {from} até a passagem para {dest}"));
    pts.push((tx, ty));
    let mut i = 0;
    for _ in 0..30000 {
        if h.place() != from {
            return;
        }
        h.mobs.clear();
        let (px, py) = pts[i.min(pts.len() - 1)];
        let (dx, dy) = (px - h.cat.x, py - h.cat.y);
        let dist = dx.hypot(dy);
        if dist < 3.0 && i < pts.len() - 1 {
            i += 1;
            continue;
        }
        let k = dist.max(1e-6);
        h.step(1.0 / 60.0, &input(dx / k, dy / k));
    }
    panic!(
        "não chegou de {from} até {dest}: gato em ({:.0}, {:.0})",
        h.cat.x, h.cat.y
    );
}

#[test]
fn floresta_ao_deserto_e_de_volta() {
    if !has("deserto") {
        eprintln!("sem o mapa do deserto neste build: pulando");
        return;
    }
    prismo::rng::seed(3);
    let mut h = House::new().unwrap();
    h.set_manual(true);
    assert!(h.go_to("floresta", "de_jardim"));
    walk_through(&mut h, "deserto");
    assert_eq!(h.place(), "deserto");
    // É grande (sem subterrâneo) e tem monstros do deserto.
    assert!(h.room.data.w >= 160 * 16 && h.room.data.h >= 120 * 16);
    assert!(!h.mobs.is_empty(), "sem monstros no deserto");
    for m in &h.mobs {
        assert!(
            (h.room.open_at(m.x.round() as i32, m.y.round() as i32)
                || (m.kind.is_seixo() && h.room.water_at(m.x, m.y))),
            "{:?} preso",
            m.kind
        );
        assert_eq!(m.kind.regiao(), "Deserto");
    }
    assert!(h.room.has_water(), "o oásis tem água de nadar");
    // A vila no nordeste tem gente (o mercador e os moradores).
    assert!(!h.povo.is_empty(), "a vila do deserto está vazia");
    walk_through(&mut h, "floresta");
    assert_eq!(h.place(), "floresta");
}

/// Um ponto de água com chão seco perto (a margem), no mapa atual.
fn margem(h: &House) -> ((f64, f64), (f64, f64)) {
    let d = h.room.data;
    for y in (40..d.h - 40).step_by(8) {
        for x in (40..d.w - 40).step_by(8) {
            let (fx, fy) = (x as f64, y as f64);
            if !h.room.open_at(x, y) {
                continue;
            }
            // seco aqui; água 40 px à direita, toda a faixa no meio livre
            let w = (fx + 40.0, fy);
            // (água larga dali para a frente, não uma pontinha)
            if (0..=100).all(|k| h.room.water_at(w.0 + k as f64, w.1))
                && (0..=140).all(|k| h.room.swim_open_at(x + k, y))
                && (-24..=24).all(|k| h.room.water_at(w.0 + 30.0, w.1 + k as f64))
            {
                return ((fx, fy), w);
            }
        }
    }
    panic!("sem margem de água no mapa");
}

#[test]
fn gato_nada_no_oasis() {
    if !has("deserto") {
        return;
    }
    let mut h = House::new().unwrap();
    h.set_manual(true);
    assert!(h.go_to("deserto", "de_floresta"));
    h.mobs.clear();
    let ((x, y), _) = margem(&h);
    h.cat.x = x;
    h.cat.y = y;
    assert!(!h.cat.swim);
    // Anda para a direita: entra na água nadando.
    let mut swam = 0;
    let mut max_v = 0.0f64;
    for _ in 0..90 {
        h.mobs.clear();
        h.step(1.0 / 60.0, &input(1.0, 0.0));
        if h.cat.swim {
            swam += 1;
            // (o embalo de quem vinha andando some em poucos quadros)
            if swam > 4 {
                max_v = max_v.max(h.cat.speed());
            }
        }
    }
    assert!(swam > 20, "não entrou na água ({swam} quadros nadando)");
    assert!(h.room.water_at(h.cat.x, h.cat.y));
    assert!(
        max_v <= casa::SWIM_SPEED + 0.5,
        "nadando rápido demais: {max_v}"
    );
    // Na água não bate nem rola.
    let atk = casa::Input {
        attack: true,
        roll: true,
        ..Default::default()
    };
    h.step(1.0 / 60.0, &atk);
    assert!(h.cat.swim);
    assert_eq!(h.cat.atk, 0.0);
    assert_eq!(h.cat.roll, 0.0);
    // Volta para a margem: sai da água e anda normal.
    for _ in 0..120 {
        h.mobs.clear();
        h.step(1.0 / 60.0, &input(-1.0, 0.0));
        if !h.cat.swim {
            break;
        }
    }
    assert!(
        !h.cat.swim,
        "não saiu da água: gato em ({:.0}, {:.0}), margem em ({x:.0}, {y:.0}), v {:.1}",
        h.cat.x, h.cat.y, h.cat.vx
    );
}

#[test]
fn quem_anda_no_chao_nao_entra_na_agua() {
    if !has("deserto") {
        return;
    }
    let mut h = House::new().unwrap();
    h.set_manual(true);
    assert!(h.go_to("deserto", "de_floresta"));
    let (_, (wx, wy)) = margem(&h);
    // Água: aberta para nadar, fechada para monstros, povo e caminhos.
    assert!(h.room.swim_open_at(wx as i32, wy as i32));
    assert!(!h.room.open_at(wx as i32, wy as i32));
    // Flecha passa por cima da água.
    assert!(!h.room.blocks_point(wx, wy));
}

/// Filminho do gato entrando no oásis e nadando (NADO_FILME=<pasta>).
#[test]
fn filme_nado() {
    let Ok(dir) = std::env::var("NADO_FILME") else {
        return;
    };
    if !has("deserto") {
        return;
    }
    let mut h = House::new().unwrap();
    h.set_manual(true);
    assert!(h.go_to("deserto", "de_floresta"));
    let ((x, y), _) = margem(&h);
    h.cat.x = x - 20.0;
    h.cat.y = y;
    let pal = [0xf08a2cu32; 3];
    let look = casa::Look {
        table: prismo::layout::Table::simple(),
        pal: &pal,
        scale: 2,
    };
    let script = [
        (0.5, (0.0, 0.0)),
        (2.2, (1.0, 0.0)),
        (1.4, (0.0, 0.0)),
        (1.6, (0.7, 0.7)),
        (1.6, (-1.0, 0.0)),
        (2.0, (-1.0, -0.2)),
        (0.6, (0.0, 0.0)),
    ];
    let mut buf = Vec::new();
    let mut n = 0;
    for (secs, (dx, dy)) in script {
        for _ in 0..(secs * 30.0) as i32 {
            h.mobs.clear();
            h.step(1.0 / 30.0, &input(dx, dy));
            let (_, _, w, hh) = h.view();
            casa::render_view(&h.room, Some(&h.cat), &look, h.view(), &mut buf);
            casa::render_fx(&h, &mut buf);
            let mut s = format!("P6 {w} {hh} 255\n").into_bytes();
            for p in &buf {
                s.extend_from_slice(&[(p >> 16) as u8, (p >> 8) as u8, *p as u8]);
            }
            std::fs::write(format!("{dir}/f{n:04}.ppm"), s).unwrap();
            n += 1;
        }
    }
}

#[test]
fn floresta_ao_pantano_e_de_volta() {
    if !has("pantano") {
        eprintln!("sem o mapa do pântano neste build: pulando");
        return;
    }
    prismo::rng::seed(5);
    let mut h = House::new().unwrap();
    h.set_manual(true);
    assert!(h.go_to("floresta", "de_jardim"));
    walk_through(&mut h, "pantano");
    assert_eq!(h.place(), "pantano");
    assert!(h.room.data.w >= 160 * 16 && h.room.data.h >= 120 * 16);
    assert!(!h.mobs.is_empty(), "sem monstros no pântano");
    for m in &h.mobs {
        assert!(
            (h.room.open_at(m.x.round() as i32, m.y.round() as i32)
                || (m.kind.is_seixo() && h.room.water_at(m.x, m.y))),
            "{:?} preso",
            m.kind
        );
        assert_eq!(m.kind.regiao(), "Pântano");
    }
    assert!(h.room.has_water(), "o brejo tem água funda de nadar");
    assert!(!h.povo.is_empty(), "a vila de palafitas está vazia");
    walk_through(&mut h, "floresta");
    assert_eq!(h.place(), "floresta");
}

#[test]
fn gato_nada_no_brejo() {
    if !has("pantano") {
        return;
    }
    let mut h = House::new().unwrap();
    h.set_manual(true);
    assert!(h.go_to("pantano", "de_floresta"));
    h.mobs.clear();
    let ((x, y), _) = margem(&h);
    h.cat.x = x;
    h.cat.y = y;
    let mut swam = 0;
    for _ in 0..90 {
        h.mobs.clear();
        h.step(1.0 / 60.0, &input(1.0, 0.0));
        swam += h.cat.swim as i32;
    }
    assert!(swam > 20, "não entrou na água ({swam} quadros nadando)");
}

#[test]
fn floresta_a_praia_e_de_volta() {
    if !has("praia") {
        eprintln!("sem o mapa da praia neste build: pulando");
        return;
    }
    prismo::rng::seed(7);
    let mut h = House::new().unwrap();
    h.set_manual(true);
    assert!(h.go_to("floresta", "de_jardim"));
    walk_through(&mut h, "praia");
    assert_eq!(h.place(), "praia");
    // O arquipélago é o maior mapa de todos.
    assert!(h.room.data.w >= 200 * 16 && h.room.data.h >= 140 * 16);
    assert!(!h.mobs.is_empty(), "sem monstros na praia");
    for m in &h.mobs {
        assert!(
            (h.room.open_at(m.x.round() as i32, m.y.round() as i32)
                || (m.kind.is_seixo() && h.room.water_at(m.x, m.y))),
            "{:?} preso",
            m.kind
        );
        assert_eq!(m.kind.regiao(), "Praia");
    }
    assert!(!h.povo.is_empty(), "a vila dos pescadores está vazia");
    walk_through(&mut h, "floresta");
    assert_eq!(h.place(), "floresta");
}

/// Nadando, o gato chega da vila até a ilha mais longe (a oeste).
#[test]
fn gato_nada_ate_as_ilhas() {
    if !has("praia") {
        return;
    }
    let mut h = House::new().unwrap();
    h.set_manual(true);
    assert!(h.go_to("praia", "de_floresta"));
    let r = &h.room;
    let d = r.data;
    // Busca em largura pelos blocos onde o gato cabe (andando ou nadando).
    let (cols, rows) = (d.cols as usize, d.rows as usize);
    let ok = |c: usize, l: usize| r.swim_open_at(c as i32 * 16 + 8, l as i32 * 16 + 8);
    let start = ((h.cat.x / 16.0) as usize, (h.cat.y / 16.0) as usize);
    let mut seen = vec![false; cols * rows];
    let mut q = std::collections::VecDeque::from([start]);
    seen[start.1 * cols + start.0] = true;
    let mut ilhas_longe = 0;
    while let Some((c, l)) = q.pop_front() {
        if c < 40 && r.open_at(c as i32 * 16 + 8, l as i32 * 16 + 8) {
            ilhas_longe += 1;
        }
        for (dc, dl) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
            let (nc, nl) = (c as i32 + dc, l as i32 + dl);
            if nc < 0 || nl < 0 || nc >= cols as i32 || nl >= rows as i32 {
                continue;
            }
            let (nc, nl) = (nc as usize, nl as usize);
            if !seen[nl * cols + nc] && ok(nc, nl) {
                seen[nl * cols + nc] = true;
                q.push_back((nc, nl));
            }
        }
    }
    assert!(
        ilhas_longe > 200,
        "não dá para chegar nadando às ilhas do oeste ({ilhas_longe} blocos)"
    );
}

#[test]
fn gato_nada_no_mar() {
    if !has("praia") {
        return;
    }
    let mut h = House::new().unwrap();
    h.set_manual(true);
    assert!(h.go_to("praia", "de_floresta"));
    h.mobs.clear();
    let ((x, y), _) = margem(&h);
    h.cat.x = x;
    h.cat.y = y;
    let mut swam = 0;
    for _ in 0..90 {
        h.mobs.clear();
        h.step(1.0 / 60.0, &input(1.0, 0.0));
        swam += h.cat.swim as i32;
    }
    assert!(swam > 20, "não entrou no mar ({swam} quadros nadando)");
}

/// Toda água do jogo é de nadar: o rio de Rivera, o laguinho do jardim e
/// do quintal, os riachos da floresta e o lago da caverna.
#[test]
fn toda_agua_da_para_nadar() {
    if !casa::available() {
        return;
    }
    for (mapa, chegada) in [
        ("rivera", "portao"),
        ("jardim", "de_floresta"),
        ("quintal", "de_hall"),
        ("floresta", "de_jardim"),
        ("caverna", "entrada"),
    ] {
        if !House::map_exists(mapa) {
            continue;
        }
        let mut h = House::new().unwrap();
        h.set_manual(true);
        assert!(h.go_to(mapa, chegada), "não foi para {mapa}");
        assert!(h.room.has_water(), "{mapa} sem água de nadar");
    }
}
