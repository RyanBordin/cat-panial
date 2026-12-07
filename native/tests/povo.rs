// O povo de Rivera: NPCs (gerador aprovado em tools/npcs) e os outros gatos.
use prismo::casa::{self, House};
use prismo::povo::{Jeito, Tipo, PASSANTES};

fn cidade() -> Option<House> {
    if !casa::available() || !House::has_city() {
        eprintln!("sem a cidade neste build: pulando");
        return None;
    }
    prismo::rng::seed(7);
    let mut h = House::new().unwrap();
    assert!(h.go_city());
    Some(h)
}

#[test]
fn rivera_cheia_de_gente() {
    let Some(mut h) = cidade() else { return };
    let pts = h.room.data.points;
    let npcs = pts.iter().filter(|p| p.0.starts_with("npc_")).count();
    let gatos = pts
        .iter()
        .filter(|p| p.0.starts_with("gato_") && p.0 != "gato_secreto")
        .count();
    let povo = &h.povo.gente;
    let n_npc = povo.iter().filter(|p| !p.is_gato()).count();
    let n_gato = povo.iter().filter(|p| p.is_gato()).count();
    // Todo ponto vira alguém, e os passantes enchem a cidade.
    assert_eq!(n_gato, gatos);
    assert_eq!(n_npc, npcs + PASSANTES, "npcs no mapa: {npcs}");
    assert!(n_npc >= 80, "cidade vazia: {n_npc}");
    assert!(!povo.iter().any(|p| p.id == "gato_secreto"));
    // Todos nascem em chão livre.
    for p in povo {
        assert!(
            h.room.open_at(p.x.round() as i32, p.y.round() as i32),
            "{} preso",
            p.id
        );
    }
    // Do estilo aprovado: 8 de largura, uns 16 de altura, sem contorno preto.
    for p in povo {
        if let Tipo::Npc { quadros, .. } = &p.tipo {
            assert_eq!(quadros.len(), 6);
            for q in quadros {
                let xs: Vec<i32> = q.iter().map(|v| v.0 as i32).collect();
                let ys: Vec<i32> = q.iter().map(|v| v.1 as i32).collect();
                assert!(*xs.iter().min().unwrap() >= 0 && *xs.iter().max().unwrap() <= 7);
                assert_eq!(*ys.iter().max().unwrap(), 0, "{} sem pé", p.id);
                assert!(*ys.iter().min().unwrap() >= -17, "{} alto demais", p.id);
                assert!(!q.iter().any(|v| v.2 == 0), "{} com preto", p.id);
            }
        }
    }
    // O visual de cada um é sempre o mesmo (não muda entre visitas).
    let antes: Vec<_> = povo
        .iter()
        .filter_map(|p| match &p.tipo {
            Tipo::Npc { quadros, .. } => Some(quadros[0].clone()),
            _ => None,
        })
        .collect();
    h.go_home();
    assert!(h.povo.is_empty());
    assert!(h.go_city());
    let depois: Vec<_> = h
        .povo
        .gente
        .iter()
        .filter_map(|p| match &p.tipo {
            Tipo::Npc { quadros, .. } => Some(quadros[0].clone()),
            _ => None,
        })
        .collect();
    assert_eq!(antes, depois);
}

#[test]
fn povo_anda_sem_entrar_em_parede() {
    let Some(mut h) = cidade() else { return };
    let inicio: Vec<(f64, f64)> = h.povo.gente.iter().map(|p| (p.x, p.y)).collect();
    let mut longe = vec![0.0f64; inicio.len()];
    let parado = casa::Input::default();
    for _ in 0..30 * 90 {
        h.step(1.0 / 30.0, &parado);
        for (i, p) in h.povo.gente.iter().enumerate() {
            assert!(
                h.room.open_at(p.x.round() as i32, p.y.round() as i32),
                "{} entrou na parede",
                p.id
            );
            let d = (p.x - inicio[i].0).hypot(p.y - inicio[i].1);
            longe[i] = longe[i].max(d);
        }
    }
    // Quem é de andar andou; quem é de ficar ficou perto do lugar.
    let mut andaram = 0;
    for (i, p) in h.povo.gente.iter().enumerate() {
        match &p.tipo {
            Tipo::Npc {
                jeito: Jeito::Fixo, ..
            } => {
                assert!(longe[i] < 30.0, "{} saiu do balcão ({:.0})", p.id, longe[i])
            }
            Tipo::Npc {
                jeito: Jeito::Passante,
                ..
            } if longe[i] > 40.0 => andaram += 1,
            _ => {}
        }
    }
    assert!(andaram > PASSANTES / 2, "só {andaram} passantes andaram");
}

#[test]
fn conversa_com_npc() {
    let Some(mut h) = cidade() else { return };
    h.set_manual(true);
    // Leva o gato para o lado da padeira e aperta a ação.
    let i = h
        .povo
        .gente
        .iter()
        .position(|p| p.id == "npc_padaria")
        .expect("padeira no mapa");
    let (px, py) = (h.povo.gente[i].x, h.povo.gente[i].y);
    let (cx, cy) = prismo::povo::livre_perto(&h.room, px + 16.0, py, 30.0).unwrap();
    h.put_cat(cx, cy);
    h.step(1.0 / 30.0, &casa::Input::default());
    assert!(h.povo.gente[i].perto, "padeira não viu o gato");
    // Ela para e olha para o gato.
    assert_eq!(h.povo.gente[i].face, if cx > px { 1 } else { -1 });
    let ação = casa::Input {
        action: true,
        ..Default::default()
    };
    h.step(1.0 / 30.0, &ação);
    let (t, _) = h.notice.clone().expect("sem fala");
    assert!(t.starts_with("Padeira: "), "{t}");
}

/// Prévias: POVO_FILME=pasta grava a folha de NPCs, um passeio pela praça
/// (ppm) e a cidade inteira com o povo.
#[test]
#[ignore]
fn filme_povo() {
    let Ok(dir) = std::env::var("POVO_FILME") else {
        return;
    };
    let Some(mut h) = cidade() else { return };
    let pal = [0xe8893fu32; 3];
    let look = casa::Look {
        table: prismo::layout::Table::simple(),
        pal: &pal,
        scale: 2,
    };
    let save = |name: &str, w: i32, hh: i32, buf: &[u32]| {
        let mut s = format!("P6 {w} {hh} 255\n").into_bytes();
        for p in buf {
            s.extend_from_slice(&[(p >> 16) as u8, (p >> 8) as u8, *p as u8]);
        }
        std::fs::write(format!("{dir}/{name}.ppm"), s).unwrap();
    };
    // Lista de quem é quem (para a folha).
    let mut lista = String::new();
    for p in &h.povo.gente {
        lista += &format!("{}\t{}\t{}\t{}\n", p.id, p.nome, p.x.round(), p.y.round());
    }
    std::fs::write(format!("{dir}/povo.txt"), lista).unwrap();
    // Folha: cada um parado, em grade (12 por linha, células de 24x44).
    {
        let (cw, ch, cols) = (24, 44, 12);
        let rows = (h.povo.gente.len() as i32 + cols - 1) / cols;
        let (w, hh) = (cw * cols, ch * rows);
        let mut buf = vec![0xd4ba83u32; (w * hh) as usize];
        for (i, p) in h.povo.gente.iter().enumerate() {
            let (gx, gy) = (i as i32 % cols * cw + cw / 2, i as i32 / cols * ch + ch - 6);
            for (dx, dy, c) in p.pixels(2) {
                let (x, y) = (gx + dx, gy + dy);
                if x >= 0 && y >= 0 && x < w && y < hh {
                    buf[(y * w + x) as usize] = c;
                }
            }
        }
        save("folha", w, hh, &buf);
    }
    // Cidade inteira depois de um tempinho.
    for _ in 0..30 * 5 {
        h.step(1.0 / 30.0, &casa::Input::default());
    }
    {
        let (w, hh) = (h.room.data.w, h.room.data.h);
        let mut sprites: Vec<casa::Sprite> = h
            .povo
            .gente
            .iter()
            .map(|p| {
                let (x, y) = (p.x.round() as i32, p.y.round() as i32);
                casa::Sprite {
                    depth: y,
                    px: p
                        .pixels(2)
                        .into_iter()
                        .map(|(dx, dy, c)| (x + dx, y + dy, c, 1.0))
                        .collect(),
                }
            })
            .collect();
        let mut buf = Vec::new();
        casa::render_view_with(&h.room, None, &look, (0, 0, w, hh), &mut sprites, &mut buf);
        save("rivera-povo", w, hh, &buf);
    }
    // Passeio: anda até cada um de uma lista, para do lado e conversa.
    h.set_manual(true);
    let roteiro: Vec<String> = std::env::var("POVO_ROTEIRO")
        .unwrap_or(
            "npc_padaria,gato_da_padaria,npc_feirante1,npc_feirante2,gato_praca1,npc_garcom".into(),
        )
        .split(',')
        .map(|s| s.to_string())
        .collect();
    let mut n = 0usize;
    let mut buf = Vec::new();
    let mut rec = |h: &House, n: &mut usize| {
        let (_, _, w, hh) = h.view();
        casa::render_world(h, &look, &mut buf);
        casa::render_fx(h, &mut buf);
        save(&format!("f{:04}", *n), w, hh, &buf);
        *n += 1;
    };
    // Começa perto do primeiro.
    if let Some(p) = h.povo.gente.iter().find(|p| p.id == roteiro[0]) {
        if let Some((x, y)) = prismo::povo::livre_perto(&h.room, p.x - 90.0, p.y + 10.0, 60.0) {
            h.put_cat(x, y);
        }
    }
    for alvo in &roteiro {
        let mut path: Vec<(f64, f64)> = Vec::new();
        for k in 0..30 * 12 {
            let Some(p) = h.povo.gente.iter().find(|p| &p.id == alvo) else {
                break;
            };
            let (tx, ty) = (p.x + if h.cat.x > p.x { 18.0 } else { -18.0 }, p.y + 2.0);
            let d = (tx - h.cat.x).hypot(ty - h.cat.y);
            if d < 6.0 {
                break;
            }
            if k % 20 == 0 || path.is_empty() {
                path = h
                    .room
                    .nearest_free(tx, ty)
                    .and_then(|g| h.room.path(h.cat.x, h.cat.y, g))
                    .unwrap_or_default();
            }
            while path.len() > 1 && (path[0].0 - h.cat.x).hypot(path[0].1 - h.cat.y) < 4.0 {
                path.remove(0);
            }
            let (px, py) = path.first().copied().unwrap_or((tx, ty));
            let (dx, dy) = (px - h.cat.x, py - h.cat.y);
            let q = dx.hypot(dy).max(1e-6);
            let inp = casa::Input {
                dx: dx / q,
                dy: dy / q,
                ..Default::default()
            };
            h.step(1.0 / 30.0, &inp);
            if k % 2 == 0 {
                rec(&h, &mut n);
            }
        }
        // Para do lado e conversa.
        for k in 0..30 * 3 {
            let inp = casa::Input {
                action: k == 8,
                ..Default::default()
            };
            h.step(1.0 / 30.0, &inp);
            if k % 2 == 0 {
                rec(&h, &mut n);
            }
        }
    }
}
