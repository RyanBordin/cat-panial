// Os monstros desenhados por nós: cada um com o seu jeito (casco, veneno,
// teia, língua, ossos que montam de volta...), testados na floresta.
use prismo::casa::{self, House, Input, Room};
use prismo::monstros::{Kind, Mob, State, TODOS};

fn has_world() -> bool {
    casa::available() && House::map_exists("floresta")
}

/// O gato na floresta, sem os monstros do mapa, com `kind` ao lado.
fn com(kind: Kind, dx: f64) -> House {
    let mut h = House::new().unwrap();
    h.set_manual(true);
    assert!(h.go_to("floresta", "de_jardim"));
    h.mobs.clear();
    let (cx, cy) = (h.cat.x, h.cat.y);
    let mut m = Mob::new(kind, cx + dx, cy);
    m.awake = true;
    m.state = State::Chase;
    m.t = 0.0;
    h.mobs.push(m);
    h
}

fn passa(h: &mut House, s: f64, inp: &Input) {
    for _ in 0..(s * 60.0).round() as i32 {
        h.step(1.0 / 60.0, inp);
    }
}

#[test]
fn todos_tem_desenho_e_nome() {
    for k in TODOS {
        assert_eq!(Kind::from_point(&format!("m_{}", k.nome())), Some(k));
        let m = Mob::new(k, 100.0, 100.0);
        // Afogado começa debaixo da lama (só bolhas); o resto aparece.
        assert!(!m.pixels().is_empty(), "{k:?} sem desenho");
    }
    // Os pontos antigos da floresta viram os nossos.
    assert_eq!(Kind::da_floresta_antiga("m_ogro"), Some(Kind::Javali));
    assert_eq!(
        Kind::da_regiao("caverna"),
        Some([Kind::Morcego, Kind::Esqueleto, Kind::Aranha, Kind::Golem])
    );
}

#[test]
fn cada_um_machuca_e_morre() {
    if !has_world() {
        return;
    }
    // O Seixo (na água, só machuca com a pedra) tem o teste dele.
    for (n, k) in TODOS.into_iter().filter(|k| !k.is_seixo()).enumerate() {
        prismo::rng::seed(11 + n as u64);
        // Machuca: o gato parado do lado, um tempo.
        let mut h = com(k, 30.0);
        h.mobs[0].state = State::Chase;
        if k == Kind::Afogado {
            h.mobs[0].state = State::Escondido;
        }
        let mut hurt = false;
        for _ in 0..60 * 12 {
            h.step(1.0 / 60.0, &Input::default());
            if h.hud.lives < casa::MAX_LIVES || h.hud.cracked {
                hurt = true;
                break;
            }
            if h.mobs.is_empty() {
                break;
            }
        }
        assert!(hurt, "{k:?} nunca machucou o gato");
        // Morre: a espada sem parar (o gato não apanha).
        let mut h = com(k, 16.0);
        h.hit_cool = 1e9;
        for i in 0..60 * 20 {
            let Some(m) = h.mobs.first() else { break };
            let (mx, my) = (m.x, m.y);
            if (mx - h.cat.x).hypot(my - h.cat.y) > 18.0 && i % 20 == 0 {
                // Chega perto (o gato pula pro lado dele, por trás).
                let c = h.room.nearest_free(mx - m.face * 12.0, my).unwrap();
                let (x, y) = Room::center(c);
                h.cat.x = x;
                h.cat.y = y;
            }
            let inp = Input {
                attack: i % 16 == 0,
                look: Some((mx - h.cat.x, my - 10.0 - h.cat.y)),
                ..Default::default()
            };
            h.step(1.0 / 60.0, &inp);
        }
        assert!(h.mobs.is_empty(), "{k:?} não morreu: {:?}", h.mobs[0].state);
    }
}

#[test]
fn caranguejo_segura_de_frente() {
    let mut m = Mob::new(Kind::Caranguejo, 100.0, 100.0);
    m.face = 1.0;
    m.state = State::Chase;
    let hp = m.hp;
    assert!(!m.hit(110.0, 100.0, 100.0), "de frente entrou");
    assert_eq!(m.hp, hp);
    assert!(m.clink > 0.0);
    m.inv = 0.0;
    m.state = State::Chase;
    assert!(m.hit(90.0, 100.0, 100.0), "por trás não entrou");
    assert!(m.hp < hp);
}

#[test]
fn esqueleto_monta_de_volta_e_bater_nos_ossos_acaba() {
    let mut m = Mob::new(Kind::Esqueleto, 100.0, 100.0);
    m.state = State::Chase;
    m.hp = 1.0;
    assert!(m.hit(90.0, 100.0, 0.0));
    assert_eq!(m.state, State::Caido);
    assert!(m.alive());
    // Ninguém bate: levanta.
    let mut h = House::new();
    if let Some(h) = h.as_mut() {
        for _ in 0..300 {
            m.step(&h.room, None, 1.0 / 60.0);
        }
        assert!(
            m.alive() && m.hp > 0.0 && m.state != State::Caido,
            "{:?}",
            m.state
        );
    }
    // Caiu de novo e apanhou nos ossos: acabou.
    m.state = State::Chase;
    m.hp = 1.0;
    m.inv = 0.0;
    m.hit(90.0, 100.0, 0.0);
    m.inv = 0.0;
    assert!(m.hit(90.0, 100.0, 0.0));
    assert!(!m.alive());
}

#[test]
fn mumia_levanta_uma_vez_so() {
    let Some(h) = House::new() else { return };
    let mut m = Mob::new(Kind::Mumia, 100.0, 100.0);
    for vez in 0..2 {
        m.state = State::Chase;
        m.hp = 1.0;
        m.inv = 0.0;
        m.hit(90.0, 100.0, 0.0);
        if vez == 0 {
            assert_eq!(m.state, State::Caido);
            for _ in 0..300 {
                m.step(&h.room, None, 1.0 / 60.0);
            }
            assert!(m.alive());
        } else {
            assert!(!m.alive(), "levantou de novo");
        }
    }
}

#[test]
fn escondido_e_enterrado_nao_apanham() {
    let mut m = Mob::new(Kind::Eremita, 100.0, 100.0);
    m.state = State::Escondido;
    assert!(!m.hit(90.0, 100.0, 0.0));
    let mut c = Mob::new(Kind::Cobra, 100.0, 100.0);
    c.state = State::Enterrado;
    assert!(!c.hit(90.0, 100.0, 0.0));
    assert!(!c.touches(100.0, 100.0));
    let mut g = Mob::new(Kind::Gralha, 100.0, 100.0);
    g.state = State::Chase; // lá no alto
    assert!(!g.hit(90.0, 100.0, 0.0));
}

#[test]
fn sanguessuga_gruda_e_solta_rolando() {
    if !has_world() {
        return;
    }
    let mut h = com(Kind::Sanguessuga, 8.0);
    h.mobs[0].state = State::Dash;
    h.mobs[0].t = 0.2;
    passa(&mut h, 0.2, &Input::default());
    assert_eq!(h.mobs[0].state, State::Grudado);
    // Vai junto com o gato e continua tirando vida.
    let lives = h.hud.lives;
    passa(
        &mut h,
        2.0,
        &Input {
            dx: 1.0,
            ..Default::default()
        },
    );
    assert!((h.mobs[0].x - h.cat.x).abs() < 8.0);
    assert!(h.hud.lives < lives || h.hud.cracked);
    // Rolando, solta.
    passa(
        &mut h,
        0.1,
        &Input {
            roll: true,
            dx: 1.0,
            ..Default::default()
        },
    );
    assert_ne!(h.mobs[0].state, State::Grudado);
}

#[test]
fn teia_prende_e_esporos_deixam_lento() {
    if !has_world() {
        return;
    }
    // Teia da aranha: o gato não sai do lugar.
    let mut h = com(Kind::Aranha, 30.0);
    h.mobs[0].face = -1.0;
    h.mobs[0].look = (-1.0, 0.0);
    h.mobs[0].state = State::Dash;
    h.mobs[0].t = 0.45 * 0.5;
    h.mobs[0].dur = 0.45;
    passa(&mut h, 0.1, &Input::default());
    assert!(h.mal.preso > 0.0, "teia não prendeu");
    let x = h.cat.x;
    passa(
        &mut h,
        0.3,
        &Input {
            dx: 1.0,
            ..Default::default()
        },
    );
    assert!((h.cat.x - x).abs() < 1.0);
    // Esporos: anda pela metade.
    let mut h = com(Kind::Cogumelo, 14.0);
    h.mobs[0].state = State::Dash;
    h.mobs[0].t = 0.5;
    h.mobs[0].dur = 0.5;
    passa(&mut h, 0.05, &Input::default());
    assert!(h.mal.lento > 0.0, "esporos não pegaram");
    // Veneno do escorpião: perde mais depois.
    let mut h = com(Kind::Escorpiao, 4.0);
    h.mobs[0].state = State::Dash;
    h.mobs[0].t = 0.2;
    passa(&mut h, 0.1, &Input::default());
    let depois = (h.hud.lives, h.hud.cracked);
    h.hit_cool = 0.0;
    h.mobs.clear();
    passa(&mut h, 4.0, &Input::default());
    assert_ne!(
        (h.hud.lives, h.hud.cracked),
        depois,
        "veneno não tirou nada"
    );
}

#[test]
fn lingua_do_sapo_puxa() {
    if !has_world() {
        return;
    }
    let mut h = com(Kind::Sapo, 34.0);
    h.mobs[0].face = -1.0;
    h.mobs[0].look = (-1.0, 0.0);
    h.mobs[0].state = State::Dash;
    h.mobs[0].t = 0.2;
    h.mobs[0].dur = 0.4;
    let d0 = h.mobs[0].x - h.cat.x;
    passa(&mut h, 0.25, &Input::default());
    let d1 = h.mobs[0].x - h.cat.x;
    assert!(d1 < d0 - 4.0, "não puxou: {d0} -> {d1}");
}

/// Prévia: MONSTROS_FILME=pasta grava (ppm) cada região: os quatro dela
/// soltos na floresta, brigando com o gato.
#[test]
#[ignore]
fn filme_monstros() {
    let Ok(dir) = std::env::var("MONSTROS_FILME") else {
        return;
    };
    let pal = [0xf08a2cu32; 3];
    let look = casa::Look {
        table: prismo::layout::Table::simple(),
        pal: &pal,
        scale: 2,
    };
    let mut buf = Vec::new();
    let mut n = 0usize;
    for (r, reg) in ["floresta", "praia", "pantano", "deserto", "caverna"]
        .iter()
        .enumerate()
    {
        prismo::rng::seed(21 + r as u64);
        let mut h = House::new().unwrap();
        h.set_manual(true);
        assert!(h.go_to("floresta", "de_jardim"));
        h.mobs.clear();
        // Um lugar aberto mais pra dentro.
        let (w, hh) = (h.room.data.w as f64, h.room.data.h as f64);
        let c = h.room.nearest_free(w * 0.42, hh * 0.62).unwrap();
        let (cx, cy) = Room::center(c);
        h.put_cat(cx, cy);
        let kinds = Kind::da_regiao(reg).unwrap();
        for (i, k) in kinds.into_iter().enumerate() {
            let a = i as f64 * 1.6 + 0.4;
            let p = h
                .room
                .nearest_free(cx + a.cos() * 70.0, cy + a.sin() * 45.0)
                .unwrap();
            let (x, y) = Room::center(p);
            let mut m = Mob::new(k, x, y);
            m.awake = true;
            m.state = State::Idle;
            h.mobs.push(m);
        }
        h.hit_cool = 0.0;
        for k in 0..60 * 9 {
            h.hud.refill();
            let near = h
                .mobs
                .iter()
                .filter(|m| m.vulneravel())
                .map(|m| (m.x, m.y))
                .min_by(|a, b| {
                    let da = (a.0 - h.cat.x).hypot(a.1 - h.cat.y);
                    let db = (b.0 - h.cat.x).hypot(b.1 - h.cat.y);
                    da.total_cmp(&db)
                });
            let inp = match near {
                Some((mx, my)) if k > 90 => {
                    let (dx, dy) = (mx - h.cat.x, my - h.cat.y);
                    let d = dx.hypot(dy);
                    if d < 24.0 {
                        Input {
                            attack: k % 16 == 0,
                            look: Some((dx, dy - 10.0)),
                            ..Default::default()
                        }
                    } else {
                        Input {
                            dx: dx / d * 0.6,
                            dy: dy / d * 0.6,
                            roll: k % 100 == 0,
                            ..Default::default()
                        }
                    }
                }
                _ => Input::default(),
            };
            h.step(1.0 / 60.0, &inp);
            if k % 2 == 1 {
                continue;
            }
            let (_, _, w, hh) = h.view();
            casa::render_world(&h, &look, &mut buf);
            casa::render_fx(&h, &mut buf);
            if *reg == "caverna" {
                // Escuro como na caverna, com as luzes de quem brilha.
                let lights = h.lights();
                let (vx, vy, _, _) = h.view();
                for y in 0..hh {
                    for x in 0..w {
                        let l = casa::light_at(&lights, (x + vx) as f64, (y + vy) as f64);
                        let l = 0.25 + 0.75 * l;
                        let p = &mut buf[(y * w + x) as usize];
                        let ch = |s: u32| ((((*p >> s) & 0xff) as f64 * l) as u32) << s;
                        *p = ch(16) | ch(8) | ch(0);
                    }
                }
            }
            let mut s = format!("P6 {w} {hh} 255\n").into_bytes();
            for p in &buf {
                s.extend_from_slice(&[(p >> 16) as u8, (p >> 8) as u8, *p as u8]);
            }
            std::fs::write(format!("{dir}/{reg}-{n:04}.ppm"), s).unwrap();
            n += 1;
        }
    }
}
