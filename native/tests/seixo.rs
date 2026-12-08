// O Seixo: mora na água rente à margem, surge e cospe uma pedrinha no gato
// em terra; a espada não alcança, mas rebate a pedra de volta nele.
use prismo::casa::{self, House, Input, Room};
use prismo::monstros::{Kind, Mob, State, SEIXOS, TODOS};

fn passa(h: &mut House, s: f64, inp: &Input) {
    for _ in 0..(s * 60.0).round() as i32 {
        h.step(1.0 / 60.0, inp);
    }
}

/// Um mapa com água rente ao chão, o gato em terra e um Seixo na água a
/// `dist` dele (na mesma linha, se der).
fn na_beira(dist: f64) -> Option<House> {
    na_beira_em(&["floresta", "jardim", "rivera", "praia", "pantano"], dist)
}

fn na_beira_em(mapas: &[&str], dist: f64) -> Option<House> {
    if !casa::available() {
        return None;
    }
    for &mapa in mapas {
        if !House::map_exists(mapa) {
            continue;
        }
        let mut h = House::new().unwrap();
        h.set_manual(true);
        let porta = match mapa {
            "floresta" => "de_jardim",
            _ => "entrada",
        };
        if !h.go_to(mapa, porta) {
            continue;
        }
        let d = h.room.data;
        // Procura água com chão livre a `dist` pra esquerda.
        let mut y = 8;
        while y < d.h - 8 {
            let mut x = 8;
            while x < d.w - 8 {
                let (fx, fy) = (x as f64, y as f64);
                let gx = fx - dist;
                if [
                    (0.0, 0.0),
                    (16.0, 0.0),
                    (-16.0, 0.0),
                    (0.0, 16.0),
                    (0.0, -16.0),
                ]
                .iter()
                .all(|&(ox, oy)| h.room.water_at(fx + ox, fy + oy))
                    && gx > 8.0
                    && h.room.open_at(gx as i32, y)
                    && h.room.open_at(gx as i32 + 10, y)
                    && (1..((dist - 14.0) as i32)).all(|k| !h.room.blocks_point(gx + k as f64, fy))
                {
                    h.mobs.clear();
                    h.put_cat(gx, fy);
                    h.mobs.push(Mob::new(Kind::seixo_do_mapa(mapa), fx, fy));
                    eprintln!("beira em {mapa} ({fx}, {fy})");
                    return Some(h);
                }
                x += 4;
            }
            y += 4;
        }
    }
    None
}

#[test]
fn todos_os_seixos_tem_desenho_e_cor() {
    for k in SEIXOS {
        assert!(TODOS.contains(&k));
        assert!(k.is_seixo());
        assert_eq!(Kind::from_point(&format!("m_{}", k.nome())), Some(k));
        let m = Mob::new(k, 50.0, 50.0);
        assert_eq!(m.state, State::Escondido);
        assert!(!m.pixels().is_empty());
        assert!(!m.vulneravel(), "afundado não apanha");
    }
    assert_eq!(Kind::seixo_do_mapa("praia_2"), Kind::SeixoPraia);
    assert_eq!(Kind::seixo_do_mapa("deserto"), Kind::SeixoOasis);
    assert_eq!(Kind::seixo_do_mapa("jardim"), Kind::SeixoLago);
    assert_eq!(Kind::seixo_do_mapa("rivera"), Kind::SeixoRivera);
    assert!(!Kind::Gosma.is_seixo());
}

#[test]
fn surge_cospe_e_machuca_o_gato_em_terra() {
    prismo::rng::seed(3);
    let Some(mut h) = na_beira(90.0) else {
        eprintln!("sem mapa com água: pulando");
        return;
    };
    let vidas = (h.hud.lives, h.hud.cracked);
    let mut cuspiu = false;
    let mut doeu = false;
    for _ in 0..60 * 8 {
        h.step(1.0 / 60.0, &Input::default());
        cuspiu |= !h.pedras.is_empty();
        if (h.hud.lives, h.hud.cracked) != vidas {
            doeu = true;
            break;
        }
    }
    assert!(cuspiu, "não cuspiu");
    assert!(doeu, "a pedra não acertou o gato");
}

#[test]
fn rebater_a_pedra_com_a_espada_derruba() {
    prismo::rng::seed(5);
    let Some(mut h) = na_beira(80.0) else {
        return;
    };
    h.hit_cool = 0.0;
    h.cat.face = 1;
    let mut batidas = 0;
    for _ in 0..60 * 30 {
        // Bate quando a pedra chega perto.
        let perto = h
            .pedras
            .iter()
            .any(|p| !p.do_gato && (p.x - h.cat.x).abs() < 22.0);
        let inp = Input {
            attack: perto && !h.cat.sword_live(),
            ..Default::default()
        };
        if inp.attack {
            batidas += 1;
        }
        h.step(1.0 / 60.0, &inp);
        h.hit_cool = 1e9; // não desmaia no meio
        if h.mobs.is_empty() {
            break;
        }
    }
    assert!(batidas > 0);
    assert!(
        h.mobs.is_empty(),
        "o Seixo não caiu com as pedras rebatidas"
    );
}

#[test]
fn flecha_derruba_quando_esta_de_fora_e_bate_na_pedra_afundado() {
    let Some(mut h) = na_beira(90.0) else {
        return;
    };
    let (mx, my) = (h.mobs[0].x, h.mobs[0].y);
    // Afundado: a pedra segura.
    assert!(h.mobs[0].segura_tiro());
    // De fora (depois de cuspir): flecha pega.
    h.mobs[0].state = State::Recover;
    h.mobs[0].t = 1.0;
    assert!(h.mobs[0].vulneravel());
    let hp = h.mobs[0].hp;
    h.hit_cool = 1e9;
    h.arrows.push(casa::Arrow {
        x: mx - 20.0,
        y: my,
        z: 6.0,
        vx: 240.0,
        vy: 0.0,
        life: 1.0,
        stuck: 0.0,
        dano: 3.0,
        fura: false,
        magia: false,
    });
    passa(&mut h, 0.3, &Input::default());
    assert!(h.mobs.is_empty() || h.mobs[0].hp < hp, "a flecha não pegou");
    let _ = Room::center;
}

#[test]
fn nos_mapas_com_agua_ele_aparece() {
    if !casa::available() || !House::map_exists("floresta") {
        return;
    }
    let mut h = House::new().unwrap();
    assert!(h.go_to("floresta", "de_jardim"));
    if h.room.has_water() {
        let s: Vec<_> = h.mobs.iter().filter(|m| m.kind.is_seixo()).collect();
        assert!(!s.is_empty(), "floresta com água e sem Seixo");
        for m in s {
            assert_eq!(m.kind, Kind::SeixoRiacho);
            assert!(h.room.water_at(m.x, m.y));
        }
    }
}

#[test]
fn quantos_em_cada_mapa() {
    if !casa::available() {
        return;
    }
    for (mapa, porta) in [
        ("floresta", "de_jardim"),
        ("jardim", "de_quarto"),
        ("praia", "entrada"),
        ("pantano", "entrada"),
        ("deserto", "entrada"),
        ("caverna", "entrada"),
        ("rivera", "entrada"),
        ("quintal", "entrada"),
    ] {
        if !House::map_exists(mapa) {
            continue;
        }
        let mut h = House::new().unwrap();
        if !h.go_to(mapa, porta) {
            continue;
        }
        let s: Vec<_> = h.mobs.iter().filter(|m| m.kind.is_seixo()).collect();
        eprintln!(
            "{mapa}: {} seixos ({}), água: {}",
            s.len(),
            s.first().map_or("-", |m| m.kind.nome()),
            h.room.has_water()
        );
        for m in &s {
            assert!(
                m.na_terra || h.room.water_at(m.x, m.y),
                "{mapa}: seixo fora da água"
            );
        }
    }
}

/// Filme: o Seixo em alguns mapas; o gato apanha uma vez, rebate com a
/// espada, e derruba com o arco. SEIXO_FILME=pasta (quadros .ppm).
#[test]
#[ignore]
fn filme_seixo() {
    let Ok(dir) = std::env::var("SEIXO_FILME") else {
        return;
    };
    let pal = [0xf08a2cu32; 3];
    let look = casa::Look {
        table: prismo::layout::Table::simple(),
        pal: &pal,
        scale: 2,
    };
    let mut buf = Vec::new();
    for (r, mapa) in ["jardim", "quintal"].iter().enumerate() {
        prismo::rng::seed(40 + r as u64);
        let Some(mut h) = na_beira_em(&[mapa], 96.0) else {
            continue;
        };
        h.cat.face = 1;
        let mut n = 0usize;
        for k in 0..60 * 11 {
            h.hud.refill();
            let t = k as f64 / 60.0;
            let seixo = h.mobs.first().map(|m| (m.x, m.y, m.vulneravel()));
            let perto = h
                .pedras
                .iter()
                .any(|p| !p.do_gato && (p.x - h.cat.x).abs() < 20.0);
            let inp = match seixo {
                // Primeiro só olha (e apanha uma pedrada).
                _ if t < 2.6 => Input::default(),
                // Depois rebate com a espada.
                _ if t < 6.5 => Input {
                    attack: perto && !h.cat.sword_live(),
                    ..Default::default()
                },
                // E por fim derruba com o arco.
                Some((mx, my, vul)) => Input {
                    aim: true,
                    aim_dir: Some((mx - h.cat.x, my - 8.0 - h.cat.y)),
                    attack: vul && k % 12 == 0,
                    ..Default::default()
                },
                None => Input::default(),
            };
            h.step(1.0 / 60.0, &inp);
            if k % 2 == 1 {
                continue;
            }
            let (_, _, w, hh) = h.view();
            casa::render_world(&h, &look, &mut buf);
            casa::render_fx(&h, &mut buf);
            let mut s = format!("P6 {w} {hh} 255\n").into_bytes();
            for p in &buf {
                s.extend_from_slice(&[(p >> 16) as u8, (p >> 8) as u8, *p as u8]);
            }
            std::fs::write(format!("{dir}/{r}-{mapa}-{n:04}.ppm"), s).unwrap();
            n += 1;
        }
    }
}
