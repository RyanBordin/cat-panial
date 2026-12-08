//! Os controles do jogo: que tecla (ou botão do controle) faz o quê. O
//! jogador troca tudo na tela de Controles do menu; fica salvo na config
//! como um texto curto. Não depende do sistema: as teclas são as teclas
//! virtuais do Windows (o Linux traduz) e os botões, os bits do XInput.

use crate::pad;

/// O que o jogador pode fazer, na ordem da tela de Controles.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Acao {
    Cima,
    Baixo,
    Esquerda,
    Direita,
    Correr,
    Rolar,
    Acao,
    ArmaPrimaria,
    ArmaSecundaria,
    Habilidade,
    Controlar,
    Menu,
}

pub const N: usize = 12;

pub const ACOES: [Acao; N] = [
    Acao::Cima,
    Acao::Baixo,
    Acao::Esquerda,
    Acao::Direita,
    Acao::Correr,
    Acao::Rolar,
    Acao::Acao,
    Acao::ArmaPrimaria,
    Acao::ArmaSecundaria,
    Acao::Habilidade,
    Acao::Controlar,
    Acao::Menu,
];

impl Acao {
    pub fn i(self) -> usize {
        self as usize
    }

    /// Nome curto (na tela e no arquivo).
    pub fn nome(self) -> &'static str {
        match self {
            Acao::Cima => "Cima",
            Acao::Baixo => "Baixo",
            Acao::Esquerda => "Esquerda",
            Acao::Direita => "Direita",
            Acao::Correr => "Correr",
            Acao::Rolar => "Rolar",
            Acao::Acao => "Ação",
            Acao::ArmaPrimaria => "Arma primária",
            Acao::ArmaSecundaria => "Arma secundária",
            Acao::Habilidade => "Habilidade",
            Acao::Controlar => "Controlar",
            Acao::Menu => "Menu",
        }
    }

    fn id(self) -> &'static str {
        match self {
            Acao::Cima => "cima",
            Acao::Baixo => "baixo",
            Acao::Esquerda => "esquerda",
            Acao::Direita => "direita",
            Acao::Correr => "correr",
            Acao::Rolar => "rolar",
            Acao::Acao => "acao",
            Acao::ArmaPrimaria => "bater",
            Acao::ArmaSecundaria => "defender",
            Acao::Habilidade => "habilidade",
            Acao::Controlar => "controlar",
            Acao::Menu => "menu",
        }
    }

    /// O tutorial: o que a ação faz no jogo (duas linhas curtas).
    pub fn ajuda(self) -> [&'static str; 2] {
        match self {
            Acao::Cima | Acao::Baixo | Acao::Esquerda | Acao::Direita => [
                "Anda com o gato. O analógico esquerdo também anda.",
                "Lá no alto, segurando Rolar, mexe a câmera.",
            ],
            Acao::Correr => [
                "Segure para correr.",
                "Correndo, o gato sobe em lugares altos.",
            ],
            Acao::Rolar => [
                "Rola para desviar dos golpes (todos os gatos rolam).",
                "Lá no alto, segure para olhar longe.",
            ],
            Acao::Acao => ["Senta, deita e dorme.", "Do lado de alguém, conversa."],
            Acao::ArmaPrimaria => [
                "A arma primária da classe (o laranja tem um combo de 3).",
                "O mouse (ou o analógico direito) mira.",
            ],
            Acao::ArmaSecundaria => [
                "Segure para usar a arma secundária da classe (escudo, bolha...).",
                "Lá no alto, desce.",
            ],
            Acao::Habilidade => [
                "A habilidade da classe.",
                "O laranja mira o arco: solte para atirar.",
            ],
            Acao::Controlar => [
                "Começa ou para de controlar o gato.",
                "Solto, ele vive sozinho pela casa.",
            ],
            Acao::Menu => [
                "Abre o menu da pausa.",
                "No teclado, o Esc sempre abre (e sempre volta).",
            ],
        }
    }
}

// --- Teclas --------------------------------------------------------------

/// Esc: fixo (abre o menu, volta e cancela a troca). Não dá para usar em
/// outra coisa.
pub const ESC: u16 = 0x1B;

/// Teclas (e botões do mouse) que dá para escolher, com o nome que aparece.
pub const TECLAS: &[(u16, &str)] = &[
    (0x01, "Mouse esq."),
    (0x02, "Mouse dir."),
    (0x04, "Mouse meio"),
    (0x08, "Backspace"),
    (0x09, "Tab"),
    (0x0D, "Enter"),
    (0x10, "Shift"),
    (0x11, "Ctrl"),
    (0x12, "Alt"),
    (0x20, "Espaço"),
    (0x25, "Esquerda"),
    (0x26, "Cima"),
    (0x27, "Direita"),
    (0x28, "Baixo"),
    (0x30, "0"),
    (0x31, "1"),
    (0x32, "2"),
    (0x33, "3"),
    (0x34, "4"),
    (0x35, "5"),
    (0x36, "6"),
    (0x37, "7"),
    (0x38, "8"),
    (0x39, "9"),
    (0x41, "A"),
    (0x42, "B"),
    (0x43, "C"),
    (0x44, "D"),
    (0x45, "E"),
    (0x46, "F"),
    (0x47, "G"),
    (0x48, "H"),
    (0x49, "I"),
    (0x4A, "J"),
    (0x4B, "K"),
    (0x4C, "L"),
    (0x4D, "M"),
    (0x4E, "N"),
    (0x4F, "O"),
    (0x50, "P"),
    (0x51, "Q"),
    (0x52, "R"),
    (0x53, "S"),
    (0x54, "T"),
    (0x55, "U"),
    (0x56, "V"),
    (0x57, "W"),
    (0x58, "X"),
    (0x59, "Y"),
    (0x5A, "Z"),
    (0x60, "Num 0"),
    (0x61, "Num 1"),
    (0x62, "Num 2"),
    (0x63, "Num 3"),
    (0x64, "Num 4"),
    (0x65, "Num 5"),
    (0x66, "Num 6"),
    (0x67, "Num 7"),
    (0x68, "Num 8"),
    (0x69, "Num 9"),
    (0x70, "F1"),
    (0x71, "F2"),
    (0x72, "F3"),
    (0x73, "F4"),
    (0x74, "F5"),
    (0x75, "F6"),
    (0x76, "F7"),
    (0x77, "F8"),
    (0x78, "F9"),
    (0x79, "F10"),
    (0x7A, "F11"),
    (0x7B, "F12"),
    (0xBB, "="),
    (0xBC, ","),
    (0xBD, "-"),
    (0xBE, "."),
];

pub fn nome_tecla(vk: u16) -> &'static str {
    if vk == ESC {
        return "Esc";
    }
    TECLAS.iter().find(|t| t.0 == vk).map_or("", |t| t.1)
}

/// As setas são desenhadas (a fonte não tem o símbolo): qual direção.
pub fn seta_da_tecla(vk: u16) -> Option<(i32, i32)> {
    match vk {
        0x25 => Some((-1, 0)),
        0x26 => Some((0, -1)),
        0x27 => Some((1, 0)),
        0x28 => Some((0, 1)),
        _ => None,
    }
}

// --- Botões do controle ----------------------------------------------------

/// Os gatilhos não são botões no XInput: ganham bits que sobram.
pub const LT: u16 = 0x0400;
pub const RT: u16 = 0x0800;
pub const BACK: u16 = 0x0020;
pub const L3: u16 = 0x0040;
pub const R3: u16 = 0x0080;

pub const BOTOES: &[(u16, &str)] = &[
    (pad::BTN_A, "A"),
    (pad::BTN_B, "B"),
    (pad::BTN_X, "X"),
    (pad::BTN_Y, "Y"),
    (pad::BTN_LB, "LB"),
    (pad::BTN_RB, "RB"),
    (LT, "LT"),
    (RT, "RT"),
    (L3, "L3"),
    (R3, "R3"),
    (pad::START, "Start"),
    (BACK, "Select"),
    (pad::DPAD_UP, "Cima"),
    (pad::DPAD_DOWN, "Baixo"),
    (pad::DPAD_LEFT, "Esquerda"),
    (pad::DPAD_RIGHT, "Direita"),
];

/// Os mesmos botões com os nomes do controle de PlayStation.
pub const BOTOES_PS: &[(u16, &str)] = &[
    (pad::BTN_A, "Xis"),
    (pad::BTN_B, "Bola"),
    (pad::BTN_X, "Quadrado"),
    (pad::BTN_Y, "Triângulo"),
    (pad::BTN_LB, "L1"),
    (pad::BTN_RB, "R1"),
    (LT, "L2"),
    (RT, "R2"),
    (L3, "L3"),
    (R3, "R3"),
    (pad::START, "Options"),
    (BACK, "Share"),
    (pad::DPAD_UP, "Cima"),
    (pad::DPAD_DOWN, "Baixo"),
    (pad::DPAD_LEFT, "Esquerda"),
    (pad::DPAD_RIGHT, "Direita"),
];

/// O nome do botão no controle ligado (Xbox ou PlayStation).
pub fn nome_botao(b: u16) -> &'static str {
    nome_botao_em(b, pad::layout())
}

pub fn nome_botao_em(b: u16, l: pad::Layout) -> &'static str {
    let t = match l {
        pad::Layout::Xbox => BOTOES,
        pad::Layout::PlayStation => BOTOES_PS,
    };
    t.iter().find(|t| t.0 == b).map_or("", |t| t.1)
}

/// O direcional desenhado com a seta.
pub fn seta_do_botao(b: u16) -> Option<(i32, i32)> {
    match b {
        pad::DPAD_LEFT => Some((-1, 0)),
        pad::DPAD_UP => Some((0, -1)),
        pad::DPAD_RIGHT => Some((1, 0)),
        pad::DPAD_DOWN => Some((0, 1)),
        _ => None,
    }
}

/// Os botões apertados do controle, com os gatilhos como botões.
pub fn bits(g: &pad::RawPad) -> u16 {
    let mut b = g.buttons & !(LT | RT);
    if g.left_trigger > 60 {
        b |= LT;
    }
    if g.right_trigger > 60 {
        b |= RT;
    }
    b
}

// --- O mapa inteiro ----------------------------------------------------------

/// Duas teclas e dois botões por ação (0 = nada).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Controles {
    pub teclas: [[u16; 2]; N],
    pub botoes: [[u16; 2]; N],
}

impl Default for Controles {
    fn default() -> Self {
        use crate::pad::*;
        Controles {
            teclas: [
                [0x57, 0x26],
                [0x53, 0x28],
                [0x41, 0x25],
                [0x44, 0x27],
                [0x10, 0],
                [0x20, 0],
                [0x45, 0x11],
                [0x01, 0],
                [0x02, 0],
                [0x46, 0],
                [0x09, 0],
                [ESC, 0],
            ],
            botoes: [
                [DPAD_UP, 0],
                [DPAD_DOWN, 0],
                [DPAD_LEFT, 0],
                [DPAD_RIGHT, 0],
                [RT, BTN_RB],
                [BTN_A, 0],
                [BTN_Y, 0],
                [BTN_X, 0],
                [BTN_B, 0],
                [LT, BTN_LB],
                [START, 0],
                [BACK, 0],
            ],
        }
    }
}

/// O que aconteceu ao trocar uma tecla.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Troca {
    /// Pôs a tecla nova.
    Feita,
    /// A tecla era de outra ação: as duas trocaram.
    Trocou(Acao),
    /// Não dá (o Esc do menu é fixo).
    Nao,
}

impl Controles {
    /// A tecla `vk` vai para a ação `a` (lugar `slot`). Se outra ação usava,
    /// ela fica com a tecla antiga desta.
    pub fn liga_tecla(&mut self, a: Acao, slot: usize, vk: u16) -> Troca {
        if (a == Acao::Menu && slot == 0) || vk == ESC || nome_tecla(vk).is_empty() {
            return Troca::Nao;
        }
        let velha = self.teclas[a.i()][slot];
        let mut r = Troca::Feita;
        for (i, t) in self.teclas.iter_mut().enumerate() {
            for (s, k) in t.iter_mut().enumerate() {
                if *k == vk && !(i == a.i() && s == slot) {
                    *k = velha;
                    if i != a.i() {
                        r = Troca::Trocou(ACOES[i]);
                    }
                }
            }
        }
        self.teclas[a.i()][slot] = vk;
        r
    }

    pub fn liga_botao(&mut self, a: Acao, slot: usize, b: u16) -> Troca {
        if nome_botao(b).is_empty() {
            return Troca::Nao;
        }
        let velho = self.botoes[a.i()][slot];
        let mut r = Troca::Feita;
        for (i, t) in self.botoes.iter_mut().enumerate() {
            for (s, k) in t.iter_mut().enumerate() {
                if *k == b && !(i == a.i() && s == slot) {
                    *k = velho;
                    if i != a.i() {
                        r = Troca::Trocou(ACOES[i]);
                    }
                }
            }
        }
        self.botoes[a.i()][slot] = b;
        r
    }

    /// Apaga uma tecla (o Esc do menu fica).
    pub fn apaga_tecla(&mut self, a: Acao, slot: usize) {
        if !(a == Acao::Menu && slot == 0) {
            self.teclas[a.i()][slot] = 0;
        }
    }

    pub fn apaga_botao(&mut self, a: Acao, slot: usize) {
        self.botoes[a.i()][slot] = 0;
    }

    /// A ação está com alguma tecla apertada? (`down` pergunta ao sistema).
    pub fn tecla(&self, a: Acao, down: impl Fn(u16) -> bool) -> bool {
        self.teclas[a.i()].iter().any(|&k| k != 0 && down(k))
    }

    /// Algum botão da ação dentro de `bits`?
    pub fn botao(&self, a: Acao, bits: u16) -> bool {
        self.botoes[a.i()].iter().any(|&b| b != 0 && b & bits != 0)
    }

    /// Nome da primeira tecla da ação (para os avisos: "Tab", "F").
    pub fn nome(&self, a: Acao) -> String {
        let t = self.teclas[a.i()];
        let k = if t[0] != 0 { t[0] } else { t[1] };
        if k == 0 {
            return "(nada)".into();
        }
        match seta_da_tecla(k) {
            Some(_) => format!("Seta {}", nome_tecla(k).to_lowercase()),
            None => nome_tecla(k).to_string(),
        }
    }

    /// Nome do primeiro botão do controle da ação ("Start", "X").
    pub fn nome_no_controle(&self, a: Acao) -> String {
        let b = self.botoes[a.i()];
        let k = if b[0] != 0 { b[0] } else { b[1] };
        if k == 0 {
            return "(nada)".into();
        }
        match seta_do_botao(k) {
            Some(_) => format!("Direcional {}", nome_botao(k).to_lowercase()),
            None => nome_botao(k).to_string(),
        }
    }

    /// O nome que a interface mostra: do controle, se é ele que está em
    /// uso, ou do teclado.
    pub fn nome_para(&self, a: Acao, controle: bool) -> String {
        if controle {
            self.nome_no_controle(a)
        } else {
            self.nome(a)
        }
    }

    /// "cima=57,26/1,0;baixo=..." (números em hexadecimal).
    pub fn to_text(&self) -> String {
        ACOES
            .iter()
            .map(|a| {
                let t = self.teclas[a.i()];
                let b = self.botoes[a.i()];
                format!("{}={:x},{:x}/{:x},{:x}", a.id(), t[0], t[1], b[0], b[1])
            })
            .collect::<Vec<_>>()
            .join(";")
    }

    /// Lê o texto da config. O que não entende fica no padrão.
    pub fn from_text(s: &str) -> Controles {
        let mut c = Controles::default();
        for part in s.split(';') {
            let Some((id, v)) = part.split_once('=') else {
                continue;
            };
            let Some(a) = ACOES.iter().find(|a| a.id() == id.trim()) else {
                continue;
            };
            let Some((t, b)) = v.split_once('/') else {
                continue;
            };
            let par = |s: &str| -> Option<[u16; 2]> {
                let (x, y) = s.split_once(',')?;
                Some([
                    u16::from_str_radix(x.trim(), 16).ok()?,
                    u16::from_str_radix(y.trim(), 16).ok()?,
                ])
            };
            if let Some(t) = par(t) {
                if t.iter()
                    .all(|&k| k == 0 || k == ESC || !nome_tecla(k).is_empty())
                {
                    c.teclas[a.i()] = t;
                }
            }
            if let Some(b) = par(b) {
                if b.iter().all(|&k| k == 0 || !nome_botao(k).is_empty()) {
                    c.botoes[a.i()] = b;
                }
            }
        }
        // O Esc do menu nunca sai.
        c.teclas[Acao::Menu.i()][0] = ESC;
        c
    }
}
