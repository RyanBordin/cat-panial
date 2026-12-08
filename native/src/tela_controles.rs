//! A tela de Controles do menu: duas abas (teclado e mouse, e controle),
//! cada ação com duas teclas ou dois botões, que o jogador troca à vontade.
//! Na aba do controle aparece um controle desenhado, com os botões da ação
//! escolhida piscando. Embaixo, o tutorial: o que a ação faz.
//!
//! Escolher uma tecla: Enter (ou clique) no lugar, e aperta a nova. Esc
//! cancela; Delete (ou botão direito) apaga.

use crate::controles::{self, Acao, Controles, Troca, ACOES, N};
use crate::fonte;
use crate::ui::{text_w, Canvas, UiInput, DARK, DIM, EDGE, HOT, INK, PANEL};

/// Linha das abas, as ações, e a linha dos botões de baixo.
const L_ABAS: usize = 0;
const L_BOTOES: usize = N + 1;

const PW: i32 = 456;
const PH: i32 = 336;
const RH: i32 = 17;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Aba {
    Teclado,
    Controle,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Saida {
    Fica,
    /// Mexeu na escolha (som de mover).
    Mexeu,
    /// Confirmou algo (som de confirmar).
    Confirmou,
    /// Voltar para a tela de antes.
    Volta,
}

pub struct TelaControles {
    pub aba: Aba,
    /// 0 = abas, 1..=N = ações, N+1 = Padrão/Voltar.
    pub linha: usize,
    /// Qual das duas teclas (ou, na linha de baixo, Padrão ou Voltar).
    pub coluna: usize,
    /// Esperando a tecla nova: só vale depois de soltar tudo.
    pub esperando: bool,
    armado: bool,
    aviso: Option<(String, u32)>,
    t: u32,
    last_mouse: (f64, f64),
}

impl Default for TelaControles {
    fn default() -> Self {
        TelaControles {
            aba: Aba::Teclado,
            linha: 1,
            coluna: 0,
            esperando: false,
            armado: false,
            aviso: None,
            t: 0,
            last_mouse: (-1.0, -1.0),
        }
    }
}

/// Onde fica cada coisa (pixels da tela dos menus).
struct Lugar {
    x: i32,
    y: i32,
    abas: [(i32, i32, i32, i32); 2],
    /// Primeira linha das ações.
    ry: i32,
    botoes: [(i32, i32, i32, i32); 2],
    ajuda: (i32, i32, i32, i32),
}

fn lugar(cw: i32, ch: i32) -> Lugar {
    let pw = PW.min(cw - 8);
    let (x, y) = ((cw - pw) / 2, ((ch - PH) / 2).max(2));
    let mid = x + pw / 2;
    let ty = y + 32;
    let ry = y + 56;
    let by = ry + RH * N as i32 + 4;
    Lugar {
        x,
        y,
        abas: [(mid - 128, ty, 124, 18), (mid + 4, ty, 124, 18)],
        ry,
        botoes: [(mid - 104, by, 100, 18), (mid + 4, by, 100, 18)],
        ajuda: (x + 10, by + 24, pw - 20, 42),
    }
}

/// As duas casas (tecla 1 e 2) de uma linha de ação.
fn casas(l: &Lugar, aba: Aba, i: usize) -> [(i32, i32, i32, i32); 2] {
    let y = l.ry + i as i32 * RH;
    match aba {
        Aba::Teclado => [(l.x + 314, y, 64, RH - 2), (l.x + 382, y, 64, RH - 2)],
        Aba::Controle => [(l.x + 316, y, 56, RH - 2), (l.x + 378, y, 56, RH - 2)],
    }
}

fn dentro(r: (i32, i32, i32, i32), x: f64, y: f64) -> bool {
    x >= r.0 as f64 && y >= r.1 as f64 && x < (r.0 + r.2) as f64 && y < (r.1 + r.3) as f64
}

impl TelaControles {
    /// Abre na aba de quem o jogador está usando.
    pub fn abre(&mut self, controle: bool) {
        *self = TelaControles {
            aba: if controle {
                Aba::Controle
            } else {
                Aba::Teclado
            },
            ..TelaControles::default()
        };
    }

    fn acao(&self) -> Option<Acao> {
        (1..=N).contains(&self.linha).then(|| ACOES[self.linha - 1])
    }

    fn avisa(&mut self, s: String) {
        self.aviso = Some((s, 150));
    }

    fn comeca(&mut self) {
        let Some(a) = self.acao() else { return };
        if self.aba == Aba::Teclado && a == Acao::Menu && self.coluna == 0 {
            self.avisa("O Esc sempre abre o menu. Use a outra casa.".into());
            return;
        }
        self.esperando = true;
        self.armado = false;
        self.aviso = None;
    }

    fn apaga(&mut self, c: &mut Controles) -> bool {
        let Some(a) = self.acao() else { return false };
        let antes = c.clone();
        match self.aba {
            Aba::Teclado => c.apaga_tecla(a, self.coluna),
            Aba::Controle => c.apaga_botao(a, self.coluna),
        }
        *c != antes
    }

    /// Um quadro da tela. `cw` x `ch`: o tamanho da tela dos menus.
    pub fn step(&mut self, inp: &UiInput, c: &mut Controles, cw: i32, ch: i32) -> Saida {
        self.t = self.t.wrapping_add(1);
        if let Some((_, n)) = self.aviso.as_mut() {
            *n = n.saturating_sub(1);
            if *n == 0 {
                self.aviso = None;
            }
        }
        if self.esperando {
            return self.step_esperando(inp, c);
        }
        let l = lugar(cw, ch);
        let (linha, coluna, aba) = (self.linha, self.coluna, self.aba);
        // Mouse: escolhe o que está embaixo (só quando mexe) e clica.
        let moved = (inp.mx, inp.my) != self.last_mouse;
        self.last_mouse = (inp.mx, inp.my);
        let mut clique = None;
        if inp.mouse_in {
            let mut sob = None;
            for (k, r) in l.abas.iter().enumerate() {
                if dentro(*r, inp.mx, inp.my) {
                    sob = Some((L_ABAS, k));
                }
            }
            for i in 0..N {
                for (k, r) in casas(&l, self.aba, i).iter().enumerate() {
                    if dentro(*r, inp.mx, inp.my) {
                        sob = Some((i + 1, k));
                    }
                }
            }
            for (k, r) in l.botoes.iter().enumerate() {
                if dentro(*r, inp.mx, inp.my) {
                    sob = Some((L_BOTOES, k));
                }
            }
            if let Some((li, k)) = sob {
                if moved || inp.click || inp.rclick {
                    self.linha = li;
                    self.coluna = k;
                }
                if inp.click {
                    clique = Some(false);
                } else if inp.rclick {
                    clique = Some(true);
                }
            }
        }
        if inp.back {
            return Saida::Volta;
        }
        if inp.wheel > 0 || inp.up {
            self.linha = if self.linha == 0 {
                L_BOTOES
            } else {
                self.linha - 1
            };
        }
        if inp.wheel < 0 || inp.down {
            self.linha = (self.linha + 1) % (L_BOTOES + 1);
        }
        if self.linha == L_ABAS {
            self.coluna = match self.aba {
                Aba::Teclado => 0,
                Aba::Controle => 1,
            };
        }
        if inp.left || inp.right {
            self.coluna = if inp.left { 0 } else { 1 };
        }
        if self.linha == L_ABAS {
            self.aba = if self.coluna == 0 {
                Aba::Teclado
            } else {
                Aba::Controle
            };
        }
        let mut out = if (self.linha, self.coluna, self.aba) != (linha, coluna, aba) {
            Saida::Mexeu
        } else {
            Saida::Fica
        };
        let apaga = inp.del || (inp.backspace && !inp.enter) || clique == Some(true);
        if apaga && self.acao().is_some() {
            if self.apaga(c) {
                out = Saida::Mexeu;
            }
            return out;
        }
        if inp.enter || clique == Some(false) {
            match self.linha {
                L_ABAS => {}
                L_BOTOES if self.coluna == 0 => {
                    *c = Controles::default();
                    self.avisa("Tudo de volta ao padrão.".into());
                    out = Saida::Confirmou;
                }
                L_BOTOES => return Saida::Volta,
                _ => {
                    self.comeca();
                    out = Saida::Confirmou;
                }
            }
        }
        out
    }

    fn step_esperando(&mut self, inp: &UiInput, c: &mut Controles) -> Saida {
        if inp.back {
            self.esperando = false;
            return Saida::Mexeu;
        }
        if !self.armado {
            self.armado = inp.solto;
            return Saida::Fica;
        }
        let Some(a) = self.acao() else {
            self.esperando = false;
            return Saida::Fica;
        };
        let r = match self.aba {
            Aba::Teclado => match inp.tecla {
                Some(vk) => c.liga_tecla(a, self.coluna, vk),
                None => return Saida::Fica,
            },
            Aba::Controle => {
                // O botão mais baixo, se desceram dois juntos.
                let b = inp.botao & inp.botao.wrapping_neg();
                if b == 0 {
                    return Saida::Fica;
                }
                c.liga_botao(a, self.coluna, b)
            }
        };
        self.esperando = false;
        if let Troca::Trocou(o) = r {
            self.avisa(format!("{} ficou com o que era de {}.", o.nome(), a.nome()));
        }
        Saida::Confirmou
    }

    // --- Desenho -------------------------------------------------------------

    pub fn draw(&self, cv: &mut Canvas, c: &Controles) {
        let l = lugar(cv.w, cv.h);
        let pw = PW.min(cv.w - 8);
        cv.fill(l.x, l.y, pw, PH, PANEL, 0.94);
        cv.frame(l.x, l.y, pw, PH, EDGE);
        cv.frame(l.x + 2, l.y + 2, pw - 4, PH - 4, 0x5a4766);
        let title = "Controles";
        cv.text_shadow(l.x + (pw - text_w(title, 2)) / 2, l.y + 6, title, EDGE, 2);
        // As abas.
        for (k, (r, nome)) in l
            .abas
            .iter()
            .zip(["Teclado e mouse", "Controle"])
            .enumerate()
        {
            let on = (k == 0) == (self.aba == Aba::Teclado);
            let sel = self.linha == L_ABAS && on;
            let fundo = if sel {
                HOT
            } else if on {
                0x5a4766
            } else {
                PANEL
            };
            cv.fill(r.0, r.1, r.2, r.3, fundo, 1.0);
            cv.frame(r.0, r.1, r.2, r.3, if on { EDGE } else { 0x5a4766 });
            let ink = if sel {
                DARK
            } else if on {
                INK
            } else {
                DIM
            };
            cv.text(r.0 + (r.2 - text_w(nome, 1)) / 2, r.1 + 4, nome, ink, 1);
        }
        // As ações.
        let lx = l.x + 224;
        for (i, a) in ACOES.iter().enumerate() {
            let y = l.ry + i as i32 * RH;
            let linha = self.linha == i + 1;
            if linha {
                cv.fill(lx - 6, y, l.x + pw - 14 - (lx - 6), RH - 2, 0x3d3150, 1.0);
            }
            let ty = y + (RH - 2 - fonte::HEIGHT) / 2 + 1;
            cv.text(lx, ty, a.nome(), if linha { EDGE } else { INK }, 1);
            for (k, r) in casas(&l, self.aba, i).iter().enumerate() {
                let sel = linha && self.coluna == k;
                let v = match self.aba {
                    Aba::Teclado => c.teclas[i][k],
                    Aba::Controle => c.botoes[i][k],
                };
                let fixo = self.aba == Aba::Teclado && *a == Acao::Menu && k == 0;
                self.casa(cv, *r, v, sel, fixo);
            }
        }
        if self.aba == Aba::Teclado {
            let destaque = self
                .acao()
                .map(|a| c.teclas[a.i()][self.coluna.min(1)])
                .unwrap_or(0);
            let pisca = self.t / 15 % 2 == 0;
            desenha_teclado(cv, l.x + 8, l.ry + 8, 2, destaque, pisca);
        }
        if self.aba == Aba::Controle {
            // Só o botão da casa escolhida pisca (não os dois da ação).
            let destaque = self
                .acao()
                .map(|a| [c.botoes[a.i()][self.coluna.min(1)], 0])
                .unwrap_or([0, 0]);
            let pisca = self.t / 15 % 2 == 0;
            desenha_controle(cv, l.x + 8, l.ry + 8, 2, destaque, pisca);
            let notas = ["O analógico esquerdo anda", "e o direito mira."];
            for (k, n) in notas.iter().enumerate() {
                let tx = l.x + 8 + (CONTROLE_W * 2 - text_w(n, 1)) / 2;
                cv.text(tx, l.ry + 8 + CONTROLE_H * 2 + 6 + k as i32 * 13, n, DIM, 1);
            }
        }
        // Padrão e Voltar.
        for (k, (r, nome)) in l.botoes.iter().zip(["Padrão", "Voltar"]).enumerate() {
            let sel = self.linha == L_BOTOES && self.coluna == k;
            cv.fill(r.0, r.1, r.2, r.3, if sel { HOT } else { 0x3d3150 }, 1.0);
            let ink = if sel { DARK } else { INK };
            cv.text(r.0 + (r.2 - text_w(nome, 1)) / 2, r.1 + 4, nome, ink, 1);
        }
        // O tutorial (ou o aviso).
        let r = l.ajuda;
        cv.fill(r.0, r.1, r.2, r.3, DARK, 0.6);
        let (a, b): (String, String) = if self.esperando {
            let onde = match self.aba {
                Aba::Teclado => "Aperte a tecla (ou o botão do mouse) nova.",
                Aba::Controle => "Aperte o botão novo no controle.",
            };
            (onde.into(), "Esc cancela.".into())
        } else if let Some((s, _)) = &self.aviso {
            (s.clone(), String::new())
        } else if let Some(a) = self.acao() {
            let [x, y] = a.ajuda();
            (x.into(), y.into())
        } else if self.linha == L_ABAS {
            (
                "Teclado e mouse, ou controle: os dois valem juntos.".into(),
                "Esquerda e direita trocam de aba.".into(),
            )
        } else {
            (
                "Enter troca a tecla, Delete apaga.".into(),
                "Padrão volta tudo como era.".into(),
            )
        };
        let ink_a = if self.esperando { EDGE } else { INK };
        cv.text(r.0 + 8, r.1 + 6, &a, ink_a, 1);
        cv.text(r.0 + 8, r.1 + 22, &b, DIM, 1);
    }

    /// Uma casa: a tecla (ou o botão) desenhada como uma teclinha.
    fn casa(&self, cv: &mut Canvas, r: (i32, i32, i32, i32), v: u16, sel: bool, fixo: bool) {
        let esperando = sel && self.esperando;
        if sel {
            cv.fill(r.0 - 1, r.1 - 1, r.2 + 2, r.3 + 2, HOT, 1.0);
        }
        cv.fill(r.0, r.1, r.2, r.3, DARK, 1.0);
        if esperando {
            if self.t / 10 % 2 == 0 {
                let s = "...";
                cv.text(r.0 + (r.2 - text_w(s, 1)) / 2, r.1 + 1, s, EDGE, 1);
            }
            return;
        }
        if v == 0 {
            cv.text(r.0 + (r.2 - text_w("-", 1)) / 2, r.1 + 1, "-", 0x5a4766, 1);
            return;
        }
        let (nome, seta, cor) = match self.aba {
            Aba::Teclado => (controles::nome_tecla(v), controles::seta_da_tecla(v), None),
            Aba::Controle => (
                controles::nome_botao(v),
                controles::seta_do_botao(v),
                cor_do_botao(v),
            ),
        };
        // A teclinha: uma tampa clara com a borda de baixo mais escura.
        let simbolo = match self.aba {
            Aba::Controle if crate::pad::layout() == crate::pad::Layout::PlayStation => {
                simbolo_ps(v)
            }
            _ => None,
        };
        let (kw, kx) = match (seta.or(simbolo.map(|_| (0, 0))), cor) {
            (Some(_), _) => (19, r.0 + (r.2 - 19) / 2),
            _ => {
                let w = text_w(nome, 1) + 10;
                (w, r.0 + (r.2 - w) / 2)
            }
        };
        let (tampa, base, tinta) = match cor {
            Some(c) => (c, escurece(c), DARK),
            None if fixo => (0x5a4766, 0x3d3150, DIM),
            None => (0xe9dccb, 0xa89a8c, DARK),
        };
        cv.fill(kx, r.1 + 1, kw, r.3 - 2, base, 1.0);
        cv.fill(kx, r.1 + 1, kw, r.3 - 4, tampa, 1.0);
        match (seta, simbolo) {
            (Some(d), _) => desenha_seta(cv, kx + kw / 2, r.1 + 1 + (r.3 - 4) / 2, d, tinta),
            (None, Some((g, c))) => {
                desenha_simbolo(cv, kx + (kw - 6) / 2, r.1 + 1 + (r.3 - 4 - 6) / 2, 2, g, c)
            }
            (None, None) => {
                cv.text(kx + 5, r.1 + 1, nome, tinta, 1);
            }
        }
    }
}

fn escurece(c: u32) -> u32 {
    let ch = |s: u32| ((c >> s & 0xff) * 2 / 3) << s;
    ch(16) | ch(8) | ch(0)
}

/// Uma setinha de 7 pixels centrada em (x, y).
fn desenha_seta(cv: &mut Canvas, x: i32, y: i32, d: (i32, i32), cor: u32) {
    for k in 0..4 {
        // Fileira k (da ponta para trás) tem 2k+1 pixels.
        let (a, b) = (k, k);
        match d {
            (0, -1) => cv.fill(x - b, y - 2 + a, 2 * b + 1, 1, cor, 1.0),
            (0, 1) => cv.fill(x - b, y + 2 - a, 2 * b + 1, 1, cor, 1.0),
            (-1, 0) => cv.fill(x - 2 + a, y - b, 1, 2 * b + 1, cor, 1.0),
            _ => cv.fill(x + 2 - a, y - b, 1, 2 * b + 1, cor, 1.0),
        }
    }
}

/// A cor de cada botão na teclinha: as do Xbox (A verde, B vermelho...).
/// No de PlayStation os quatro são escuros, com o símbolo colorido.
fn cor_do_botao(b: u16) -> Option<u32> {
    use crate::pad::*;
    if layout() == Layout::PlayStation {
        return Some(if simbolo_ps(b).is_some() {
            0x544a72
        } else {
            0xb3a6b8
        });
    }
    Some(match b {
        BTN_A => 0x6cc46c,
        BTN_B => 0xe0605a,
        BTN_X => 0x5a8fe0,
        BTN_Y => 0xf2c84b,
        _ => 0xb3a6b8,
    })
}

/// O símbolo (3 x 3) e a cor de um botão do controle de PlayStation.
pub fn simbolo_ps(b: u16) -> Option<([&'static str; 3], u32)> {
    use crate::pad::*;
    Some(match b {
        BTN_A => (["#.#", ".#.", "#.#"], 0x82b4fa),
        BTN_B => ([".#.", "#.#", ".#."], 0xf66c6c),
        BTN_X => (["###", "#.#", "###"], 0xf096d2),
        BTN_Y => ([".#.", "#.#", "###"], 0x78d296),
        _ => return None,
    })
}

fn desenha_simbolo(cv: &mut Canvas, x: i32, y: i32, k: i32, g: [&str; 3], cor: u32) {
    for (j, linha) in g.iter().enumerate() {
        for (i, ch) in linha.bytes().enumerate() {
            if ch == b'#' {
                cv.fill(x + i as i32 * k, y + j as i32 * k, k, k, cor, 1.0);
            }
        }
    }
}

// --- O controle desenhado ------------------------------------------------------

/// O botão de cada letra de `controle_arte::PECAS`.
const BOTAO_DA_PECA: [u16; 16] = {
    use crate::controles::{BACK, L3, LT, R3, RT};
    use crate::pad::*;
    [
        BTN_A, BTN_B, BTN_X, BTN_Y, BTN_LB, BTN_RB, LT, RT, L3, R3, START, BACK, DPAD_UP,
        DPAD_DOWN, DPAD_LEFT, DPAD_RIGHT,
    ]
};

/// O contorno preto do desenho (não acende).
const CONTORNO: u32 = 0x100c14;

/// A cor de um pixel aceso: o laranja da interface, mais claro onde o
/// desenho era claro (o botão continua com volume).
fn aceso_cor(c: u32) -> u32 {
    let ch = |s: u32| (c >> s & 0xff) as f64;
    let lum = (ch(16) * 3.0 + ch(8) * 6.0 + ch(0)) / 2550.0;
    let t = (0.35 + lum * 1.4).min(1.0);
    let hot = |s: u32| (HOT >> s & 0xff) as f64;
    let claro = [255.0, 240.0, 200.0];
    let mut out = 0;
    for (i, s) in [16u32, 8, 0].into_iter().enumerate() {
        let lo = hot(s) * 0.55;
        let hi = hot(s) + (claro[i] - hot(s)) * 0.6;
        out |= ((lo + (hi - lo) * t).round().clamp(0.0, 255.0) as u32) << s;
    }
    out
}

/// Tamanho do desenho do controle, em pixels do desenho.
pub const CONTROLE_W: i32 = crate::controle_arte::W;
pub const CONTROLE_H: i32 = crate::controle_arte::H;

/// Desenha o controle ligado (Xbox ou PlayStation) em (x, y), ampliado `k`
/// vezes, com os botões `acesos` piscando.
pub fn desenha_controle(cv: &mut Canvas, x: i32, y: i32, k: i32, acesos: [u16; 2], pisca: bool) {
    desenha_controle_em(cv, x, y, k, crate::pad::layout(), acesos, pisca);
}

pub fn desenha_controle_em(
    cv: &mut Canvas,
    x: i32,
    y: i32,
    k: i32,
    layout: crate::pad::Layout,
    acesos: [u16; 2],
    pisca: bool,
) {
    use crate::controle_arte as arte;
    let a = match layout {
        crate::pad::Layout::Xbox => &arte::XBOX,
        crate::pad::Layout::PlayStation => &arte::PLAYSTATION,
    };
    let chars = arte::CHARS.as_bytes();
    let pecas = arte::PECAS.as_bytes();
    for (py, (linha, plinha)) in a.px.iter().zip(a.pecas.iter()).enumerate() {
        for (px, (c, p)) in linha.bytes().zip(plinha.bytes()).enumerate() {
            if c == b' ' {
                continue;
            }
            let Some(i) = chars.iter().position(|&q| q == c) else {
                continue;
            };
            let mut cor = a.cores[i];
            let peca = pecas.iter().position(|&q| q == p.to_ascii_lowercase());
            if let Some(n) = peca {
                let b = BOTAO_DA_PECA[n];
                if pisca && acesos.contains(&b) {
                    if p.is_ascii_uppercase() {
                        cor = DARK;
                    } else if cor != CONTORNO {
                        cor = aceso_cor(cor);
                    }
                }
            }
            cv.fill(x + px as i32 * k, y + py as i32 * k, k, k, cor, 1.0);
        }
    }
}

/// Desenha o teclado e o mouse em (x, y), ampliados `k` vezes, com a tecla
/// `acesa` piscando (as duas, se ela aparece duas vezes, como o Shift).
pub fn desenha_teclado(cv: &mut Canvas, x: i32, y: i32, k: i32, acesa: u16, pisca: bool) {
    use crate::controle_arte as arte;
    let a = &arte::TECLADO;
    let chars = arte::CHARS.as_bytes();
    let idx = |c: u8| chars.iter().position(|&q| q == c);
    for (py, (linha, tlinha)) in a.px.iter().zip(a.teclas.iter()).enumerate() {
        for (px, (c, t)) in linha.bytes().zip(tlinha.bytes()).enumerate() {
            let Some(i) = idx(c) else {
                continue;
            };
            let mut cor = a.cores[i];
            if pisca && acesa != 0 && t != b'.' {
                if let Some(j) = idx(t) {
                    if a.vks[j] == acesa {
                        cor = aceso_teclado(cor);
                    }
                }
            }
            cv.fill(x + px as i32 * k, y + py as i32 * k, k, k, cor, 1.0);
        }
    }
}

/// O laranja das teclas acesas (mais forte que no controle: as teclas são
/// claras).
fn aceso_teclado(c: u32) -> u32 {
    let ch = |s: u32| (c >> s & 0xff) as f64;
    let lum = (ch(16) * 3.0 + ch(8) * 6.0 + ch(0)) / 2550.0;
    let t = (0.15 + lum * 0.75).min(1.0);
    let hot = |s: u32| (HOT >> s & 0xff) as f64;
    let claro = [255.0, 240.0, 200.0];
    let mut out = 0;
    for (i, s) in [16u32, 8, 0].into_iter().enumerate() {
        let lo = hot(s) * 0.55;
        let hi = hot(s) + (claro[i] - hot(s)) * 0.6;
        out |= ((lo + (hi - lo) * t).round().clamp(0.0, 255.0) as u32) << s;
    }
    out
}
