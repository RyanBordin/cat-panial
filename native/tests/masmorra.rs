// A masmorra infinita (pelo menu): 50 salas, pedras e monstros
// sorteados, escada no meio quando o último monstro cai, contador de nível.
use prismo::casa::{self, House, Input, Room};
use prismo::masmorra;

#[test]
fn as_50_salas_montam_e_o_meio_tem_caminho() {
    assert_eq!(masmorra::moldes(), 50);
    for i in 0..masmorra::moldes() {
        prismo::rng::seed(100 + i as u64);
        let s = masmorra::monta(i, 1.0);
        let d = s.data;
        assert!(d.name.starts_with("caverna"), "escuro");
        assert!(
            d.w >= 300 && d.w <= 520 && d.h >= 240 && d.h <= 400,
            "sala pequena"
        );
        assert_eq!(d.objects[s.escada].name, masmorra::ESCADA);
        assert!(d.objects.len() > 8, "sala {i} quase sem enfeite");
        let mut layout = casa::Layout::default_for(d);
        layout.0.retain(|p| p.src != casa::Src::Map(s.escada));
        let room = Room::with_layout(d, &layout);
        let (cx, cy) = room.point("entrada").unwrap();
        // Sem as pedras soltas o caminho sempre existe (a casa tenta com
        // menos pedras até achar).
        let vazia = masmorra::monta(i, 0.0);
        let mut l2 = casa::Layout::default_for(vazia.data);
        l2.0.retain(|p| p.src != casa::Src::Map(vazia.escada));
        let r2 = Room::with_layout(vazia.data, &l2);
        let goal = r2.nearest_free(s.meio.0, s.meio.1).unwrap();
        assert!(
            r2.path(cx, cy, goal).is_some(),
            "sala {i}: sem caminho até o meio"
        );
        let _ = room;
    }
}

#[test]
fn os_monstros_crescem_com_o_nivel() {
    use prismo::monstros::Kind;
    prismo::rng::seed(3);
    let um = masmorra::monstros_do_nivel(1);
    assert!(um.len() >= 3);
    assert!(!um
        .iter()
        .any(|k| matches!(k, Kind::Golem | Kind::Esqueleto)));
    let dez = masmorra::monstros_do_nivel(10);
    assert!(dez.len() > um.len());
    assert!(dez.iter().all(|k| k.regiao() == "Caverna"));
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
fn matar_todos_abre_a_escada_e_desce() {
    let Some(mut h) = casa() else { return };
    prismo::rng::seed(9);
    h.comeca_masmorra();
    assert_eq!(h.nivel_masmorra(), Some(1));
    assert!(h.dark());
    assert!(!h.mobs.is_empty());
    let n = h.mobs.len();
    // Todos nascem onde o gato alcança, longe dele.
    for m in &h.mobs {
        assert!((m.x - h.cat.x).hypot(m.y - h.cat.y) > 70.0);
    }
    h.step(0.1, &Input::default());
    assert!(
        h.masmorra.as_ref().unwrap().aberta.is_none(),
        "{n} monstros vivos: fechada"
    );
    // Mata todos.
    for _ in 0..240 {
        for m in &mut h.mobs {
            let (x, y) = (m.x, m.y);
            m.inv = 0.0;
            m.awake = true;
            m.hit_for(x + 1.0, y, 10.0, 1e6);
        }
        h.hit_cool = 9.0;
        h.step(1.0 / 30.0, &Input::default());
    }
    let mm = h.masmorra.clone().unwrap();
    assert!(mm.aberta.is_some(), "escada abriu");
    assert!(h.room.objs.iter().any(|o| o.name == masmorra::ESCADA));
    // Anda até a escada.
    let goal = h.room.nearest_free(mm.meio.0, mm.meio.1 + 6.0).unwrap();
    let pts = h
        .room
        .path(h.cat.x, h.cat.y, goal)
        .expect("caminho até a escada");
    let mut i = 0;
    for _ in 0..4000 {
        if h.nivel_masmorra() == Some(2) {
            break;
        }
        let (tx, ty) = if i < pts.len() { pts[i] } else { mm.meio };
        let (dx, dy) = (tx - h.cat.x, ty - h.cat.y);
        let d = dx.hypot(dy);
        if d < 3.0 && i < pts.len() {
            i += 1;
            continue;
        }
        h.step(
            1.0 / 60.0,
            &Input {
                dx: dx / d.max(1e-6),
                dy: dy / d.max(1e-6),
                ..Default::default()
            },
        );
        h.hud.refill();
    }
    assert_eq!(h.nivel_masmorra(), Some(2), "desceu um nível");
    assert_eq!(h.recorde_masmorra, 2);
    assert!(h.masmorra.as_ref().unwrap().aberta.is_none());
    // Desmaiar acaba a descida e volta para casa.
    h.hud.lives = 0;
    h.mobs[0].hp = h.mobs[0].hp.max(1.0);
    h.step(0.02, &Input::default());
    assert_eq!(h.nivel_masmorra(), None);
    assert!(h.notice.as_ref().unwrap().0.contains("nível 2"));
}

/// Prévia (MASMORRA_FILME=pasta): o gato desce três níveis brigando.
#[test]
#[ignore]
fn filme_masmorra() {
    let Ok(dir) = std::env::var("MASMORRA_FILME") else {
        return;
    };
    let Some(mut h) = casa() else { return };
    prismo::rng::seed(
        std::env::var("MASMORRA_SEED")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(5),
    );
    let pal = [0xf08a2cu32; 3];
    let look = casa::Look {
        table: prismo::layout::Table::simple(),
        pal: &pal,
        scale: 2,
    };
    h.comeca_masmorra();
    let mut buf = Vec::new();
    let mut ui = Vec::new();
    let mut n = 0usize;
    let mut caminho: Vec<(f64, f64)> = Vec::new();
    let mut alvo_nivel = 0;
    let niveis = 3;
    h.hud.lives = 2;
    for k in 0..60 * 120 {
        // Sem desmaiar no filme, mas mostrando a vida voltando.
        if h.hud.lives <= 1 {
            h.hud.lives = 2;
        }
        let nivel = h.nivel_masmorra().unwrap_or(0);
        if nivel > niveis {
            break;
        }
        let aberta = h.masmorra.as_ref().and_then(|m| m.aberta.map(|_| m.meio));
        let luz = (!h.hud.full())
            .then(|| {
                h.centelhas
                    .iter()
                    .filter(|c| c.t > 0.4)
                    .map(|c| (c.x, c.y))
                    .min_by(|a, b| {
                        let da = (a.0 - h.cat.x).hypot(a.1 - h.cat.y);
                        let db = (b.0 - h.cat.x).hypot(b.1 - h.cat.y);
                        da.total_cmp(&db)
                    })
            })
            .flatten()
            .filter(|_| h.mobs.iter().all(|m| !m.alive()) || aberta.is_some());
        let inp = if let Some((lx, ly)) = luz {
            let g = h.room.nearest_free(lx, ly);
            let p = g.and_then(|g| h.room.path(h.cat.x, h.cat.y, g));
            let (tx, ty) = p.and_then(|p| p.first().copied()).unwrap_or((lx, ly));
            let (dx, dy) = (tx - h.cat.x, ty - h.cat.y);
            let d = dx.hypot(dy).max(1e-6);
            alvo_nivel = 0;
            Input {
                dx: dx / d * 0.7,
                dy: dy / d * 0.7,
                ..Default::default()
            }
        } else if let Some(meio) = aberta {
            // Vai até a escada pelo caminho livre.
            if alvo_nivel != nivel {
                alvo_nivel = nivel;
                let g = h.room.nearest_free(meio.0, meio.1 + 6.0).unwrap();
                caminho = h.room.path(h.cat.x, h.cat.y, g).unwrap_or_default();
                caminho.push(meio);
            }
            while caminho.len() > 1 && (caminho[0].0 - h.cat.x).hypot(caminho[0].1 - h.cat.y) < 4.0
            {
                caminho.remove(0);
            }
            let (tx, ty) = caminho.first().copied().unwrap_or(meio);
            let (dx, dy) = (tx - h.cat.x, ty - h.cat.y);
            let d = dx.hypot(dy).max(1e-6);
            Input {
                dx: dx / d * 0.7,
                dy: dy / d * 0.7,
                ..Default::default()
            }
        } else {
            let near = h
                .mobs
                .iter()
                .filter(|m| m.alive())
                .map(|m| (m.x, m.y))
                .min_by(|a, b| {
                    let da = (a.0 - h.cat.x).hypot(a.1 - h.cat.y);
                    let db = (b.0 - h.cat.x).hypot(b.1 - h.cat.y);
                    da.total_cmp(&db)
                });
            match near {
                Some((mx, my)) => {
                    let (dx, dy) = (mx - h.cat.x, my - h.cat.y);
                    let d = dx.hypot(dy);
                    if d < 24.0 {
                        Input {
                            attack: k % 14 == 0,
                            look: Some((dx, dy - 10.0)),
                            ..Default::default()
                        }
                    } else {
                        // Pelo caminho livre até perto do monstro.
                        let g = h.room.nearest_free(mx, my);
                        let p = g.and_then(|g| h.room.path(h.cat.x, h.cat.y, g));
                        let (tx, ty) = p.and_then(|p| p.first().copied()).unwrap_or((mx, my));
                        let (dx, dy) = (tx - h.cat.x, ty - h.cat.y);
                        let d = dx.hypot(dy).max(1e-6);
                        Input {
                            dx: dx / d * 0.8,
                            dy: dy / d * 0.8,
                            roll: k % 140 == 0,
                            ..Default::default()
                        }
                    }
                }
                None => Input::default(),
            }
        };
        let antes = h.masmorra.as_ref().map(|m| (m.nivel, m.aberta.is_some()));
        let tinha = h.centelhas.len();
        h.step(1.0 / 60.0, &inp);
        if h.centelhas.len() != tinha {
            eprintln!("quadro {n}: centelhas {}", h.centelhas.len());
        }
        if antes != h.masmorra.as_ref().map(|m| (m.nivel, m.aberta.is_some())) {
            eprintln!(
                "quadro {n}: {:?}",
                h.masmorra.as_ref().map(|m| (m.nivel, m.aberta.is_some()))
            );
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
        if let Some(nv) = h.nivel_masmorra() {
            prismo::ui::draw_nivel(&mut c, nv, h.recorde_masmorra);
        }
        if let Some((t, left)) = &h.notice {
            prismo::ui::draw_notice(&mut c, &t.replace("%n", "Prismo"), (left / 0.5).min(1.0));
        }
        let mut s = format!("P6 {cw} {ch} 255\n").into_bytes();
        for p in ui.iter() {
            s.extend_from_slice(&[(p >> 16) as u8, (p >> 8) as u8, *p as u8]);
        }
        std::fs::write(format!("{dir}/m-{n:05}.ppm"), s).unwrap();
        n += 1;
    }
}

#[test]
fn monstro_morto_solta_centelha_que_cura() {
    use prismo::monstros::{Kind, Mob};
    let Some(mut h) = casa() else { return };
    prismo::rng::seed(4);
    h.comeca_masmorra();
    let (cx, cy) = (h.cat.x, h.cat.y);
    h.mobs.clear();
    // Um fraco (meia seta) e um forte (seta inteira), longe do gato.
    for (k, dx) in [(Kind::Morcego, 60.0), (Kind::Golem, -60.0)] {
        let c = h.room.nearest_free(cx + dx, cy).unwrap();
        let (x, y) = Room::center(c);
        let mut m = Mob::new(k, x, y);
        m.awake = true;
        h.mobs.push(m);
    }
    assert!(!Kind::Morcego.forte() && Kind::Golem.forte());
    for _ in 0..60 {
        for m in &mut h.mobs {
            let (x, y) = (m.x, m.y);
            m.inv = 0.0;
            m.hit_for(x + 1.0, y, 10.0, 1e6);
        }
        h.hit_cool = 9.0;
        h.step(1.0 / 30.0, &Input::default());
    }
    assert_eq!(h.centelhas.len(), 2, "uma centelha por monstro");
    let mut meias: Vec<u8> = h.centelhas.iter().map(|c| c.meias).collect();
    meias.sort();
    assert_eq!(meias, vec![1, 2]);
    // Boiando no ar, longe do chão.
    assert!(h.centelhas.iter().all(|c| c.z >= 5.0));
    // Com a vida cheia o gato passa por cima e ela fica.
    let c0 = h.centelhas[0];
    h.put_cat(c0.x, c0.y);
    h.hud.refill();
    h.step(0.1, &Input::default());
    assert_eq!(h.centelhas.len(), 2);
    // Machucado, pega e cura.
    h.hud.hurt_by(3);
    let antes = h.hud.lives as i32 * 2 - h.hud.cracked as i32;
    for _ in 0..10 {
        h.step(1.0 / 30.0, &Input::default());
    }
    assert_eq!(h.centelhas.len(), 1, "pegou a de perto");
    let depois = h.hud.lives as i32 * 2 - h.hud.cracked as i32;
    assert_eq!(depois - antes, c0.meias as i32);
    // Trocar de mapa leva as centelhas embora.
    h.comeca_masmorra();
    assert!(h.centelhas.is_empty());
}
