// Quest do gato preto: moitas que escondem.
use prismo::casa;

#[test]
fn moitas_escondem_e_cercas_nao() {
    for n in ["arbusto", "arbusto_flor_v", "moita_brejo", "mato", "samambaia1"] {
        assert!(casa::esconde(n), "{n} deveria esconder");
    }
    for n in ["cerca_viva", "topiaria", "arvore", "flor_rosa0", "capim0"] {
        assert!(!casa::esconde(n), "{n} não deveria esconder");
    }
}
