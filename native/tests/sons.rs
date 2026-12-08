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

#[test]
fn cada_lugar_tem_seu_tema() {
    use prismo::casa::tema_do_mapa;
    use prismo::musica::Tema;
    assert_eq!(tema_do_mapa("sala"), Tema::Casa);
    assert_eq!(tema_do_mapa("floresta"), Tema::Floresta);
    assert_eq!(tema_do_mapa("caverna_masmorra"), Tema::Masmorra);
    assert_eq!(tema_do_mapa("rivera"), Tema::Rivera);
    assert_eq!(tema_do_mapa("deserto"), Tema::Deserto);
}

#[test]
fn o_jogo_pede_os_sons() {
    use prismo::casa::{self, House, Input};
    use prismo::efeitos::Efeito;
    if !casa::available() {
        return;
    }
    let mut h = House::new().unwrap();
    h.set_manual(true);
    let bate = Input {
        attack: true,
        ..Default::default()
    };
    h.step(1.0 / 60.0, &bate);
    for _ in 0..20 {
        h.step(1.0 / 60.0, &Input::default());
    }
    assert!(h.sons.contains(&Efeito::Golpe1), "{:?}", h.sons);
    h.sons.clear();
    h.hurt();
    h.step(1.0 / 60.0, &Input::default());
    assert!(h.sons.contains(&Efeito::Dano), "{:?}", h.sons);
}

#[test]
fn tocador_mistura_sem_estourar() {
    let mut t = prismo::tocador::Tocador::new();
    t.volumes(4, 4);
    t.musica(Some(musica::Tema::Floresta));
    t.toca([
        efeitos::Efeito::Golpe3,
        efeitos::Efeito::Acerto,
        efeitos::Efeito::Golpe3,
    ]);
    let mut out = vec![0i16; 8192];
    let mut buf = Vec::new();
    prismo::tocador::preenche(&mut out, &mut buf);
    assert!(out.iter().any(|&a| a.unsigned_abs() > 500));
}
