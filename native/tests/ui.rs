// Menus e editor do quarto (sem janela: entrada simulada).
use prismo::casa::{self, House, Layout, Src, PIECES};
use prismo::ui::{Action, Canvas, Screen, Settings, Ui, UiInput, ZOOM};

fn settings() -> Settings {
    Settings {
        color: 0,
        skin: 0,
        size: 1,
        energy: 0,
        climb: true,
        hide_fs: true,
        autostart: false,
        house_full: false,
        name: "Prismo".into(),
        in_city: false,
        has_city: false,
        has_save: false,
        musica: 3,
        efeitos: 4,
        controles: Default::default(),
        controle: false,
        preto: Default::default(),
        periodo: 0,
    }
}

fn key(f: impl Fn(&mut UiInput)) -> UiInput {
    let mut i = UiInput::default();
    f(&mut i);
    i
}

#[test]
fn arrumacao_vai_e_volta_do_texto() {
    let h = House::new().unwrap();
    let l = h.room.layout();
    assert_eq!(l, Layout::default_for(h.room.data));
    let mut l2 = l.clone();
    if !PIECES.is_empty() {
        l2.0.push(casa::Placed {
            src: Src::Piece(PIECES.len() - 1),
            x: 30,
            y: 40,
            flip: true,
            size: 150,
        });
    }
    let t = l2.to_text();
    assert_eq!(Layout::from_text(&t, h.room.data), Some(l2));
    assert_eq!(Layout::from_text("lixo", h.room.data), None);
}

#[test]
fn menu_principal_navega() {
    let mut h = House::new().unwrap();
    let mut s = settings();
    let mut ui = Ui::new();
    ui.open(Screen::Main);
    // Desce até "Prismo" (depois de "Masmorra") e entra.
    ui.step(&key(|i| i.down = true), &mut s, &mut h);
    ui.step(&key(|i| i.down = true), &mut s, &mut h);
    ui.step(&key(|i| i.enter = true), &mut s, &mut h);
    assert_eq!(ui.screen(), Some(Screen::Prismo));
    // Desce para a pelagem e troca para a próxima.
    ui.step(&key(|i| i.down = true), &mut s, &mut h);
    ui.step(&key(|i| i.right = true), &mut s, &mut h);
    assert_eq!(s.color, 1);
    // Nome: Enter começa a escrever.
    ui.step(&key(|i| i.up = true), &mut s, &mut h);
    ui.step(&key(|i| i.enter = true), &mut s, &mut h);
    ui.step(&key(|i| i.backspace = true), &mut s, &mut h);
    ui.step(&key(|i| i.chars = vec!['a']), &mut s, &mut h);
    ui.step(&key(|i| i.enter = true), &mut s, &mut h);
    assert_eq!(s.name, "Prisma");
    // Esc volta ao principal; lá, Esc não fecha.
    ui.step(&key(|i| i.back = true), &mut s, &mut h);
    assert_eq!(ui.screen(), Some(Screen::Main));
    ui.step(&key(|i| i.back = true), &mut s, &mut h);
    assert_eq!(ui.screen(), Some(Screen::Main));
    // Masmorra desce para o nível 1 e fecha os menus.
    ui.step(&key(|i| i.up = true), &mut s, &mut h);
    let a = ui.step(&key(|i| i.enter = true), &mut s, &mut h);
    assert!(a.contains(&Action::Masmorra), "{a:?}");
    assert!(!ui.active());
    // Jogar fecha os menus.
    ui.open(Screen::Main);
    let a = ui.step(&key(|i| i.enter = true), &mut s, &mut h);
    assert!(a.contains(&Action::Resume));
    assert!(!ui.active());
}

#[test]
fn pausa_bolinha_e_configuracoes() {
    let mut h = House::new().unwrap();
    let mut s = settings();
    let mut ui = Ui::new();
    ui.open(Screen::Pause);
    for _ in 0..5 {
        ui.step(&key(|i| i.down = true), &mut s, &mut h);
    }
    ui.step(&key(|i| i.enter = true), &mut s, &mut h);
    assert_eq!(ui.screen(), Some(Screen::Config));
    // O primeiro item é o período do dia: Hora do PC → Amanhecer, e volta
    // pela esquerda até a Noite.
    ui.step(&key(|i| i.right = true), &mut s, &mut h);
    assert_eq!(s.periodo, 1);
    ui.step(&key(|i| i.left = true), &mut s, &mut h);
    ui.step(&key(|i| i.left = true), &mut s, &mut h);
    assert_eq!(prismo::tempo::PERIODOS[s.periodo].1, "Noite");
    ui.step(&key(|i| i.down = true), &mut s, &mut h);
    ui.step(&key(|i| i.right = true), &mut s, &mut h);
    assert_eq!(s.energy, 1);
    ui.step(&key(|i| i.left = true), &mut s, &mut h);
    ui.step(&key(|i| i.left = true), &mut s, &mut h);
    assert_eq!(s.energy, 5);
    ui.step(&key(|i| i.back = true), &mut s, &mut h);
    assert_eq!(ui.screen(), Some(Screen::Pause));
    ui.step(&key(|i| i.up = true), &mut s, &mut h);
    let a = ui.step(&key(|i| i.enter = true), &mut s, &mut h);
    assert!(a.contains(&Action::Ball), "{a:?}");
}

/// Clique na tela dos menus, em pixels do mapa.
fn click_map(ui: &mut Ui, s: &mut Settings, h: &mut House, x: f64, y: f64) -> Vec<Action> {
    let (mx, my) = (x * ZOOM as f64, y * ZOOM as f64);
    let mut a = ui.step(
        &key(|i| {
            i.mx = mx;
            i.my = my;
            i.mouse_in = true;
            i.click = true;
            i.held = true;
        }),
        s,
        h,
    );
    a.extend(ui.step(
        &key(|i| {
            i.mx = mx;
            i.my = my;
            i.mouse_in = true;
            i.release = true;
        }),
        s,
        h,
    ));
    a
}

#[test]
fn editor_poe_espelha_apaga_e_desfaz() {
    if PIECES.is_empty() {
        return;
    }
    let mut h = House::new().unwrap();
    let mut s = settings();
    let mut ui = Ui::new();
    ui.open(Screen::Pause);
    // Continuar, Masmorra, Prismo, Quarto.
    for _ in 0..3 {
        ui.step(&key(|i| i.down = true), &mut s, &mut h);
    }
    ui.step(&key(|i| i.enter = true), &mut s, &mut h);
    assert_eq!(ui.screen(), Some(Screen::Editor));
    assert!(ui.paused());
    let before = h.room.objs.len();
    // Clica no primeiro móvel da barra (as miniaturas ficam embaixo do
    // quarto) e depois no meio do quarto.
    let (cw, ch) = ui.canvas_size(h.room.data.w, h.room.data.h);
    let map_h = h.room.data.h as f64;
    let mut found = false;
    for x in (0..cw).step_by(4) {
        let y = (map_h * ZOOM as f64 + 22.0 + 20.0) / ZOOM as f64;
        click_map(&mut ui, &mut s, &mut h, x as f64 / ZOOM as f64, y);
        // Tem algo na mão? Põe no quarto.
        click_map(&mut ui, &mut s, &mut h, 120.0, 120.0);
        if h.room.objs.len() == before + 1 {
            found = true;
            break;
        }
    }
    let _ = ch;
    assert!(found, "não pôs o móvel");
    let i = h.room.objs.len() - 1;
    assert!(matches!(h.room.objs[i].src, Src::Piece(_)));
    // R espelha o que está embaixo do mouse.
    let o = &h.room.objs[i];
    let (ox, oy) = (0..o.w * o.h)
        .find(|k| o.px[*k as usize] != 0)
        .map(|k| (o.x + k % o.w, o.y + k / o.w))
        .unwrap();
    let at = |ui: &mut Ui, s: &mut Settings, h: &mut House, f: &dyn Fn(&mut UiInput)| {
        let mut inp = UiInput {
            mx: (ox as f64 + 0.5) * ZOOM as f64,
            my: (oy as f64 + 0.5) * ZOOM as f64,
            mouse_in: true,
            ..Default::default()
        };
        f(&mut inp);
        ui.step(&inp, s, h)
    };
    // O ponto de cima pode estar em outro móvel por cima; usa o índice
    // do que o quarto acha.
    let top = h.room.obj_at(ox, oy).unwrap();
    let was = h.room.objs[top].flip;
    at(&mut ui, &mut s, &mut h, &|i| i.rotate = true);
    assert_ne!(h.room.layout().0[top].flip, was);
    // Rodinha para cima em cima dele: fica maior, com o pé no mesmo lugar.
    let (w0, h0, bottom) = {
        let o = &h.room.objs[top];
        (o.w, o.h, o.y + o.h)
    };
    at(&mut ui, &mut s, &mut h, &|i| i.wheel = 120);
    let o = &h.room.objs[top];
    assert_eq!(o.size, 125);
    assert!(o.w > w0 && o.h > h0);
    assert_eq!(o.y + o.h, bottom);
    at(&mut ui, &mut s, &mut h, &|i| i.smaller = true);
    assert_eq!(h.room.objs[top].size, 100);
    assert_eq!((h.room.objs[top].w, h.room.objs[top].h), (w0, h0));
    at(&mut ui, &mut s, &mut h, &|i| i.del = true);
    assert_eq!(h.room.objs.len(), before);
    at(&mut ui, &mut s, &mut h, &|i| i.undo = true);
    assert_eq!(h.room.objs.len(), before + 1);
    // Esc salva e sai.
    let a = at(&mut ui, &mut s, &mut h, &|i| i.back = true);
    assert!(a.iter().any(|a| matches!(a, Action::SaveRoom(_))));
    assert_eq!(ui.screen(), Some(Screen::Pause));
}

#[test]
fn caminha_apagada_acorda_o_gato() {
    let mut h = House::new().unwrap();
    let mut l = h.room.layout();
    l.0.retain(|p| match p.src {
        Src::Map(i) => !h.room.data.objects[i].name.starts_with("caminha"),
        _ => true,
    });
    h.cat.to_bed = true;
    h.set_layout(&l);
    assert!(!h.cat.to_bed);
    assert!(h
        .room
        .open_at(h.cat.x.round() as i32, h.cat.y.round() as i32));
}

/// Prévia das telas: `UI_PREVIA=pasta cargo test --test ui previa -- --ignored`.
#[test]
#[ignore]
fn previa() {
    let Ok(dir) = std::env::var("UI_PREVIA") else {
        return;
    };
    let mut h = House::new().unwrap();
    let mut s = settings();
    s.color = 0;
    let pal = [0xe8893fu32; 3];
    let look = casa::Look {
        table: prismo::layout::Table::simple(),
        pal: &pal,
        scale: 2,
    };
    let mut ui = Ui::new();
    let shot = |ui: &mut Ui, h: &House, s: &Settings, name: &str| {
        let mut room = Vec::new();
        casa::render(&h.room, Some(&h.cat), &look, &mut room);
        let (w, hh) = ui.canvas_size(h.room.data.w, h.room.data.h);
        let mut px = vec![0u32; (w * hh) as usize];
        let mut c = Canvas {
            px: &mut px,
            w,
            h: hh,
        };
        ui.draw(&mut c, &room, h, s, &look);
        let mut out = format!("P6 {w} {hh} 255\n").into_bytes();
        for p in px {
            out.extend_from_slice(&[(p >> 16) as u8, (p >> 8) as u8, p as u8]);
        }
        std::fs::write(format!("{dir}/{name}.ppm"), out).unwrap();
    };
    // O jogo com o aviso de como controlar (solto e com o mouse em cima).
    for (name, manual, hover) in [
        ("0-aviso", false, false),
        ("0-aviso-mouse", false, true),
        ("0-aviso-controlando", true, false),
    ] {
        let mut room = Vec::new();
        casa::render(&h.room, Some(&h.cat), &look, &mut room);
        let (w, hh) = (h.room.data.w * ZOOM, h.room.data.h * ZOOM);
        let mut px = vec![0u32; (w * hh) as usize];
        let mut c = Canvas {
            px: &mut px,
            w,
            h: hh,
        };
        prismo::ui::upscale(&mut c, &room, h.room.data.w, h.room.data.h);
        let t = prismo::ui::Teclas::de(&Default::default(), false);
        prismo::ui::draw_hint(&mut c, "Prismo", manual, hover, &t);
        let mut out = format!("P6 {w} {hh} 255\n").into_bytes();
        for p in px {
            out.extend_from_slice(&[(p >> 16) as u8, (p >> 8) as u8, p as u8]);
        }
        std::fs::write(format!("{dir}/{name}.ppm"), out).unwrap();
    }
    ui.open(Screen::Main);
    shot(&mut ui, &h, &s, "1-principal");
    ui.step(&key(|i| i.down = true), &mut s, &mut h);
    ui.step(&key(|i| i.enter = true), &mut s, &mut h);
    shot(&mut ui, &h, &s, "2-prismo");
    ui.open(Screen::Pause);
    shot(&mut ui, &h, &s, "3-pausa");
    s.periodo = 4;
    for _ in 0..5 {
        ui.step(&key(|i| i.down = true), &mut s, &mut h);
    }
    ui.step(&key(|i| i.enter = true), &mut s, &mut h);
    shot(&mut ui, &h, &s, "4-config");
    ui.open(Screen::Pause);
    ui.step(&key(|i| i.down = true), &mut s, &mut h);
    ui.step(&key(|i| i.down = true), &mut s, &mut h);
    ui.step(&key(|i| i.enter = true), &mut s, &mut h);
    // Põe um móvel e fica segurando outro.
    let map_h = h.room.data.h as f64;
    let y = (map_h * ZOOM as f64 + 22.0 + 20.0) / ZOOM as f64;
    click_map(&mut ui, &mut s, &mut h, 60.0, y);
    click_map(&mut ui, &mut s, &mut h, 90.0, 110.0);
    click_map(&mut ui, &mut s, &mut h, 110.0, y);
    let inp = UiInput {
        mx: 300.0,
        my: 200.0,
        mouse_in: true,
        ..Default::default()
    };
    ui.step(&inp, &mut s, &mut h);
    let mut big = inp.clone();
    big.wheel = 120;
    ui.step(&big, &mut s, &mut h);
    ui.step(&big, &mut s, &mut h);
    shot(&mut ui, &h, &s, "5-editor");
}
