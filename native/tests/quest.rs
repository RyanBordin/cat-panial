// Quest do gato preto: moitas que escondem.
use prismo::casa;

#[test]
fn moitas_escondem_e_cercas_nao() {
    for n in [
        "arbusto",
        "arbusto_flor_v",
        "mato",
        "moita_outono_v",
        "arbusto_hortensia",
        "mato_baldio",
        "moita_restinga",
        "moita_junco",
        "moita_capim_seco",
    ] {
        assert!(casa::esconde(n), "{n} deveria esconder");
    }
    for n in [
        "cerca_viva",
        "topiaria",
        "arvore",
        "flor_rosa0",
        "capim0",
        "moita_c",
        "moita_brejo",
        "samambaia1",
    ] {
        assert!(!casa::esconde(n), "{n} não deveria esconder");
    }
}
