//! As classes dos gatinhos: cada pelagem luta de um jeito, sempre nos mesmos
//! botões. Clique esquerdo = arma principal, segurar o direito = arma
//! secundária (defesa), F = habilidade (única de cada gato).
//!
//! O plano com os números está no documento "habilidades de cada gatinho".
//! Escala de dano: um golpe da espada do laranja tira 3 pontos; um monstro
//! comum tem uns 6.

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Classe {
    /// Laranja: espada (combo de 3), escudo e arco no F. O único que rola.
    #[default]
    Guerreiro,
    /// Cinza: faísca arcana, escudo de runas e chuva de estrelas.
    Mago,
    /// Preto: garras, passo sombrio e sumir na sombra.
    Assassino,
    /// Branco: cajado, bolha e bênção (o único que se cura sozinho).
    Curandeiro,
    /// Creme: maça, escudão e modo pãozinho.
    Tanque,
    /// Tricolor: flecha (carrega segurando), salto com armadilha e chuva de
    /// flechas.
    Arqueiro,
    /// Amarelo: faísca que pula, escudo estático e corrida trovão.
    Relampago,
    /// Roxo: chicote de sombra, casulo e gatinhos fantasmas.
    Bruxo,
}

pub const TODAS: [Classe; 8] = [
    Classe::Guerreiro,
    Classe::Mago,
    Classe::Assassino,
    Classe::Curandeiro,
    Classe::Tanque,
    Classe::Arqueiro,
    Classe::Relampago,
    Classe::Bruxo,
];

/// Uma arma de corpo a corpo: a mesma conta da espada (um leque que a ponta
/// varre), com outro tamanho, outro ritmo e outro desenho. Valores por golpe
/// do combo (as armas sem combo usam só o primeiro).
#[derive(Clone, Copy, Debug)]
pub struct Arma {
    /// Comprimento (pixels do quadro).
    pub lamina: [f64; 3],
    /// Duração de cada golpe (segundos).
    pub tempos: [f64; 3],
    pub dano: [f64; 3],
    /// Passo para a frente no meio do golpe (pixels por segundo).
    pub avanco: [f64; 3],
    /// Empurrão no monstro.
    pub empurrao: [f64; 3],
    /// Emenda golpes (até 3).
    pub combo: bool,
    /// Cores: cabo, corpo, ponta, detalhe atravessado (None = sem guarda),
    /// e o rastro.
    pub cabo: u32,
    pub corpo: u32,
    pub ponta: u32,
    pub guarda: Option<u32>,
    pub rastro: u32,
    /// Grossura (pixels do mapa).
    pub grossura: f64,
}

const ESPADA: Arma = Arma {
    lamina: [7.0, 7.0, 8.5],
    tempos: [0.26, 0.24, 0.36],
    dano: [3.0, 3.0, 5.0],
    avanco: [120.0, 120.0, 190.0],
    empurrao: [180.0, 180.0, 300.0],
    combo: true,
    cabo: 0x7a4b25,
    corpo: 0xdfe6ee,
    ponta: 0xffffff,
    guarda: Some(0xe0b040),
    rastro: 0xffffff,
    grossura: 0.9,
};

const GARRAS: Arma = Arma {
    lamina: [4.5, 4.5, 5.0],
    tempos: [0.18, 0.16, 0.2],
    dano: [2.0, 2.0, 2.0],
    avanco: [90.0, 90.0, 120.0],
    empurrao: [70.0, 70.0, 110.0],
    combo: true,
    cabo: 0x3a2f5c,
    corpo: 0x8f7ad8,
    ponta: 0xe6ddff,
    guarda: None,
    rastro: 0xb9a6ff,
    grossura: 0.9,
};

const CAJADO: Arma = Arma {
    lamina: [9.0, 9.0, 9.0],
    tempos: [0.32, 0.32, 0.32],
    dano: [1.5, 1.5, 1.5],
    avanco: [70.0, 70.0, 70.0],
    empurrao: [150.0, 150.0, 150.0],
    combo: false,
    cabo: 0x8a5a2b,
    corpo: 0xa8733f,
    ponta: 0xfff4b0,
    guarda: None,
    rastro: 0xfff4b0,
    grossura: 0.9,
};

const MACA: Arma = Arma {
    lamina: [7.5, 7.5, 7.5],
    tempos: [0.7, 0.7, 0.7],
    dano: [3.0, 3.0, 3.0],
    avanco: [60.0, 60.0, 60.0],
    empurrao: [320.0, 320.0, 320.0],
    combo: false,
    cabo: 0x6b3d1c,
    corpo: 0x7a4b25,
    ponta: 0x9aa3b5,
    guarda: None,
    rastro: 0xffe2a8,
    grossura: 1.8,
};

const FAISCA: Arma = Arma {
    lamina: [5.0, 5.0, 5.5],
    tempos: [0.2, 0.2, 0.24],
    dano: [1.5, 1.5, 1.5],
    avanco: [110.0, 110.0, 150.0],
    empurrao: [90.0, 90.0, 140.0],
    combo: true,
    cabo: 0xb07a10,
    corpo: 0xffd84d,
    ponta: 0xffffff,
    guarda: None,
    rastro: 0xfff07a,
    grossura: 0.9,
};

const CHICOTE: Arma = Arma {
    lamina: [11.0, 11.0, 11.0],
    tempos: [0.34, 0.34, 0.34],
    dano: [2.5, 2.5, 2.5],
    avanco: [40.0, 40.0, 40.0],
    empurrao: [120.0, 120.0, 120.0],
    combo: false,
    cabo: 0x3b2150,
    corpo: 0x7b3fb0,
    ponta: 0xd3a6ff,
    guarda: None,
    rastro: 0xb57cf0,
    grossura: 0.6,
};

impl Classe {
    /// A classe de cada pelagem (o id da cor no menu).
    pub fn da_cor(cor: &str) -> Classe {
        match cor {
            "cinza" => Classe::Mago,
            "preto" => Classe::Assassino,
            "branco" => Classe::Curandeiro,
            "creme" => Classe::Tanque,
            "tricolor" => Classe::Arqueiro,
            "amarelo" => Classe::Relampago,
            "roxo" => Classe::Bruxo,
            _ => Classe::Guerreiro,
        }
    }

    /// O id da pelagem de cada classe (o contrário de `da_cor`).
    pub fn cor(self) -> &'static str {
        match self {
            Classe::Guerreiro => "laranja",
            Classe::Mago => "cinza",
            Classe::Assassino => "preto",
            Classe::Curandeiro => "branco",
            Classe::Tanque => "creme",
            Classe::Arqueiro => "tricolor",
            Classe::Relampago => "amarelo",
            Classe::Bruxo => "roxo",
        }
    }

    /// A cor da pelagem (a da skin simples).
    pub fn cor_rgb(self) -> u32 {
        let id = self.cor();
        crate::config::COLORS
            .iter()
            .find(|c| c.0 == id)
            .map_or(0xe8893f, |c| c.2)
    }

    pub fn nome(self) -> &'static str {
        match self {
            Classe::Guerreiro => "Guerreiro",
            Classe::Mago => "Mago",
            Classe::Assassino => "Assassino",
            Classe::Curandeiro => "Curandeiro",
            Classe::Tanque => "Tanque",
            Classe::Arqueiro => "Arqueiro",
            Classe::Relampago => "Relâmpago",
            Classe::Bruxo => "Bruxo",
        }
    }

    /// Os três botões, para a tela do Prismo.
    pub fn botoes(self) -> [&'static str; 3] {
        match self {
            Classe::Guerreiro => ["Combo da espada", "Escudo", "Arco"],
            Classe::Mago => ["Faísca arcana", "Escudo de runas", "Chuva de estrelas"],
            Classe::Assassino => ["Garradas", "Passo sombrio", "Sumir na sombra"],
            Classe::Curandeiro => ["Cajadada", "Bolha", "Bênção"],
            Classe::Tanque => ["Maça", "Escudão", "Modo pãozinho"],
            Classe::Arqueiro => ["Flecha", "Salto e armadilha", "Chuva de flechas"],
            Classe::Relampago => ["Faísca", "Escudo estático", "Corrida trovão"],
            Classe::Bruxo => [
                "Chicote de sombra",
                "Casulo de sombra",
                "Gatinhos fantasmas",
            ],
        }
    }

    /// Todos os gatos rolam no Espaço (decisão do Ryan, 08/12).
    pub fn rola(self) -> bool {
        true
    }

    /// Velocidade de andar e correr (1 = a normal).
    pub fn velocidade(self) -> f64 {
        match self {
            Classe::Tanque => 0.85,
            Classe::Relampago => 1.2,
            _ => 1.0,
        }
    }

    /// A arma de corpo a corpo do clique esquerdo (o mago e o arqueiro
    /// atiram).
    pub fn arma(self) -> Option<&'static Arma> {
        match self {
            Classe::Guerreiro => Some(&ESPADA),
            Classe::Assassino => Some(&GARRAS),
            Classe::Curandeiro => Some(&CAJADO),
            Classe::Tanque => Some(&MACA),
            Classe::Relampago => Some(&FAISCA),
            Classe::Bruxo => Some(&CHICOTE),
            Classe::Mago | Classe::Arqueiro => None,
        }
    }

    /// Recarga da habilidade do F (segundos). O arco do laranja não tem.
    pub fn recarga_f(self) -> f64 {
        match self {
            Classe::Guerreiro => 0.0,
            Classe::Mago => 12.0,
            Classe::Assassino => 14.0,
            Classe::Curandeiro => 25.0,
            Classe::Tanque => 14.0,
            Classe::Arqueiro => 15.0,
            Classe::Relampago => 7.0,
            Classe::Bruxo => 18.0,
        }
    }

    /// Defesa de segurar com tempo máximo, e a recarga depois (None = sem
    /// limite, ou não é de segurar).
    pub fn defesa_limite(self) -> Option<(f64, f64)> {
        match self {
            Classe::Mago => Some((3.0, 4.0)),
            Classe::Curandeiro => Some((2.5, 5.0)),
            Classe::Relampago => Some((1.5, 3.0)),
            _ => None,
        }
    }

    /// Mostra as armas desenhadas no quadro (escudo e arco do laranja; o
    /// arco do tricolor; o escudão do creme).
    pub fn mostra_equipamento(self, frame: &str) -> bool {
        match self {
            Classe::Guerreiro => true,
            Classe::Arqueiro => frame == "r_aim" || frame == "r_shoot",
            Classe::Tanque => frame == "r_guard",
            _ => false,
        }
    }
}

// Números das habilidades (os mesmos do documento).

/// Mago: faísca arcana.
pub const MAGIA_DANO: f64 = 4.0;
pub const MAGIA_VEL: f64 = 220.0;
pub const MAGIA_ALCANCE: f64 = 200.0;
pub const MAGIA_RECARGA: f64 = 0.5;
/// Mago: chuva de estrelas (raio, quantas, dano, duração).
pub const ESTRELAS_RAIO: f64 = 45.0;
pub const ESTRELAS_N: u32 = 8;
pub const ESTRELAS_DANO: f64 = 3.0;
pub const ESTRELAS_TEMPO: f64 = 1.5;

/// Assassino: passo sombrio e sumir.
pub const PASSO_DIST: f64 = 60.0;
pub const PASSO_TEMPO: f64 = 0.18;
pub const PASSO_INVENCIVEL: f64 = 0.25;
pub const PASSO_RECARGA: f64 = 1.2;
pub const CRITICO_COSTAS: f64 = 3.0;
pub const SOMBRA_TEMPO: f64 = 4.0;
pub const SOMBRA_GOLPE: f64 = 12.0;

/// Curandeiro: bênção.
pub const BENCAO_POR_ACERTO: f64 = 0.1;
pub const BENCAO_RAIO: f64 = 50.0;

/// Tanque.
pub const ESCUDAO_VEL: f64 = 22.0;
pub const ESCUDAO_DEVOLVE: f64 = 2.0;
pub const PAO_TEMPO: f64 = 3.0;
pub const PAO_ATRAI: f64 = 150.0;
pub const PAO_ONDA_RAIO: f64 = 50.0;
pub const PAO_ONDA_DANO: f64 = 5.0;
pub const CASCA_MAX: u8 = 2;
pub const CASCA_VOLTA: f64 = 10.0;

/// Arqueiro.
pub const FLECHA_LEVE: f64 = 2.0;
pub const FLECHA_CARREGADA: f64 = 7.0;
pub const CARGA_TEMPO: f64 = 1.0;
pub const SALTO_DIST: f64 = 70.0;
pub const SALTO_TEMPO: f64 = 0.25;
pub const SALTO_RECARGA: f64 = 3.0;
pub const ARMADILHA_PRENDE: f64 = 2.0;
pub const CHUVA_RAIO: f64 = 50.0;
pub const CHUVA_DANO: f64 = 2.0;
pub const CHUVA_TEMPO: f64 = 5.0;
pub const SORTE: f64 = 0.15;

/// Relâmpago.
pub const PULO_RAIO: f64 = 60.0;
pub const PULOS: usize = 2;
pub const CHOQUE_DANO: f64 = 2.0;
pub const CHOQUE_PARALISA: f64 = 1.0;
pub const TROVAO_DIST: f64 = 200.0;
pub const TROVAO_TEMPO: f64 = 0.2;
pub const TROVAO_DANO: f64 = 5.0;

/// Bruxo.
pub const GOTA_A_CADA: f64 = 10.0;
pub const GOTAS_MAX: u8 = 3;
pub const FANTASMAS: usize = 3;
pub const FANTASMA_TEMPO: f64 = 8.0;
pub const FANTASMA_DPS: f64 = 2.0;
pub const FANTASMA_VEL: f64 = 90.0;

/// Arco do laranja: flecha simples.
pub const ARCO_LARANJA: f64 = 2.0;
