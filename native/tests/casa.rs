// A casinha: o gato anda só pelo chão livre e às vezes dorme na caminha.
use cat_panial::casa::{self, House, CELL};

#[test]
fn gato_vive_na_casinha() {
    if !casa::available() {
        eprintln!("sem mapas ou sem o pacote de gatos neste build: pulando");
        return;
    }
    cat_panial::rng::seed(7);
    let mut h = House::new().unwrap();
    let simple = std::env::var("CASA_SIMPLES").is_ok();
    let table = if simple {
        cat_panial::layout::Table::simple()
    } else {
        cat_panial::layout::Table::detailed("laranja").unwrap()
    };
    let pal: Vec<u32> = if simple {
        vec![0xf08a2c; 3]
    } else {
        cat_panial::pack::coat("laranja").unwrap().pal.to_vec()
    };
    let scale: i32 = std::env::var("CASA_ESCALA")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(1);
    let look = casa::Look {
        table,
        pal: &pal,
        scale,
    };
    let mut buf = Vec::new();
    let mut slept = false;
    let mut walked = 0.0;
    let dump = std::env::var("CASA_DUMP").ok();
    let (mut px, mut py) = (h.cat.x, h.cat.y);
    for i in 0..(20 * 60 * 5) {
        h.step(0.05);
        walked += ((h.cat.x - px).powi(2) + (h.cat.y - py).powi(2)).sqrt();
        px = h.cat.x;
        py = h.cat.y;
        if h.cat.act == casa::Act::Sleep && !h.cat.walking() {
            slept = true;
        }
        if h.cat.walking() {
            let c = ((h.cat.x as i32) / CELL, (h.cat.y as i32) / CELL);
            let r = &h.room;
            assert!(
                r.free[(c.1 * r.gw + c.0) as usize] || h.cat.to_bed,
                "fora do chão em {:?}",
                (h.cat.x, h.cat.y)
            );
        }
        if let Some(d) = &dump {
            if i % 2 == 0 && i < 1600 {
                casa::render(&h.room, Some(&h.cat), &look, &mut buf);
                let (w, hh) = (h.room.data.w, h.room.data.h);
                let mut s = format!("P6 {w} {hh} 255\n").into_bytes();
                for p in &buf {
                    s.extend_from_slice(&[(p >> 16) as u8, (p >> 8) as u8, *p as u8]);
                }
                std::fs::write(format!("{d}/f{:04}.ppm", i / 2), s).unwrap();
            }
        }
    }
    assert!(walked > 200.0, "andou só {walked}");
    assert!(slept, "não dormiu na caminha em 5 minutos");
}
