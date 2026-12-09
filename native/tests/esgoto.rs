// O esgoto de Rivera (tools/esgoto/gen.py): mapa do tamanho da cidade,
// galerias e cavernas todas ligadas, uma saleta com escada em cada entrada.
use prismo::casa::{self, House, Input, Room};
use prismo::esgoto;

#[test]
fn o_esgoto_tem_o_tamanho_de_rivera_e_tudo_se_liga() {
    let d = esgoto::sala();
    assert_eq!(d.name, "esgoto");
    assert_eq!((d.w, d.h), (4800, 3360), "mesmas coordenadas da cidade");
    let ents = &esgoto::dados().entradas;
    assert_eq!(ents.len(), 10);
    assert_eq!(d.doors.len(), 10);
    assert!(d.doors.iter().all(|p| p.dest == "rivera"));
    let room = Room::new(d);
    // De toda entrada dá para chegar em toda outra andando.
    let (x0, y0) = room.point("de_rivera_3").expect("chegada da praça");
    for e in ents {
        let nome = format!("de_rivera_{}", e.n);
        let (x, y) = room.point(&nome).unwrap_or_else(|| panic!("{nome}"));
        assert!(room.open_at(x as i32, y as i32), "{nome} em chão livre");
        let goal = room.nearest_free(x, y).unwrap();
        assert!(
            room.path(x0, y0, goal).is_some(),
            "sem caminho da praça até a entrada {} ({})",
            e.n,
            e.nome
        );
        // a porta que sobe fica logo acima de onde o gato chega
        let p = d
            .doors
            .iter()
            .find(|p| p.arrive == format!("esgoto_{}", e.n))
            .unwrap();
        assert!(((p.x + p.w / 2) as f64 - x).abs() < 4.0 && y > p.y as f64);
    }
    // Gente, gatos, monstros e luzes.
    let tem = |pre: &str| d.points.iter().filter(|p| p.0.starts_with(pre)).count();
    assert!(tem("npc_mendigo") >= 5, "mendigos da Vila do Cano");
    assert!(tem("gato_gangue") >= 5, "a gangue no esconderijo");
    assert!(tem("m_") >= 40, "monstros");
    assert!(tem("luz_") >= 60, "fachos dos bueiros");
    assert!(d.objects.len() > 500, "bem enfeitado");
}

fn casa() -> Option<House> {
    if !casa::available() {
        return None;
    }
    let mut h = House::new()?;
    h.set_manual(true);
    Some(h)
}

#[test]
fn desce_pelo_bueiro_e_sobe_de_volta() {
    let Some(mut h) = casa() else {
        eprintln!("sem a casa neste build: pulando");
        return;
    };
    assert!(h.go_to("esgoto", "de_rivera_3"));
    assert!(h.dark(), "esgoto é escuro");
    eprintln!("esgoto do disco: {}", !std::ptr::eq(h.room.data, esgoto::sala()));
    assert!(!h.mobs.is_empty());
    assert!(h.povo.gente.iter().any(|p| p.id.starts_with("npc_mendigo")));
    // Anda até a escada e sobe: aparece em Rivera, no bueiro da praça.
    let porta = *h
        .room
        .data
        .doors
        .iter()
        .find(|p| p.arrive == "esgoto_3")
        .unwrap();
    h.mobs.clear();
    for _ in 0..400 {
        if h.room.data.name != "esgoto" {
            break;
        }
        let (tx, ty) = (
            (porta.x + porta.w / 2) as f64,
            (porta.y + porta.h / 2) as f64,
        );
        let (dx, dy) = (tx - h.cat.x, ty - h.cat.y);
        let d = dx.hypot(dy).max(1e-6);
        h.step(
            1.0 / 60.0,
            &Input {
                dx: dx / d,
                dy: dy / d,
                ..Default::default()
            },
        );
    }
    if !casa::House::map_exists("rivera") {
        eprintln!("sem Rivera neste build: pulando a subida");
        return;
    }
    assert_eq!(h.room.data.name, "rivera");
    assert!(h.doors().iter().filter(|p| p.dest == "esgoto").count() == 10);
}

/// Prévia (ESGOTO_FILME=pasta): o gato desce pela janela do galpão, passa
/// pela gangue, atravessa a Vila do Cano e briga com os ratos da toca.
#[test]
#[ignore]
fn filme_esgoto() {
    let Ok(dir) = std::env::var("ESGOTO_FILME") else {
        return;
    };
    let Some(mut h) = casa() else { return };
    prismo::rng::seed(4);
    let pal = [0xf08a2cu32; 3];
    let look = casa::Look {
        table: prismo::layout::Table::simple(),
        pal: &pal,
        scale: 2,
    };
    assert!(h.go_to("esgoto", "de_rivera_10"));
    let alvos: Vec<(f64, f64)> = vec![
        (1060.0, 1560.0),
        (940.0, 1450.0),
        (900.0, 1800.0),
        (880.0, 2330.0),
        (760.0, 2440.0),
        (600.0, 2180.0),
        (430.0, 1930.0),
        (300.0, 2060.0),
    ];
    let mut alvo = 0usize;
    let mut caminho: Vec<(f64, f64)> = Vec::new();
    let mut buf = Vec::new();
    let mut ui = Vec::new();
    let mut n = 0usize;
    let quadros = std::env::var("ESGOTO_QUADROS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(60 * 75);
    for k in 0..quadros {
        if h.hud.lives <= 2 {
            h.hud.refill();
        }
        if alvo >= alvos.len() {
            break;
        }
        let perto = h
            .mobs
            .iter()
            .filter(|m| m.alive() && (m.x - h.cat.x).hypot(m.y - h.cat.y) < 70.0)
            .map(|m| (m.x, m.y))
            .min_by(|a, b| {
                let da = (a.0 - h.cat.x).hypot(a.1 - h.cat.y);
                let db = (b.0 - h.cat.x).hypot(b.1 - h.cat.y);
                da.total_cmp(&db)
            });
        let inp = if let Some((mx, my)) = perto {
            caminho.clear();
            let (dx, dy) = (mx - h.cat.x, my - h.cat.y);
            let d = dx.hypot(dy).max(1e-6);
            if d < 24.0 {
                Input {
                    attack: k % 14 == 0,
                    look: Some((dx, dy - 10.0)),
                    ..Default::default()
                }
            } else {
                Input {
                    dx: dx / d * 0.8,
                    dy: dy / d * 0.8,
                    ..Default::default()
                }
            }
        } else {
            let (gx, gy) = alvos[alvo];
            if caminho.is_empty() {
                let g = h.room.nearest_free(gx, gy).unwrap();
                caminho = h.room.path(h.cat.x, h.cat.y, g).unwrap_or_default();
                caminho.push(casa::Room::center(g));
            }
            while caminho.len() > 1 && (caminho[0].0 - h.cat.x).hypot(caminho[0].1 - h.cat.y) < 4.0
            {
                caminho.remove(0);
            }
            let (tx, ty) = caminho[0];
            let (dx, dy) = (tx - h.cat.x, ty - h.cat.y);
            let d = dx.hypot(dy);
            if d < 5.0 && caminho.len() == 1 {
                alvo += 1;
                caminho.clear();
            }
            Input {
                dx: dx / d.max(1e-6) * 0.75,
                dy: dy / d.max(1e-6) * 0.75,
                ..Default::default()
            }
        };
        h.step(1.0 / 60.0, &inp);
        if h.room.data.name != "esgoto" {
            break;
        }
        if k % 2 == 1 {
            continue;
        }
        let (_, _, w, hh) = h.view();
        casa::render_world(&h, &look, &mut buf);
        casa::render_fx(&h, &mut buf);
        casa::render_hud(&h.hud, w, hh, &mut buf);
        let z = prismo::ui::ZOOM;
        let (cw, ch) = (w * z, hh * z);
        ui.clear();
        ui.resize((cw * ch) as usize, 0);
        let mut c = prismo::ui::Canvas {
            px: &mut ui,
            w: cw,
            h: ch,
        };
        prismo::ui::upscale(&mut c, &buf, w, hh);
        if let Some((t, left)) = &h.notice {
            prismo::ui::draw_notice(&mut c, &t.replace("%n", "Prismo"), (left / 0.5).min(1.0));
        }
        let mut s = format!("P6 {cw} {ch} 255\n").into_bytes();
        for p in ui.iter() {
            s.extend_from_slice(&[(p >> 16) as u8, (p >> 8) as u8, *p as u8]);
        }
        std::fs::write(format!("{dir}/e-{n:05}.ppm"), s).unwrap();
        n += 1;
    }
    eprintln!("{n} quadros, chegou no alvo {alvo}");
}
