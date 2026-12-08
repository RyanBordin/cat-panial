// Os sons: todo efeito e toda música renderizam sem estourar e sem silêncio.
use prismo::{efeitos, musica, som};

#[test]
fn efeitos_tocam() {
    for &(e, nome, _) in efeitos::TODOS {
        let s = efeitos::som(e);
        assert!(s.dur > 0.0 && s.dur < 3.0, "{nome}: {}", s.dur);
        let a = s.render(s.dur + 0.1);
        let pico = a.iter().fold(0f32, |m, x| m.max(x.abs()));
        assert!(pico > 0.02 && pico <= 1.0, "{nome}: pico {pico}");
    }
}

#[test]
fn musicas_tocam_em_laco() {
    for &(t, nome, _) in musica::TEMAS {
        let s = musica::som(t);
        assert!(s.laco.is_some() && s.dur > 20.0, "{nome}: {}", s.dur);
    }
}

/// Grava as prévias: SONS_DIR=pasta cargo test --release --test sons -- --ignored
#[test]
#[ignore]
fn grava_previas() {
    let dir = std::env::var("SONS_DIR").unwrap_or("sons".into());
    std::fs::create_dir_all(&dir).unwrap();
    for &(e, nome, _) in efeitos::TODOS {
        let s = efeitos::som(e);
        let mut m = som::Mixer::new();
        m.tocar_som(s.clone(), 1.0);
        let mut a = vec![0.0; ((s.dur + 0.4) * som::TAXA as f32) as usize];
        m.preenche(&mut a);
        std::fs::write(format!("{dir}/{nome}.wav"), som::wav(&a)).unwrap();
    }
    for &(t, nome, _) in musica::TEMAS {
        let s = musica::som(t);
        let mut m = som::Mixer::new();
        m.musica(s.clone());
        // Uma volta inteira e mais um pedaço, para ouvir o laço emendar.
        let mut a = vec![0.0; ((s.dur + 6.0) * som::TAXA as f32) as usize];
        m.preenche(&mut a);
        std::fs::write(format!("{dir}/{nome}.wav"), som::wav(&a)).unwrap();
    }
}
