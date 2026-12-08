// O caminho de casa até a floresta: quarto → corredor → jardim → floresta
// (→ Rivera), os monstros e o desmaio que leva de volta para casa.
use prismo::casa::{self, House, Room};
use prismo::monstros::{Kind, Mob};

fn input(dx: f64, dy: f64) -> casa::Input {
    casa::Input {
        dx,
        dy,
        ..Default::default()
    }
}

fn has_world() -> bool {
    casa::available()
        && House::map_exists("corredor")
        && House::map_exists("jardim")
        && House::map_exists("floresta")
}

/// Anda (controlado, seguindo o caminho livre) até a passagem para `dest`
/// e devolve quantos passos levou. Falha se não chegar.
fn walk_through(h: &mut House, dest: &str) -> usize {
    walk_rec(h, dest, true, &mut |_| {})
}

/// Como `walk_through`, chamando `rec` a cada passo; `clear` tira os
/// monstros do caminho.
fn walk_rec(h: &mut House, dest: &str, clear: bool, rec: &mut dyn FnMut(&House)) -> usize {
    let from = h.place();
    let d = h
        .doors()
        .into_iter()
        .find(|d| d.dest == dest)
        .unwrap_or_else(|| panic!("{from} não tem passagem para {dest}"));
    let (tx, ty) = ((d.x + d.w / 2) as f64, (d.y + d.h / 2) as f64);
    let goal = h.room.nearest_free(tx, ty).unwrap();
    let path = h
        .room
        .path(h.cat.x, h.cat.y, goal)
        .unwrap_or_else(|| panic!("sem caminho em {from} até a passagem para {dest}"));
    let mut pts: Vec<(f64, f64)> = path;
    pts.push((tx, ty));
    let mut i = 0;
    for step in 0..20000 {
        if h.place() != from {
            return step;
        }
        if clear {
            h.mobs.clear();
        }
        let (px, py) = pts[i.min(pts.len() - 1)];
        let (dx, dy) = (px - h.cat.x, py - h.cat.y);
        let dist = dx.hypot(dy);
        if dist < 3.0 && i < pts.len() - 1 {
            i += 1;
            continue;
        }
        let k = dist.max(1e-6);
        h.step(1.0 / 60.0, &input(dx / k, dy / k));
        rec(h);
    }
    panic!(
        "não chegou na passagem de {from} para {dest}: gato em ({:.0}, {:.0})",
        h.cat.x, h.cat.y
    );
}

#[test]
fn de_casa_ate_rivera_pela_floresta() {
    if !has_world() {
        eprintln!("sem os mapas do mundo neste build: pulando");
        return;
    }
    prismo::rng::seed(11);
    let mut h = House::new().unwrap();
    h.set_manual(true);
    assert_eq!(h.place(), "sala");
    // Sai do quarto pela esquerda.
    walk_through(&mut h, "corredor");
    assert_eq!(h.place(), "corredor");
    assert!(h.in_city(), "fora de casa, o quarto fica guardado");
    walk_through(&mut h, "jardim");
    assert_eq!(h.place(), "jardim");
    walk_through(&mut h, "floresta");
    assert_eq!(h.place(), "floresta");
    // Na floresta tem monstros, nos lugares livres.
    assert!(
        h.mobs.len() >= 10 && h.mobs.len() <= 24,
        "{} monstros",
        h.mobs.len()
    );
    for m in &h.mobs {
        assert!(
            (h.room.open_at(m.x.round() as i32, m.y.round() as i32)
                || (m.kind.is_seixo() && h.room.water_at(m.x, m.y))),
            "{:?} preso",
            m.kind
        );
    }
    if House::has_city() {
        walk_through(&mut h, "rivera");
        assert_eq!(h.place(), "rivera");
        // E o portão de Rivera leva de volta à floresta.
        walk_through(&mut h, "floresta");
        assert_eq!(h.place(), "floresta");
        walk_through(&mut h, "jardim");
    } else {
        walk_through(&mut h, "jardim");
    }
    walk_through(&mut h, "corredor");
    walk_through(&mut h, "sala");
    assert_eq!(h.place(), "sala");
    assert!(!h.in_city());
    assert!(h.mobs.is_empty());
}

#[test]
fn caminho_fechado_avisa() {
    if !has_world() {
        return;
    }
    let mut h = House::new().unwrap();
    h.set_manual(true);
    assert!(h.go_to("floresta", "de_jardim"));
    h.mobs.clear();
    // (a praia, o pântano e o deserto já têm mapa: o aviso só vale para
    // uma saída que ainda não leva a lugar nenhum)
    let Some(d) = h.doors().into_iter().find(|d| !House::map_exists(&d.dest)) else {
        return;
    };
    let dest = d.dest.clone();
    h.cat.x = (d.x + d.w / 2) as f64;
    h.cat.y = (d.y + d.h / 2) as f64;
    for _ in 0..40 {
        h.step(1.0 / 60.0, &input(0.0, 0.0));
    }
    assert_eq!(h.place(), "floresta");
    let (t, _) = h.notice.clone().expect("sem aviso");
    assert!(!t.is_empty(), "{t} ({dest})");
}

/// Põe um monstro encostado no gato (num lugar livre da floresta).
fn face_mob(kind: Kind) -> House {
    let mut h = House::new().unwrap();
    h.set_manual(true);
    assert!(h.go_to("floresta", "de_jardim"));
    h.mobs.clear();
    let mut m = Mob::new(kind, h.cat.x + 4.0, h.cat.y);
    m.state = prismo::monstros::State::Chase;
    h.mobs.push(m);
    h
}

#[test]
fn cada_monstro_tira_um_tanto() {
    if !has_world() {
        return;
    }
    prismo::rng::seed(5);
    // Gosma: meia seta.
    let mut h = face_mob(Kind::Gosma);
    h.mobs[0].z = 0.0;
    for _ in 0..30 {
        h.step(1.0 / 60.0, &input(0.0, 0.0));
        if h.hud.cracked || h.hud.lives < casa::MAX_LIVES {
            break;
        }
    }
    assert_eq!(h.hud.lives, casa::MAX_LIVES);
    assert!(h.hud.cracked, "gosma tira meia seta");
    // Golem: duas setas.
    let mut h = face_mob(Kind::Golem);
    h.mobs[0].hit(h.cat.x - 30.0, h.cat.y, 0.0); // acorda
    h.mobs[0].inv = 0.0;
    h.mobs[0].state = prismo::monstros::State::Dash;
    h.mobs[0].t = 0.3;
    h.mobs[0].x = h.cat.x + 3.0;
    h.mobs[0].y = h.cat.y;
    for _ in 0..10 {
        h.step(1.0 / 60.0, &input(0.0, 0.0));
        if h.hud.lives < casa::MAX_LIVES {
            break;
        }
    }
    assert_eq!(h.hud.lives, casa::MAX_LIVES - 2, "golem tira duas setas");
    // Depois de apanhar, um tempinho sem apanhar de novo.
    assert!(h.hit_cool > 0.0);
}

#[test]
fn escudo_e_rolada_protegem() {
    if !has_world() {
        return;
    }
    let mut h = face_mob(Kind::Javali);
    for _ in 0..30 {
        let inp = casa::Input {
            guard: true,
            ..Default::default()
        };
        h.step(1.0 / 60.0, &inp);
    }
    assert_eq!(h.hud.lives, casa::MAX_LIVES);
    assert!(!h.hud.cracked);
}

#[test]
fn espada_derruba_a_gosma() {
    if !has_world() {
        return;
    }
    prismo::rng::seed(9);
    let mut h = face_mob(Kind::Gosma);
    h.mobs[0].x = h.cat.x + 14.0;
    h.mobs[0].y = h.cat.y;
    h.hit_cool = 100.0; // o gato não apanha neste teste
    for k in 0..240 {
        let m = h.mobs.first().map(|m| (m.x, m.y));
        let Some((mx, my)) = m else { break };
        let inp = casa::Input {
            attack: k % 20 == 0,
            look: Some((mx - h.cat.x, my - 10.0 - h.cat.y)),
            ..Default::default()
        };
        h.step(1.0 / 60.0, &inp);
    }
    assert!(h.mobs.is_empty(), "a gosma sobreviveu");
}

#[test]
fn desmaia_e_acorda_em_casa() {
    if !has_world() {
        return;
    }
    let mut h = face_mob(Kind::Esqueleto);
    h.hud.lives = 1;
    h.mobs[0].state = prismo::monstros::State::Dash;
    h.mobs[0].t = 0.3;
    for _ in 0..30 {
        h.step(1.0 / 60.0, &input(0.0, 0.0));
        if h.place() == "sala" {
            break;
        }
    }
    assert_eq!(h.place(), "sala");
    assert_eq!(h.hud.lives, casa::MAX_LIVES);
    assert!(h.notice.as_ref().unwrap().0.contains("casa"));
    assert!(h.mobs.is_empty());
}

#[test]
fn monstros_cada_um_do_seu_jeito() {
    if !has_world() {
        return;
    }
    prismo::rng::seed(3);
    let mut h = House::new().unwrap();
    h.set_manual(true);
    assert!(h.go_to("floresta", "de_jardim"));
    // Ninguém atravessa árvore nem barranco, com ou sem o gato por perto.
    let kinds: Vec<Kind> = h.mobs.iter().map(|m| m.kind).collect();
    assert!(kinds.contains(&Kind::Gosma) && kinds.contains(&Kind::Javali));
    h.hit_cool = 1e9;
    for k in 0..1800 {
        // o gato vai para perto de cada monstro, um de cada vez
        let i = (k / 120) % h.mobs.len().max(1);
        if let Some(m) = h.mobs.get(i) {
            let (mx, my) = (m.x, m.y);
            let c = h.room.nearest_free(mx + 40.0, my).unwrap();
            let (cx, cy) = Room::center(c);
            if k % 120 == 0 {
                h.cat.x = cx;
                h.cat.y = cy;
            }
        }
        h.step(1.0 / 60.0, &input(0.0, 0.0));
        for m in &h.mobs {
            assert!(
                (h.room.open_at(m.x.round() as i32, m.y.round() as i32)
                    || (m.kind.is_seixo() && h.room.water_at(m.x, m.y))),
                "{:?} entrou em parede em ({:.0}, {:.0})",
                m.kind,
                m.x,
                m.y
            );
        }
    }
}

/// Prévia: MUNDO_FILME=pasta grava os quadros (ppm) do caminho.
#[test]
#[ignore]
fn filme_mundo() {
    let Ok(dir) = std::env::var("MUNDO_FILME") else {
        return;
    };
    prismo::rng::seed(5);
    let mut h = House::new().unwrap();
    h.set_manual(true);
    let pal = [0xf08a2cu32; 3];
    let look = casa::Look {
        table: prismo::layout::Table::simple(),
        pal: &pal,
        scale: 2,
    };
    let mut buf = Vec::new();
    let mut n = 0usize;
    let mut tick = 0usize;
    let mut rec = |h: &House| {
        tick += 1;
        if tick % 2 == 1 {
            return;
        }
        let (_, _, w, hh) = h.view();
        casa::render_world(h, &look, &mut buf);
        casa::render_fx(h, &mut buf);
        let mut s = format!("P6 {w} {hh} 255\n").into_bytes();
        for p in &buf {
            s.extend_from_slice(&[(p >> 16) as u8, (p >> 8) as u8, *p as u8]);
        }
        std::fs::write(format!("{dir}/f{n:04}.ppm"), s).unwrap();
        n += 1;
    };
    walk_rec(&mut h, "corredor", true, &mut rec);
    walk_rec(&mut h, "jardim", true, &mut rec);
    walk_rec(&mut h, "floresta", true, &mut rec);
    // Na floresta: vai atrás do monstro mais perto e briga.
    let mut path: Vec<(f64, f64)> = Vec::new();
    for k in 0..60 * 14 {
        if h.place() != "floresta" {
            break;
        }
        let near = h.mobs.iter().map(|m| (m.x, m.y)).min_by(|a, b| {
            let da = (a.0 - h.cat.x).hypot(a.1 - h.cat.y);
            let db = (b.0 - h.cat.x).hypot(b.1 - h.cat.y);
            da.total_cmp(&db)
        });
        let Some((mx, my)) = near else { break };
        let d = (mx - h.cat.x).hypot(my - h.cat.y);
        let inp = if d < 22.0 {
            casa::Input {
                attack: k % 14 == 0,
                guard: k % 90 > 70,
                look: Some((mx - h.cat.x, my - 10.0 - h.cat.y)),
                ..Default::default()
            }
        } else {
            if k % 30 == 0 || path.is_empty() {
                path = h
                    .room
                    .nearest_free(mx, my)
                    .and_then(|g| h.room.path(h.cat.x, h.cat.y, g))
                    .unwrap_or_default();
            }
            while path.len() > 1 && (path[0].0 - h.cat.x).hypot(path[0].1 - h.cat.y) < 4.0 {
                path.remove(0);
            }
            let (px, py) = path.first().copied().unwrap_or((mx, my));
            let (dx, dy) = (px - h.cat.x, py - h.cat.y);
            let q = dx.hypot(dy).max(1e-6);
            input(dx / q, dy / q)
        };
        h.step(1.0 / 60.0, &inp);
        rec(&h);
    }
}

/// Prévia: MUNDO_FILME=pasta grava cada mapa inteiro (ppm), com os monstros.
#[test]
#[ignore]
fn mapas_inteiros() {
    let Ok(dir) = std::env::var("MUNDO_FILME") else {
        return;
    };
    let pal = [0xf08a2cu32; 3];
    let look = casa::Look {
        table: prismo::layout::Table::simple(),
        pal: &pal,
        scale: 2,
    };
    for name in ["corredor", "jardim", "floresta"] {
        let mut h = House::new().unwrap();
        assert!(h.go_to(name, "entrada"));
        let (w, hh) = (h.room.data.w, h.room.data.h);
        let mut sprites: Vec<casa::Sprite> = h
            .mobs
            .iter()
            .map(|m| {
                let (x, y) = (m.x.round() as i32, m.y.round() as i32);
                casa::Sprite {
                    depth: y,
                    px: m
                        .pixels()
                        .into_iter()
                        .map(|(dx, dy, c, a)| (x + dx, y + dy, c, a))
                        .collect(),
                }
            })
            .collect();
        let mut buf = Vec::new();
        casa::render_view_with(
            &h.room,
            Some(&h.cat),
            &look,
            (0, 0, w, hh),
            &mut sprites,
            &mut buf,
        );
        let mut s = format!("P6 {w} {hh} 255\n").into_bytes();
        for p in &buf {
            s.extend_from_slice(&[(p >> 16) as u8, (p >> 8) as u8, *p as u8]);
        }
        std::fs::write(format!("{dir}/mapa-{name}.ppm"), s).unwrap();
    }
}

#[test]
fn save_texto_ida_e_volta() {
    let s = casa::Save {
        map: "floresta".into(),
        x: 123.5,
        y: 456.0,
        face: -1,
    };
    assert_eq!(casa::Save::from_text(&s.to_text()), Some(s));
    assert_eq!(casa::Save::from_text("x=1\ny=2"), None);
    assert_eq!(casa::Save::from_text("lixo"), None);
}

#[test]
fn voltar_pro_quarto_e_para_a_aventura() {
    if !has_world() {
        return;
    }
    let mut h = House::new().unwrap();
    h.set_manual(true);
    assert!(!h.can_resume());
    assert!(h.go_to("floresta", "de_jardim"));
    h.mobs.clear();
    // Anda um pouco pela floresta e anota onde parou.
    for _ in 0..90 {
        h.step(1.0 / 60.0, &input(1.0, 0.0));
    }
    let (x, y) = (h.cat.x, h.cat.y);
    h.go_home();
    assert!(!h.in_city());
    assert_eq!(h.place(), "sala");
    let s = h.save.clone().expect("sem save");
    assert_eq!(s.map, "floresta");
    assert!(h.can_resume());
    // No quarto um tempinho, e volta.
    for _ in 0..30 {
        h.step(1.0 / 60.0, &input(0.0, 0.0));
    }
    assert!(h.resume());
    assert!(h.in_city());
    assert_eq!(h.place(), "floresta");
    assert!((h.cat.x - x).hypot(h.cat.y - y) < 12.0, "longe do save");
    assert!(!h.can_resume());
}
