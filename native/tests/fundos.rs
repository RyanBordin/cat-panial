// Os fundos de casa: quarto → (direita) hall → quintal → caverna escura, com a
// grade trancada lá no fundo.
use prismo::casa::{self, House};

fn input(dx: f64, dy: f64) -> casa::Input {
    casa::Input {
        dx,
        dy,
        ..Default::default()
    }
}

fn has_backyard() -> bool {
    casa::available()
        && House::map_exists("hall")
        && House::map_exists("quintal")
        && House::map_exists("caverna")
}

/// Anda (controlado, pelo caminho livre) até a passagem para `dest`,
/// chamando `rec` a cada passo. Devolve se trocou de mapa.
fn walk_rec(h: &mut House, dest: &str, rec: &mut dyn FnMut(&House)) -> bool {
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
    for _ in 0..20000 {
        if h.place() != from {
            return true;
        }
        if h.notice.is_some() && i == pts.len() - 1 {
            return false;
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
fn do_quarto_ate_a_grade_da_caverna_e_de_volta() {
    if !has_backyard() {
        eprintln!("sem os mapas dos fundos neste build: pulando");
        return;
    }
    prismo::rng::seed(3);
    let mut h = House::new().unwrap();
    h.set_manual(true);
    assert_eq!(h.place(), "sala");
    // Sai do quarto pela direita (a esquerda continua sendo o corredor).
    let doors = h.doors();
    let right = doors
        .iter()
        .find(|d| d.dest == "hall")
        .expect("sem porta para o hall");
    let left = doors
        .iter()
        .find(|d| d.dest == "corredor")
        .expect("sem porta para o corredor");
    assert!(right.x > left.x);
    assert!(walk_rec(&mut h, "hall", &mut |_| {}));
    assert_eq!(h.place(), "hall");
    assert!(h.in_city(), "fora do quarto, o quarto fica guardado");
    // Do hall, a porta dos fundos dá no quintal.
    assert!(walk_rec(&mut h, "quintal", &mut |_| {}));
    assert_eq!(h.place(), "quintal");
    assert!(!h.dark(), "o quintal é de dia");
    assert!(walk_rec(&mut h, "caverna", &mut |_| {}));
    assert_eq!(h.place(), "caverna");
    assert!(h.dark());
    // Os monstros da caverna derrubariam o gato no caminho (ele acordaria
    // em casa e o teste acharia que a grade abriu): aqui só a grade conta.
    h.mobs.clear();
    // A grade não abre: aviso de chave, e o gato continua na caverna.
    assert!(!walk_rec(&mut h, "caverna_funda", &mut |_| {}));
    assert_eq!(h.place(), "caverna");
    let (t, _) = h.notice.clone().expect("sem aviso na grade");
    assert!(t.contains("chave"), "{t}");
    // E dá para voltar até o quarto, chegando pela direita.
    for _ in 0..200 {
        h.step(1.0 / 60.0, &input(0.0, 0.0));
    }
    assert!(walk_rec(&mut h, "quintal", &mut |_| {}));
    assert_eq!(h.place(), "quintal");
    assert!(walk_rec(&mut h, "hall", &mut |_| {}));
    assert_eq!(h.place(), "hall");
    assert!(walk_rec(&mut h, "sala", &mut |_| {}));
    assert_eq!(h.place(), "sala");
    assert!(
        h.cat.x > h.room.data.w as f64 * 0.6,
        "chegou em x={}",
        h.cat.x
    );
    assert!(!h.in_city());
}

#[test]
fn caverna_escura_so_clareia_perto_da_luz() {
    if !has_backyard() {
        return;
    }
    let mut h = House::new().unwrap();
    h.set_manual(true);
    assert!(h.go_to("caverna", "de_quintal"));
    let lights = h.lights();
    assert!(lights.len() >= 4, "{} luzes", lights.len());
    let (cx, cy) = (h.cat.x, h.cat.y - 6.0);
    assert_eq!(casa::light_at(&lights, cx, cy), 1.0);
    // Lá em cima, atrás da grade, longe de tudo: escuro.
    let g = h
        .doors()
        .into_iter()
        .find(|d| d.dest == "caverna_funda")
        .unwrap();
    let only_cat = &lights[..1];
    assert_eq!(casa::light_at(only_cat, g.x as f64, g.y as f64 - 60.0), 0.0);
    // Na tela, perto do gato fica claro e longe fica bem escuro.
    let pal = [0xf08a2cu32; 3];
    let look = casa::Look {
        table: prismo::layout::Table::simple(),
        pal: &pal,
        scale: 2,
    };
    let mut buf = Vec::new();
    casa::render_world(&h, &look, &mut buf);
    let before = buf.clone();
    casa::render_dark(&h, &mut buf);
    let (vx, vy, w, _) = h.view();
    let at = |x: f64, y: f64| ((y as i32 - vy) * w + (x as i32 - vx)) as usize;
    let i = at(cx + 4.0, cy + 2.0);
    assert_eq!(buf[i], before[i], "perto do gato não escurece");
    let lum = |p: u32| ((p >> 16) & 255) + ((p >> 8) & 255) + (p & 255);
    let dark_px = buf.iter().filter(|&&p| lum(p) < 40).count();
    assert!(
        dark_px > buf.len() / 3,
        "só {dark_px} de {} pixels escuros",
        buf.len()
    );
}

/// Prévia: FUNDOS_FILME=pasta grava o passeio do quarto até a grade (ppm).
#[test]
#[ignore]
fn filme_fundos() {
    let Ok(dir) = std::env::var("FUNDOS_FILME") else {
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
        if tick % 3 != 0 {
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
    walk_rec(&mut h, "hall", &mut rec);
    walk_rec(&mut h, "quintal", &mut rec);
    walk_rec(&mut h, "caverna", &mut rec);
    walk_rec(&mut h, "caverna_funda", &mut rec);
    for _ in 0..90 {
        h.step(1.0 / 60.0, &input(0.0, 0.0));
        rec(&h);
    }
}
