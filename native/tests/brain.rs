// Os mesmos testes do cérebro da versão em JavaScript (test/brain.test.js).
// Cada teste fixa a semente dos sorteios, para dar sempre o mesmo resultado.

use cat_panial::ball::{Ball, BallSt};
use cat_panial::brain::*;
use cat_panial::rng::seed;
use cat_panial::world::*;
use std::collections::HashSet;

const S: f64 = 4.0;
const DT: f64 = 1.0 / 60.0;

fn rect(x: f64, y: f64, width: f64, height: f64) -> Rect {
    Rect {
        x,
        y,
        width,
        height,
    }
}
fn disp(id: u64, x: f64, w: f64, h: f64) -> Display {
    Display {
        id,
        bounds: rect(x, 0.0, w, h),
        work: rect(x, 0.0, w, h - 40.0),
    }
}
fn display() -> Display {
    disp(1, 0.0, 1920.0, 1080.0)
}
fn win(key: u64, x: f64, y: f64, w: f64, h: f64) -> Win {
    Win {
        key,
        rect: rect(x, y, w, h),
    }
}
const BOUNDS: Bounds = Bounds {
    x1: 0.0,
    x2: 1920.0,
    top: 0.0,
    bottom: 1040.0,
};

fn world(windows: &[Win], cursor: Option<(f64, f64)>) -> World {
    World {
        surfaces: build_surfaces(&[display()], windows, 40.0, 40.0),
        bounds: BOUNDS,
        screens: vec![],
        home: None,
        cursor,
        ..Default::default()
    }
}
fn bw(displays: &[Display], lock: Option<u64>, cursor: Option<(f64, f64)>) -> World {
    build_world(displays, &[], lock, cursor, 40.0, 40.0)
}
fn run(cat: &mut Cat, w: &World, seconds: f64) {
    let mut t = 0.0;
    while t < seconds {
        step(cat, DT, w, None);
        t += DT;
    }
}
fn ground(w: &World) -> Surface {
    *w.surfaces.iter().find(|s| s.kind == Kind::Ground).unwrap()
}
fn sign(v: f64) -> f64 {
    if v > 0.0 {
        1.0
    } else if v < 0.0 {
        -1.0
    } else {
        0.0
    }
}

#[test]
fn subtract_corta_os_trechos_cobertos() {
    seed(7);
    assert_eq!(
        subtract(0.0, 100.0, &[(20.0, 30.0), (80.0, 200.0)]),
        vec![(0.0, 20.0), (30.0, 80.0)]
    );
    assert_eq!(subtract(0.0, 100.0, &[(-10.0, 200.0)]), vec![]);
}

#[test]
fn topo_de_janela_vira_plataforma_menos_onde_outra_esta_na_frente() {
    seed(7);
    let s = build_surfaces(
        &[display()],
        &[
            win(1, 300.0, 200.0, 400.0, 300.0),
            win(2, 100.0, 400.0, 800.0, 300.0),
        ],
        40.0,
        40.0,
    );
    let b: Vec<(f64, f64)> = s
        .iter()
        .filter(|x| x.key == Key::Win(2))
        .map(|x| (x.x1, x.x2))
        .collect();
    assert_eq!(b, vec![(100.0, 300.0), (700.0, 900.0)]);
    assert!(s.iter().any(|x| x.key == Key::Win(1) && x.y == 200.0));
    assert!(s.iter().any(|x| x.kind == Kind::Ground && x.y == 1040.0));
}

#[test]
fn janela_maximizada_nao_vira_plataforma() {
    seed(7);
    let s = build_surfaces(
        &[display()],
        &[win(1, 0.0, 0.0, 1920.0, 1040.0)],
        40.0,
        40.0,
    );
    assert_eq!(s.iter().filter(|x| x.kind == Kind::Window).count(), 0);
}

#[test]
fn o_gato_cai_e_pousa_no_chao() {
    seed(7);
    let mut cat = Cat::new(500.0, 100.0, S);
    run(&mut cat, &world(&[], None), 3.0);
    assert_eq!(cat.y, 1040.0);
    assert_ne!(cat.st, St::Air);
    assert_eq!(cat.surf_key, Some(Key::Ground(1)));
}

#[test]
fn caindo_ele_pousa_em_cima_de_uma_janela_no_caminho() {
    seed(7);
    let mut cat = Cat::new(500.0, 100.0, S);
    let w = world(&[win(1, 300.0, 600.0, 500.0, 300.0)], None);
    run(&mut cat, &w, 0.2);
    let mut i = 0;
    while i < 200 && cat.st == St::Air {
        step(&mut cat, DT, &w, None);
        i += 1;
    }
    assert_eq!(cat.y, 600.0);
    assert_eq!(cat.surf_key, Some(Key::Win(1)));
}

#[test]
fn o_arco_balistico_chega_no_ponto_pedido() {
    seed(7);
    let g = TUNING.gravity * S;
    let b = ballistic(0.0, 1000.0, 200.0, 700.0, 40.0, g);
    assert!((b.vx * b.t - 200.0).abs() < 1e-6);
    assert!((1000.0 + b.vy * b.t + g * b.t * b.t / 2.0 - 700.0).abs() < 1e-6);
}

#[test]
fn acha_pulo_para_janela_ao_alcance_e_nao_para_uma_longe() {
    seed(7);
    let mut cat = Cat::new(500.0, 1040.0, S);
    let near = world(&[win(1, 450.0, 900.0, 400.0, 140.0)], None);
    let cur = ground(&near);
    cat.surf_key = Some(cur.key);
    let j = pick_jump(&cat, &cur, &near.surfaces, &BOUNDS, &[]);
    assert_eq!(j.unwrap().land.key, Some(Key::Win(1)));
    let far = world(&[win(2, 450.0, 200.0, 400.0, 140.0)], None);
    assert!(pick_jump(&cat, &ground(&far), &far.surfaces, &BOUNDS, &[]).is_none());
}

#[test]
fn pulando_ele_sobe_numa_janela_e_fica_la() {
    seed(7);
    let w = world(&[win(1, 450.0, 900.0, 400.0, 140.0)], None);
    let mut ok = false;
    for _ in 0..40 {
        let mut cat = Cat::new(380.0, 1040.0, S);
        run(&mut cat, &w, 0.5);
        cat.target = pick_jump(&cat, &ground(&w), &w.surfaces, &BOUNDS, &[]).map(Into::into);
        cat.st = St::Move;
        cat.t = 0.0;
        run(&mut cat, &w, 4.0);
        ok = cat.surf_key == Some(Key::Win(1)) && cat.y == 900.0;
        if ok {
            break;
        }
    }
    assert!(ok);
}

#[test]
fn anda_junto_quando_a_janela_e_arrastada() {
    seed(7);
    let mut cat = Cat::new(500.0, 100.0, S);
    let at = |dx: f64| world(&[win(1, 300.0 + dx, 600.0, 500.0, 300.0)], None);
    run(&mut cat, &at(0.0), 2.0);
    command(&mut cat, Command::Sleep);
    run(&mut cat, &at(0.0), 0.5);
    let x0 = cat.x;
    let mut t = 0.0;
    while t < 1.0 {
        step(&mut cat, DT, &at((t * 300.0f64).min(150.0)), None);
        t += DT;
    }
    assert_eq!(cat.surf_key, Some(Key::Win(1)));
    assert!((cat.x - (x0 + 150.0)).abs() < 1e-6);
}

#[test]
fn se_a_janela_some_ele_cai_ate_o_chao() {
    seed(7);
    let mut cat = Cat::new(500.0, 100.0, S);
    run(
        &mut cat,
        &world(&[win(1, 300.0, 600.0, 500.0, 300.0)], None),
        2.0,
    );
    assert_eq!(cat.surf_key, Some(Key::Win(1)));
    run(&mut cat, &world(&[], None), 2.0);
    assert_eq!(cat.surf_key, Some(Key::Ground(1)));
}

#[test]
fn pendurado_segue_a_mao_e_solto_cai_de_pe() {
    seed(7);
    let mut cat = Cat::new(500.0, 1040.0, S);
    let w = world(&[], None);
    run(&mut cat, &w, 1.0);
    grab(&mut cat, By::Scruff);
    for i in 0..30 {
        let h = cat.hold.as_mut().unwrap();
        h.x = 500.0 + i as f64 * 10.0;
        h.y = 400.0;
        step(&mut cat, DT, &w, None);
    }
    assert_eq!(cat.x, 790.0);
    assert!(cat.hold.unwrap().shear < 0.0);
    release(&mut cat);
    assert_eq!(cat.st, St::Air);
    assert!(cat.vx > 0.0);
    run(&mut cat, &w, 3.0);
    assert_eq!(cat.y, 1040.0);
}

#[test]
fn cutucar_acorda_o_gato_dormindo() {
    seed(7);
    let mut cat = Cat::new(500.0, 1040.0, S);
    let w = world(&[], None);
    run(&mut cat, &w, 1.0);
    command(&mut cat, Command::Sleep);
    run(&mut cat, &w, 2.5);
    assert_eq!(cat.st, St::Sleep);
    poke(&mut cat);
    assert_eq!(cat.st, St::Wake);
}

#[test]
fn vive_dez_minutos_sem_sair_da_tela_nem_travar() {
    seed(7);
    let mut cat = Cat::new(900.0, 50.0, S);
    let w = world(
        &[
            win(1, 200.0, 700.0, 600.0, 340.0),
            win(2, 700.0, 820.0, 700.0, 220.0),
        ],
        Some((600.0, 680.0)),
    );
    let mut seen = HashSet::new();
    for _ in 0..60 * 600 {
        step(&mut cat, DT, &w, None);
        seen.insert(cat.st);
        assert!(cat.x >= 0.0 && cat.x <= 1920.0, "x fora da tela: {}", cat.x);
        assert!(cat.y <= 1040.0 + 1e-6);
        assert!(cat.x.is_finite() && cat.y.is_finite());
    }
    for st in [St::Sit, St::Move, St::Air, St::Land] {
        assert!(seen.contains(&st), "nunca entrou em {st:?}");
    }
}

#[test]
fn lateral_visivel_de_janela_alta_vira_caminho_para_escalar() {
    seed(7);
    let s = build_surfaces(
        &[display()],
        &[win(1, 600.0, 200.0, 500.0, 840.0)],
        40.0,
        40.0,
    );
    let top = s.iter().find(|x| x.key == Key::Win(1)).unwrap();
    assert!(top.corner_l && top.corner_r);
    assert_eq!(top.wy2, 1040.0);
}

fn climb_to(windows: &[Win], start_x: f64) -> Option<(Cat, HashSet<St>, Option<Key>)> {
    let w = world(windows, None);
    for _ in 0..40 {
        let mut cat = Cat::new(start_x, 1040.0, S);
        run(&mut cat, &w, 0.5);
        let cur = ground(&w);
        let mut j = None;
        for _ in 0..50 {
            j = pick_jump(&cat, &cur, &w.surfaces, &BOUNDS, &[]);
            if j.map_or(false, |o| o.climb.is_some()) {
                break;
            }
        }
        let Some(j) = j.filter(|o| o.climb.is_some()) else {
            continue;
        };
        let key = j.climb.unwrap().key;
        cat.target = Some(j.into());
        cat.st = St::Move;
        cat.t = 0.0;
        let mut seen = HashSet::new();
        let mut i = 0;
        while i < 60 * 40 && cat.surf_key != key {
            step(&mut cat, DT, &w, None);
            seen.insert(cat.st);
            i += 1;
        }
        return Some((cat, seen, key));
    }
    None
}

#[test]
fn sozinho_escala_a_lateral_de_uma_janela_alta() {
    seed(7);
    let (cat, seen, _) =
        climb_to(&[win(1, 600.0, 200.0, 500.0, 840.0)], 300.0).expect("não achou escalada");
    assert!(seen.contains(&St::Climb));
    assert_eq!(cat.surf_key, Some(Key::Win(1)));
    assert_eq!(cat.y, 200.0);
}

#[test]
fn janela_que_nao_encosta_no_chao_pula_agarra_e_sobe() {
    seed(7);
    let (cat, seen, _) =
        climb_to(&[win(1, 600.0, 250.0, 500.0, 650.0)], 300.0).expect("não achou escalada");
    assert!(seen.contains(&St::Climb));
    assert_eq!(cat.surf_key, Some(Key::Win(1)));
    assert_eq!(cat.y, 250.0);
}

#[test]
fn em_alguns_minutos_chega_no_topo_de_janelas_altas() {
    seed(7);
    let mut cat = Cat::new(100.0, 1040.0, S);
    let w = world(
        &[
            win(1, 300.0, 150.0, 600.0, 890.0),
            win(2, 1100.0, 300.0, 600.0, 600.0),
        ],
        None,
    );
    let mut visited = HashSet::new();
    for _ in 0..60 * 600 {
        step(&mut cat, DT, &w, None);
        if let Some(k) = cat.surf_key {
            visited.insert(k);
        }
    }
    assert!(visited.contains(&Key::Win(1)) || visited.contains(&Key::Win(2)));
}

#[test]
fn passa_de_um_monitor_para_o_outro() {
    seed(7);
    let left = disp(1, 0.0, 1920.0, 1080.0);
    let right = Display {
        id: 2,
        bounds: rect(1920.0, 0.0, 2560.0, 1440.0),
        work: rect(1920.0, 0.0, 2560.0, 1400.0),
    };
    let w = World {
        surfaces: build_surfaces(&[left, right], &[], 40.0, 40.0),
        bounds: Bounds {
            x1: 0.0,
            x2: 4480.0,
            top: 0.0,
            bottom: 1400.0,
        },
        ..Default::default()
    };
    let mut cat = Cat::new(1700.0, 900.0, S);
    let mut visited = HashSet::new();
    for _ in 0..60 * 600 {
        step(&mut cat, DT, &w, None);
        if let Some(k) = cat.surf_key {
            visited.insert(k);
        }
        assert!(cat.y <= 1400.0 + 1e-6);
    }
    assert!(
        visited.contains(&Key::Ground(1)) && visited.contains(&Key::Ground(2)),
        "{visited:?}"
    );
}

#[test]
fn com_varias_janelas_pula_bastante_entre_elas() {
    seed(7);
    let mut cat = Cat::new(100.0, 1040.0, S);
    let w = world(
        &[
            win(1, 200.0, 700.0, 400.0, 340.0),
            win(2, 700.0, 600.0, 400.0, 300.0),
            win(3, 1200.0, 750.0, 400.0, 290.0),
        ],
        None,
    );
    let mut hops = 0;
    let mut last = cat.surf_key;
    for _ in 0..60 * 300 {
        step(&mut cat, DT, &w, None);
        if cat.surf_key.is_some() && cat.surf_key != last {
            if matches!(cat.surf_key, Some(Key::Win(_))) {
                hops += 1;
            }
            last = cat.surf_key;
        }
    }
    assert!(hops >= 15, "só pulou {hops} vezes em 5 minutos");
}

#[test]
fn a_bolinha_cai_quica_e_para_em_cima_de_uma_janela() {
    seed(7);
    let w = world(&[win(1, 300.0, 600.0, 500.0, 300.0)], None);
    let mut b = Ball::new(500.0, 100.0, S);
    for _ in 0..60 * 5 {
        b.step(DT, &w);
    }
    assert_eq!(b.key, Some(Key::Win(1)));
    assert_eq!(b.y, 600.0);
    assert_eq!(b.vx, 0.0);
}

fn chase_test(bx: f64, by: f64, windows: &[Win]) -> i32 {
    let w = world(windows, None);
    let mut cat = Cat::new(100.0, 1040.0, S);
    run(&mut cat, &w, 1.0);
    let mut b = Ball::new(bx, by, S);
    command(&mut cat, Command::Ball);
    let mut near = 0;
    for _ in 0..60 * 90 {
        b.step(DT, &w);
        step(&mut cat, DT, &w, Some(&mut b));
        if cat.surf_key.is_some() && cat.surf_key == b.key && (cat.x - b.x).abs() < 20.0 * S {
            near += 1;
        }
    }
    near
}

#[test]
fn vai_atras_da_bolinha_no_chao() {
    seed(7);
    assert!(chase_test(1500.0, 900.0, &[]) > 60);
}

#[test]
fn vai_atras_da_bolinha_em_cima_de_uma_janela_alta() {
    seed(7);
    assert!(chase_test(1000.0, 100.0, &[win(1, 800.0, 300.0, 500.0, 740.0)]) > 60);
}

#[test]
fn jogada_pelo_mouse_a_bolinha_sai_com_a_velocidade_da_mao() {
    seed(7);
    let w = world(&[], None);
    let mut b = Ball::new(500.0, 1040.0, S);
    b.grab();
    for i in 0..10 {
        let h = b.hold.as_mut().unwrap();
        h.x = 500.0 + i as f64 * 15.0;
        h.y = 600.0;
        b.step(DT, &w);
    }
    b.release();
    assert!(b.vx > 300.0);
    for _ in 0..60 * 10 {
        b.step(DT, &w);
    }
    assert_eq!(b.y, 1040.0);
}

#[test]
fn dormindo_acorda_quando_a_bolinha_e_jogada() {
    seed(7);
    let w = world(&[], None);
    let mut cat = Cat::new(500.0, 1040.0, S);
    run(&mut cat, &w, 1.0);
    command(&mut cat, Command::Sleep);
    run(&mut cat, &w, 2.5);
    assert_eq!(cat.st, St::Sleep);
    let mut b = Ball::new(900.0, 500.0, S);
    step(&mut cat, DT, &w, Some(&mut b));
    assert_eq!(cat.st, St::Wake);
}

fn activity(energy: u8) -> (i32, i32) {
    let w = world(
        &[
            win(1, 200.0, 700.0, 400.0, 340.0),
            win(2, 700.0, 400.0, 400.0, 640.0),
            win(3, 1200.0, 750.0, 400.0, 290.0),
        ],
        None,
    );
    let (mut jumps, mut sleep) = (0, 0);
    for _ in 0..3 {
        let mut cat = Cat::new(100.0, 1040.0, S);
        cat.energy = energy;
        let mut last = None;
        for _ in 0..60 * 300 {
            step(&mut cat, DT, &w, None);
            if matches!(cat.st, St::Sleep | St::Loaf) {
                sleep += 1;
            }
            if cat.surf_key.is_some() && cat.surf_key != last {
                jumps += 1;
                last = cat.surf_key;
            }
        }
    }
    (jumps, sleep)
}

#[test]
fn nivel_1_dorme_mais_e_pula_menos_que_o_nivel_5() {
    seed(7);
    let a = activity(1);
    let z = activity(5);
    assert!(a.0 * 4 < z.0, "pulos {} x {}", a.0, z.0);
    assert!(a.1 > z.1 * 3, "sono {} x {}", a.1, z.1);
}

#[test]
fn no_nivel_1_chega_na_bolinha_e_se_deita_junto() {
    seed(7);
    let w = world(&[], None);
    let mut napped = false;
    for _ in 0..5 {
        let mut cat = Cat::new(300.0, 1040.0, S);
        cat.energy = 1;
        run(&mut cat, &w, 1.0);
        let mut b = Ball::new(900.0, 1040.0, S);
        b.st = BallSt::Roll;
        b.key = Some(Key::Ground(1));
        command(&mut cat, Command::Ball);
        for _ in 0..60 * 60 {
            b.step(DT, &w);
            step(&mut cat, DT, &w, Some(&mut b));
            napped = matches!(cat.st, St::Loaf | St::Sleep) && (cat.x - b.x).abs() < 12.0 * S;
            if napped {
                break;
            }
        }
        if napped {
            break;
        }
    }
    assert!(napped);
}

fn lr() -> [Display; 2] {
    [
        disp(1, 0.0, 1920.0, 1080.0),
        disp(2, 1920.0, 1920.0, 1080.0),
    ]
}

#[test]
fn laterais_livres_dos_monitores_viram_parede_a_do_meio_nao() {
    seed(7);
    let w = bw(&lr(), None, None);
    let (a, b) = (w.screens[0], w.screens[1]);
    assert_eq!(
        [a.edge_l, a.edge_r, b.edge_l, b.edge_r],
        [true, false, false, true]
    );
    let lk = bw(&lr(), Some(2), None);
    assert_eq!(lk.screens.len(), 1);
    assert!(lk.screens[0].edge_l);
    assert_eq!(lk.bounds.x1, 1920.0);
}

#[test]
fn no_nivel_5_escala_a_lateral_do_monitor_e_anda_no_teto() {
    seed(7);
    let w = bw(&[display()], None, None);
    let mut seen = HashSet::new();
    for _ in 0..3 {
        if seen.contains(&St::Ceiling) {
            break;
        }
        let mut cat = Cat::new(960.0, 1040.0, S);
        cat.energy = 5;
        for _ in 0..60 * 300 {
            step(&mut cat, DT, &w, None);
            seen.insert(cat.st);
            if cat.st == St::Ceiling {
                assert_eq!(cat.y, 0.0);
            }
        }
    }
    assert!(seen.contains(&St::Ceiling));
}

#[test]
fn nos_niveis_1_a_3_nao_sobe_pela_lateral_do_monitor() {
    seed(7);
    let w = bw(&[display()], None, None);
    for energy in [1, 2, 3] {
        let mut cat = Cat::new(960.0, 1040.0, S);
        cat.energy = energy;
        for _ in 0..60 * 200 {
            step(&mut cat, DT, &w, None);
            assert_ne!(cat.st, St::Ceiling);
        }
    }
}

#[test]
fn travado_num_monitor_nunca_sai_dele() {
    seed(7);
    let w = bw(&lr(), Some(1), None);
    let mut cat = Cat::new(1800.0, 1040.0, S);
    cat.energy = 5;
    for _ in 0..60 * 300 {
        step(&mut cat, DT, &w, None);
        assert!(cat.x <= 1920.0, "saiu para {}", cat.x);
    }
}

#[test]
fn solto_vai_para_o_monitor_onde_esta_o_mouse() {
    seed(7);
    let w = bw(&lr(), None, Some((2800.0, 500.0)));
    let mut cat = Cat::new(300.0, 1040.0, S);
    cat.tired = 0.0;
    let mut on_right = 0;
    for i in 0..60 * 300 {
        step(&mut cat, DT, &w, None);
        if i > 60 * 60 && cat.x > 1920.0 {
            on_right += 1;
        }
    }
    assert!(
        on_right > 60 * 200,
        "ficou {}s no monitor do mouse",
        on_right / 60
    );
}

#[test]
fn a_partir_do_nivel_3_caca_a_bolinha_dos_dois_lados() {
    seed(7);
    let w = bw(&[display()], None, None);
    let mut cat = Cat::new(600.0, 1040.0, S);
    cat.energy = 3;
    cat.tired = 0.0; // sem sono: com sono agora ele leva a bolinha e vai dormir
    run(&mut cat, &w, 1.0);
    let mut b = Ball::new(800.0, 1040.0, S);
    b.st = BallSt::Roll;
    b.key = Some(Key::Ground(1));
    command(&mut cat, Command::Ball);
    let mut sides = HashSet::new();
    let mut hops = 0;
    let mut prev = cat.st;
    for _ in 0..60 * 60 {
        b.step(DT, &w);
        step(&mut cat, DT, &w, Some(&mut b));
        if cat.st == St::Air && prev != St::Air {
            hops += 1;
        }
        if cat.st == St::Sit && (cat.x - b.x).abs() < 20.0 * S {
            sides.insert(sign(cat.x - b.x) as i32);
        }
        prev = cat.st;
    }
    assert!(hops > 10, "só {hops} pulos");
    assert!(
        sides.contains(&1) && sides.contains(&-1),
        "não rodeou a bolinha"
    );
}

#[test]
fn todo_nivel_dorme() {
    seed(7);
    let w = bw(&[display()], None, None);
    let mut stats = vec![];
    for energy in [1, 5] {
        let mut cat = Cat::new(960.0, 1040.0, S);
        cat.energy = energy;
        cat.tired = 0.0;
        let (mut naps, mut asleep) = (0, 0);
        let mut prev = St::Air;
        for _ in 0..60 * 60 * 30 {
            step(&mut cat, DT, &w, None);
            if cat.st == St::Sleep {
                asleep += 1;
                if prev != St::Sleep {
                    naps += 1;
                }
            }
            prev = cat.st;
        }
        stats.push((naps, asleep));
    }
    let (one, five) = (stats[0], stats[1]);
    assert!(five.0 >= 1, "o elétrico nunca dormiu");
    assert!(one.0 > five.0, "sonecas {} x {}", one.0, five.0);
    assert!(one.1 > five.1 * 4, "sono {} x {}", one.1, five.1);
}

#[test]
fn cacando_salta_por_cima_da_bolinha_e_da_tapa_de_volta() {
    seed(7);
    let w = bw(&[display()], None, None);
    let mut cat = Cat::new(600.0, 1040.0, S);
    cat.energy = 3;
    cat.tired = 0.0;
    run(&mut cat, &w, 1.0);
    let mut b = Ball::new(900.0, 1040.0, S);
    b.st = BallSt::Roll;
    b.key = Some(Key::Ground(1));
    command(&mut cat, Command::Ball);
    let (mut overs, mut swats) = (0, 0);
    let mut prev = St::Air;
    let mut before = 0.0;
    for _ in 0..60 * 60 {
        b.step(DT, &w);
        if cat.st != St::Air {
            before = sign(cat.x - b.x);
        }
        step(&mut cat, DT, &w, Some(&mut b));
        if prev == St::Air && cat.st != St::Air && before != 0.0 && sign(cat.x - b.x) == -before {
            overs += 1;
        }
        if cat.st == St::Swat && prev != St::Swat {
            swats += 1;
        }
        prev = cat.st;
    }
    assert!(overs >= 5, "só saltou por cima {overs}x");
    assert!(swats >= 5, "só {swats} tapas");
}
