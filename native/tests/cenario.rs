//! Peças de cenário que mexem (tools/cenario): os quadros abrem, têm o
//! tamanho certo, o vento passa por todos e a sacudida volta pro vento.
use prismo::cenario::{arte, Mexe, ARTES, SACODE_T, VENTO_T};

#[test]
fn quadros_abrem_com_o_tamanho_certo() {
    assert!(ARTES.len() > 20);
    for (i, a) in ARTES.iter().enumerate() {
        let m = Mexe::new(i as u16, 10, 10);
        for k in 0..40 {
            let t = k as f64 * 0.137;
            let q = m.quadro(t);
            assert_eq!(q.len(), (a.w * a.h) as usize, "{}", a.nome);
            assert!(q.iter().any(|&c| c != 0), "{} vazio", a.nome);
        }
    }
}

#[test]
fn acha_pelo_nome_e_tamanho() {
    let a = &ARTES[0];
    assert_eq!(arte(a.nome, a.w, a.h), Some(0));
    // A comprada antiga com o mesmo nome (outro tamanho) fica parada.
    assert_eq!(arte(a.nome, a.w + 3, a.h), None);
}

#[test]
fn sacode_e_volta_pro_vento() {
    let i = ARTES.iter().position(|a| a.nome == "arbusto").unwrap() as u16;
    let mut m = Mexe::new(i, 0, 0);
    let parado = m.quadro_id(5.0);
    assert!(m.empurra(5.0, 1));
    // Logo depois não sacode de novo (senão treme parado).
    assert!(!m.empurra(5.1, -1));
    let mexendo: Vec<u16> = (1..8).map(|k| m.quadro_id(5.0 + k as f64 * 0.08)).collect();
    assert!(mexendo.iter().any(|&q| !m.arte().vento.contains(&q)));
    let _ = parado;
    assert!(m.arte().vento.contains(&m.quadro_id(5.0 + SACODE_T + 0.01)));
    // O vento dá a volta.
    let ids: std::collections::HashSet<u16> = (0..48)
        .map(|k| m.quadro_id(20.0 + k as f64 * VENTO_T / 48.0))
        .collect();
    assert!(ids.len() > 1);
}

#[test]
fn fogo_e_agua_tem_ritmo_proprio() {
    // As peças de Rivera: a fogueira tremula rápido, o chafariz corre a água.
    for (nome, max) in [("fogueira", 1.0), ("chafariz", 2.0)] {
        let i = ARTES
            .iter()
            .position(|a| a.nome == nome)
            .unwrap_or_else(|| panic!("{nome}")) as u16;
        let m = Mexe::new(i, 0, 0);
        assert!(m.arte().periodo <= max, "{nome}");
        assert!(m.arte().sacode_d.is_empty(), "{nome} não sacode");
        let ids: std::collections::HashSet<u16> = (0..32)
            .map(|k| m.quadro_id(k as f64 * m.arte().periodo / 32.0))
            .collect();
        assert!(ids.len() >= 4, "{nome}: {}", ids.len());
    }
}
