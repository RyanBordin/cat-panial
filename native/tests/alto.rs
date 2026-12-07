// Lugares altos: o gato sobe em árvores, postes, casas e prédios correndo
// (Shift) na direção deles; lá
// em cima segura Espaço para olhar longe, e desce com o botão direito.
use prismo::casa::{self, House, CLIMB_MIN};

fn has_forest() -> bool {
    casa::available() && House::map_exists("floresta")
}

/// Leva o gato (controlado) até do lado de baixo de alguma coisa alta da
/// floresta e devolve a casinha pronta para subir.
fn at_tall_thing() -> Option<House> {
    let mut h = House::new().unwrap();
    h.set_manual(true);
    assert!(h.go_to("floresta", "de_jardim"));
    h.mobs.clear();
    let (cx, cy) = (h.cat.x, h.cat.y);
    // Árvores primeiro (as desenhadas no chão e as que são objetos).
    let mut talls: Vec<(i32, i32, i32, i32)> = h
        .room
        .data
        .highs
        .iter()
        .filter(|r| r.3 >= CLIMB_MIN)
        .map(|&(x, y, w, hh)| (x + w / 3, y + hh - 6, x + w - w / 3, y + hh))
        .collect();
    let mut objs: Vec<(i32, i32, i32, i32)> = h
        .room
        .objs
        .iter()
        .filter(|o| !o.flat && o.h >= CLIMB_MIN)
        .filter(|o| o.name.contains("arvore") || o.name.contains("betula"))
        .filter_map(|o| o.foot)
        .collect();
    let mut others: Vec<(i32, i32, i32, i32)> = h
        .room
        .objs
        .iter()
        .filter(|o| !o.flat && o.h >= CLIMB_MIN)
        .filter_map(|o| o.foot)
        .collect();
    talls.sort_by(|a, b| {
        let da = ((a.0 + a.2) as f64 / 2.0 - cx).hypot(a.3 as f64 - cy);
        let db = ((b.0 + b.2) as f64 / 2.0 - cx).hypot(b.3 as f64 - cy);
        da.total_cmp(&db)
    });
    objs.sort_by(|a, b| {
        let da = ((a.0 + a.2) as f64 / 2.0 - cx).hypot(a.3 as f64 - cy);
        let db = ((b.0 + b.2) as f64 / 2.0 - cx).hypot(b.3 as f64 - cy);
        da.total_cmp(&db)
    });
    others.sort_by(|a, b| {
        let da = ((a.0 + a.2) as f64 / 2.0 - cx).hypot(a.3 as f64 - cy);
        let db = ((b.0 + b.2) as f64 / 2.0 - cx).hypot(b.3 as f64 - cy);
        da.total_cmp(&db)
    });
    talls.extend(objs);
    talls.extend(others);
    for (x0, _, x1, y1) in talls {
        let want = ((x0 + x1) as f64 / 2.0, y1 as f64 + 5.0);
        let Some(cell) = h.room.nearest_free(want.0, want.1) else {
            continue;
        };
        let spot = casa::Room::center(cell);
        if (spot.0 - want.0).hypot(spot.1 - want.1) > 6.0 {
            continue;
        }
        if h.room.path(h.cat.x, h.cat.y, cell).is_none()
            || h.room.high_near(spot.0, spot.1).is_none()
        {
            continue;
        }
        h.put_cat(spot.0, spot.1);
        h.set_manual(true);
        return Some(h);
    }
    None
}

fn step(h: &mut House, secs: f64, inp: casa::Input) {
    let n = (secs * 60.0).round() as usize;
    for _ in 0..n {
        h.step(1.0 / 60.0, &inp);
    }
}

#[test]
fn sobe_olha_longe_e_desce() {
    if !has_forest() {
        return;
    }
    let mut h = at_tall_thing().expect("nenhuma coisa alta alcançável na floresta");
    h.step(1.0 / 60.0, &casa::Input::default());
    assert!(
        h.climb_hint,
        "do lado de algo alto devia aparecer a setinha"
    );
    let base = (h.cat.x, h.cat.y);
    // Andando para lá não sobe; correndo, sobe.
    h.step(
        1.0 / 60.0,
        &casa::Input {
            dy: -1.0,
            ..Default::default()
        },
    );
    assert!(h.cat.perch.is_none(), "subiu sem correr");
    h.put_cat(base.0, base.1);
    h.set_manual(true);
    // Correndo para o outro lado também não.
    h.step(
        1.0 / 60.0,
        &casa::Input {
            dy: 1.0,
            run: true,
            ..Default::default()
        },
    );
    assert!(h.cat.perch.is_none(), "subiu correndo para longe");
    h.put_cat(base.0, base.1);
    h.set_manual(true);
    let base = (h.cat.x, h.cat.y);
    h.step(
        1.0 / 60.0,
        &casa::Input {
            dy: -1.0,
            run: true,
            ..Default::default()
        },
    );
    assert!(h.cat.perch.is_some(), "não subiu");
    step(&mut h, 0.8, casa::Input::default());
    let p = h.cat.perch.unwrap();
    assert!(p.t >= 1.0);
    assert!(
        h.cat.y < base.1 - 15.0,
        "lá em cima devia estar bem acima: {} vs {}",
        h.cat.y,
        base.1
    );
    assert!(h.cat.invulnerable());
    // Andar sem Espaço não tira ele de lá.
    step(
        &mut h,
        0.5,
        casa::Input {
            dx: 1.0,
            ..Default::default()
        },
    );
    assert!(h.cat.perch.is_some());
    assert_eq!(h.look_off, (0.0, 0.0));
    // Segurando Espaço, a direção leva a câmera para longe.
    let cam0 = h.cam;
    step(
        &mut h,
        1.0,
        casa::Input {
            dx: 1.0,
            dy: 1.0,
            look_hold: true,
            ..Default::default()
        },
    );
    assert!(
        h.look_off.0 > 150.0 && h.look_off.1 > 150.0,
        "{:?}",
        h.look_off
    );
    assert!(h.cam != cam0, "a câmera não andou");
    assert_eq!(
        (h.cat.x, h.cat.y),
        p.top,
        "o gato não sai do lugar olhando longe"
    );
    // Soltou: a câmera volta.
    step(&mut h, 2.0, casa::Input::default());
    assert!(
        h.look_off.0.abs() < 5.0 && h.look_off.1.abs() < 5.0,
        "{:?}",
        h.look_off
    );
    // Botão direito desce.
    h.step(
        1.0 / 60.0,
        &casa::Input {
            guard: true,
            ..Default::default()
        },
    );
    step(&mut h, 0.6, casa::Input::default());
    assert!(h.cat.perch.is_none(), "não desceu");
    assert!(!h.room.blocks_point(h.cat.x, h.cat.y));
    assert!((h.cat.x - base.0).hypot(h.cat.y - base.1) < 10.0);
}

#[test]
fn longe_de_tudo_nao_sobe() {
    if !has_forest() {
        return;
    }
    let mut h = House::new().unwrap();
    h.set_manual(true);
    assert!(h.go_to("floresta", "de_jardim"));
    h.mobs.clear();
    if h.room.high_near(h.cat.x, h.cat.y).is_some() {
        return;
    }
    assert!(!h.climb());
    h.step(
        1.0 / 60.0,
        &casa::Input {
            dx: 1.0,
            run: true,
            ..Default::default()
        },
    );
    assert!(h.cat.perch.is_none());
}

#[test]
fn soltar_o_controle_desce() {
    if !has_forest() {
        return;
    }
    let mut h = at_tall_thing().unwrap();
    assert!(h.climb());
    step(&mut h, 0.8, casa::Input::default());
    h.set_manual(false);
    assert!(h.cat.perch.is_none());
    assert!(!h.room.blocks_point(h.cat.x, h.cat.y));
}

/// Prévia: ALTO_FILME=pasta grava (ppm) o gato subindo, olhando longe e
/// descendo.
#[test]
#[ignore]
fn alto_filme() {
    let Ok(dir) = std::env::var("ALTO_FILME") else {
        return;
    };
    let mut h = at_tall_thing().unwrap();
    // Começa um pouco longe para ver chegar.
    let (bx, by) = (h.cat.x, h.cat.y);
    if let Some(c) = h.room.nearest_free(bx, by + 30.0) {
        let (x, y) = casa::Room::center(c);
        h.put_cat(x, y);
        h.set_manual(true);
    }
    for _ in 0..30 {
        h.step(1.0 / 60.0, &casa::Input::default());
    }
    let pal = [0xf08a2cu32; 3];
    let look = casa::Look {
        table: prismo::layout::Table::simple(),
        pal: &pal,
        scale: 2,
    };
    let mut buf = Vec::new();
    let mut n = 0usize;
    let mut rec = |h: &House| {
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
    let run = |h: &mut House, secs: f64, inp: casa::Input, rec: &mut dyn FnMut(&House)| {
        for k in 0..(secs * 30.0) as usize {
            h.step(1.0 / 30.0, &inp);
            let _ = k;
            rec(h);
        }
    };
    // Anda até o pé.
    for _ in 0..90 {
        let (dx, dy) = (bx - h.cat.x, by - h.cat.y);
        let d = dx.hypot(dy);
        if d < 1.5 {
            break;
        }
        h.step(
            1.0 / 30.0,
            &casa::Input {
                dx: dx / d,
                dy: dy / d,
                ..Default::default()
            },
        );
        rec(&h);
    }
    run(&mut h, 0.6, casa::Input::default(), &mut rec);
    run(
        &mut h,
        2.0 / 30.0,
        casa::Input {
            dy: -1.0,
            run: true,
            ..Default::default()
        },
        &mut rec,
    );
    run(&mut h, 1.2, casa::Input::default(), &mut rec);
    let pan = |dx: f64, dy: f64| casa::Input {
        dx,
        dy,
        look_hold: true,
        ..Default::default()
    };
    run(&mut h, 1.3, pan(1.0, 0.0), &mut rec);
    run(&mut h, 1.0, pan(0.0, -1.0), &mut rec);
    run(&mut h, 1.6, pan(-1.0, 0.3), &mut rec);
    run(&mut h, 1.6, casa::Input::default(), &mut rec);
    run(
        &mut h,
        1.0 / 30.0,
        casa::Input {
            guard: true,
            ..Default::default()
        },
        &mut rec,
    );
    run(&mut h, 1.2, casa::Input::default(), &mut rec);
}
