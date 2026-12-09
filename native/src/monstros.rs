//! Os monstros do mundo, desenhados por nós (tools/monstros) no estilo do
//! gato: cores chapadas, sem contorno, de lado, com 37 quadros cada (parado,
//! anda, prepara, ataque, dano e morre). Quatro por região:
//!
//! - Floresta: gosma (pula), cogumelo (finge ser cogumelo, solta esporos
//!   que deixam o gato lento), javali (cava e investe; bate em árvore e fica
//!   tonto), gralha (voa em volta e dá rasante).
//! - Praia: caranguejo (de frente o casco segura o golpe), eremita (se
//!   esconde na concha e rola), água-viva (dá choque, até em quem bate
//!   nela), gaivota (rasante rápido).
//! - Pântano: sapo (língua que puxa), afogado (sai do chão e agarra),
//!   fogo-fátuo (some, aparece do lado e explode), sanguessuga (gruda).
//! - Deserto: escorpião (aviso longo, veneno), cobra (anda enterrada),
//!   besouro (investe com a bola), múmia (levanta de novo uma vez).
//! - Caverna: morcego (dorme no teto), esqueleto (monta de volta se não
//!   bater nos ossos), aranha (teia que prende), golem (dorme, brilha no
//!   escuro e dá um soco pesado).
//!
//! - Seixo (um de cada cor em todo lugar com água): fica afundado com só a
//!   pedra das costas e os olhinhos de fora, surge, enche as bochechas e
//!   cospe uma pedrinha no gato que está em terra. A espada não alcança:
//!   flecha, faísca, ou rebater a pedra de volta com a espada ou o escudo.
//!
//! Nascem nos pontos `m_<tipo>` do mapa; mapa de região sem pontos (praia,
//! pântano, deserto, caverna) ganha os da região espalhados.

use crate::bestiario::{ARTES, PAL, PX, QUADROS_POR_MONSTRO};
use crate::casa::Room;
use crate::rng::{chance, rnd, rnd_range};
use std::f64::consts::PI;

/// 1 px da arte = 2 px do mapa (como o gato).
pub const ESCALA: i32 = 2;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Gosma,
    Cogumelo,
    Javali,
    Gralha,
    Caranguejo,
    Eremita,
    AguaViva,
    Gaivota,
    Sapo,
    Afogado,
    Fatuo,
    Sanguessuga,
    Escorpiao,
    Cobra,
    Besouro,
    Mumia,
    Morcego,
    Esqueleto,
    Aranha,
    Golem,
    SeixoRiacho,
    SeixoPraia,
    SeixoLodo,
    SeixoOasis,
    SeixoGruta,
    SeixoRivera,
    SeixoLago,
    Rato,
    Ratazana,
    Barata,
    GosmaEsgoto,
}

/// Os Seixos, um por região (mesmo jeito, outra cor).
pub const SEIXOS: [Kind; 7] = [
    Kind::SeixoRiacho,
    Kind::SeixoPraia,
    Kind::SeixoLodo,
    Kind::SeixoOasis,
    Kind::SeixoGruta,
    Kind::SeixoRivera,
    Kind::SeixoLago,
];

/// Todos, na ordem da arte (ARTES).
pub const TODOS: [Kind; 31] = [
    Kind::Gosma,
    Kind::Cogumelo,
    Kind::Javali,
    Kind::Gralha,
    Kind::Caranguejo,
    Kind::Eremita,
    Kind::AguaViva,
    Kind::Gaivota,
    Kind::Sapo,
    Kind::Afogado,
    Kind::Fatuo,
    Kind::Sanguessuga,
    Kind::Escorpiao,
    Kind::Cobra,
    Kind::Besouro,
    Kind::Mumia,
    Kind::Morcego,
    Kind::Esqueleto,
    Kind::Aranha,
    Kind::Golem,
    Kind::SeixoRiacho,
    Kind::SeixoPraia,
    Kind::SeixoLodo,
    Kind::SeixoOasis,
    Kind::SeixoGruta,
    Kind::SeixoRivera,
    Kind::SeixoLago,
    Kind::Rato,
    Kind::Ratazana,
    Kind::Barata,
    Kind::GosmaEsgoto,
];

/// Os do esgoto de Rivera.
pub const DO_ESGOTO: [Kind; 4] = [Kind::Rato, Kind::Ratazana, Kind::Barata, Kind::GosmaEsgoto];

/// O que o golpe faz no gato além de tirar vida.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Efeito {
    Nada,
    /// Esporos: anda devagar um tempo.
    Lento,
    /// Picada: perde meia seta mais algumas vezes.
    Veneno,
    /// Teia, agarrão: não sai do lugar um instante.
    Preso,
    /// Língua: puxado para perto do monstro.
    Puxa,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Golpe {
    /// Investe na direção do gato.
    Bote,
    /// Explode em volta (raio em pixels do mapa).
    Area(f64),
    /// Estica para a frente (comprimento em pixels do mapa).
    Raio(f64),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Mov {
    Anda,
    Pula,
    Voa,
    Flutua,
    /// Mora na água (ou na areia): afunda, surge e cospe.
    Mergulha,
}

/// Como cada um se comporta.
struct Stats {
    /// Vida em golpes de espada.
    hp: i32,
    /// Quanto tira do gato, em meias setas.
    damage: u8,
    speed: f64,
    /// Distância em que prepara o golpe, quanto treme antes, e o bote
    /// (velocidade e duração; nos golpes parados, só a duração).
    reach: f64,
    windup: f64,
    dash: f64,
    dash_time: f64,
    aggro: f64,
    /// Pesado: quase não é empurrado pelos golpes.
    heavy: bool,
    golpe: Golpe,
    mov: Mov,
    efeito: Efeito,
    /// Dorme (ou finge) até o gato chegar perto.
    dorme: bool,
    /// Se bater de frente em algo no bote fica tonto.
    tonteia: bool,
}

const DEF: Stats = Stats {
    hp: 2,
    damage: 1,
    speed: 40.0,
    reach: 30.0,
    windup: 0.4,
    dash: 150.0,
    dash_time: 0.22,
    aggro: 130.0,
    heavy: false,
    golpe: Golpe::Bote,
    mov: Mov::Anda,
    efeito: Efeito::Nada,
    dorme: false,
    tonteia: false,
};

impl Kind {
    /// O ponto `m_<tipo>` do mapa.
    pub fn from_point(name: &str) -> Option<Kind> {
        let n = name.strip_prefix("m_")?;
        TODOS.iter().copied().find(|k| k.nome() == n)
    }

    /// Os pontos da floresta de antes (monstros do pacote) viram os nossos.
    pub fn da_floresta_antiga(name: &str) -> Option<Kind> {
        Some(match name.strip_prefix("m_")? {
            "goblin" | "encapuzado" => Kind::Gralha,
            "esqueleto" | "zumbi" => Kind::Cogumelo,
            "ogro" => Kind::Javali,
            _ => return None,
        })
    }

    /// Nome no mapa (m_<nome>).
    pub fn nome(self) -> &'static str {
        match self {
            Kind::Gosma => "gosma",
            Kind::Cogumelo => "cogumelo",
            Kind::Javali => "javali",
            Kind::Gralha => "gralha",
            Kind::Caranguejo => "caranguejo",
            Kind::Eremita => "eremita",
            Kind::AguaViva => "aguaviva",
            Kind::Gaivota => "gaivota",
            Kind::Sapo => "sapo",
            Kind::Afogado => "afogado",
            Kind::Fatuo => "fatuo",
            Kind::Sanguessuga => "sanguessuga",
            Kind::Escorpiao => "escorpiao",
            Kind::Cobra => "cobra",
            Kind::Besouro => "besouro",
            Kind::Mumia => "mumia",
            Kind::Morcego => "morcego",
            Kind::Esqueleto => "esqueleto",
            Kind::Aranha => "aranha",
            Kind::Golem => "golem",
            Kind::SeixoRiacho => "seixo_riacho",
            Kind::SeixoPraia => "seixo_praia",
            Kind::SeixoLodo => "seixo_lodo",
            Kind::SeixoOasis => "seixo_oasis",
            Kind::SeixoGruta => "seixo_gruta",
            Kind::SeixoRivera => "seixo_rivera",
            Kind::SeixoLago => "seixo_lago",
            Kind::Rato => "rato",
            Kind::Ratazana => "ratazana",
            Kind::Barata => "barata",
            Kind::GosmaEsgoto => "gosma_esgoto",
        }
    }

    pub fn is_seixo(self) -> bool {
        SEIXOS.contains(&self)
    }

    /// O Seixo da cor do mapa (pelo começo do nome); fora das regiões, o
    /// do lago (jardim, quintal).
    pub fn seixo_do_mapa(mapa: &str) -> Kind {
        let pares = [
            ("floresta", Kind::SeixoRiacho),
            ("praia", Kind::SeixoPraia),
            ("pantano", Kind::SeixoLodo),
            ("deserto", Kind::SeixoOasis),
            ("caverna", Kind::SeixoGruta),
            ("rivera", Kind::SeixoRivera),
        ];
        pares
            .iter()
            .find(|(p, _)| mapa.starts_with(p))
            .map_or(Kind::SeixoLago, |&(_, k)| k)
    }

    /// Cores da pedrinha que ele cospe (a mesma pedra das costas): clara e
    /// sombra.
    pub fn cor_pedra(self) -> (u32, u32) {
        match self {
            Kind::SeixoRiacho => (0x8a96a6, 0x6a7486),
            Kind::SeixoPraia => (0xd8c6a0, 0xb49c76),
            Kind::SeixoLodo => (0x5e6a48, 0x454f36),
            Kind::SeixoOasis => (0xc47a4a, 0x9a5a36),
            Kind::SeixoGruta => (0x64647a, 0x363646),
            Kind::SeixoRivera => (0xb0aabc, 0x8a8498),
            _ => (0xe4e2da, 0xbcbab0),
        }
    }

    fn idx(self) -> usize {
        TODOS.iter().position(|&k| k == self).unwrap()
    }

    /// Os monstros de cada região (pelo começo do nome do mapa).
    pub fn da_regiao(mapa: &str) -> Option<[Kind; 4]> {
        if mapa == "esgoto" {
            return Some(DO_ESGOTO);
        }
        let i = ["floresta", "praia", "pantano", "deserto", "caverna"]
            .iter()
            .position(|r| mapa.starts_with(r))?;
        Some([TODOS[i * 4], TODOS[i * 4 + 1], TODOS[i * 4 + 2], TODOS[i * 4 + 3]])
    }

    pub fn regiao(self) -> &'static str {
        ARTES[self.idx()].regiao
    }

    /// Monstro forte (4 golpes ou mais): solta um coração inteiro de luz.
    pub fn forte(self) -> bool {
        self.stats().hp >= 4
    }

    fn stats(self) -> Stats {
        match self {
            Kind::Gosma => Stats {
                speed: 80.0,
                reach: 0.0,
                aggro: 110.0,
                mov: Mov::Pula,
                ..DEF
            },
            Kind::Cogumelo => Stats {
                speed: 22.0,
                reach: 26.0,
                windup: 0.6,
                dash_time: 0.5,
                aggro: 90.0,
                golpe: Golpe::Area(30.0),
                efeito: Efeito::Lento,
                dorme: true,
                ..DEF
            },
            Kind::Javali => Stats {
                hp: 4,
                damage: 2,
                speed: 34.0,
                reach: 100.0,
                windup: 0.75,
                dash: 220.0,
                dash_time: 0.55,
                tonteia: true,
                ..DEF
            },
            Kind::Gralha => Stats {
                hp: 1,
                speed: 70.0,
                reach: 40.0,
                windup: 0.35,
                dash: 200.0,
                dash_time: 0.35,
                aggro: 150.0,
                mov: Mov::Voa,
                ..DEF
            },
            Kind::Caranguejo => Stats {
                hp: 3,
                reach: 30.0,
                dash: 140.0,
                dash_time: 0.2,
                aggro: 120.0,
                ..DEF
            },
            Kind::Eremita => Stats {
                hp: 3,
                speed: 30.0,
                reach: 60.0,
                windup: 0.5,
                dash: 180.0,
                dash_time: 0.45,
                aggro: 120.0,
                ..DEF
            },
            Kind::AguaViva => Stats {
                damage: 2,
                speed: 12.0,
                reach: 24.0,
                windup: 0.55,
                dash_time: 0.45,
                aggro: 80.0,
                golpe: Golpe::Area(24.0),
                mov: Mov::Flutua,
                ..DEF
            },
            Kind::Gaivota => Stats {
                hp: 1,
                speed: 90.0,
                reach: 46.0,
                windup: 0.3,
                dash: 230.0,
                dash_time: 0.3,
                aggro: 170.0,
                mov: Mov::Voa,
                ..DEF
            },
            Kind::Sapo => Stats {
                speed: 70.0,
                reach: 40.0,
                windup: 0.45,
                dash_time: 0.4,
                aggro: 140.0,
                golpe: Golpe::Raio(40.0),
                mov: Mov::Pula,
                efeito: Efeito::Puxa,
                ..DEF
            },
            Kind::Afogado => Stats {
                hp: 4,
                damage: 2,
                speed: 20.0,
                reach: 26.0,
                windup: 0.6,
                dash: 110.0,
                dash_time: 0.3,
                aggro: 70.0,
                heavy: true,
                efeito: Efeito::Preso,
                dorme: true,
                ..DEF
            },
            Kind::Fatuo => Stats {
                hp: 1,
                damage: 2,
                speed: 40.0,
                reach: 26.0,
                windup: 0.5,
                dash_time: 0.4,
                aggro: 160.0,
                golpe: Golpe::Area(28.0),
                mov: Mov::Flutua,
                ..DEF
            },
            Kind::Sanguessuga => Stats {
                speed: 26.0,
                reach: 30.0,
                dash: 120.0,
                dash_time: 0.25,
                aggro: 110.0,
                ..DEF
            },
            Kind::Escorpiao => Stats {
                hp: 3,
                damage: 2,
                speed: 38.0,
                reach: 40.0,
                windup: 0.9,
                dash: 200.0,
                dash_time: 0.25,
                efeito: Efeito::Veneno,
                ..DEF
            },
            Kind::Cobra => Stats {
                damage: 2,
                speed: 60.0,
                reach: 70.0,
                windup: 0.25,
                dash: 260.0,
                dash_time: 0.3,
                aggro: 150.0,
                ..DEF
            },
            Kind::Besouro => Stats {
                hp: 4,
                damage: 2,
                speed: 30.0,
                reach: 110.0,
                windup: 0.6,
                dash: 200.0,
                dash_time: 0.7,
                aggro: 120.0,
                tonteia: true,
                ..DEF
            },
            Kind::Mumia => Stats {
                hp: 5,
                damage: 2,
                speed: 18.0,
                reach: 28.0,
                windup: 0.6,
                dash: 110.0,
                dash_time: 0.3,
                aggro: 120.0,
                heavy: true,
                ..DEF
            },
            Kind::Morcego => Stats {
                hp: 1,
                speed: 80.0,
                reach: 40.0,
                windup: 0.25,
                dash: 210.0,
                dash_time: 0.3,
                aggro: 70.0,
                mov: Mov::Voa,
                dorme: true,
                ..DEF
            },
            Kind::Esqueleto => Stats {
                hp: 3,
                damage: 2,
                reach: 34.0,
                windup: 0.45,
                ..DEF
            },
            Kind::Aranha => Stats {
                speed: 44.0,
                reach: 44.0,
                windup: 0.5,
                dash_time: 0.45,
                golpe: Golpe::Raio(44.0),
                efeito: Efeito::Preso,
                ..DEF
            },
            Kind::SeixoRiacho
            | Kind::SeixoPraia
            | Kind::SeixoLodo
            | Kind::SeixoOasis
            | Kind::SeixoGruta
            | Kind::SeixoRivera
            | Kind::SeixoLago => Stats {
                hp: 2,
                damage: 1,
                speed: 30.0,
                reach: SEIXO_ALCANCE,
                windup: 0.6,
                dash_time: 0.36,
                aggro: SEIXO_ALCANCE + 20.0,
                mov: Mov::Mergulha,
                ..DEF
            },
            // O esgoto: ratos rápidos (em bando), a ratazana que aguenta e
            // morde forte, a barata que corre e dá bote curto, e a gosma de
            // lodo que deixa o gato lento.
            Kind::Rato => Stats {
                hp: 1,
                speed: 72.0,
                reach: 34.0,
                windup: 0.3,
                dash: 190.0,
                dash_time: 0.22,
                aggro: 150.0,
                ..DEF
            },
            Kind::Ratazana => Stats {
                hp: 4,
                damage: 2,
                speed: 40.0,
                reach: 40.0,
                windup: 0.55,
                dash: 200.0,
                dash_time: 0.3,
                aggro: 130.0,
                heavy: true,
                ..DEF
            },
            Kind::Barata => Stats {
                hp: 1,
                speed: 100.0,
                reach: 56.0,
                windup: 0.2,
                dash: 280.0,
                dash_time: 0.22,
                aggro: 120.0,
                ..DEF
            },
            Kind::GosmaEsgoto => Stats {
                hp: 3,
                speed: 70.0,
                reach: 0.0,
                aggro: 110.0,
                mov: Mov::Pula,
                efeito: Efeito::Lento,
                ..DEF
            },
            Kind::Golem => Stats {
                hp: 8,
                damage: 4,
                speed: 26.0,
                reach: 100.0,
                windup: 0.8,
                dash: 200.0,
                dash_time: 0.55,
                aggro: 90.0,
                heavy: true,
                dorme: true,
                tonteia: true,
                ..DEF
            },
        }
    }

    /// Quantas vezes levanta depois de cair (múmia uma; esqueleto sempre,
    /// se ninguém bater nos ossos).
    fn levanta(self) -> u8 {
        match self {
            Kind::Mumia => 1,
            Kind::Esqueleto => u8::MAX,
            _ => 0,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum State {
    /// À toa perto de casa (ou dormindo, ou fingindo ser cogumelo).
    Idle,
    /// No meio do pulo (gosma, sapo).
    Hop,
    /// Indo atrás do gato (ou rodeando, ou ficando de longe).
    Chase,
    /// Tremendo antes do golpe (o aviso para o jogador).
    Windup,
    /// O golpe: bote, explosão ou língua/teia esticada.
    Dash,
    /// Depois do golpe (tonto, se bateu em algo).
    Recover,
    /// Sumido (o fogo-fátuo vai aparecer do lado do gato).
    Vanish,
    /// Empurrado por um golpe.
    Knock,
    /// Sumindo.
    Dying,
    /// Escondido: eremita na concha, afogado debaixo da lama.
    Escondido,
    /// Cobra andando debaixo da areia (só o rastro aparece).
    Enterrado,
    /// Saindo do chão (afogado) ou levantando (esqueleto, múmia).
    Surgindo,
    /// Caído: esqueleto em ossos, múmia no chão; bater de novo acaba.
    Caido,
    /// Sanguessuga grudada no gato.
    Grudado,
}

#[derive(Clone, Debug)]
pub struct Mob {
    pub kind: Kind,
    /// Posição no chão (pés) e altura (pulo, voo).
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub vx: f64,
    pub vy: f64,
    /// Vida em pontos (um golpe da espada tira 3).
    pub hp: f64,
    /// Preso (armadilha, choque): parado, sem atacar (segundos).
    pub stun: f64,
    pub home: (f64, f64),
    pub state: State,
    /// Tempo que falta no estado e quanto ele dura.
    pub t: f64,
    pub dur: f64,
    /// Piscando branco depois de apanhar, e sem apanhar de novo.
    pub flash: f64,
    pub inv: f64,
    /// Para onde olha (tamanho 1), e o lado do desenho (1 direita, -1
    /// esquerda).
    pub look: (f64, f64),
    pub face: f64,
    pub clock: f64,
    /// Relógio da animação de andar (anda mais rápido, passo mais rápido).
    passo: f64,
    wander: Option<(f64, f64)>,
    side: f64,
    /// Acordou (quem dorme ou finge).
    pub awake: bool,
    /// O bote acertou (para não acertar duas vezes no mesmo).
    pub struck: bool,
    /// Bateu de frente em algo no bote (fica tonto).
    bumped: bool,
    /// O último golpe de espada que pegou nele (um por golpe).
    pub last_swing: u32,
    /// Quantas vezes ainda levanta.
    levanta: u8,
    /// O casco segurou um golpe agora há pouco (faísca).
    pub clink: f64,
    /// Seixo: a pedrinha que acabou de cuspir (de onde sai, altura e
    /// direção); a casa pega e faz voar.
    pub cuspe: Option<(f64, f64, f64, (f64, f64))>,
    /// Seixo que mora na areia (o do oásis sem água) em vez da água.
    pub na_terra: bool,
    /// Já soltou a centelha de luz ao morrer.
    pub deu_luz: bool,
}

/// Seixo: até onde enxerga e cospe, a velocidade da pedrinha (pixels do
/// mapa) e quanto fica de fora depois de cuspir (a hora de acertar).
pub const SEIXO_ALCANCE: f64 = 150.0;
pub const PEDRA_VEL: f64 = 125.0;
const SEIXO_DE_FORA: f64 = 1.3;

/// Longe de casa assim, desiste e volta.
const LEASH: f64 = 300.0;
/// A vida da tabela é em golpes de espada; cada golpe vale 3 pontos.
pub const HP_POR_GOLPE: f64 = 3.0;
const HOP_TIME: f64 = 0.42;
const DYING_TIME: f64 = 0.6;
/// Quanto dura o efeito de cada golpe no gato.
pub const LENTO_TEMPO: f64 = 2.5;
pub const PRESO_TEMPO: f64 = 0.9;
pub const VENENO_GOLES: u8 = 3;

// Início de cada animação nos quadros do monstro.
const PARADO: (usize, usize) = (0, 6);
const ANDA: (usize, usize) = (6, 8);
const PREPARA: (usize, usize) = (14, 6);
const ATAQUE: (usize, usize) = (20, 6);
const DANO: (usize, usize) = (26, 3);
const MORRE: (usize, usize) = (29, 8);

impl Mob {
    pub fn new(kind: Kind, x: f64, y: f64) -> Mob {
        let st = kind.stats();
        let mut m = Mob {
            kind,
            x,
            y,
            z: 0.0,
            vx: 0.0,
            vy: 0.0,
            hp: st.hp as f64 * HP_POR_GOLPE,
            stun: 0.0,
            home: (x, y),
            state: State::Idle,
            t: rnd_range(0.2, 1.5),
            dur: 1.0,
            flash: 0.0,
            inv: 0.0,
            look: (1.0, 0.0),
            face: if chance(0.5) { 1.0 } else { -1.0 },
            clock: rnd() * 10.0,
            passo: rnd(),
            wander: None,
            side: if chance(0.5) { 1.0 } else { -1.0 },
            awake: !st.dorme,
            struck: false,
            bumped: false,
            last_swing: 0,
            levanta: kind.levanta(),
            clink: 0.0,
            cuspe: None,
            na_terra: false,
            deu_luz: false,
        };
        if kind.is_seixo() {
            // Começa afundado, esperando.
            m.state = State::Escondido;
            m.awake = true;
        }
        if kind == Kind::Afogado {
            // Debaixo da lama até o gato chegar perto.
            m.state = State::Escondido;
        }
        m.look = (m.face, 0.0);
        m
    }

    fn st(&self) -> Stats {
        self.kind.stats()
    }

    /// Quanto tira do gato (meias setas).
    pub fn damage(&self) -> u8 {
        self.st().damage
    }

    /// Pesado: quase não é empurrado.
    pub fn heavy(&self) -> bool {
        self.st().heavy
    }

    /// O efeito do golpe no gato.
    pub fn efeito(&self) -> Efeito {
        self.st().efeito
    }

    /// Bater nele machuca quem bate (a água-viva dá choque): meias setas.
    pub fn espinhos(&self) -> u8 {
        if self.kind == Kind::AguaViva {
            1
        } else {
            0
        }
    }

    /// Luz no escuro (raio), para quem brilha.
    pub fn luz(&self) -> Option<f64> {
        if !self.alive() {
            return None;
        }
        match self.kind {
            Kind::Golem => Some(if self.awake { 46.0 } else { 34.0 }),
            Kind::Fatuo if self.state != State::Vanish => Some(36.0),
            Kind::AguaViva => Some(22.0),
            _ => None,
        }
    }

    pub fn alive(&self) -> bool {
        self.state != State::Dying
    }

    pub fn gone(&self) -> bool {
        self.state == State::Dying && self.t <= 0.0
    }

    fn set(&mut self, s: State, t: f64) {
        self.state = s;
        self.t = t;
        self.dur = t.max(1e-6);
    }

    /// Parte do estado que já passou (0 a 1).
    pub fn phase(&self) -> f64 {
        (1.0 - self.t / self.dur).clamp(0.0, 1.0)
    }

    fn face_to(&mut self, dx: f64, dy: f64) {
        let d = dx.hypot(dy);
        if d > 0.5 {
            self.look = (dx / d, dy / d);
            if dx.abs() > 0.5 {
                self.face = dx.signum();
            }
        }
    }

    /// Anda sem entrar em parede, árvore ou móvel; escorrega na quina.
    /// Devolve se bateu.
    fn travel(&mut self, room: &Room, dx: f64, dy: f64) -> bool {
        let mut hit = false;
        let nx = self.x + dx;
        if room.open_at(nx.round() as i32, self.y.round() as i32) {
            self.x = nx;
        } else {
            hit = dx.abs() > 0.01;
        }
        let ny = self.y + dy;
        if room.open_at(self.x.round() as i32, ny.round() as i32) {
            self.y = ny;
        } else {
            hit |= dy.abs() > 0.01;
        }
        hit
    }

    /// Anda na direção de (tx, ty) com a velocidade dada.
    fn walk_to(&mut self, room: &Room, tx: f64, ty: f64, speed: f64, dt: f64) -> bool {
        let (dx, dy) = (tx - self.x, ty - self.y);
        let d = dx.hypot(dy);
        if d < 1.0 {
            self.vx = 0.0;
            self.vy = 0.0;
            return false;
        }
        let s = speed.min(d / dt.max(1e-6));
        self.vx = dx / d * s;
        self.vy = dy / d * s;
        self.face_to(dx, dy);
        let (mx, my) = (self.vx * dt, self.vy * dt);
        self.travel(room, mx, my)
    }

    /// Está andando (para a animação de andar)?
    pub fn moving(&self) -> bool {
        self.vx.hypot(self.vy) > 4.0
    }

    /// Solta do gato (sanguessuga), quando ele rola ou some.
    pub fn solta(&mut self) {
        if self.state == State::Grudado {
            self.vx = -self.face * 120.0;
            self.vy = 0.0;
            self.set(State::Knock, 0.3);
        }
    }

    /// Um passo. `cat`: onde está o gato (no chão), se ele está sendo
    /// jogado (senão os monstros ficam à toa).
    pub fn step(&mut self, room: &Room, cat: Option<(f64, f64)>, dt: f64) {
        self.clock += dt;
        self.t -= dt;
        self.flash = (self.flash - dt).max(0.0);
        self.inv = (self.inv - dt).max(0.0);
        self.clink = (self.clink - dt).max(0.0);
        let sp = self.vx.hypot(self.vy);
        self.passo += dt * (1.2 + sp / 30.0);
        if self.stun > 0.0 && self.alive() {
            // Preso: fica parado no lugar até soltar.
            self.stun = (self.stun - dt).max(0.0);
            self.vx = 0.0;
            self.vy = 0.0;
            if self.st().mov == Mov::Pula {
                self.z = 0.0;
            }
            if self.stun <= 0.0 {
                self.set(State::Chase, 0.3);
            }
            return;
        }
        let st = self.st();
        // Percebe o gato perto; depois de perceber, só desiste se ele for
        // longe de casa demais.
        let target = cat.filter(|&(cx, cy)| {
            let d = (cx - self.x).hypot(cy - self.y);
            let from_home = (cx - self.home.0).hypot(cy - self.home.1);
            if matches!(self.state, State::Idle | State::Escondido) {
                d < st.aggro
            } else {
                from_home < LEASH || d < st.aggro
            }
        });
        if st.mov == Mov::Mergulha && !matches!(self.state, State::Dying | State::Knock) {
            self.step_seixo(room, target, &st, dt);
            return;
        }
        match self.state {
            State::Dying => {
                self.z = (self.z - 40.0 * dt).max(0.0);
            }
            State::Knock => {
                let k = (-10.0 * dt).exp();
                self.vx *= k;
                self.vy *= k;
                let (dx, dy) = (self.vx * dt, self.vy * dt);
                self.travel(room, dx, dy);
                if st.mov == Mov::Pula {
                    self.z = (self.z - 60.0 * dt).max(0.0);
                }
                if self.t <= 0.0 {
                    self.vx = 0.0;
                    self.vy = 0.0;
                    if st.mov == Mov::Mergulha {
                        // Apanhou: afunda.
                        self.set(State::Surgindo, 0.3);
                    } else if self.kind == Kind::Eremita && self.hp > 0.0 {
                        // Apanhou: se esconde na concha.
                        self.set(State::Escondido, 1.4);
                    } else {
                        self.set(State::Chase, rnd_range(0.3, 0.8));
                    }
                }
            }
            State::Caido => {
                self.vx = 0.0;
                self.vy = 0.0;
                if self.t <= 0.0 {
                    // Ninguém bateu nos ossos: levanta de novo.
                    self.levanta = self.levanta.saturating_sub(1);
                    self.hp = (st.hp as f64 * HP_POR_GOLPE / 2.0).ceil();
                    self.set(State::Surgindo, 0.8);
                }
            }
            State::Surgindo => {
                self.vx = 0.0;
                self.vy = 0.0;
                if self.t <= 0.0 {
                    self.awake = true;
                    self.set(State::Chase, 0.4);
                }
            }
            State::Escondido => {
                self.vx = 0.0;
                self.vy = 0.0;
                if self.kind == Kind::Afogado {
                    if let Some((cx, cy)) = target {
                        if (cx - self.x).hypot(cy - self.y) < 70.0 {
                            self.face_to(cx - self.x, cy - self.y);
                            self.set(State::Surgindo, 0.9);
                        }
                    }
                } else if self.t <= 0.0 {
                    // Eremita sai da concha rolando para cima do gato.
                    if let Some((cx, cy)) = target {
                        self.face_to(cx - self.x, cy - self.y);
                        self.set(State::Windup, 0.25);
                    } else {
                        self.set(State::Idle, 0.6);
                    }
                }
            }
            State::Grudado => {
                // Grudada: vai junto com o gato, tirando vida (o gato
                // apanha de novo a cada piscada).
                self.vx = 0.0;
                self.vy = 0.0;
                match target {
                    Some((cx, cy)) if self.t > 0.0 => {
                        self.x = cx - self.face * 5.0;
                        self.y = cy + 1.0;
                    }
                    _ => self.solta(),
                }
            }
            _ => match st.mov {
                Mov::Pula => self.step_hopper(room, target, &st, dt),
                Mov::Voa => self.step_flyer(room, target, &st, dt),
                _ => self.step_walker(room, target, &st, dt),
            },
        }
    }

    /// Onde o Seixo pode ficar: água (ou areia, o do oásis seco).
    fn meio_ok(&self, room: &Room, x: f64, y: f64) -> bool {
        if self.na_terra {
            room.open_at(x.round() as i32, y.round() as i32)
        } else {
            room.water_at(x, y)
        }
    }

    /// Seixo: afundado (só a pedra e os olhos), surge quando o gato está em
    /// terra e longe o bastante, enche as bochechas, cospe, fica um
    /// instante de fora (a hora de acertar) e afunda de novo. Gato nadando
    /// perto: fica no fundo e escapa devagar. Sem gato, muda de lugar.
    fn step_seixo(&mut self, room: &Room, cat: Option<(f64, f64)>, st: &Stats, dt: f64) {
        let em_terra = |c: &(f64, f64)| !room.water_at(c.0, c.1);
        match self.state {
            State::Windup => {
                self.vx = 0.0;
                self.vy = 0.0;
                if let Some((cx, cy)) = cat {
                    if self.phase() < 0.6 {
                        self.face_to(cx - self.x, cy - self.y);
                    }
                }
                if self.t <= 0.0 {
                    self.struck = false;
                    self.set(State::Dash, st.dash_time);
                }
            }
            State::Dash => {
                // A pedrinha sai no começo do cuspe, uma vez.
                if !self.struck && self.phase() >= 0.2 {
                    self.struck = true;
                    let (lx, ly) = self.look;
                    let bx = self.x + lx * 9.0;
                    self.cuspe = Some((bx, self.y + ly * 4.0, 9.0, (lx, ly)));
                }
                if self.t <= 0.0 {
                    self.set(State::Recover, SEIXO_DE_FORA);
                }
            }
            State::Recover => {
                if self.t <= 0.0 {
                    self.set(State::Surgindo, 0.3);
                }
            }
            State::Surgindo => {
                // Afundando de volta.
                if self.t <= 0.0 {
                    self.set(State::Escondido, rnd_range(1.0, 2.0));
                }
            }
            State::Enterrado => {
                // Deslizando debaixo d'água até outro canto.
                let Some((tx, ty)) = self.wander else {
                    self.set(State::Escondido, rnd_range(0.6, 1.2));
                    return;
                };
                let (dx, dy) = (tx - self.x, ty - self.y);
                let d = dx.hypot(dy);
                let step = st.speed * dt;
                let (nx, ny) = (self.x + dx / d.max(1e-6) * step, self.y + dy / d.max(1e-6) * step);
                self.face_to(dx, dy);
                if d < 2.0 || self.t <= 0.0 || !self.meio_ok(room, nx, ny) {
                    self.wander = None;
                    self.vx = 0.0;
                    self.vy = 0.0;
                    self.set(State::Escondido, rnd_range(0.8, 1.6));
                } else {
                    self.vx = dx / d * st.speed;
                    self.vy = dy / d * st.speed;
                    self.x = nx;
                    self.y = ny;
                }
            }
            _ => {
                // Escondido (ou qualquer outro: volta a ficar escondido).
                if self.state != State::Escondido {
                    self.set(State::Escondido, rnd_range(0.4, 1.0));
                }
                self.vx = 0.0;
                self.vy = 0.0;
                if self.t > 0.0 {
                    return;
                }
                match cat {
                    Some(c) => {
                        let (dx, dy) = (c.0 - self.x, c.1 - self.y);
                        let d = dx.hypot(dy);
                        if em_terra(&c) && d < st.reach && d > 14.0 {
                            self.face_to(dx, dy);
                            self.set(State::Windup, st.windup);
                        } else if !em_terra(&c) && d < 60.0 {
                            // Gato nadando por perto: foge pro outro lado.
                            self.foge_para(room, self.x - dx / d.max(1.0) * 40.0, self.y - dy / d.max(1.0) * 40.0);
                        } else {
                            self.t = 0.3;
                        }
                    }
                    None if chance(0.35) => {
                        let (hx, hy) = self.home;
                        let a = rnd() * PI * 2.0;
                        let r = rnd_range(8.0, 36.0);
                        self.foge_para(room, hx + a.cos() * r, hy + a.sin() * r * 0.7);
                    }
                    None => self.t = rnd_range(1.0, 2.5),
                }
            }
        }
    }

    /// Começa a deslizar para (x, y), se for água (ou areia) e perto de casa.
    fn foge_para(&mut self, room: &Room, x: f64, y: f64) {
        let (hx, hy) = self.home;
        if self.meio_ok(room, x, y) && (x - hx).hypot(y - hy) < 60.0 {
            self.wander = Some((x, y));
            self.set(State::Enterrado, 2.0);
        } else {
            self.t = rnd_range(0.5, 1.2);
        }
    }

    /// Seixo afundado segurando uma flecha com a pedra das costas: faz
    /// faísca e a flecha cai. Devolve se segurou.
    pub fn segura_tiro(&mut self) -> bool {
        if self.alive()
            && self.kind.is_seixo()
            && matches!(self.state, State::Escondido | State::Enterrado | State::Surgindo)
        {
            self.clink = 0.2;
            return true;
        }
        false
    }

    /// A pedrinha voltou rebatida e acertou o Seixo: pega mesmo afundado.
    pub fn pedrada(&mut self, fx: f64, fy: f64, dano: f64) -> bool {
        if !self.alive() {
            return false;
        }
        if matches!(self.state, State::Escondido | State::Enterrado | State::Surgindo) {
            self.state = State::Recover;
        }
        self.inv = 0.0;
        self.hit_for(fx, fy, 0.0, dano)
    }

    /// À toa: anda devagar até um ponto perto de casa, para um pouco, e
    /// escolhe outro.
    fn idle_walk(&mut self, room: &Room, speed: f64, dt: f64) {
        if self.t > 0.0 && self.wander.is_none() {
            self.vx = 0.0;
            self.vy = 0.0;
            return;
        }
        let (hx, hy) = self.home;
        let (tx, ty) = *self.wander.get_or_insert_with(|| {
            let a = rnd() * PI * 2.0;
            let r = rnd_range(10.0, 46.0);
            (hx + a.cos() * r, hy + a.sin() * r * 0.7)
        });
        let blocked = self.walk_to(room, tx, ty, speed, dt);
        if blocked || (tx - self.x).hypot(ty - self.y) < 2.0 {
            self.wander = None;
            self.vx = 0.0;
            self.vy = 0.0;
            self.t = rnd_range(0.8, 2.6);
        }
    }

    /// Volta para casa quando perde o gato.
    fn go_home(&mut self, room: &Room, st: &Stats, dt: f64) {
        let (hx, hy) = self.home;
        self.walk_to(room, hx, hy, st.speed * 0.6, dt);
        if (hx - self.x).hypot(hy - self.y) < 6.0 || self.t < -6.0 {
            self.vx = 0.0;
            self.vy = 0.0;
            self.set(State::Idle, rnd_range(1.0, 2.0));
        }
    }

    /// Começa o golpe que já tremeu: bote, explosão ou língua.
    fn strike_now(&mut self, st: &Stats) {
        self.struck = false;
        self.bumped = false;
        match st.golpe {
            Golpe::Bote => {
                self.vx = self.look.0 * st.dash;
                self.vy = self.look.1 * st.dash;
            }
            _ => {
                self.vx = 0.0;
                self.vy = 0.0;
            }
        }
        self.set(State::Dash, st.dash_time);
    }

    /// Tremor, golpe e descanso (iguais para quase todos).
    fn step_attack(&mut self, room: &Room, cat: Option<(f64, f64)>, st: &Stats, dt: f64) -> bool {
        match self.state {
            State::Windup => {
                self.vx = 0.0;
                self.vy = 0.0;
                if let Some((cx, cy)) = cat {
                    // Mira até a metade do tremor; depois não muda mais.
                    if self.phase() < 0.5 {
                        self.face_to(cx - self.x, cy - self.y);
                    }
                }
                if self.t <= 0.0 {
                    self.strike_now(st);
                }
                true
            }
            State::Dash => {
                if st.golpe == Golpe::Bote {
                    let (dx, dy) = (self.vx * dt, self.vy * dt);
                    if self.travel(room, dx, dy) {
                        self.bumped = true;
                        self.t = 0.0;
                    }
                }
                if self.t <= 0.0 {
                    self.vx = 0.0;
                    self.vy = 0.0;
                    if self.kind == Kind::Fatuo {
                        // Explodiu: acabou a luzinha.
                        self.set(State::Dying, DYING_TIME);
                        return true;
                    }
                    let rest = if st.tonteia && self.bumped {
                        1.6
                    } else if st.mov == Mov::Voa {
                        0.7 // no chão um instante: a hora de bater
                    } else {
                        0.5
                    };
                    self.set(State::Recover, rest);
                }
                true
            }
            State::Recover => {
                self.vx = 0.0;
                self.vy = 0.0;
                if self.t <= 0.0 {
                    self.side = if chance(0.5) { 1.0 } else { -1.0 };
                    self.set(State::Chase, rnd_range(0.5, 1.4));
                }
                true
            }
            _ => false,
        }
    }

    fn step_hopper(&mut self, room: &Room, cat: Option<(f64, f64)>, st: &Stats, dt: f64) {
        if self.step_attack(room, cat, st, dt) {
            return;
        }
        match self.state {
            State::Hop => {
                let (dx, dy) = (self.vx * dt, self.vy * dt);
                self.travel(room, dx, dy);
                self.z = (self.phase() * PI).sin() * 9.0;
                if self.t <= 0.0 {
                    self.z = 0.0;
                    self.vx = 0.0;
                    self.vy = 0.0;
                    // Perto do gato pula mais seguido; às vezes cansa.
                    let wait = match cat {
                        Some(_) if chance(0.15) => rnd_range(0.9, 1.4),
                        Some(_) => rnd_range(0.2, 0.5),
                        None => rnd_range(0.9, 2.2),
                    };
                    let s = if cat.is_some() {
                        State::Chase
                    } else {
                        State::Idle
                    };
                    self.set(s, wait);
                }
            }
            _ => {
                self.vx = 0.0;
                self.vy = 0.0;
                if self.t > 0.0 {
                    return;
                }
                // Sapo: alinhado com o gato e na distância da língua, estica.
                if let (Golpe::Raio(len), Some((cx, cy))) = (st.golpe, cat) {
                    let (dx, dy) = (cx - self.x, cy - self.y);
                    if dy.abs() < 9.0 && dx.abs() > 12.0 && dx.abs() < len {
                        self.face_to(dx, 0.0);
                        self.look = (dx.signum(), 0.0);
                        self.set(State::Windup, st.windup);
                        return;
                    }
                }
                // Pula para o gato (meio torto, gosma não mira bem; o sapo
                // pula para a linha dele, de lado), ou à toa perto de casa.
                let (tx, ty, speed): (f64, f64, f64) = match cat {
                    Some((cx, cy)) => {
                        if let Golpe::Raio(len) = st.golpe {
                            let s = (self.x - cx).signum();
                            (cx + s * len * 0.7, cy + rnd_range(-3.0, 3.0), st.speed)
                        } else {
                            (cx + rnd_range(-14.0, 14.0), cy + rnd_range(-8.0, 8.0), st.speed)
                        }
                    }
                    None => {
                        let (hx, hy) = self.home;
                        let a = rnd() * PI * 2.0;
                        (hx + a.cos() * 30.0, hy + a.sin() * 22.0, 34.0)
                    }
                };
                let (dx, dy) = (tx - self.x, ty - self.y);
                let d = dx.hypot(dy).max(1e-6);
                let s = speed.min(d / HOP_TIME);
                self.vx = dx / d * s;
                self.vy = dy / d * s;
                self.face_to(dx, dy);
                self.set(State::Hop, HOP_TIME);
            }
        }
    }

    /// Quem voa: rodeia o gato lá no alto e desce num rasante; depois do
    /// rasante fica um instante no chão (a hora de bater). O morcego dorme
    /// pendurado até o gato chegar perto.
    fn step_flyer(&mut self, room: &Room, cat: Option<(f64, f64)>, st: &Stats, dt: f64) {
        let alto = 20.0;
        self.z = match self.state {
            State::Dash => alto * (1.0 - (self.phase() * PI).sin()),
            State::Recover | State::Knock => 0.0,
            State::Idle if !self.awake => alto,
            State::Idle => 0.0,
            _ => alto,
        };
        if self.step_attack(room, cat, st, dt) {
            return;
        }
        match self.state {
            State::Idle => {
                if !self.awake {
                    self.vx = 0.0;
                    self.vy = 0.0;
                    if let Some((cx, cy)) = cat {
                        if (cx - self.x).hypot(cy - self.y) < st.aggro {
                            self.awake = true;
                            self.set(State::Chase, 0.6);
                        }
                    }
                    return;
                }
                self.idle_walk(room, 14.0, dt);
                if cat.is_some() {
                    self.wander = None;
                    self.set(State::Chase, rnd_range(0.4, 1.0));
                }
            }
            State::Chase => {
                let Some((cx, cy)) = cat else {
                    self.go_home(room, st, dt);
                    return;
                };
                // Roda em volta do gato (o morcego em zigue-zague).
                let (dx, dy) = (cx - self.x, cy - self.y);
                let d = dx.hypot(dy);
                let a = dy.atan2(dx) + PI + self.side * 0.8;
                let zig = if self.kind == Kind::Morcego {
                    (self.clock * 7.0).sin() * 14.0
                } else {
                    0.0
                };
                let r = 52.0;
                let (tx, ty) = (cx + a.cos() * r + zig, cy + a.sin() * r * 0.7);
                self.walk_to(room, tx, ty, st.speed, dt);
                self.face_to(dx, dy);
                if self.t <= 0.0 && d < st.reach + 30.0 {
                    self.vx = 0.0;
                    self.vy = 0.0;
                    self.set(State::Windup, st.windup);
                }
            }
            _ => self.set(State::Chase, 0.5),
        }
    }

    fn step_walker(&mut self, room: &Room, cat: Option<(f64, f64)>, st: &Stats, dt: f64) {
        if self.step_attack(room, cat, st, dt) {
            return;
        }
        match self.state {
            State::Idle => {
                if !self.awake {
                    // Dorme (ou finge que é cogumelo) até o gato chegar
                    // bem perto.
                    self.vx = 0.0;
                    self.vy = 0.0;
                    if let Some((cx, cy)) = cat {
                        if (cx - self.x).hypot(cy - self.y) < 56.0 {
                            self.awake = true;
                            self.face_to(cx - self.x, cy - self.y);
                            self.set(State::Recover, 0.6);
                        }
                    }
                    return;
                }
                let slow = (st.speed * 0.5).min(24.0);
                if st.mov == Mov::Flutua {
                    // Flutua devagar perto de casa.
                    self.idle_walk(room, slow * 0.6, dt);
                } else {
                    self.idle_walk(room, slow, dt);
                }
                if cat.is_some() {
                    self.wander = None;
                    self.set(State::Chase, rnd_range(0.4, 1.0));
                }
            }
            State::Chase | State::Enterrado => {
                let Some((cx, cy)) = cat else {
                    if self.state == State::Enterrado {
                        self.set(State::Surgindo, 0.3);
                        return;
                    }
                    self.go_home(room, st, dt);
                    return;
                };
                let (dx, dy) = (cx - self.x, cy - self.y);
                let d = dx.hypot(dy);
                match (self.kind, st.golpe) {
                    (Kind::Fatuo, _) => {
                        // Fica de longe; some e aparece do lado do gato.
                        let want = 70.0;
                        let (tx, ty) =
                            (cx - dx / d.max(1.0) * want, cy - dy / d.max(1.0) * want);
                        self.walk_to(room, tx, ty, st.speed, dt);
                        self.face_to(dx, dy);
                        if self.t <= 0.0 {
                            self.vx = 0.0;
                            self.vy = 0.0;
                            self.set(State::Vanish, 0.5);
                        }
                    }
                    (_, Golpe::Raio(len)) => {
                        // Fica na linha do gato, na distância da teia.
                        let s = (self.x - cx).signum();
                        let s = if s == 0.0 { 1.0 } else { s };
                        let (tx, ty) = (cx + s * len * 0.75, cy);
                        self.walk_to(room, tx, ty, st.speed, dt);
                        self.face_to(dx, 0.0);
                        if self.t <= 0.0 && dy.abs() < 9.0 && dx.abs() < len && dx.abs() > 10.0 {
                            self.vx = 0.0;
                            self.vy = 0.0;
                            self.look = (dx.signum(), 0.0);
                            self.set(State::Windup, st.windup);
                        }
                    }
                    (Kind::AguaViva, _) => {
                        // Não sai de perto de casa (a beira da água).
                        let (hx, hy) = self.home;
                        let (mut tx, mut ty) = (cx, cy);
                        let (ox, oy) = (tx - hx, ty - hy);
                        let od = ox.hypot(oy);
                        if od > 50.0 {
                            tx = hx + ox / od * 50.0;
                            ty = hy + oy / od * 50.0;
                        }
                        self.walk_to(room, tx, ty, st.speed, dt);
                        if self.t <= 0.0 && d < st.reach {
                            self.vx = 0.0;
                            self.vy = 0.0;
                            self.set(State::Windup, st.windup);
                        }
                    }
                    (Kind::Cobra, _) => {
                        // Debaixo da areia até chegar na distância do bote.
                        if d > st.reach {
                            self.state = State::Enterrado;
                            self.walk_to(room, cx, cy, st.speed, dt);
                        } else if self.state == State::Enterrado {
                            self.vx = 0.0;
                            self.vy = 0.0;
                            self.face_to(dx, dy);
                            self.set(State::Windup, st.windup + 0.15);
                        } else if self.t <= 0.0 {
                            self.face_to(dx, dy);
                            self.set(State::Windup, st.windup);
                        } else {
                            self.walk_to(room, cx, cy, st.speed * 0.4, dt);
                        }
                    }
                    _ => {
                        // Vai reto (o afogado e a múmia cambaleando; o
                        // caranguejo de lado, rodeando).
                        let wob = match self.kind {
                            Kind::Afogado | Kind::Mumia => (self.clock * 2.3).sin() * 10.0,
                            _ => 0.0,
                        };
                        let (tx, ty) = if self.kind == Kind::Caranguejo {
                            let a = dy.atan2(dx) + PI + self.side * 0.6;
                            (cx + a.cos() * 24.0, cy + a.sin() * 16.0)
                        } else {
                            (cx + wob, cy)
                        };
                        if self.walk_to(room, tx, ty, st.speed, dt) && self.kind == Kind::Caranguejo {
                            self.side = -self.side;
                        }
                        if self.kind == Kind::Caranguejo {
                            self.face_to(dx, dy);
                        }
                        if d < st.reach && self.t <= 0.0 {
                            self.vx = 0.0;
                            self.vy = 0.0;
                            self.face_to(dx, dy);
                            self.set(State::Windup, st.windup);
                        }
                    }
                }
            }
            State::Vanish => {
                if self.t <= 0.0 {
                    // Aparece de lado do gato, perto de explodir.
                    if let Some((cx, cy)) = cat {
                        for _ in 0..12 {
                            let a = rnd() * PI * 2.0;
                            let (nx, ny) = (cx + a.cos() * 22.0, cy + a.sin() * 16.0);
                            if room.open_at(nx.round() as i32, ny.round() as i32) {
                                self.x = nx;
                                self.y = ny;
                                break;
                            }
                        }
                        self.face_to(cx - self.x, cy - self.y);
                    }
                    self.inv = 0.0;
                    self.set(State::Windup, st.windup);
                }
            }
            _ => self.set(State::Idle, 0.5),
        }
    }

    /// Meia largura e altura do desenho (pixels do mapa), para golpes e
    /// contato.
    fn size(&self) -> (f64, f64) {
        if self.kind.is_seixo() {
            // De fora, o corpo inteiro (o primeiro quadro andando é só a pedra).
            return (8.0, 20.0);
        }
        let a = &ARTES[self.kind.idx()];
        (
            (a.meia_largura * ESCALA) as f64 - 2.0,
            (a.altura * ESCALA) as f64 - 2.0,
        )
    }

    /// Altura do corpo acima do chão: quem voa (no alto, no rasante), quem
    /// pula ou flutua.
    fn lift(&self) -> f64 {
        match self.st().mov {
            Mov::Voa | Mov::Pula => self.z,
            Mov::Flutua => 10.0,
            Mov::Anda | Mov::Mergulha => 0.0,
        }
    }

    /// O corpo, para golpes (x0, y0, x1, y1 no mapa).
    pub fn body(&self) -> (f64, f64, f64, f64) {
        let (hw, h) = self.size();
        let top = self.y - self.lift().min(8.0);
        (self.x - hw, top - h, self.x + hw, top)
    }

    /// Dá pra bater agora? (escondido, enterrado, sumido ou lá no alto, não)
    pub fn vulneravel(&self) -> bool {
        if !self.alive() {
            return false;
        }
        match self.state {
            State::Vanish | State::Enterrado | State::Surgindo => false,
            State::Escondido => false,
            State::Idle | State::Chase if self.kind.is_seixo() => false,
            _ if self.st().mov == Mov::Voa => match self.state {
                State::Chase | State::Windup => false,
                State::Idle => self.awake,
                State::Dash => self.phase() > 0.3,
                _ => true,
            },
            _ => true,
        }
    }

    /// Machuca o gato com os pés em (cx, cy)? Encostando, no bote, na
    /// explosão ou na ponta da língua/teia.
    pub fn touches(&self, cx: f64, cy: f64) -> bool {
        if self.kind.is_seixo() {
            // Só machuca com a pedrinha.
            let _ = (cx, cy);
            return false;
        }
        if self.stun > 0.0
            || !self.alive()
            || matches!(
                self.state,
                State::Knock
                    | State::Vanish
                    | State::Dying
                    | State::Escondido
                    | State::Enterrado
                    | State::Surgindo
                    | State::Caido
            )
        {
            return false;
        }
        if self.state == State::Grudado {
            return true;
        }
        let st = self.st();
        if !self.awake {
            return false;
        }
        let (dx, dy) = (cx - self.x, cy - self.y);
        if self.state == State::Dash {
            match st.golpe {
                Golpe::Area(r) => {
                    if self.phase() < 0.6 && dx.hypot(dy * 1.3) < r {
                        return true;
                    }
                }
                Golpe::Raio(len) => {
                    let p = self.phase();
                    let reach = len * (p * PI).sin().max(0.0);
                    let ahead = dx * self.face;
                    if (0.2..0.8).contains(&p) && ahead > 0.0 && ahead < reach + 4.0 && dy.abs() < 9.0 {
                        return true;
                    }
                }
                Golpe::Bote => {}
            }
        }
        match st.mov {
            Mov::Voa => {
                if !(self.state == State::Dash && (0.3..0.85).contains(&self.phase())) {
                    return false;
                }
            }
            Mov::Pula if self.z > 6.0 => return false,
            _ => {}
        }
        let (hw, _) = self.size();
        let reach = if self.state == State::Dash && st.golpe == Golpe::Bote {
            6.0
        } else {
            0.0
        };
        dx.abs() < hw.min(12.0) + 5.0 + reach && dy.abs() < 8.0 + reach
    }

    /// Acertou o gato (que estava em cx, cy): o que acontece com o
    /// monstro. Devolve se o gato deve ser empurrado para longe.
    pub fn acertou_gato(&mut self, cx: f64, cy: f64) -> bool {
        match self.kind {
            Kind::Sanguessuga if self.state != State::Grudado => {
                self.face = if cx >= self.x { 1.0 } else { -1.0 };
                self.set(State::Grudado, 3.5);
                false
            }
            Kind::Sanguessuga => false,
            Kind::Fatuo => {
                self.set(State::Dying, DYING_TIME);
                true
            }
            _ if self.state == State::Dash && self.st().golpe != Golpe::Bote => {
                // Explosão e língua seguem até o fim.
                self.efeito() != Efeito::Puxa
            }
            _ => {
                self.bounce(cx, cy);
                true
            }
        }
    }

    /// Apanhou de (fx, fy): perde vida, pisca e é empurrado para longe.
    /// Devolve se acertou (não estava piscando).
    pub fn hit(&mut self, fx: f64, fy: f64, push: f64) -> bool {
        self.hit_for(fx, fy, push, HP_POR_GOLPE)
    }

    /// Apanhou com `dano` pontos.
    pub fn hit_for(&mut self, fx: f64, fy: f64, push: f64, dano: f64) -> bool {
        if self.inv > 0.0 || !self.alive() {
            return false;
        }
        if self.state == State::Caido {
            // Bateu nos ossos: agora acabou de vez.
            self.flash = 0.14;
            self.set(State::Dying, DYING_TIME);
            return true;
        }
        if !self.vulneravel() {
            return false;
        }
        // O casco do caranguejo segura o golpe de frente.
        if self.kind == Kind::Caranguejo
            && (fx - self.x) * self.face > 2.0
            && !matches!(self.state, State::Recover | State::Knock)
        {
            self.clink = 0.2;
            self.inv = 0.2;
            let s = -(fx - self.x).signum();
            self.vx = s * 60.0;
            self.vy = 0.0;
            self.set(State::Knock, 0.12);
            return false;
        }
        self.hp -= dano;
        self.flash = 0.14;
        self.inv = 0.28;
        self.awake = true;
        let st = self.st();
        let push = if st.mov == Mov::Mergulha {
            0.0 // não sai do lugar (fica na água)
        } else if st.heavy {
            push * 0.3
        } else {
            push
        };
        let (dx, dy) = (self.x - fx, self.y - fy);
        let d = dx.hypot(dy).max(1e-6);
        self.vx = dx / d * push;
        self.vy = dy / d * push;
        if self.hp <= 1e-9 {
            if self.levanta > 0 {
                // Cai e fica no chão; se ninguém bater de novo, levanta.
                self.vx = 0.0;
                self.vy = 0.0;
                self.set(State::Caido, 3.0);
            } else {
                self.set(State::Dying, DYING_TIME);
            }
        } else if st.heavy && matches!(self.state, State::Windup | State::Dash) {
            // O pesado não para o golpe por uma pancada.
        } else {
            self.set(State::Knock, 0.24);
        }
        true
    }

    /// Prende no lugar por `t` segundos (armadilha, choque).
    pub fn prender(&mut self, t: f64) {
        if self.alive() {
            self.stun = self.stun.max(t);
            self.flash = self.flash.max(0.1);
        }
    }

    /// Provocado (o pãozinho do creme): acorda e vem atrás do gato.
    pub fn provocar(&mut self) {
        if self.alive() && self.stun <= 0.0 {
            self.awake = true;
            if matches!(self.state, State::Idle | State::Escondido) {
                self.set(State::Chase, 0.5);
            }
        }
    }

    /// Bateu no escudo (ou acabou de acertar o gato): volta empurrado.
    pub fn bounce(&mut self, fx: f64, fy: f64) {
        if !self.alive() || matches!(self.state, State::Caido | State::Escondido) {
            return;
        }
        let (dx, dy) = (self.x - fx, self.y - fy);
        let d = dx.hypot(dy).max(1e-6);
        let k = if self.st().heavy { 60.0 } else { 150.0 };
        self.vx = dx / d * k;
        self.vy = dy / d * k;
        self.inv = 0.15;
        self.set(State::Knock, 0.22);
    }

    /// O quadro da animação agora (índice nos quadros do monstro), ou None
    /// quando não aparece (enterrado, debaixo da lama).
    pub fn quadro(&self) -> Option<usize> {
        let at = |(s, n): (usize, usize), p: f64| s + ((p * n as f64) as usize).min(n - 1);
        let lp = |(s, n): (usize, usize), t: f64| s + ((t.rem_euclid(1.0) * n as f64) as usize) % n;
        let st = self.st();
        if st.mov == Mov::Mergulha {
            return Some(match self.state {
                State::Dying => at(MORRE, self.phase()),
                State::Knock => at(DANO, self.phase()),
                State::Windup => at(PREPARA, self.phase()),
                State::Dash => at(ATAQUE, self.phase()),
                State::Recover => ATAQUE.0 + ATAQUE.1 - 1,
                State::Surgindo => at(PREPARA, (1.0 - self.phase()) * 0.5),
                State::Enterrado => lp(ANDA, self.clock * 1.5),
                _ => lp(PARADO, self.clock * 0.5),
            });
        }
        Some(match self.state {
            State::Dying => at(MORRE, self.phase()),
            State::Caido => MORRE.0 + MORRE.1 - 1,
            State::Surgindo if self.kind == Kind::Cobra => at(ATAQUE, 0.0),
            State::Surgindo => at(MORRE, 1.0 - self.phase()),
            State::Escondido if self.kind == Kind::Afogado => return None,
            State::Escondido => PREPARA.0 + PREPARA.1 - 1,
            State::Enterrado => return None,
            State::Knock => at(DANO, self.phase()),
            State::Windup => at(PREPARA, self.phase()),
            State::Dash => at(ATAQUE, self.phase()),
            State::Grudado => lp((ATAQUE.0 + 1, 3), self.clock * 3.0),
            State::Hop => at(ANDA, self.phase()),
            State::Recover if self.bumped && st.tonteia => lp(DANO, self.clock * 4.0),
            State::Vanish => at(PREPARA, self.phase()),
            _ if !self.awake => lp(PARADO, self.clock * 0.6),
            _ if st.mov == Mov::Voa && self.state != State::Idle => lp(ANDA, self.clock * 2.2),
            _ if st.mov == Mov::Flutua => lp(ANDA, self.clock * 0.9),
            _ if self.moving() => lp(ANDA, self.passo),
            // Acordado e parado: quem dorme no parado (golem) fica de pé.
            _ if st.dorme && st.mov == Mov::Anda && self.kind != Kind::Cogumelo => ANDA.0,
            _ => lp(PARADO, self.clock * 0.7),
        })
    }

    /// O Seixo: a marola (ou o montinho de areia) na linha da água e o
    /// desenho, que já some abaixo dela.
    fn pixels_seixo(&self) -> Vec<(i32, i32, u32, f64)> {
        let mut out = Vec::new();
        let (claro, escuro) = if self.na_terra {
            (0xe8c890, 0xa8783e)
        } else {
            (0xe6f4f4, 0x3a6a86)
        };
        // Meia largura do que está de fora: só a pedra afundado, o corpo
        // inteiro de fora.
        let fora = matches!(self.state, State::Windup | State::Dash | State::Recover | State::Knock)
            || (self.state == State::Dying && self.phase() < 0.5);
        let r = if fora { 11 } else { 9 };
        // Sombra da água em volta, e a marola que vai e volta.
        for dx in -r..=r {
            out.push((dx, 0, escuro, 0.35));
        }
        let onda = ((self.clock * 3.0).sin() * 1.5).round() as i32;
        for (dx, a) in [(-r - 1 - onda, 0.8), (-r - 2 - onda, 0.5), (r + 1 + onda, 0.8), (r + 2 + onda, 0.5)] {
            out.push((dx, 0, claro, a));
            out.push((dx, -1, claro, a * 0.6));
        }
        // Surgindo: um anel de espirro.
        if self.state == State::Windup && self.phase() < 0.4 {
            let k = self.phase() / 0.4;
            for i in 0..10 {
                let a = i as f64 / 10.0 * PI * 2.0;
                let rr = 8.0 + k * 10.0;
                out.push(((a.cos() * rr) as i32, (a.sin() * rr * 0.35 - k * 4.0) as i32, claro, 1.0 - k));
            }
        }
        let Some(q) = self.quadro() else {
            return out;
        };
        let alpha = if self.state == State::Dying && self.phase() > 0.75 {
            ((1.0 - self.phase()) * 4.0).max(0.0)
        } else {
            1.0
        };
        let shake = if self.state == State::Windup && self.phase() > 0.5 {
            if (self.clock * 30.0) as i64 % 2 == 0 { 1 } else { -1 }
        } else {
            0
        };
        let tint = |c: u32| -> u32 {
            if self.flash > 0.0 {
                0xffffff
            } else if self.state == State::Windup
                && self.phase() > 0.5
                && (self.clock * 12.0) as i64 % 2 == 0
            {
                mix(c, 0xff4030, 0.45)
            } else {
                c
            }
        };
        let (s, n) = ARTES[self.kind.idx()].quadros[q];
        let px = &PX[s as usize * 3..(s as usize + n as usize) * 3];
        let flip = self.face < 0.0;
        for p in px.chunks_exact(3) {
            let ax = p[0] as i32 - 128;
            let ay = p[1] as i32 - 128;
            let c = tint(PAL[p[2] as usize]);
            let bx = if flip { -ax - 1 } else { ax } * ESCALA + shake;
            let by = ay * ESCALA;
            for oy in 0..ESCALA {
                for ox in 0..ESCALA {
                    out.push((bx + ox, by + oy - 1, c, alpha));
                }
            }
        }
        if self.clink > 0.0 {
            for (dx, dy) in [(0, -8), (1, -9), (-1, -9), (0, -10), (2, -7), (-2, -7)] {
                out.push((dx, dy, 0xfff6c0, 1.0));
            }
        }
        out
    }

    /// Pixels do desenho, relativos aos pés: (x, y, cor, opacidade).
    pub fn pixels(&self) -> Vec<(i32, i32, u32, f64)> {
        let mut out = Vec::new();
        let (hw, _) = self.size();
        let st = self.st();
        // Sombra no chão (menor para quem está lá no alto).
        let high = matches!(st.mov, Mov::Voa) && self.z > 4.0;
        let sw = ((hw * if high { 0.5 } else { 0.8 }).round() as i32).max(4);
        if st.mov == Mov::Mergulha {
            return self.pixels_seixo();
        }
        if self.state != State::Enterrado && !(self.state == State::Escondido && self.kind == Kind::Afogado) {
            for dx in -sw..=sw {
                let edge = dx.abs() >= sw - 1;
                for dy in -1..=0 {
                    if edge && dy == -1 {
                        continue;
                    }
                    out.push((dx, dy, 0x1c2a1e, if high { 0.18 } else { 0.3 }));
                }
            }
        }
        if self.state == State::Enterrado
            || (self.state == State::Escondido && self.kind == Kind::Afogado)
        {
            // Rastro na areia (cobra) ou bolhas na lama (afogado).
            let cor = if self.kind == Kind::Cobra { 0xd9b47a } else { 0x55604a };
            for k in 0..4 {
                let p = (self.clock * 2.0 + k as f64 * 0.25).fract();
                let x = (-self.face * (k as f64 * 6.0 + p * 4.0)).round() as i32;
                let y = ((self.clock * 5.0 + k as f64).sin() * 1.5).round() as i32;
                let a = if self.kind == Kind::Cobra { 0.9 } else { 0.5 * (1.0 - p) };
                for (ox, oy) in [(0, 0), (1, 0), (0, -1), (1, -1)] {
                    out.push((x + ox, y + oy - 1, cor, a));
                }
            }
            return out;
        }
        let Some(q) = self.quadro() else {
            return out;
        };
        // Some aos pouquinhos (fogo-fátuo sumindo; o fim da morte).
        let alpha = match self.state {
            State::Vanish => (1.0 - self.phase()).max(0.0),
            State::Dying if self.phase() > 0.75 => ((1.0 - self.phase()) * 4.0).max(0.0),
            _ => 1.0,
        };
        if alpha <= 0.02 {
            return out;
        }
        let shake = if self.state == State::Windup && (self.clock * 30.0) as i64 % 2 == 0 {
            1
        } else if self.state == State::Windup {
            -1
        } else {
            0
        };
        // A arte do pulo e do voo já sobe; o resto sobe pela altura.
        let z = match st.mov {
            Mov::Voa => (self.z - 20.0).round() as i32,
            Mov::Pula => 0,
            _ => 0,
        };
        let tint = |c: u32| -> u32 {
            if self.flash > 0.0 {
                0xffffff
            } else if self.state == State::Windup && (self.clock * 12.0) as i64 % 2 == 0 {
                mix(c, 0xff4030, 0.45)
            } else if self.state == State::Grudado {
                mix(c, 0xb03040, 0.2)
            } else {
                c
            }
        };
        let (s, n) = ARTES[self.kind.idx()].quadros[q];
        debug_assert!(q < QUADROS_POR_MONSTRO);
        let px = &PX[s as usize * 3..(s as usize + n as usize) * 3];
        let flip = self.face < 0.0;
        for p in px.chunks_exact(3) {
            let ax = p[0] as i32 - 128;
            let ay = p[1] as i32 - 128;
            let c = tint(PAL[p[2] as usize]);
            let bx = if flip { -ax - 1 } else { ax } * ESCALA + shake;
            let by = (ay + 1) * ESCALA - ESCALA + 1 - z;
            for oy in 0..ESCALA {
                for ox in 0..ESCALA {
                    out.push((bx + ox, by + oy - 1, c, alpha));
                }
            }
        }
        // Casco segurando o golpe: faísca na frente.
        if self.clink > 0.0 {
            let fx = (self.face * hw) as i32;
            for (dx, dy) in [(0, -8), (1, -9), (-1, -9), (0, -10), (2, -7), (-2, -7)] {
                out.push((fx + dx, dy, 0xfff6c0, 1.0));
            }
        }
        // Tonto: estrelinhas rodando em cima.
        if self.state == State::Recover && self.bumped && st.tonteia {
            let (_, h) = self.size();
            for k in 0..3 {
                let a = self.clock * 6.0 + k as f64 * 2.1;
                let (sx, sy) = ((a.cos() * 7.0) as i32, (-h - 4.0 + a.sin() * 2.0) as i32);
                for (dx, dy) in [(0, 0), (1, 0), (0, 1), (-1, 0), (0, -1)] {
                    out.push((sx + dx, sy + dy, 0xfff080, 0.9));
                }
            }
        }
        out
    }
}

fn mix(a: u32, b: u32, t: f64) -> u32 {
    let ch = |s: u32| -> u32 {
        let x = ((a >> s) & 0xff) as f64;
        let y = ((b >> s) & 0xff) as f64;
        ((x + (y - x) * t).round() as u32) << s
    };
    ch(16) | ch(8) | ch(0)
}
