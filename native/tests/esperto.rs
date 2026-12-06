// Gato esperto: necessidades e percepção do dono (vídeo tocando, teclado,
// cliques, janela nova, carência) e dormir no alto em todos os níveis.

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
fn disp() -> Display {
    Display {
        id: 1,
        bounds: rect(0.0, 0.0, 1920.0, 1080.0),
        work: rect(0.0, 0.0, 1920.0, 1040.0),
    }
}
fn win(key: u64, x: f64, y: f64, w: f64, h: f64) -> Win {
    Win {
        key,
        rect: rect(x, y, w, h),
    }
}
fn world(windows: &[Win]) -> World {
    build_world(&[disp()], windows, None, None, 40.0, 40.0)
}
fn run(cat: &mut Cat, w: &World, secs: f64) {
    for _ in 0..(secs * 60.0) as usize {
        step(cat, DT, w, None);
    }
}
/// Põe o gato sentado em cima da janela `key`.
fn sit_on(w: &World, key: u64, x: f64) -> Cat {
    let sf = w.surfaces.iter().find(|o| o.key == Key::Win(key)).unwrap();
    let mut cat = Cat::new(x, sf.y - 2.0, S);
    cat.energy = 3;
    cat.tired = 0.0;
    run(&mut cat, w, 1.0);
    assert_eq!(cat.surf_key, Some(Key::Win(key)));
    cat
}
fn two_windows() -> World {
    world(&[
        win(1, 300.0, 600.0, 500.0, 440.0),
        win(2, 900.0, 650.0, 500.0, 390.0),
    ])
}

#[test]
fn sai_de_cima_da_janela_que_esta_tocando_video() {
    for sd in 0..8 {
        seed(100 + sd);
        let mut w = two_windows();
        let mut cat = sit_on(&w, 1, 550.0);
        w.aware.noisy = vec![Key::Win(1)];
        w.aware.quiet = true;
        run(&mut cat, &w, 12.0);
        assert_ne!(cat.surf_key, Some(Key::Win(1)), "ficou em cima do vídeo");
        // E não volta enquanto o vídeo toca.
        let mut back = 0;
        for _ in 0..60 * 120 {
            step(&mut cat, DT, &w, None);
            back += (cat.surf_key == Some(Key::Win(1)) && !cat.st.busy()) as i32;
        }
        assert!(back < 60 * 3, "voltou pro vídeo por {}s", back / 60);
    }
}

#[test]
fn dormindo_em_cima_do_video_acorda_e_sai() {
    seed(7);
    let mut w = two_windows();
    let mut cat = sit_on(&w, 1, 550.0);
    cat.tired = 1.0;
    command(&mut cat, Command::Sleep);
    run(&mut cat, &w, 5.0);
    assert_eq!(cat.st, St::Sleep);
    w.aware.noisy = vec![Key::Win(1)];
    run(&mut cat, &w, 15.0);
    assert_ne!(cat.surf_key, Some(Key::Win(1)));
}

#[test]
fn no_automatico_vem_pra_janela_onde_o_dono_trabalha() {
    let mut stayed = 0;
    for sd in 0..10 {
        seed(150 + sd);
        let mut w = two_windows();
        w.aware.follow = true;
        w.aware.work = Some(Key::Win(2));
        let mut cat = Cat::new(200.0, 1030.0, S);
        cat.energy = 4;
        cat.tired = 0.0;
        run(&mut cat, &w, 30.0);
        // Nos 2 minutos seguintes, fica a maior parte do tempo em cima dela.
        let mut on = 0;
        for _ in 0..60 * 120 {
            step(&mut cat, DT, &w, None);
            on += (cat.surf_key == Some(Key::Win(2))) as i32;
        }
        stayed += (on > 60 * 70) as i32;
    }
    assert!(
        stayed >= 8,
        "ficou na janela do dono só {stayed} de 10 vezes"
    );
}

#[test]
fn sem_o_automatico_nao_persegue_a_janela_do_dono() {
    let mut total = 0;
    for sd in 0..10 {
        seed(170 + sd);
        let mut w = two_windows();
        w.aware.work = Some(Key::Win(2));
        let mut cat = Cat::new(200.0, 1030.0, S);
        cat.energy = 4;
        cat.tired = 0.0;
        for _ in 0..60 * 150 {
            step(&mut cat, DT, &w, None);
            total += (cat.surf_key == Some(Key::Win(2))) as i32;
        }
    }
    assert!(
        total < 10 * 60 * 90,
        "sem o Automático ficou demais na janela do dono"
    );
}

#[test]
fn leva_a_bolinha_pra_janela_onde_o_dono_trabalha() {
    use cat_panial::ball::Ball;
    let mut brought = 0;
    for sd in 0..10 {
        seed(180 + sd);
        let mut w = two_windows();
        w.aware.follow = true;
        w.aware.work = Some(Key::Win(2));
        let mut cat = Cat::new(200.0, 1030.0, S);
        cat.energy = 3;
        cat.tired = 0.0;
        let mut b = Ball::new(150.0, 1030.0, S);
        let mut got = false;
        for _ in 0..60 * 120 {
            b.step(DT, &w);
            step(&mut cat, DT, &w, Some(&mut b));
            got |= b.key == Some(Key::Win(2));
        }
        brought += got as i32;
    }
    assert!(
        brought >= 7,
        "levou a bolinha pra janela do dono só {brought} de 10"
    );
}

#[test]
fn fica_longe_de_onde_o_dono_clica() {
    let mut near = 0;
    for sd in 0..10 {
        seed(200 + sd);
        let mut w = world(&[]);
        let mut cat = Cat::new(960.0, 1030.0, S);
        cat.energy = 3;
        cat.tired = 0.0;
        cat.climb = false;
        run(&mut cat, &w, 1.0);
        w.aware.clicks = vec![(cat.x, 1000.0)];
        run(&mut cat, &w, 15.0);
        near += (w.aware.click_dist(cat.x, cat.y - 6.0 * S) < 30.0 * S) as i32;
    }
    assert!(near <= 1, "ficou perto dos cliques {near} de 10 vezes");
}

#[test]
fn vai_ver_a_janela_que_acabou_de_abrir() {
    let mut went = 0;
    for sd in 0..10 {
        seed(300 + sd);
        let w = two_windows();
        let mut cat = Cat::new(1600.0, 1030.0, S);
        cat.energy = 5;
        cat.tired = 0.0;
        cat.needs.curiosity = 0.8;
        run(&mut cat, &w, 1.0);
        notice(&mut cat, Key::Win(1));
        let mut got = false;
        for _ in 0..60 * 25 {
            step(&mut cat, DT, &w, None);
            got |= cat.surf_key == Some(Key::Win(1));
        }
        went += got as i32;
    }
    assert!(went >= 7, "foi ver a janela nova só {went} de 10 vezes");
}

#[test]
fn carente_vem_sentar_perto_do_mouse() {
    let mut close = 0;
    for sd in 0..10 {
        seed(400 + sd);
        let mut w = two_windows();
        w.cursor = Some((1150.0, 500.0)); // acima da janela 2
        w.aware.idle = 10.0;
        let mut cat = Cat::new(200.0, 1030.0, S);
        cat.energy = 3;
        cat.tired = 0.0;
        cat.needs.attention = 1.0;
        let mut got = false;
        for _ in 0..60 * 60 {
            step(&mut cat, DT, &w, None);
            got |= cat.surf_key == Some(Key::Win(2))
                && (cat.x - 1150.0).abs() < 25.0 * S
                && matches!(cat.st, St::Sit | St::Loaf);
        }
        close += got as i32;
    }
    assert!(close >= 7, "veio pra perto do mouse só {close} de 10 vezes");
}

#[test]
fn com_o_dono_assistindo_fica_quietinho() {
    seed(500);
    let mut w = two_windows();
    w.aware.quiet = true;
    let mut cat = Cat::new(200.0, 1030.0, S);
    cat.energy = 5;
    cat.tired = 0.0;
    cat.needs.play = 1.0;
    let (mut running, mut total) = (0, 0);
    for _ in 0..60 * 120 {
        step(&mut cat, DT, &w, None);
        if cat.st == St::Move {
            total += 1;
            running += cat.run as i32;
        }
    }
    assert!(
        running * 10 < total.max(1),
        "correu {running} de {total} quadros"
    );
}

#[test]
fn depois_do_colo_ele_se_limpa() {
    let mut groomed = 0;
    for sd in 0..10 {
        seed(600 + sd);
        let w = world(&[]);
        let mut cat = Cat::new(900.0, 1030.0, S);
        cat.energy = 3;
        cat.tired = 0.0;
        cat.needs.groom = 0.0;
        run(&mut cat, &w, 1.0);
        grab(&mut cat, By::Scruff);
        step(&mut cat, DT, &w, None);
        release(&mut cat);
        let mut g = false;
        for _ in 0..60 * 30 {
            step(&mut cat, DT, &w, None);
            g |= cat.st == St::Groom;
        }
        groomed += g as i32;
    }
    assert!(groomed >= 7, "se limpou só {groomed} de 10 vezes");
}

/// Com sono e o dono por perto: quantas vezes, de `n`, dorme em cima da
/// janela mais alta.
fn sleeps_high(energy: u8, n: u64) -> i32 {
    let mut high = 0;
    for sd in 0..n {
        seed(700 + sd + energy as u64 * 100);
        let w = world(&[
            win(1, 300.0, 700.0, 500.0, 340.0),
            win(2, 1000.0, 500.0, 500.0, 540.0),
        ]);
        let mut cat = Cat::new(200.0, 1030.0, S);
        cat.energy = energy;
        run(&mut cat, &w, 1.0);
        cat.tired = 1.1;
        for _ in 0..60 * 120 {
            step(&mut cat, DT, &w, None);
            if cat.st == St::Sleep {
                break;
            }
        }
        high += (cat.st == St::Sleep && cat.surf_key == Some(Key::Win(2))) as i32;
    }
    high
}

#[test]
fn calmo_quase_sempre_dorme_no_alto_e_agitado_as_vezes() {
    let calm = sleeps_high(1, 20);
    let wild = sleeps_high(5, 20);
    assert!(calm >= 14, "preguiçoso dormiu no alto só {calm} de 20");
    assert!(
        wild >= 2 && wild <= 13,
        "elétrico dormiu no alto {wild} de 20"
    );
}
