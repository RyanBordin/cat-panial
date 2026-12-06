// A casinha: o gato anda só pelo chão livre e às vezes dorme na caminha.
use cat_panial::casa::{self, House, CELL};

#[test]
fn gato_vive_na_casinha() {
    if !casa::available() {
        eprintln!("sem mapas ou sem o pacote de gatos neste build: pulando");
        return;
    }
    cat_panial::rng::seed(7);
    let mut h = House::new().unwrap();
    let simple = std::env::var("CASA_SIMPLES").is_ok();
    let table = if simple {
        cat_panial::layout::Table::simple()
    } else {
        cat_panial::layout::Table::detailed("laranja").unwrap()
    };
    let pal: Vec<u32> = if simple {
        vec![0xf08a2c; 3]
    } else {
        cat_panial::pack::coat("laranja").unwrap().pal.to_vec()
    };
    let scale: i32 = std::env::var("CASA_ESCALA")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(1);
    let look = casa::Look {
        table,
        pal: &pal,
        scale,
    };
    let mut buf = Vec::new();
    let mut slept = false;
    let mut walked = 0.0;
    let dump = std::env::var("CASA_DUMP").ok();
    let (mut px, mut py) = (h.cat.x, h.cat.y);
    for i in 0..(20 * 60 * 5) {
        h.step(0.05, &casa::Input::default());
        walked += ((h.cat.x - px).powi(2) + (h.cat.y - py).powi(2)).sqrt();
        px = h.cat.x;
        py = h.cat.y;
        if h.cat.act == casa::Act::Sleep && !h.cat.walking() {
            slept = true;
        }
        if h.cat.walking() {
            let c = ((h.cat.x as i32) / CELL, (h.cat.y as i32) / CELL);
            let r = &h.room;
            assert!(
                r.free[(c.1 * r.gw + c.0) as usize] || h.cat.to_bed,
                "fora do chão em {:?}",
                (h.cat.x, h.cat.y)
            );
        }
        if let Some(d) = &dump {
            if i % 2 == 0 && i < 1600 {
                casa::render(&h.room, Some(&h.cat), &look, &mut buf);
                let (w, hh) = (h.room.data.w, h.room.data.h);
                let mut s = format!("P6 {w} {hh} 255\n").into_bytes();
                for p in &buf {
                    s.extend_from_slice(&[(p >> 16) as u8, (p >> 8) as u8, *p as u8]);
                }
                std::fs::write(format!("{d}/f{:04}.ppm", i / 2), s).unwrap();
            }
        }
    }
    assert!(walked > 200.0, "andou só {walked}");
    assert!(slept, "não dormiu na caminha em 5 minutos");
}

#[test]
fn jogador_controla_o_gato() {
    if !casa::available() {
        return;
    }
    let mut h = House::new().unwrap();
    h.set_manual(true);
    let r = |h: &House| {
        let c = ((h.cat.x as i32) / CELL, (h.cat.y as i32) / CELL);
        h.room.free[(c.1 * h.room.gw + c.0) as usize]
    };
    // Parado, não sai do lugar sozinho.
    let (x0, y0) = (h.cat.x, h.cat.y);
    h.step(20.0, &casa::Input::default());
    assert_eq!((h.cat.x, h.cat.y), (x0, y0));
    // Segurando para a direita e para cima: anda, sem atravessar nada.
    for _ in 0..200 {
        h.step(
            0.02,
            &casa::Input {
                dx: 1.0,
                dy: -0.5,
                run: true,
                ..Default::default()
            },
        );
        assert!(
            r(&h)
                || h.room
                    .open_at(h.cat.x.round() as i32, h.cat.y.round() as i32)
        );
    }
    assert!(h.cat.x > x0 + 20.0, "não andou: {} -> {}", x0, h.cat.x);
    assert_eq!(h.cat.face, 1);
    // Vai até a caminha clicando, e o botão de ação deita nela.
    let (bx, by) = h.room.bed_spot().unwrap();
    h.cat.walk_to(&h.room, bx, by + 6.0);
    for _ in 0..600 {
        h.step(0.05, &casa::Input::default());
    }
    h.step(
        0.02,
        &casa::Input {
            action: true,
            ..Default::default()
        },
    );
    assert_eq!(h.cat.act, casa::Act::Sleep);
    assert_eq!((h.cat.x, h.cat.y), (bx, by));
    // Andar de novo tira ele da caminha.
    h.step(
        0.5,
        &casa::Input {
            dx: -1.0,
            ..Default::default()
        },
    );
    assert!(h.cat.moving);
}

/// Gera os quadros de uma cena controlada (para a prévia):
/// `CASA_FILME=pasta cargo test --test casa filme -- --ignored`.
#[test]
#[ignore]
fn filme() {
    let Ok(dir) = std::env::var("CASA_FILME") else {
        return;
    };
    let mut h = House::new().unwrap();
    h.cat.x = 60.0;
    h.cat.y = 150.0;
    h.set_manual(true);
    let pal = [0xf08a2cu32; 3];
    let look = casa::Look {
        table: cat_panial::layout::Table::simple(),
        pal: &pal,
        scale: 2,
    };
    let mut buf = Vec::new();
    let mut n = 0;
    let i = |dx: f64, dy: f64, run: bool, action: bool| casa::Input {
        dx,
        dy,
        run,
        action,
        ..Default::default()
    };
    // (segundos, comando)
    let script: Vec<(f64, casa::Input)> = vec![
        (0.8, i(0.0, 0.0, false, false)),
        (1.6, i(1.0, 0.0, false, false)),
        (0.9, i(0.0, 0.0, false, false)),
        (1.2, i(-1.0, 0.0, false, false)),
        (0.2, i(0.0, 0.0, false, false)),
        (1.0, i(1.0, -0.6, true, false)),
        (0.6, i(1.0, 0.0, true, false)),
        (1.0, i(0.0, 0.0, false, false)),
        (0.8, i(0.0, 1.0, false, false)),
        (1.0, i(0.0, 0.0, false, false)),
        // Dano: a seta da direita apaga e não acende mais.
        (0.01, i(0.0, 0.0, false, false)),
        (0.8, i(1.0, 0.0, false, false)),
        (0.6, i(-1.0, 0.0, false, false)),
        (0.6, i(0.0, -1.0, false, false)),
        (0.8, i(0.0, 0.0, false, false)),
        // Rolada para a direita andando, outra para cima, e uma parado.
        (0.3, i(1.0, 0.0, false, false)),
        (0.6, i(1.0, 0.0, false, false)),
        (0.6, i(0.0, -1.0, false, false)),
        (0.4, i(0.0, 0.0, false, false)),
        (0.8, i(0.0, 0.0, false, false)),
        (0.3, i(-1.0, 0.0, false, false)),
        (0.5, i(0.0, 0.0, false, false)),
        (0.5, i(0.0, 0.0, false, false)),
        (1.2, i(-1.0, 0.0, false, false)),
        (0.5, i(0.0, 0.0, false, false)),
        (0.6, i(0.0, 0.0, false, false)),
        (1.2, i(0.0, 0.0, false, false)),
    ];
    for (k, (secs, mut inp)) in script.into_iter().enumerate() {
        if k == 10 {
            h.hud.hurt();
        }
        let roll = matches!(k, 16 | 17 | 18);
        // Combate: espada, espada de novo, escudo, mira e dois tiros.
        inp.attack = matches!(k, 21 | 22 | 25 | 26);
        inp.guard = k == 23;
        inp.aim = matches!(k, 24 | 25 | 26);
        if inp.aim {
            inp.aim_dir = Some((1.0, -0.5 + 0.5 * (k - 24) as f64));
        }
        let mut t = 0.0;
        let mut first = true;
        let attack = inp.attack;
        while t < secs {
            inp.roll = roll && first;
            inp.attack = attack && first;
            first = false;
            h.step(1.0 / 30.0, &inp);
            t += 1.0 / 30.0;
            casa::render(&h.room, Some(&h.cat), &look, &mut buf);
            let (w, hh) = (h.room.data.w, h.room.data.h);
            casa::render_fx(&h, &mut buf);
            casa::render_hud(&h.hud, w, hh, &mut buf);
            let mut s = format!("P6 {w} {hh} 255\n").into_bytes();
            for p in &buf {
                s.extend_from_slice(&[(p >> 16) as u8, (p >> 8) as u8, *p as u8]);
            }
            std::fs::write(format!("{dir}/f{n:04}.ppm"), s).unwrap();
            n += 1;
        }
    }
}

/// Exe de teste: lê o mapa da pasta igual ao que vai no exe, e percebe
/// quando o arquivo muda.
#[cfg(feature = "mapas-ao-vivo")]
#[test]
fn mapa_ao_vivo() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../pixelartpack/mapas");
    if !dir.join("sala.tmx").exists() {
        return;
    }
    let tmp = std::env::temp_dir().join(format!("casa-ao-vivo-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).unwrap();
    for f in ["sala.tmx", "piso.tsx", "moveis.tsx"] {
        let t = std::fs::read_to_string(dir.join(f)).unwrap();
        // As folhas ficam uma pasta acima dos mapas.
        std::fs::write(
            tmp.join(f),
            t.replace("../", &format!("{}/", dir.join("..").display())),
        )
        .unwrap();
    }
    std::env::set_var("CAT_PANIAL_MAPAS", &tmp);
    let (live, watch) = casa::ao_vivo::load("sala").unwrap();
    let baked = casa::ROOMS.iter().find(|r| r.name == "sala").unwrap();
    assert_eq!(
        (live.w, live.h, live.objects.len()),
        (baked.w, baked.h, baked.objects.len())
    );
    assert_eq!(live.bg, baked.bg);
    assert!(!watch.changed());
    std::thread::sleep(std::time::Duration::from_millis(20));
    let t = std::fs::read_to_string(tmp.join("sala.tmx")).unwrap();
    std::fs::write(
        tmp.join("sala.tmx"),
        t.replace("name=\"sofa\"", "name=\"sofa2\""),
    )
    .unwrap();
    assert!(watch.changed());
    let mut h = House::new().unwrap();
    assert!(!h.reload_if_changed());
    std::fs::write(tmp.join("sala.tmx"), t).unwrap();
    std::thread::sleep(std::time::Duration::from_millis(20));
    let t2 = std::fs::read_to_string(tmp.join("sala.tmx")).unwrap();
    std::fs::write(
        tmp.join("sala.tmx"),
        t2.replace("name=\"planta\"", "name=\"vaso\""),
    )
    .unwrap();
    assert!(h.reload_if_changed());
    assert!(h.room.objs.iter().any(|o| o.data.name == "vaso"));
    let _ = std::fs::remove_dir_all(&tmp);
}

/// As setas do canto: acendem com o movimento, e a vida perdida não acende.
#[test]
fn setas_acendem_e_a_vida_perdida_apaga() {
    let mut hud = casa::Hud::default();
    let right = casa::Input {
        dx: 1.0,
        ..Default::default()
    };
    hud.step(&right, 0.1);
    assert_eq!(hud.glow[casa::RIGHT], 1.0);
    assert_eq!(hud.glow[casa::LEFT], 0.0);
    hud.step(&casa::Input::default(), 1.0);
    assert_eq!(hud.glow[casa::RIGHT], 0.0);
    hud.hurt();
    assert_eq!(hud.lives, 3);
    assert!(!hud.alive(casa::RIGHT));
    hud.step(&right, 0.1);
    assert_eq!(hud.glow[casa::RIGHT], 0.0);
    for _ in 0..9 {
        hud.hurt();
    }
    assert_eq!(hud.lives, 0);
    hud.heal();
    assert!(hud.alive(casa::UP));
}

/// Rolada: vai rápido para o lado mandado, é invencível no começo, e depois
/// volta ao normal.
#[test]
fn rolada_e_rapida_e_invencivel_no_comeco() {
    let Some(mut h) = House::new() else { return };
    h.set_manual(true);
    // Um lugar com espaço livre à direita.
    let (x0, y0) = (h.cat.x, h.cat.y);
    let roll = casa::Input {
        dx: 1.0,
        roll: true,
        ..Default::default()
    };
    h.step(0.02, &roll);
    assert!(h.cat.rolling());
    assert!(h.cat.invulnerable());
    assert!(!h.hurt(), "machucou rolando");
    assert_eq!(h.hud.lives, casa::MAX_LIVES);
    for _ in 0..10 {
        h.step(
            0.02,
            &casa::Input {
                dx: 1.0,
                ..Default::default()
            },
        );
    }
    let rolled = (h.cat.x - x0).hypot(h.cat.y - y0);
    for _ in 0..20 {
        h.step(0.02, &casa::Input::default());
    }
    assert!(!h.cat.rolling());
    assert!(h.hurt());
    assert_eq!(h.hud.lives, casa::MAX_LIVES - 1);
    // Ou bateu em algo, ou foi longe e rápido (mais que correndo).
    assert!(
        rolled > 30.0 || !h.room.open_at(h.cat.x as i32 + 6, h.cat.y as i32),
        "rolou só {rolled}"
    );
}

/// As armas são desenhadas grudadas no gato, dos dois lados.
#[test]
fn armas_ficam_no_lugar_do_gato_dos_dois_lados() {
    let pal = [0xf08a2cu32; 3];
    let look = casa::Look {
        table: cat_panial::layout::Table::simple(),
        pal: &pal,
        scale: 2,
    };
    for frame in ["r_atk1", "r_atk2", "r_atk3", "r_guard", "r_aim", "r_shoot"] {
        for face in [1, -1] {
            let cat: std::collections::HashSet<(i32, i32)> = look
                .pixels(frame, face)
                .iter()
                .map(|p| (p.0, p.1))
                .collect();
            let arms = casa::weapon_pixels(frame, face, 2);
            assert!(!arms.is_empty(), "{frame} sem arma");
            // A arma fica na frente do gato (do lado para onde ele olha).
            let front = arms.iter().filter(|p| p.0 * face > 0).count();
            assert!(front * 2 > arms.len(), "{frame} {face}: arma atrás");
            assert!(
                arms.iter().all(|p| !cat.contains(&(p.0, p.1))),
                "{frame} {face}: arma em cima do gato"
            );
            // Encosta no gato (pelo menos um pixel vizinho).
            assert!(
                arms.iter().any(|p| [(2, 0), (-2, 0), (0, 2), (0, -2)]
                    .iter()
                    .any(|d| cat.contains(&(p.0 + d.0, p.1 + d.1)))),
                "{frame} {face}: arma solta"
            );
        }
    }
}

/// Espada bate na frente, escudo segura o dano, e a flecha voa e crava.
#[test]
fn espada_escudo_e_flecha() {
    let Some(mut h) = House::new() else { return };
    h.set_manual(true);
    let atk = casa::Input {
        attack: true,
        ..Default::default()
    };
    h.step(0.02, &atk);
    assert!(h.cat.attack_phase().is_some());
    for _ in 0..6 {
        h.step(0.02, &casa::Input::default());
    }
    let b = h.cat.sword_box().expect("golpe sem área");
    assert!(b.0 > h.cat.x - 1.0 || b.2 < h.cat.x + 1.0);
    for _ in 0..20 {
        h.step(0.02, &casa::Input::default());
    }
    assert!(h.cat.attack_phase().is_none());
    // Escudo: não perde vida.
    let guard = casa::Input {
        guard: true,
        ..Default::default()
    };
    h.step(0.02, &guard);
    assert!(h.cat.guarding);
    assert!(!h.hurt());
    assert_eq!(h.hud.lives, casa::MAX_LIVES);
    h.step(0.02, &casa::Input::default());
    assert!(!h.cat.guarding);
    // Arco: mira e atira; a flecha voa e some ou crava em algo.
    let aim = casa::Input {
        aim: true,
        aim_dir: Some((-1.0, 0.0)),
        ..Default::default()
    };
    h.step(0.02, &aim);
    assert_eq!(h.cat.face, -1);
    h.step(
        0.02,
        &casa::Input {
            attack: true,
            ..aim
        },
    );
    assert_eq!(h.arrows.len(), 1);
    let x0 = h.arrows[0].x;
    h.step(0.05, &aim);
    assert!(h.arrows[0].x < x0 || h.arrows[0].stuck > 0.0);
    for _ in 0..100 {
        h.step(0.05, &casa::Input::default());
    }
    assert!(h.arrows.is_empty());
}

/// O gato olha para o mouse: anda de costas para ele e bate para o lado dele.
#[test]
fn olha_e_bate_para_o_lado_do_mouse() {
    let Some(mut h) = House::new() else { return };
    h.set_manual(true);
    let mouse_left = Some((-40.0, 0.0));
    for _ in 0..10 {
        h.step(
            0.02,
            &casa::Input {
                dx: 1.0,
                look: mouse_left,
                ..Default::default()
            },
        );
    }
    assert_eq!(h.cat.face, -1);
    h.step(
        0.02,
        &casa::Input {
            dx: 1.0,
            attack: true,
            look: mouse_left,
            ..Default::default()
        },
    );
    for _ in 0..6 {
        h.step(
            0.02,
            &casa::Input {
                look: Some((40.0, 0.0)),
                ..Default::default()
            },
        );
    }
    let b = h.cat.sword_box().expect("sem golpe");
    assert!(b.2 <= h.cat.x, "golpe não foi para a esquerda");
    for _ in 0..20 {
        h.step(
            0.02,
            &casa::Input {
                look: Some((40.0, 0.0)),
                ..Default::default()
            },
        );
    }
    assert_eq!(h.cat.face, 1);
}
