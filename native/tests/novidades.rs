// Comportamentos novos: provocar com a bolinha, dormir no alto, levar a
// bolinha na boca e cuidado para ela não cair da janela.

use cat_panial::ball::{Ball, BallSt};
use cat_panial::brain::*;
use cat_panial::rng::seed;
use cat_panial::world::*;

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
fn disp(id: u64, x: f64) -> Display {
    Display {
        id,
        bounds: rect(x, 0.0, 1920.0, 1080.0),
        work: rect(x, 0.0, 1920.0, 1040.0),
    }
}
fn win(key: u64, x: f64, y: f64, w: f64, h: f64) -> Win {
    Win {
        key,
        rect: rect(x, y, w, h),
    }
}
fn world(displays: &[Display], windows: &[Win]) -> World {
    build_world(displays, windows, None, None, 40.0, 40.0)
}
fn on_ground(cat: &mut Cat, w: &World) {
    for _ in 0..60 {
        step(cat, DT, w, None);
    }
}
/// Bolinha na mão do dono, parada em (x, y).
fn held(x: f64, y: f64) -> Ball {
    let mut b = Ball::new(x, y, S);
    b.grab();
    b
}
fn hold_at(b: &mut Ball, x: f64, y: f64) {
    let h = b.hold.as_mut().unwrap();
    h.x = x;
    h.y = y;
}

#[test]
fn nivel_3_fica_em_pe_e_acompanha_a_bolinha_na_mao() {
    seed(3);
    let w = world(&[disp(1, 0.0)], &[]);
    let mut cat = Cat::new(600.0, 1040.0, S);
    cat.energy = 3;
    cat.tired = 0.0;
    on_ground(&mut cat, &w);
    let mut b = held(700.0, 1040.0 - 25.0 * S);
    let mut begs = 0;
    for _ in 0..60 * 6 {
        b.step(DT, &w);
        step(&mut cat, DT, &w, Some(&mut b));
        begs += (cat.st == St::Beg) as i32;
    }
    assert!(begs > 60, "ficou em pé só {begs} quadros");
    assert!((cat.x - 700.0).abs() < 20.0 * S);
    // Leva a bolinha pro outro lado: ele vai atrás.
    hold_at(&mut b, 1300.0, 1040.0 - 25.0 * S);
    for _ in 0..60 * 8 {
        b.step(DT, &w);
        step(&mut cat, DT, &w, Some(&mut b));
    }
    assert!((cat.x - 1300.0).abs() < 20.0 * S, "ficou em {}", cat.x);
    assert_eq!(cat.face, 1.0);
}

#[test]
fn niveis_1_e_2_so_olham_a_bolinha_na_mao() {
    seed(4);
    let w = world(&[disp(1, 0.0)], &[]);
    for energy in [1, 2] {
        let mut cat = Cat::new(600.0, 1040.0, S);
        cat.energy = energy;
        cat.tired = 0.0;
        on_ground(&mut cat, &w);
        let x0 = cat.x;
        let mut b = held(900.0, 1040.0 - 25.0 * S);
        for i in 0..60 * 10 {
            let side = if (i / 120) % 2 == 0 { 900.0 } else { 300.0 };
            hold_at(&mut b, side, 1040.0 - 25.0 * S);
            b.step(DT, &w);
            step(&mut cat, DT, &w, Some(&mut b));
            assert_ne!(cat.st, St::Beg);
            if cat.st == St::Sit && i % 120 > 30 {
                assert_eq!(cat.face, if side > cat.x { 1.0 } else { -1.0 });
            }
        }
        assert!((cat.x - x0).abs() < 1.0, "o preguiçoso foi atrás");
    }
}

#[test]
fn nivel_5_pula_atras_da_bolinha_no_alto() {
    seed(5);
    let w = world(&[disp(1, 0.0)], &[]);
    let mut cat = Cat::new(600.0, 1040.0, S);
    cat.energy = 5;
    cat.tired = 0.0;
    on_ground(&mut cat, &w);
    let mut b = held(620.0, 1040.0 - 35.0 * S);
    let mut leaps = 0;
    let mut prev = cat.st;
    for _ in 0..60 * 15 {
        b.step(DT, &w);
        step(&mut cat, DT, &w, Some(&mut b));
        leaps += (cat.st == St::Air && prev != St::Air) as i32;
        prev = cat.st;
    }
    assert!(leaps >= 3, "só pulou {leaps} vezes");
}

/// Joga bolinha em cima de uma janela estreita: devolve em quantos segundos
/// ela caiu pela primeira vez (ou None se não caiu).
fn first_fall(secs: usize) -> Option<f64> {
    let w = world(&[disp(1, 0.0)], &[win(1, 800.0, 640.0, 320.0, 400.0)]);
    let mut cat = Cat::new(900.0, 600.0, S);
    cat.energy = 5;
    let mut b = Ball::new(1000.0, 600.0, S);
    for _ in 0..60 {
        b.step(DT, &w);
        step(&mut cat, DT, &w, None);
    }
    command(&mut cat, Command::Ball);
    for i in 0..60 * secs {
        cat.tired = 0.0;
        b.step(DT, &w);
        step(&mut cat, DT, &w, Some(&mut b));
        if b.key.is_some() && b.key != Some(Key::Win(1)) {
            return Some(i as f64 / 60.0);
        }
    }
    None
}

#[test]
fn em_cima_da_janela_ele_cuida_para_a_bolinha_nao_cair() {
    // Sem esse cuidado, numa janela estreita a bolinha caía em uns 7 s.
    seed(6);
    let runs: Vec<Option<f64>> = (0..30).map(|_| first_fall(120)).collect();
    let mean = runs.iter().map(|r| r.unwrap_or(120.0)).sum::<f64>() / runs.len() as f64;
    let falls = runs.iter().filter(|r| r.is_some()).count();
    assert!(mean > 13.0, "caiu em média em {mean:.1}s");
    assert!(falls >= 3, "quase nunca errou ({falls} de 30)");
}

/// Mundo com dois monitores e janelas de alturas diferentes; a mais alta
/// (key 3) fica no monitor da direita.
fn tall_world() -> World {
    world(
        &[disp(1, 0.0), disp(2, 1920.0)],
        &[
            win(1, 300.0, 700.0, 500.0, 340.0),
            win(2, 1000.0, 500.0, 500.0, 540.0),
            win(3, 2600.0, 350.0, 600.0, 690.0),
        ],
    )
}

/// Dormindo, ou de esfinge esperando o dono voltar.
fn lying(cat: &Cat) -> bool {
    cat.st == St::Sleep || cat.st == St::Loaf && cat.stay
}

#[test]
fn com_o_dono_parado_ele_deita_no_lugar_mais_alto() {
    seed(8);
    let w = tall_world();
    let mut cat = Cat::new(500.0, 1040.0, S);
    cat.energy = 3;
    on_ground(&mut cat, &w);
    set_away(&mut cat, true);
    let mut slept_high = 0;
    for _ in 0..60 * 240 {
        step(&mut cat, DT, &w, None);
        slept_high += (lying(&cat) && cat.surf_key == Some(Key::Win(3))) as i32;
    }
    assert!(
        slept_high > 60 * 60,
        "deitou no alto só {}s",
        slept_high / 60
    );
    assert!(lying(&cat), "levantou com o dono longe");
    // O dono voltou: ele levanta logo.
    set_away(&mut cat, false);
    for _ in 0..60 * 12 {
        step(&mut cat, DT, &w, None);
    }
    assert!(!lying(&cat));
}

#[test]
fn parado_ele_quase_sempre_leva_a_bolinha_junto_pro_alto() {
    seed(9);
    let w = tall_world();
    let mut with_ball = 0;
    for _ in 0..10 {
        let mut cat = Cat::new(500.0, 1040.0, S);
        cat.energy = 3;
        on_ground(&mut cat, &w);
        let mut b = Ball::new(900.0, 1040.0, S);
        for _ in 0..30 {
            b.step(DT, &w);
        }
        set_away(&mut cat, true);
        for _ in 0..60 * 240 {
            b.step(DT, &w);
            step(&mut cat, DT, &w, Some(&mut b));
        }
        if lying(&cat)
            && cat.surf_key == Some(Key::Win(3))
            && b.key == Some(Key::Win(3))
            && (b.x - cat.x).abs() < 20.0 * S
        {
            with_ball += 1;
        }
    }
    assert!(with_ball >= 7, "levou a bolinha só {with_ball} de 10 vezes");
}

#[test]
fn preguicoso_com_sono_leva_a_bolinha_pro_alto_mais_ou_menos_80_por_cento() {
    seed(10);
    let w = tall_world();
    let (mut carried, mut naps) = (0, 0);
    for _ in 0..20 {
        let mut cat = Cat::new(500.0, 1040.0, S);
        cat.energy = 1;
        on_ground(&mut cat, &w);
        let mut b = Ball::new(900.0, 1040.0, S);
        for _ in 0..30 {
            b.step(DT, &w);
        }
        cat.tired = 1.0; // morrendo de sono
        command(&mut cat, Command::Ball);
        let mut went = false;
        for _ in 0..60 * 200 {
            b.step(DT, &w);
            step(&mut cat, DT, &w, Some(&mut b));
            went |= b.st == BallSt::Carried;
            if cat.st == St::Sleep {
                break;
            }
        }
        if cat.st == St::Sleep {
            naps += 1;
            carried += went as i32;
            if went {
                assert_eq!(cat.surf_key, Some(Key::Win(3)), "levou mas não subiu");
            }
        }
    }
    assert!(naps >= 15);
    let p = carried as f64 / naps as f64;
    assert!((0.6..=0.97).contains(&p), "levou {carried} de {naps}");
}

#[test]
fn nivel_alto_as_vezes_leva_a_bolinha_pro_alto_para_brincar() {
    seed(11);
    let w = tall_world();
    let mut cat = Cat::new(500.0, 1040.0, S);
    cat.energy = 4;
    cat.tired = 0.0;
    on_ground(&mut cat, &w);
    let mut b = Ball::new(900.0, 1040.0, S);
    command(&mut cat, Command::Ball);
    let mut carried = 0;
    let mut high = 0;
    for _ in 0..60 * 300 {
        cat.tired = 0.0; // sem sono, só brincadeira
        b.step(DT, &w);
        step(&mut cat, DT, &w, Some(&mut b));
        carried += (b.st == BallSt::Carried) as i32;
        high += matches!(b.key, Some(Key::Win(_))) as i32;
    }
    assert!(carried > 60, "nunca levou a bolinha na boca");
    assert!(
        high > 60 * 10,
        "a bolinha quase não ficou no alto ({}s)",
        high / 60
    );
}

#[test]
fn pegar_o_gato_faz_ele_soltar_a_bolinha() {
    seed(12);
    let w = tall_world();
    let mut cat = Cat::new(500.0, 1040.0, S);
    cat.energy = 3;
    on_ground(&mut cat, &w);
    let mut b = Ball::new(560.0, 1040.0, S);
    set_away(&mut cat, true);
    let mut i = 0;
    while b.st != BallSt::Carried && i < 60 * 60 {
        b.step(DT, &w);
        step(&mut cat, DT, &w, Some(&mut b));
        i += 1;
    }
    assert_eq!(b.st, BallSt::Carried);
    grab(&mut cat, By::Scruff);
    b.step(DT, &w);
    step(&mut cat, DT, &w, Some(&mut b));
    assert_eq!(b.st, BallSt::Air);
}

#[test]
fn parado_as_vezes_fica_de_esfinge_do_lado_da_bolinha_sem_dormir() {
    seed(12);
    let w = tall_world();
    let (mut sphinx, mut sleep) = (0, 0);
    for _ in 0..12 {
        let mut cat = Cat::new(500.0, 1040.0, S);
        cat.energy = 2;
        on_ground(&mut cat, &w);
        let mut b = Ball::new(900.0, 1040.0, S);
        for _ in 0..30 {
            b.step(DT, &w);
        }
        set_away(&mut cat, true);
        let mut was_sphinx = false;
        let mut slept_after = false;
        for _ in 0..60 * 300 {
            b.step(DT, &w);
            step(&mut cat, DT, &w, Some(&mut b));
            if cat.st == St::Loaf && cat.stay {
                was_sphinx = true;
                assert!(pose(&cat).frame.starts_with("loaf"));
            }
            slept_after |= was_sphinx && cat.st == St::Sleep;
        }
        if was_sphinx {
            assert!(!slept_after, "dormiu em vez de ficar de esfinge");
            assert!(cat.st == St::Loaf && cat.stay);
            assert_eq!(cat.surf_key, Some(Key::Win(3)));
            assert_eq!(b.key, Some(Key::Win(3)), "esfinge sem a bolinha do lado");
            assert!((b.x - cat.x).abs() < 20.0 * S);
            sphinx += 1;
        } else if cat.st == St::Sleep {
            sleep += 1;
        }
    }
    assert!(
        sphinx >= 2 && sleep >= 2,
        "esfinge {sphinx}, dormindo {sleep}"
    );
}

#[test]
fn dormindo_tem_zzz_e_acordado_nao() {
    seed(13);
    let w = tall_world();
    let mut cat = Cat::new(500.0, 1040.0, S);
    on_ground(&mut cat, &w);
    assert_eq!(pose(&cat).zzz, -1);
    command(&mut cat, Command::Sleep);
    let mut phases = std::collections::HashSet::new();
    for _ in 0..60 * 20 {
        step(&mut cat, DT, &w, None);
        let p = pose(&cat);
        if cat.st == St::Sleep {
            phases.insert(p.zzz);
        } else {
            assert_eq!(p.zzz, -1);
        }
    }
    assert!(phases.len() >= 4, "zzz parado: {phases:?}");
}

#[test]
fn sentado_em_cima_da_janela_o_rabo_pende_na_frente() {
    seed(14);
    let w = tall_world();
    let mut edge = 0;
    for x in [2900.0, 500.0] {
        let mut cat = Cat::new(x, 340.0, S);
        cat.energy = 1;
        for _ in 0..60 * 120 {
            step(&mut cat, DT, &w, None);
            let p = pose(&cat);
            if p.frame.ends_with("_edge") {
                // Só em cima de janela, parado.
                assert!(cat.on_window, "rabo pendurado fora da janela");
                assert!(matches!(cat.st, St::Sit | St::Loaf | St::Sleep | St::Wake));
                edge += 1;
            }
        }
    }
    assert!(edge > 60, "o rabo quase não pendeu: {edge}");
}

#[test]
fn preguicoso_brincando_leva_a_bolinha_quando_bate_o_sono() {
    // Níveis 1 e 2 cochilam do lado da bolinha: na maioria das vezes, antes
    // de dormir, levam ela na boca lá pro alto.
    seed(15);
    let w = tall_world();
    for lvl in [1, 2] {
        let mut cat = Cat::new(500.0, 1040.0, S);
        cat.energy = lvl;
        let mut b = Ball::new(900.0, 1040.0, S);
        let (mut picks, mut was) = (0, false);
        for _ in 0..60 * 60 * 20 {
            b.step(DT, &w);
            step(&mut cat, DT, &w, Some(&mut b));
            let now = b.st == BallSt::Carried;
            picks += (now && !was) as i32;
            was = now;
        }
        assert!(
            picks >= 3,
            "nível {lvl} levou a bolinha só {picks} vezes em 20 min"
        );
    }
}

#[test]
fn nivel_alto_leva_a_bolinha_pra_brincar_varias_vezes() {
    seed(16);
    let w = world(
        &[disp(1, 0.0), disp(2, 1920.0)],
        &[
            win(1, 300.0, 700.0, 500.0, 340.0),
            win(2, 1000.0, 500.0, 500.0, 540.0),
            win(3, 2600.0, 350.0, 600.0, 690.0),
            win(4, 150.0, 300.0, 700.0, 300.0),
        ],
    );
    let mut cat = Cat::new(500.0, 1040.0, S);
    cat.energy = 3;
    let mut b = Ball::new(900.0, 1040.0, S);
    let (mut picks, mut was) = (0, false);
    for _ in 0..60 * 60 * 20 {
        b.step(DT, &w);
        step(&mut cat, DT, &w, Some(&mut b));
        let now = b.st == BallSt::Carried;
        picks += (now && !was) as i32;
        was = now;
    }
    assert!(picks >= 6, "levou a bolinha só {picks} vezes em 20 min");
}
