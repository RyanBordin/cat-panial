// Controles: trocar teclas e botões, salvar, e a tela (sem janela).
use prismo::controles::{self, Acao, Controles, Troca};
use prismo::pad::{self, PadMap, PadMenu, RawPad};
use prismo::tela_controles::{Aba, Saida, TelaControles};
use prismo::ui::{Canvas, UiInput};

const CW: i32 = 480;
const CH: i32 = 352;

fn key(f: impl Fn(&mut UiInput)) -> UiInput {
    let mut i = UiInput {
        solto: true,
        ..UiInput::default()
    };
    f(&mut i);
    i
}

#[test]
fn padrao_e_o_de_antes() {
    let c = Controles::default();
    assert!(c.tecla(Acao::Rolar, |k| k == 0x20));
    assert!(c.tecla(Acao::Acao, |k| k == 0x11));
    assert!(c.tecla(Acao::Acao, |k| k == 0x45));
    assert!(c.tecla(Acao::Cima, |k| k == 0x26));
    assert!(c.botao(Acao::Correr, pad::BTN_RB));
    assert!(c.botao(Acao::Correr, controles::RT));
    assert!(c.botao(Acao::Habilidade, controles::LT));
    assert!(c.botao(Acao::Controlar, pad::START));
    assert_eq!(c.nome(Acao::Controlar), "Tab");
    assert_eq!(c.nome_no_controle(Acao::Controlar), "Start");
}

#[test]
fn trocar_tecla_usada_troca_com_a_outra_acao() {
    let mut c = Controles::default();
    // Rolar no F: a Habilidade (que era F) fica com o Espaço.
    assert_eq!(
        c.liga_tecla(Acao::Rolar, 0, 0x46),
        Troca::Trocou(Acao::Habilidade)
    );
    assert_eq!(c.teclas[Acao::Rolar.i()][0], 0x46);
    assert_eq!(c.teclas[Acao::Habilidade.i()][0], 0x20);
    // O Esc é fixo.
    assert_eq!(c.liga_tecla(Acao::Menu, 0, 0x51), Troca::Nao);
    assert_eq!(
        c.liga_tecla(Acao::ArmaPrimaria, 0, controles::ESC),
        Troca::Nao
    );
    // Botão do controle: Arma primária no A, Rolar fica com o X.
    assert_eq!(
        c.liga_botao(Acao::ArmaPrimaria, 0, pad::BTN_A),
        Troca::Trocou(Acao::Rolar)
    );
    assert_eq!(c.botoes[Acao::Rolar.i()][0], pad::BTN_X);
    c.apaga_tecla(Acao::Menu, 0);
    assert_eq!(c.teclas[Acao::Menu.i()][0], controles::ESC);
}

#[test]
fn texto_vai_e_volta() {
    let mut c = Controles::default();
    c.liga_tecla(Acao::Correr, 1, 0x58);
    c.liga_botao(Acao::ArmaSecundaria, 1, controles::L3);
    c.apaga_tecla(Acao::ArmaPrimaria, 0);
    let t = c.to_text();
    assert_eq!(Controles::from_text(&t), c);
    // Lixo fica no padrão; o que entende, vale.
    let d = Controles::from_text("bater=46,0/4000,0;nada=1,2/3,4;cima=zz");
    assert_eq!(d.teclas[Acao::ArmaPrimaria.i()], [0x46, 0]);
    assert_eq!(d.teclas[Acao::Cima.i()], Controles::default().teclas[0]);
}

#[test]
fn config_guarda_os_controles() {
    let mut cfg = prismo::config::Config::default();
    cfg.controles.liga_tecla(Acao::Rolar, 0, 0x51);
    let back = prismo::config::Config::parse(&cfg.to_json());
    assert_eq!(back, cfg);
}

#[test]
fn controle_segue_a_troca() {
    let mut c = Controles::default();
    c.liga_botao(Acao::ArmaPrimaria, 0, pad::BTN_RB);
    let mut m = PadMap::default();
    let raw = RawPad {
        buttons: pad::BTN_RB,
        ..RawPad::default()
    };
    let p = m.map(Some(raw), &c);
    assert!(p.attack);
    assert!(!p.run, "RB saiu do correr");
    let raw = RawPad {
        right_trigger: 255,
        ..RawPad::default()
    };
    assert!(m.map(Some(raw), &c).run);
}

#[test]
fn controle_no_menu() {
    let mut m = PadMenu::default();
    let n = m.read(Some(RawPad {
        buttons: pad::BTN_A,
        ..RawPad::default()
    }));
    assert!(n.enter && n.novo == pad::BTN_A && !n.solto);
    // Segurar não repete o aperto.
    let n = m.read(Some(RawPad {
        buttons: pad::BTN_A,
        ..RawPad::default()
    }));
    assert!(!n.enter);
    let n = m.read(Some(RawPad {
        ly: -30000,
        ..RawPad::default()
    }));
    assert!(n.down);
    assert!(m.read(None).solto);
}

#[test]
fn tela_troca_tecla_e_botao() {
    let mut t = TelaControles::default();
    t.abre(false);
    let mut c = Controles::default();
    // Linha 1 é Cima. Desce até Rolar (6), Enter, solta, aperta Q.
    for _ in 0..5 {
        t.step(&key(|i| i.down = true), &mut c, CW, CH);
    }
    assert_eq!(t.linha, 6);
    assert_eq!(
        t.step(&key(|i| i.enter = true), &mut c, CW, CH),
        Saida::Confirmou
    );
    assert!(t.esperando);
    // Ainda segurando o Enter: não pega.
    t.step(&key(|i| i.solto = false), &mut c, CW, CH);
    t.step(&key(|_| {}), &mut c, CW, CH);
    t.step(&key(|i| i.tecla = Some(0x51)), &mut c, CW, CH);
    assert!(!t.esperando);
    assert_eq!(c.teclas[Acao::Rolar.i()][0], 0x51);
    // Esc cancela a espera sem mudar nada.
    t.step(&key(|i| i.enter = true), &mut c, CW, CH);
    t.step(&key(|_| {}), &mut c, CW, CH);
    t.step(&key(|i| i.back = true), &mut c, CW, CH);
    assert!(!t.esperando);
    assert_eq!(c.teclas[Acao::Rolar.i()][0], 0x51);
    // Delete apaga.
    t.step(&key(|i| i.del = true), &mut c, CW, CH);
    assert_eq!(c.teclas[Acao::Rolar.i()][0], 0);
    // Aba do controle: sobe até as abas e vai para a direita.
    for _ in 0..6 {
        t.step(&key(|i| i.up = true), &mut c, CW, CH);
    }
    t.step(&key(|i| i.right = true), &mut c, CW, CH);
    assert_eq!(t.aba, Aba::Controle);
    t.step(&key(|i| i.down = true), &mut c, CW, CH);
    t.step(&key(|i| i.left = true), &mut c, CW, CH);
    t.step(&key(|i| i.enter = true), &mut c, CW, CH);
    t.step(&key(|_| {}), &mut c, CW, CH);
    t.step(&key(|i| i.botao = pad::BTN_Y), &mut c, CW, CH);
    assert_eq!(c.botoes[Acao::Cima.i()][0], pad::BTN_Y);
    // Padrão volta tudo; Esc sai.
    for _ in 0..2 {
        t.step(&key(|i| i.up = true), &mut c, CW, CH);
    }
    t.step(&key(|i| i.left = true), &mut c, CW, CH);
    t.step(&key(|i| i.enter = true), &mut c, CW, CH);
    assert_eq!(c, Controles::default());
    assert_eq!(
        t.step(&key(|i| i.back = true), &mut c, CW, CH),
        Saida::Volta
    );
}

/// Prévia: CONTROLES_PREVIA=pasta grava as duas abas (ppm).
#[test]
#[ignore]
fn previa() {
    let Ok(dir) = std::env::var("CONTROLES_PREVIA") else {
        return;
    };
    let c = Controles::default();
    use prismo::pad::Layout;
    let cenas: [(&str, bool, usize, bool, Layout); 6] = [
        ("teclado", false, 6, false, Layout::Xbox),
        ("teclado-esperando", false, 8, true, Layout::Xbox),
        ("controle", true, 8, false, Layout::Xbox),
        ("controle-habilidade", true, 10, false, Layout::Xbox),
        ("controle-ps", true, 8, false, Layout::PlayStation),
        (
            "controle-ps-habilidade",
            true,
            10,
            false,
            Layout::PlayStation,
        ),
    ];
    for (nome, pad, linha, esperando, layout) in cenas {
        prismo::pad::set_layout(layout);
        let mut t = TelaControles::default();
        t.abre(pad);
        for _ in 1..linha {
            t.step(&key(|i| i.down = true), &mut c.clone(), CW, CH);
        }
        if esperando {
            t.step(&key(|i| i.enter = true), &mut c.clone(), CW, CH);
        }
        let mut px = vec![0x6b5d52u32; (CW * CH) as usize];
        let mut cv = Canvas {
            px: &mut px,
            w: CW,
            h: CH,
        };
        cv.fill(0, 0, CW, CH, 0x1a1420, 0.55);
        t.draw(&mut cv, &c);
        let mut out = format!("P6\n{CW} {CH}\n255\n").into_bytes();
        for p in px {
            out.extend([(p >> 16) as u8, (p >> 8) as u8, p as u8]);
        }
        std::fs::write(format!("{dir}/{nome}.ppm"), out).unwrap();
    }
    prismo::pad::set_layout(Layout::Xbox);
}

#[test]
fn nomes_do_controle_de_playstation() {
    use prismo::controles::{nome_botao_em, BOTOES, BOTOES_PS};
    use prismo::pad::{Layout, BTN_A, BTN_Y, START};
    assert_eq!(nome_botao_em(BTN_A, Layout::Xbox), "A");
    assert_eq!(nome_botao_em(BTN_A, Layout::PlayStation), "Xis");
    assert_eq!(nome_botao_em(BTN_Y, Layout::PlayStation), "Triângulo");
    assert_eq!(nome_botao_em(START, Layout::PlayStation), "Options");
    // Todo botão tem nome nos dois.
    assert_eq!(BOTOES.len(), BOTOES_PS.len());
    for (b, _) in BOTOES {
        assert!(!nome_botao_em(*b, Layout::PlayStation).is_empty());
    }
}

/// Os dois desenhos: cada botão do controle existe no desenho e acende.
#[test]
fn controle_desenhado_acende_cada_botao() {
    use prismo::controles::BOTOES;
    use prismo::pad::Layout;
    use prismo::tela_controles::{desenha_controle_em, CONTROLE_H, CONTROLE_W};
    let (w, h) = (CONTROLE_W, CONTROLE_H);
    let desenha = |l: Layout, b: u16| {
        let mut px = vec![0u32; (w * h) as usize];
        let mut cv = Canvas { px: &mut px, w, h };
        desenha_controle_em(&mut cv, 0, 0, 1, l, [b, 0], true);
        px
    };
    for l in [Layout::Xbox, Layout::PlayStation] {
        let apagado = desenha(l, 0);
        for (b, nome) in BOTOES {
            let aceso = desenha(l, *b);
            let mudou = apagado.iter().zip(&aceso).filter(|(a, b)| a != b).count();
            assert!(mudou >= 3, "{l:?}: {nome} não acende ({mudou})");
        }
    }
    assert_ne!(desenha(Layout::Xbox, 0), desenha(Layout::PlayStation, 0));
}

/// Na aba do controle só pisca o botão da casa escolhida: em Correr (RT e
/// RB), a primeira casa acende o RT e a segunda o RB, nunca os dois.
#[test]
fn pisca_so_o_botao_da_casa() {
    use prismo::controles::Acao;
    let c = Controles::default();
    let linha = prismo::controles::ACOES
        .iter()
        .position(|a| *a == Acao::Correr)
        .unwrap();
    let [b0, b1] = c.botoes[Acao::Correr.i()];
    assert!(b0 != 0 && b1 != 0);
    let mut t = TelaControles::default();
    t.abre(true);
    for _ in 0..linha {
        t.step(&key(|i| i.down = true), &mut c.clone(), CW, CH);
    }
    let desenha = |t: &TelaControles| {
        let mut px = vec![0u32; (CW * CH) as usize];
        let mut cv = Canvas {
            px: &mut px,
            w: CW,
            h: CH,
        };
        t.draw(&mut cv, &c);
        px
    };
    // Só a área do desenho do controle (à esquerda das ações).
    let area = |px: Vec<u32>| -> Vec<u32> {
        (72..204)
            .flat_map(|y| (20..224).map(move |x| (x, y)))
            .map(|(x, y)| px[(y * CW + x) as usize])
            .collect()
    };
    let primeira = area(desenha(&t));
    t.step(&key(|i| i.right = true), &mut c.clone(), CW, CH);
    assert_eq!(t.coluna, 1);
    let segunda = area(desenha(&t));
    assert_ne!(primeira, segunda);
}

/// Toda tecla padrão (e os botões do mouse) aparece no teclado desenhado
/// e acende.
#[test]
fn teclado_desenhado_acende_as_teclas_padrao() {
    use prismo::controle_arte::{TECLADO_H, TECLADO_W};
    use prismo::tela_controles::desenha_teclado;
    let (w, h) = (TECLADO_W, TECLADO_H);
    let desenha = |vk: u16| {
        let mut px = vec![0u32; (w * h) as usize];
        let mut cv = Canvas {
            px: &mut px,
            w,
            h,
        };
        desenha_teclado(&mut cv, 0, 0, 1, vk, true);
        px
    };
    let apagado = desenha(0);
    let c = Controles::default();
    for t in c.teclas.iter().flatten().filter(|&&k| k != 0) {
        let mudou = apagado
            .iter()
            .zip(&desenha(*t))
            .filter(|(a, b)| a != b)
            .count();
        assert!(mudou >= 8, "tecla {t:#x} não acende ({mudou})");
    }
    for m in [0x01u16, 0x02, 0x04] {
        assert_ne!(apagado, desenha(m), "mouse {m:#x}");
    }
}
