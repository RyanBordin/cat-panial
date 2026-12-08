// A casinha: o gato anda só pelo chão livre e às vezes dorme na caminha.
use prismo::casa::{self, House, CELL};

#[test]
fn gato_vive_na_casinha() {
    if !casa::available() {
        eprintln!("sem mapas ou sem o pacote de gatos neste build: pulando");
        return;
    }
    prismo::rng::seed(7);
    let mut h = House::new().unwrap();
    let simple = std::env::var("CASA_SIMPLES").is_ok();
    let table = if simple {
        prismo::layout::Table::simple()
    } else {
        prismo::layout::Table::detailed("laranja").unwrap()
    };
    let pal: Vec<u32> = if simple {
        vec![0xf08a2c; 3]
    } else {
        prismo::pack::coat("laranja").unwrap().pal.to_vec()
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
    // Segurando para a direita e para cima: anda, sem atravessar nada (e
    // para antes da parede da direita, que leva ao hall dos fundos). Andando, não
    // correndo: correndo contra um móvel alto ele sobe (tests/alto.rs).
    for _ in 0..400 {
        if h.cat.x > h.room.data.w as f64 - 24.0 {
            break;
        }
        h.step(
            0.02,
            &casa::Input {
                dx: 1.0,
                dy: -0.5,
                run: false,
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
        table: prismo::layout::Table::simple(),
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
    std::env::set_var("PRISMO_MAPAS", &tmp);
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
    assert!(h.room.objs.iter().any(|o| o.name == "vaso"));
    let _ = std::fs::remove_dir_all(&tmp);
}

/// A gema do canto: cada vida é um lado, a cor apaga com o dano, e a borda
/// mostra a recarga do F.
#[test]
fn gema_perde_lados_e_cor() {
    let mut hud = casa::Hud::default();
    let laranja = 0xe8893f;
    hud.tick(0.1, 1.0, laranja, false);
    assert_eq!(casa::cinzento(laranja, 4), laranja);
    assert!(hud.lascas.is_empty());
    hud.hurt();
    hud.tick(0.1, 1.0, laranja, false);
    assert_eq!(hud.lives, 3);
    assert!(!hud.lascas.is_empty(), "perder um lado solta estilhaços");
    assert!(hud.animating());
    // Meia vida não solta estilhaço (a lasca fica presa, piscando).
    hud.tick(2.0, 1.0, laranja, false);
    hud.hurt_by(1);
    hud.tick(0.1, 1.0, laranja, false);
    assert!(hud.cracked && hud.lascas.is_empty());
    // Menos vida = mais cinza.
    let sat = |c: u32| {
        let (r, g, b) = ((c >> 16) & 255, (c >> 8) & 255, c & 255);
        r.max(g).max(b) - r.min(g).min(b)
    };
    assert!(sat(casa::cinzento(laranja, 3)) < sat(laranja));
    assert!(sat(casa::cinzento(laranja, 2)) < sat(casa::cinzento(laranja, 3)));
    assert!(sat(casa::cinzento(laranja, 1)) < 8);
    // Recarga: quando enche, a borda brilha.
    hud.tick(0.1, 0.4, laranja, false);
    assert!(hud.recarga < 1.0);
    hud.tick(0.1, 1.0, laranja, false);
    assert!(hud.ready_t < 0.2);
    // Só aparece em combate: some depois de um tempo andando à toa, e um
    // golpe faz ela voltar.
    for _ in 0..60 {
        hud.tick(0.1, 1.0, laranja, false);
    }
    assert_eq!(hud.visivel, 0.0);
    assert!(!hud.animating());
    hud.tick(0.1, 1.0, laranja, true);
    hud.tick(0.3, 1.0, laranja, false);
    assert_eq!(hud.visivel, 1.0);
    // Lados: hexágono cheio, triângulo na última vida.
    assert_eq!(casa::gema_pontas(4 + 2, 0.0, 0.0, 9.0).len(), 6);
    assert_eq!(casa::gema_pontas(1 + 2, 0.0, 0.0, 9.0).len(), 3);
    for _ in 0..9 {
        hud.hurt();
    }
    assert_eq!(hud.lives, 0);
    hud.heal();
    assert_eq!(hud.lives, 1);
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
        table: prismo::layout::Table::simple(),
        pal: &pal,
        scale: 2,
    };
    for frame in ["r_guard", "r_aim", "r_shoot"] {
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

/// O mouse só vira o gato no clique: andando, ele olha para onde anda; o
/// golpe vai para o lado do mouse.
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
    assert_eq!(h.cat.face, 1, "virou pro mouse sem clicar");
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
    assert_eq!(h.cat.face, -1, "virou pro mouse parado");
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
    assert_eq!(h.cat.face, 1);
}

/// O golpe funciona em qualquer ângulo: a espada, no meio do golpe, aponta
/// para onde o mouse está, e a pose muda para cima e para baixo.
#[test]
fn espada_bate_em_todas_as_direcoes() {
    let Some(h0) = House::new() else { return };
    for k in 0..16 {
        let a = k as f64 * std::f64::consts::TAU / 16.0;
        let (dx, dy) = (a.cos(), -a.sin());
        let mut h = House::new().unwrap();
        h.cat.x = h0.cat.x;
        h.cat.y = h0.cat.y;
        h.set_manual(true);
        let look = Some((dx * 50.0, dy * 50.0 - 12.0));
        h.step(
            0.01,
            &casa::Input {
                attack: true,
                look,
                ..Default::default()
            },
        );
        assert!(
            (h.cat.atk_dir.0 - dx).abs() < 0.05 && (h.cat.atk_dir.1 - dy).abs() < 0.05,
            "dir {k}"
        );
        // Fim da varrida: a ponta da espada passou da direção do golpe.
        while h.cat.attack_phase().map_or(false, |p| p < 0.5) {
            h.step(
                0.01,
                &casa::Input {
                    look,
                    ..Default::default()
                },
            );
        }
        let frame = h.cat.frame();
        assert!(frame.starts_with("r_atk"), "{k}: {frame} (sempre de lado)");
        if dy < -0.6 {
            assert!(frame.starts_with("r_atkU"), "{k}: {frame}");
        } else if dy > 0.6 {
            assert!(frame.starts_with("r_atkD"), "{k}: {frame}");
        } else if dy.abs() < 0.2 {
            assert_eq!(frame, "r_atk2", "{k}");
        }
        let px = casa::sword_pixels(&h.cat, frame, 2);
        assert!(!px.is_empty(), "{k}: sem espada");
        // A espada alcança na direção do golpe, até a ponta da lâmina, e
        // não muito além.
        let sw = h.cat.sword().expect("sem espada");
        let (px, py) = (h.cat.x + sw.ox, h.cat.y + sw.oy);
        let at = |r: f64| (px + dx * r, py + dy * r);
        let near = at(sw.blade * 0.8);
        assert!(
            h.cat.sword_reaches(near.0, near.1),
            "{k}: não pega na frente"
        );
        let far = at(sw.blade + 12.0);
        assert!(!h.cat.sword_reaches(far.0, far.1), "{k}: pega longe demais");
        let back = at(-sw.blade * 0.8);
        assert!(!h.cat.sword_reaches(back.0, back.1), "{k}: pega atrás");
    }
}

/// Prévia: os golpes nas 8 direções, quadro a quadro (CASA_GOLPES=arquivo.ppm).
#[test]
#[ignore]
fn golpes() {
    let Ok(path) = std::env::var("CASA_GOLPES") else {
        return;
    };
    let Some(h0) = House::new() else { return };
    let pal = [0xf08a2cu32; 3];
    let look = casa::Look {
        table: prismo::layout::Table::simple(),
        pal: &pal,
        scale: 2,
    };
    let (cw, ch) = (70, 60);
    let phases: Vec<f64> = (0..20).map(|i| i as f64 / 20.0).collect();
    let (w, hh) = (cw * phases.len() as i32, ch * 8);
    let mut img = vec![0x9a6a3cu32; (w * hh) as usize];
    for k in 0..8 {
        let a = k as f64 * std::f64::consts::TAU / 8.0;
        let mut h = House::new().unwrap();
        h.cat.x = h0.cat.x;
        h.cat.y = h0.cat.y;
        h.set_manual(true);
        let look_dir = Some((a.cos() * 50.0, -a.sin() * 50.0 - 12.0));
        h.step(
            0.001,
            &casa::Input {
                attack: true,
                look: look_dir,
                ..Default::default()
            },
        );
        for (j, &p) in phases.iter().enumerate() {
            h.cat.atk = 0.30 * (1.0 - p);
            let frame = h.cat.frame();
            let (fx, fy) = (j as i32 * cw + cw / 2, k * ch + ch * 2 / 3);
            let mut put = |x: i32, y: i32, c: u32, al: f64| {
                let (x, y) = (fx + x, fy + y);
                if x >= j as i32 * cw && x < (j as i32 + 1) * cw && y >= k * ch && y < (k + 1) * ch
                {
                    let i = (y * w + x) as usize;
                    let d = img[i];
                    let m = |s: u32| {
                        let (a, b) = (((d >> s) & 255) as f64, ((c >> s) & 255) as f64);
                        ((a + (b - a) * al) as u32) << s
                    };
                    img[i] = m(16) | m(8) | m(0);
                }
            };
            for (x, y, c) in look.pixels(frame, h.cat.face) {
                put(x, y, c, 1.0);
            }
            for (x, y, c, al) in casa::sword_pixels(&h.cat, frame, 2) {
                put(x, y, c, al);
            }
        }
    }
    let mut s = format!("P6 {w} {hh} 255\n").into_bytes();
    for p in &img {
        s.extend_from_slice(&[(p >> 16) as u8, (p >> 8) as u8, *p as u8]);
    }
    std::fs::write(path, s).unwrap();
}

/// Andando para cima ou para baixo o gato continua de lado (sem a visão de
/// cima), e parado senta de lado.
#[test]
fn anda_sempre_de_lado() {
    let Some(mut h) = House::new() else { return };
    h.set_manual(true);
    let go = |h: &mut House, dx: f64, dy: f64, n: usize| {
        for _ in 0..n {
            h.step(
                0.02,
                &casa::Input {
                    dx,
                    dy,
                    ..Default::default()
                },
            );
        }
    };
    let (w, hh) = (h.room.data.w as f64, h.room.data.h as f64);
    h.put_cat(w * 0.45, hh * 0.6);
    for (dx, dy) in [(0.0, -1.0), (0.0, 1.0), (0.7, 0.7), (-1.0, 0.0)] {
        go(&mut h, dx, dy, 12);
        let f = h.cat.frame();
        assert!(!f.starts_with("r_f") && !f.starts_with("r_b"), "{f}");
    }
    go(&mut h, 0.0, 1.0, 10);
    go(&mut h, 0.0, 0.0, 30);
    assert_eq!(h.cat.frame(), "r_walk1");
}

/// Combo: apertando de novo no meio do golpe, emenda o segundo e o
/// terceiro; o terceiro é mais forte; depois recomeça do primeiro.
#[test]
fn combo_de_tres_golpes() {
    let Some(mut h) = House::new() else { return };
    h.set_manual(true);
    let (w, hh) = (h.room.data.w as f64, h.room.data.h as f64);
    h.put_cat(w * 0.45, hh * 0.6);
    let atk = casa::Input {
        attack: true,
        look: Some((40.0, -12.0)),
        ..Default::default()
    };
    let idle = casa::Input {
        look: Some((40.0, -12.0)),
        ..Default::default()
    };
    let mut seen = Vec::new();
    let mut swings = Vec::new();
    for i in 0..60 {
        // Aperta a cada 0,1 s (o jogador martelando o botão).
        h.step(0.02, if i % 5 == 0 { &atk } else { &idle });
        if h.cat.attack_phase().is_some() && !swings.contains(&h.cat.swing) {
            swings.push(h.cat.swing);
            seen.push(h.cat.combo);
        }
    }
    assert_eq!(&seen[..3], &[0, 1, 2], "{seen:?}");
    if seen.len() > 3 {
        assert_eq!(seen[3], 0, "{seen:?}");
    }
    // Sem apertar de novo, volta ao primeiro golpe.
    for _ in 0..40 {
        h.step(0.02, &idle);
    }
    h.step(0.02, &atk);
    assert_eq!(h.cat.combo, 0);
}

/// Acertar um monstro congela um instante, treme a tela e solta faíscas;
/// cada golpe pega uma vez só no mesmo monstro.
#[test]
fn acerto_tem_peso() {
    let Some(mut h) = House::new() else { return };
    h.set_manual(true);
    let (w, hh) = (h.room.data.w as f64, h.room.data.h as f64);
    h.put_cat(w * 0.45, hh * 0.6);
    let (cx, cy) = (h.cat.x, h.cat.y);
    let mut m = prismo::monstros::Mob::new(prismo::monstros::Kind::Esqueleto, cx + 20.0, cy);
    m.hp = 30.0;
    h.mobs.push(m);
    let atk = casa::Input {
        attack: true,
        look: Some((40.0, -12.0)),
        ..Default::default()
    };
    h.step(0.01, &atk);
    let mut froze = false;
    let mut sparks = false;
    for _ in 0..40 {
        h.step(0.01, &casa::Input::default());
        froze |= h.hitstop > 0.0;
        sparks |= !h.sparks.is_empty();
    }
    assert!(froze && sparks, "acerto sem peso");
    assert!(h.mobs[0].hp == 27.0, "hp {}", h.mobs[0].hp);
    // Um monstro bem longe (fora da lâmina) não apanha (o golem dormindo,
    // que não sai do lugar).
    let mut h2 = House::new().unwrap();
    h2.set_manual(true);
    h2.put_cat(w * 0.45, hh * 0.6);
    let (cx, cy) = (h2.cat.x, h2.cat.y);
    let mut m = prismo::monstros::Mob::new(prismo::monstros::Kind::Golem, cx + 72.0, cy);
    m.hp = 30.0;
    h2.mobs.push(m);
    h2.step(0.01, &atk);
    for _ in 0..40 {
        h2.step(0.01, &casa::Input::default());
    }
    assert_eq!(h2.mobs[0].hp, 30.0, "pegou longe demais");
}

/// Prévia: andando e correndo nas 8 direções (CASA_OITO=pasta).
#[test]
#[ignore]
fn oito() {
    let Ok(dir) = std::env::var("CASA_OITO") else {
        return;
    };
    let Some(mut h) = House::new() else { return };
    let (w, hh) = (h.room.data.w, h.room.data.h);
    h.put_cat(w as f64 * 0.45, hh as f64 * 0.62);
    h.set_manual(true);
    let pal = [0xf08a2cu32; 3];
    let look = casa::Look {
        table: prismo::layout::Table::simple(),
        pal: &pal,
        scale: 2,
    };
    let mut buf = Vec::new();
    let mut n = 0;
    let dirs = [
        (0.0, -1.0),
        (1.0, -1.0),
        (1.0, 0.0),
        (1.0, 1.0),
        (0.0, 1.0),
        (-1.0, 1.0),
        (-1.0, 0.0),
        (-1.0, -1.0),
    ];
    let mut script = Vec::new();
    for run in [false, true] {
        for &(dx, dy) in &dirs {
            let m: f64 = (dx * dx + dy * dy as f64).sqrt();
            script.push((if run { 0.35 } else { 0.6 }, dx / m, dy / m, run));
            script.push((0.25, 0.0, 0.0, false));
        }
    }
    for (secs, dx, dy, run) in script {
        let mut t = 0.0;
        while t < secs {
            h.step(
                1.0 / 30.0,
                &casa::Input {
                    dx,
                    dy,
                    run,
                    ..Default::default()
                },
            );
            t += 1.0 / 30.0;
            casa::render(&h.room, Some(&h.cat), &look, &mut buf);
            let mut s = format!("P6 {w} {hh} 255\n").into_bytes();
            for p in &buf {
                s.extend_from_slice(&[(p >> 16) as u8, (p >> 8) as u8, *p as u8]);
            }
            std::fs::write(format!("{dir}/f{n:04}.ppm"), s).unwrap();
            std::fs::write(
                format!("{dir}/f{n:04}.pos"),
                format!("{} {}", h.cat.x, h.cat.y),
            )
            .unwrap();
            n += 1;
        }
    }
}

/// Com a bolinha no quarto o gato brinca sozinho: vai atrás, dá tapas e a
/// bolinha rola; cansado, para de brincar.
#[test]
fn brinca_sozinho_com_a_bolinha_no_quarto() {
    let Some(mut h) = House::new() else { return };
    let (w, hh) = (h.room.data.w as f64, h.room.data.h as f64);
    h.drop_ball(w * 0.5, hh * 0.7);
    let mut hits = 0;
    let mut was = 0.0;
    let mut rolled = 0.0;
    let (mut px, mut py) = (h.ball.as_ref().unwrap().x, h.ball.as_ref().unwrap().y);
    for _ in 0..(60 * 20) {
        h.step(0.05, &casa::Input::default());
        let b = h.ball.as_ref().unwrap();
        if b.speed() > was + 40.0 {
            hits += 1;
        }
        was = b.speed();
        rolled += (b.x - px).hypot(b.y - py);
        px = b.x;
        py = b.y;
        assert!(
            b.carried || b.x > 0.0 && b.x < w && b.y > 0.0 && b.y <= hh,
            "bolinha fora do quarto: {} {} carried={:?} cat={} {}",
            b.x,
            b.y,
            b.carried,
            h.cat.x,
            h.cat.y
        );
    }
    assert!(hits >= 3, "só {hits} tapas em 60 s");
    assert!(rolled > 100.0, "a bolinha quase não rolou: {rolled}");
}

/// Prévia: o gato sozinho com a bolinha no quarto (CASA_BOLINHA=pasta).
#[test]
#[ignore]
fn bolinha() {
    let Ok(dir) = std::env::var("CASA_BOLINHA") else {
        return;
    };
    let Some(mut h) = House::new() else { return };
    let (w, hh) = (h.room.data.w, h.room.data.h);
    h.needs.play = 0.9;
    h.drop_ball(w as f64 * 0.5, hh as f64 * 0.7);
    let pal = [0xf08a2cu32; 3];
    let look = casa::Look {
        table: prismo::layout::Table::simple(),
        pal: &pal,
        scale: 2,
    };
    let mut buf = Vec::new();
    let mut hits = 0;
    let mut was = 0.0;
    for n in 0..(30 * 40) {
        if n == 30 * 22 {
            h.drop_ball(w as f64 * 0.2, hh as f64 * 0.8);
        }
        h.step(1.0 / 30.0, &casa::Input::default());
        let s = h.ball.as_ref().unwrap().speed();
        if s > was + 40.0 {
            hits += 1;
        }
        was = s;
        if n % 2 == 0 {
            casa::render(&h.room, Some(&h.cat), &look, &mut buf);
            casa::render_fx(&h, &mut buf);
            let mut s = format!("P6 {w} {hh} 255\n").into_bytes();
            for p in &buf {
                s.extend_from_slice(&[(p >> 16) as u8, (p >> 8) as u8, *p as u8]);
            }
            std::fs::write(format!("{dir}/f{:04}.ppm", n / 2), s).unwrap();
        }
    }
    eprintln!(
        "tapas: {hits}, vontade no fim: {:.2}, carregando: {}",
        h.needs.play,
        h.ball.as_ref().unwrap().carried
    );
}

/// O humor decide no quarto: carente e com o mouse na janela ele vem pra
/// perto; com sono vai dormir na caminha; carinho acorda e passa a carência.
#[test]
fn humor_no_quarto() {
    let Some(mut h) = House::new() else { return };
    let (w, hh) = (h.room.data.w as f64, h.room.data.h as f64);
    // Carente, com o mouse parado num canto: em pouco tempo está perto.
    h.needs.attention = 1.0;
    h.needs.curiosity = 0.0;
    h.needs.groom = 0.0;
    h.needs.play = 0.0;
    let m = (w * 0.8, hh * 0.75);
    h.mouse = Some(m);
    let mut closest: f64 = 1e9;
    for _ in 0..(90 * 20) {
        h.mouse = Some(m);
        h.step(0.05, &casa::Input::default());
        closest = closest.min((h.cat.x - m.0).hypot(h.cat.y - m.1));
    }
    assert!(
        closest < 30.0,
        "não veio pra perto do mouse ({closest:.0} px) act={:?} path={} trans={} left={:.1} pos={:.0},{:.0} chase={}",
        h.cat.act, h.cat.path.len(), h.cat.trans.len(), h.cat.left, h.cat.x, h.cat.y, h.chase
    );
    // Carinho: acorda, senta e mostra o coração.
    h.cat.path.clear();
    h.cat.trans.clear();
    h.cat.act = casa::Act::Sleep;
    h.pet();
    assert!(h.heart > 0.0);
    assert!(h.needs.attention < 0.6);
    for _ in 0..20 {
        h.step(0.05, &casa::Input::default());
    }
    assert_ne!(h.cat.act, casa::Act::Sleep);
    // Muito tempo acordado: vai dormir na caminha.
    h.mouse = None;
    let mut slept = false;
    for _ in 0..(60 * 20 * 6) {
        h.step(0.05, &casa::Input::default());
        if h.cat.act == casa::Act::Sleep && h.cat.to_bed {
            slept = true;
            break;
        }
    }
    assert!(slept, "não foi dormir na caminha act={:?} path={} trans={} left={:.1} pos={:.0},{:.0} chase={} bed={}",
        h.cat.act, h.cat.path.len(), h.cat.trans.len(), h.cat.left, h.cat.x, h.cat.y, h.chase, h.cat.to_bed);
}

/// O quarto já começa com uma bolinha; a bolinha jogada do PC cai dentro do
/// quarto, rola e dá pra pegar de novo com o mouse.
#[test]
fn bolinha_entra_e_sai_do_quarto() {
    let Some(mut h) = House::new() else { return };
    let (w, hh) = (h.room.data.w as f64, h.room.data.h as f64);
    assert!(h.ball.is_some(), "o quarto começa sem bolinha");
    h.take_ball();
    h.throw_ball_in(-30.0, hh * 0.5, 200.0, 50.0);
    for _ in 0..40 {
        h.step(0.05, &casa::Input::default());
    }
    let b = h.ball.as_ref().unwrap();
    assert!(b.x > 0.0 && b.x < w && b.y > 0.0 && b.y <= hh);
    let (bx, by) = (b.x, b.y - b.z - 2.5);
    if !b.carried {
        assert!(h.ball_at(bx, by));
        assert!(!h.ball_at(bx + 20.0, by));
    }
}

/// Prévia: o combo de três golpes num monstro parado (CASA_COMBO=pasta).
#[test]
#[ignore]
fn combo_filme() {
    let Ok(dir) = std::env::var("CASA_COMBO") else {
        return;
    };
    prismo::rng::seed(3);
    let mut h = House::new().unwrap();
    h.set_manual(true);
    let (w, hh) = (h.room.data.w as f64, h.room.data.h as f64);
    h.put_cat(w * 0.35, hh * 0.65);
    let pal = [0xf08a2cu32; 3];
    let look = casa::Look {
        table: prismo::layout::Table::simple(),
        pal: &pal,
        scale: 2,
    };
    let mut buf = Vec::new();
    let mut n = 0;
    for round in 0..2 {
        let (cx, cy) = (h.cat.x, h.cat.y);
        let mut m = prismo::monstros::Mob::new(prismo::monstros::Kind::Mumia, cx + 26.0, cy);
        m.hp = 90.0;
        h.mobs.clear();
        h.mobs.push(m);
        for k in 0..70 {
            let m = &h.mobs[0];
            let (mx, my) = (m.x, m.y);
            let inp = casa::Input {
                attack: k % 6 == 0 && k < 40,
                look: Some((
                    mx - h.cat.x,
                    my - 10.0 - h.cat.y + if round == 1 { 20.0 } else { 0.0 },
                )),
                ..Default::default()
            };
            h.hud.refill();
            h.hit_cool = 1.0;
            h.step(1.0 / 30.0, &inp);
            h.hit_cool = 0.0;
            if h.mobs.is_empty() {
                break;
            }
            let (vx, vy, vw, vh) = h.view();
            casa::render_world(&h, &look, &mut buf);
            // O monstro (sem o pacote, um bloco no lugar do corpo).
            for m in &h.mobs {
                let b = m.body();
                let c = if m.flash > 0.0 { 0xffffff } else { 0x5a8a3c };
                for y in b.1 as i32..b.3 as i32 {
                    for x in b.0 as i32..b.2 as i32 {
                        let (x, y) = (x - vx, y - vy);
                        if x >= 0 && y >= 0 && x < vw && y < vh {
                            buf[(y * vw + x) as usize] = c;
                        }
                    }
                }
            }
            casa::render_fx(&h, &mut buf);
            let mut s = format!("P6 {vw} {vh} 255\n").into_bytes();
            for p in &buf {
                s.extend_from_slice(&[(p >> 16) as u8, (p >> 8) as u8, *p as u8]);
            }
            std::fs::write(format!("{dir}/f{n:04}.ppm"), s).unwrap();
            n += 1;
        }
    }
}
