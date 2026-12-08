// A cidade de Rivera: mapa grande com câmera, colisão e ida e volta de casa.
use prismo::casa::{self, House};

fn input(dx: f64, dy: f64, run: bool) -> casa::Input {
    casa::Input {
        dx,
        dy,
        run,
        ..Default::default()
    }
}

#[test]
fn passeio_em_rivera() {
    if !casa::available() || !House::has_city() {
        eprintln!("sem a cidade neste build: pulando");
        return;
    }
    prismo::rng::seed(3);
    let mut h = House::new().unwrap();
    let screen = (h.room.data.w, h.room.data.h);
    assert!(!h.in_city());
    assert_eq!(h.view(), (0, 0, screen.0, screen.1));
    assert!(h.go_city());
    assert!(h.in_city());
    assert_eq!(h.room.data.name, casa::CITY);
    // A câmera mostra um pedaço com a proporção da janela.
    let (vx, vy, vw, vh) = h.view();
    assert!(vw < h.room.data.w && vh < h.room.data.h);
    let ratio = |a: i32, b: i32| a as f64 / b as f64;
    assert!((ratio(vw, vh) - ratio(screen.0, screen.1)).abs() < 0.02);
    // O gato nasce na porta de casa, livre, e a câmera está nele.
    let (cx, cy) = (h.cat.x, h.cat.y);
    assert!(h.room.open_at(cx.round() as i32, cy.round() as i32));
    assert!(cx >= vx as f64 && cx < (vx + vw) as f64);
    assert!(cy >= vy as f64 && cy < (vy + vh) as f64);

    // Passeio controlado: anda para todo lado e nunca entra em prédio,
    // árvore ou muralha.
    h.set_manual(true);
    let dirs = [
        (1.0, 0.0),
        (0.0, 1.0),
        (-1.0, 0.0),
        (0.0, -1.0),
        (0.7, 0.7),
        (-0.7, 0.7),
        (0.7, -0.7),
        (-0.7, -0.7),
    ];
    // Sorteio fixo (LCG): uma sequência periódica de direções se anula e
    // deixa o gato rodando em volta do ponto de partida.
    let mut seed = 12345u64;
    let mut far = 0.0f64;
    for k in 0..400 {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let (dx, dy) = dirs[(seed >> 33) as usize % dirs.len()];
        let inp = input(dx, dy, k % 3 == 0);
        for _ in 0..12 {
            h.step(1.0 / 30.0, &inp);
            let (x, y) = (h.cat.x.round() as i32, h.cat.y.round() as i32);
            // Lá no alto (subiu correndo numa árvore ou num prédio) o gato
            // fica em cima da coisa, e aí vale estar no pé dela.
            assert!(
                h.cat.up_high() || !h.room.blocks_point(h.cat.x, h.cat.y),
                "gato dentro de algo em ({x}, {y})"
            );
            let (vx, vy, vw, vh) = h.view();
            assert!(vx >= 0 && vy >= 0 && vx + vw <= h.room.data.w && vy + vh <= h.room.data.h);
        }
        far = far.max((h.cat.x - cx).hypot(h.cat.y - cy));
        if !h.in_city() {
            // Entrou em casa pela porta: volta para a rua.
            assert!(h.go_city());
        }
    }
    assert!(far > 200.0, "o gato quase não saiu do lugar ({far})");

    // Desenho: só o pedaço da câmera.
    let pal = [0xf08a2cu32; 3];
    let look = casa::Look {
        table: prismo::layout::Table::simple(),
        pal: &pal,
        scale: 2,
    };
    let mut buf = Vec::new();
    casa::render_view(&h.room, Some(&h.cat), &look, h.view(), &mut buf);
    assert_eq!(buf.len() as i32, vw * vh);
    assert!(buf.iter().filter(|&&p| p != 0).count() as i32 > vw * vh / 2);

    // Voltar para casa: o quarto como estava, sem câmera.
    h.go_home();
    assert!(!h.in_city());
    assert_eq!(h.room.data.name, "sala");
    assert_eq!(h.view(), (0, 0, screen.0, screen.1));
}

/// A porta da casa do Prismo em Rivera é só cenário: encostar nela não
/// leva de volta para o quarto (o caminho de volta é pela floresta).
#[test]
fn porta_de_casa_nao_teleporta() {
    if !casa::available() || !House::has_city() {
        return;
    }
    let mut h = House::new().unwrap();
    assert!(h.go_city());
    h.set_manual(true);
    let (x, y) = h.room.point("casa").unwrap();
    h.cat.x = x;
    h.cat.y = y + 14.0;
    for _ in 0..60 {
        h.step(1.0 / 30.0, &input(0.0, -1.0, false));
        assert!(h.in_city(), "a porta de casa levou de volta ao quarto");
    }
}

/// Prévia: CIDADE_FILME=pasta grava os quadros (ppm) de um passeio.
#[test]
#[ignore]
fn filme_rivera() {
    let Ok(dir) = std::env::var("CIDADE_FILME") else {
        return;
    };
    let mut h = House::new().unwrap();
    assert!(h.go_city());
    h.set_manual(true);
    let pal = [0xf08a2cu32; 3];
    let look = casa::Look {
        table: prismo::layout::Table::simple(),
        pal: &pal,
        scale: 2,
    };
    let script: Vec<(f64, (f64, f64), bool)> = vec![
        (0.6, (0.0, 0.0), false),
        (1.2, (0.0, 1.0), false),
        (2.6, (1.0, 0.0), true),
        (1.4, (0.0, -1.0), false),
        (1.0, (1.0, 0.0), false),
        (2.2, (0.0, -1.0), true),
        (2.2, (-1.0, 0.0), true),
        (1.6, (0.0, 1.0), true),
        (0.6, (0.0, 0.0), false),
    ];
    let mut buf = Vec::new();
    let mut n = 0;
    for (secs, (dx, dy), run) in script {
        let steps = (secs * 30.0) as i32;
        for _ in 0..steps {
            h.step(1.0 / 30.0, &input(dx, dy, run));
            let (_, _, w, hh) = h.view();
            casa::render_view(&h.room, Some(&h.cat), &look, h.view(), &mut buf);
            casa::render_fx(&h, &mut buf);
            let mut s = format!("P6 {w} {hh} 255\n").into_bytes();
            for p in &buf {
                s.extend_from_slice(&[(p >> 16) as u8, (p >> 8) as u8, *p as u8]);
            }
            std::fs::write(format!("{dir}/f{n:04}.ppm"), s).unwrap();
            n += 1;
        }
    }
}
