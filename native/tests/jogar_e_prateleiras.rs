// Jogar o gato (ele volta correndo) e prateleiras.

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
fn world(windows: &[Win]) -> World {
    build_world(&[disp(1, 0.0)], windows, None, None, 52.0, 48.0)
}
fn settle(cat: &mut Cat, w: &World, secs: f64) {
    for _ in 0..(secs * 60.0) as usize {
        step(cat, DT, w, None);
    }
}

/// Pega o gato, arrasta `dx` por quadro durante `frames` quadros e solta.
fn throw(cat: &mut Cat, w: &World, dx: f64, frames: usize) {
    grab(cat, By::Scruff);
    for _ in 0..frames {
        let h = cat.hold.as_mut().unwrap();
        h.x += dx;
        h.y -= dx.abs() * 0.3;
        step(cat, DT, w, None);
    }
    release(cat);
}

#[test]
fn jogado_ele_volta_correndo_para_onde_estava() {
    seed(21);
    let w = world(&[]);
    let mut back = 0;
    for _ in 0..8 {
        let mut cat = Cat::new(500.0, 1039.0, S);
        cat.energy = 3;
        settle(&mut cat, &w, 1.0);
        let start = cat.x;
        throw(&mut cat, &w, 14.0, 12);
        let mut far = 0.0f64;
        let mut ran = false;
        for _ in 0..60 * 12 {
            step(&mut cat, DT, &w, None);
            far = far.max((cat.x - start).abs());
            ran |= cat.run && cat.st == St::Move;
            if far > 200.0 && (cat.x - start).abs() < 8.0 * S {
                break;
            }
        }
        assert!(far > 200.0, "nem foi longe: {far}");
        if (cat.x - start).abs() < 8.0 * S && ran {
            back += 1;
        }
    }
    assert_eq!(back, 8, "voltou só {back} de 8 vezes");
}

#[test]
fn colocado_com_calma_ele_fica_onde_foi_posto() {
    seed(22);
    let w = world(&[]);
    let mut cat = Cat::new(500.0, 1039.0, S);
    settle(&mut cat, &w, 1.0);
    grab(&mut cat, By::Scruff);
    for _ in 0..30 {
        cat.hold.as_mut().unwrap().x = 1400.0;
        cat.hold.as_mut().unwrap().y = 1000.0;
        step(&mut cat, DT, &w, None);
    }
    for _ in 0..60 {
        step(&mut cat, DT, &w, None);
    }
    release(&mut cat);
    assert!(cat.go_back.is_none());
}

#[test]
fn jogado_do_alto_da_janela_ele_sobe_de_volta() {
    seed(23);
    let w = world(&[win(1, 700.0, 760.0, 500.0, 280.0)]);
    let mut back = 0;
    for _ in 0..6 {
        let mut cat = Cat::new(950.0, 759.0, S);
        cat.energy = 3;
        settle(&mut cat, &w, 0.5);
        assert_eq!(cat.surf_key, Some(Key::Win(1)));
        throw(&mut cat, &w, 16.0, 12);
        for _ in 0..60 * 20 {
            step(&mut cat, DT, &w, None);
            if cat.surf_key == Some(Key::Win(1)) && !cat.st.busy() && cat.go_back.is_none() {
                break;
            }
        }
        back += (cat.surf_key == Some(Key::Win(1))) as i32;
    }
    assert!(back >= 5, "voltou pra janela só {back} de 6 vezes");
}

fn shelf(id: u64, x: f64, y: f64) -> Win {
    win(SHELF | id, x, y, SHELF_W as f64 * S, SHELF_H as f64 * S)
}

#[test]
fn prateleira_vira_lugar_alto_sem_lateral_para_escalar() {
    let w = world(&[shelf(1, 900.0, 800.0)]);
    let sf = w
        .surfaces
        .iter()
        .find(|o| is_shelf(o.key))
        .expect("a prateleira virou superfície");
    assert_eq!(sf.y, 800.0);
    assert_eq!(sf.kind, Kind::Window);
    assert!(!sf.corner_l && !sf.corner_r);
    assert!(!is_shelf(Key::Win(3)));
}

#[test]
fn com_prateleiras_em_escada_ele_sobe_ate_a_mais_alta() {
    seed(24);
    let top = Key::Win(SHELF | 3);
    let w = world(&[
        shelf(1, 860.0, 800.0),
        shelf(2, 1060.0, 580.0),
        shelf(3, 860.0, 360.0),
    ]);
    let mut up = 0;
    for k in 0..5 {
        let mut cat = Cat::new(300.0 + 200.0 * k as f64, 1039.0, S);
        cat.energy = 3;
        settle(&mut cat, &w, 1.0);
        set_away(&mut cat, true);
        for _ in 0..60 * 120 {
            step(&mut cat, DT, &w, None);
        }
        up += (cat.surf_key == Some(top)) as i32;
    }
    assert!(up >= 4, "chegou na prateleira mais alta só {up} de 5 vezes");
}

#[test]
fn em_cima_da_prateleira_ele_anda_junto_quando_ela_e_arrastada() {
    seed(25);
    let w0 = world(&[shelf(1, 900.0, 800.0)]);
    let mut cat = Cat::new(970.0, 799.0, S);
    command(&mut cat, Command::Sleep);
    settle(&mut cat, &w0, 1.0);
    assert_eq!(cat.surf_key, Some(Key::Win(SHELF | 1)));
    let x0 = cat.x;
    // O dono arrasta a prateleira 60 px para a direita e 100 px para cima.
    let w1 = world(&[shelf(1, 960.0, 700.0)]);
    settle(&mut cat, &w1, 0.2);
    assert_eq!(cat.surf_key, Some(Key::Win(SHELF | 1)));
    assert!((cat.x - (x0 + 60.0)).abs() < 1.0);
    assert_eq!(cat.y, 700.0);
}
