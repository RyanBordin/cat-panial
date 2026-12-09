//! O povo de Rivera: os NPCs minimalistas e os outros gatinhos da cidade.
//!
//! Os NPCs seguem o gerador aprovado (tools/npcs/esboco1.py, "peças
//! trocáveis"): corpo de 8x16, cabeça 4x4 sem olhos, bracinhos e perninhas
//! de 1 px, andar em 4 quadros e parado em 2 (respira). As cores vêm da
//! paleta da região (Rivera: pardos a loiros, roupa de cidade); quem tem
//! papel (guarda, padeira, prefeito...) ganha a roupa do papel.
//!
//! Cada NPC nasce no ponto `npc_<papel>` do mapa e, além deles, uma porção
//! de passantes anda pela cidade. Os gatos nascem nos pontos `gato_<nome>`,
//! desenhados com o mesmo gato simples do Prismo, em outras pelagens, e cada
//! um tem um jeito (o bando da Baixada anda junto, o da biblioteca dorme).
//!
//! Perto do Prismo, o NPC para, olha para ele e mostra um balãozinho; com a
//! tecla de ação ele fala.

use crate::casa::Room;
use crate::layout::Table;

// --- Sorteio próprio (o visual de cada um não muda entre visitas) --------

struct Dado(u64);

impl Dado {
    fn new(seed: &str, extra: u64) -> Dado {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325 ^ extra.wrapping_mul(0x9E37_79B9_7F4A_7C15);
        for b in seed.bytes() {
            h ^= b as u64;
            h = h.wrapping_mul(0x0100_0000_01b3);
        }
        Dado(h | 1)
    }
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    fn f(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
    fn range(&mut self, a: f64, b: f64) -> f64 {
        a + self.f() * (b - a)
    }
    fn pick<T: Copy>(&mut self, v: &[T]) -> T {
        v[(self.next() >> 33) as usize % v.len()]
    }
    /// Sorteio com pesos: [(coisa, peso)].
    fn weighted<T: Copy>(&mut self, v: &[(T, u32)]) -> T {
        let total: u32 = v.iter().map(|p| p.1).sum();
        let mut r = (self.next() >> 33) as u32 % total.max(1);
        for &(t, w) in v {
            if r < w {
                return t;
            }
            r -= w;
        }
        v[0].0
    }
    /// Uma cor da lista que não seja nenhuma das evitadas.
    fn other(&mut self, v: &[u32], avoid: &[u32]) -> u32 {
        let ok: Vec<u32> = v.iter().copied().filter(|c| !avoid.contains(c)).collect();
        if ok.is_empty() {
            self.pick(v)
        } else {
            self.pick(&ok)
        }
    }
}

// --- Paleta de Rivera (tools/npcs/regioes.py) ----------------------------

const CREME: u32 = 0xd9d5bb;
const ROXO: u32 = 0x825384;
const ROXO_E: u32 = 0x674276;
const ROSADO: u32 = 0xaf7c8c;
const MARINHO: u32 = 0x2a3573;
const AZUL: u32 = 0x7093b8;
const PETROLEO: u32 = 0x375375;
const BENGALA: u32 = 0x5e4636;
/// Roupa gasta da Baixada.
const GASTO: u32 = 0x5a4a62;
const TERRA: u32 = 0x6e5a48;

const PELE: [u32; 4] = [0xb07c5c, 0xc4926c, 0xd6a880, 0x9a6a4e];
const CABELO: [u32; 5] = [0x4a3328, 0x6e4a32, 0x94683e, 0xbd955a, 0xdcbd7c];
const ROUPA: [u32; 7] = [AZUL, MARINHO, PETROLEO, ROSADO, ROXO, ROXO_E, CREME];
const CALCA: [u32; 5] = [MARINHO, ROXO_E, PETROLEO, ROXO, GASTO];
const SAPATO: [u32; 3] = [MARINHO, ROXO_E, 0x3a2c30];
const ACC: [u32; 5] = [MARINHO, AZUL, ROSADO, PETROLEO, CREME];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Cabelo {
    Espetado,
    Curto,
    Comprido,
    Coque,
    Franja,
    Careca,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Camisa {
    Lisa,
    Jaqueta,
    Regata,
    Colete,
    Vestido,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Pernas {
    Calca,
    Bermuda,
    Saia,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Acc {
    Nada,
    Bone,
    Chapeu,
    Bolsa,
    Cachecol,
    Oculos,
    Bengala,
    Lenco,
}

/// As peças sorteadas de um NPC.
#[derive(Clone, Copy, Debug)]
struct Pecas {
    pele: u32,
    cabelo: Cabelo,
    cab_c: u32,
    camisa: Camisa,
    cam_c: u32,
    pernas: Pernas,
    per_c: u32,
    sapato: u32,
    acc: Acc,
    acc_c: u32,
    /// Criança: 2 linhas mais baixa.
    crianca: bool,
}

/// As cores e os pesos do sorteio de uma região (tools/npcs/regioes.py).
struct Paleta {
    pele: &'static [u32],
    cabelo: &'static [u32],
    roupa: &'static [u32],
    calca: &'static [u32],
    sapato: &'static [u32],
    acc: &'static [u32],
    /// lisa, jaqueta, regata, colete, vestido
    camisa: [u32; 5],
    /// calça, bermuda, saia
    pernas: [u32; 3],
    /// nada, boné, chapéu, bolsa, cachecol, óculos, bengala, lenço
    acess: [u32; 8],
    /// espetado, curto, comprido, coque, franja, careca
    cabelo_tipo: [u32; 6],
}

const RIVERA: Paleta = Paleta {
    pele: &PELE,
    cabelo: &CABELO,
    roupa: &ROUPA,
    calca: &CALCA,
    sapato: &SAPATO,
    acc: &ACC,
    camisa: [3, 3, 1, 2, 2],
    pernas: [4, 1, 2],
    acess: [4, 1, 1, 2, 2, 2, 1, 0],
    cabelo_tipo: [2, 3, 2, 2, 2, 1],
};

/// Praia: mais pardos, pele de sol, roupa leve e clara.
const PRAIA: Paleta = Paleta {
    pele: &[0x8e5a3c, 0xa26a46, 0xb37a52, 0x7a4c34],
    cabelo: &[0x2e2424, 0x4a3328, 0x6e4a32, 0xc9a466],
    roupa: &[0xd4786a, 0x6fb0b0, 0xecdfb8, AZUL, 0xe0be66, ROSADO],
    calca: &[0x4f7fa8, 0xd4786a, 0x6fb0b0, PETROLEO, 0xe0be66],
    sapato: &[0xc79a6a, 0x8e5a3c, PETROLEO],
    acc: &[0xe0be66, 0xecdfb8, 0xd4786a, AZUL],
    camisa: [2, 0, 5, 1, 2],
    pernas: [0, 5, 1],
    acess: [3, 3, 3, 1, 0, 3, 0, 0],
    cabelo_tipo: [3, 3, 3, 1, 1, 2],
};

/// Pântano: pele clara e acinzentada, roupa musgo e terra, botas.
const PANTANO: Paleta = Paleta {
    pele: &[0xcbb09c, 0xb59c88, 0xd9c3ae, 0xa08a7a],
    cabelo: &[0x2e2a2a, 0x7a3e2c, 0x8a8a80, 0x4a3a30],
    roupa: &[0x4f5e3c, 0x6e6a44, 0x5e4636, 0x586470, 0x8a7a5a],
    calca: &[0x3e3428, 0x4f5e3c, 0x4a4e56, 0x5e4636],
    sapato: &[0x2e2620, 0x3e3428],
    acc: &[0x8a7a5a, 0x3e3428, 0x6e6a44, 0xa3a47a],
    camisa: [2, 4, 1, 3, 1],
    pernas: [5, 1, 1],
    acess: [2, 0, 4, 2, 1, 0, 2, 0],
    cabelo_tipo: [1, 2, 3, 1, 2, 2],
};

/// Deserto: pele escura, cabelo preto, túnica e lenço cor de areia.
const DESERTO: Paleta = Paleta {
    pele: &[0x6e4430, 0x5a3626, 0x7e5038, 0x8e5c40],
    cabelo: &[0x241c1c, 0x2e2424, 0x3a2c26],
    roupa: &[0xeadcb8, 0xb0603e, 0xc89646, MARINHO, 0xd8c08e],
    calca: &[0x8a5a3a, MARINHO, 0xb0603e, 0x6a4a36],
    sapato: &[0x6a4a36, 0x3a2c26],
    acc: &[0xeadcb8, 0xb0603e, MARINHO, 0xc89646],
    camisa: [1, 1, 1, 2, 5],
    pernas: [3, 0, 2],
    acess: [2, 0, 1, 2, 1, 0, 1, 5],
    cabelo_tipo: [1, 3, 2, 1, 1, 1],
};

/// A paleta do lugar (Rivera e a casa usam a de Rivera).
fn paleta_do(lugar: &str) -> &'static Paleta {
    match lugar {
        "praia" => &PRAIA,
        "pantano" => &PANTANO,
        "deserto" => &DESERTO,
        _ => &RIVERA,
    }
}

/// O sorteio de uma pessoa com as cores e os pesos da região.
fn sortear(d: &mut Dado, pal: &Paleta) -> Pecas {
    use Acc::*;
    use Cabelo::*;
    use Camisa::*;
    let w = &pal.cabelo_tipo;
    let pele = d.pick(pal.pele);
    let cabelo = d.weighted(&[
        (Espetado, w[0]),
        (Curto, w[1]),
        (Comprido, w[2]),
        (Coque, w[3]),
        (Franja, w[4]),
        (Careca, w[5]),
    ]);
    let cab_c = d.pick(pal.cabelo);
    let w = &pal.camisa;
    let camisa = d.weighted(&[
        (Lisa, w[0]),
        (Jaqueta, w[1]),
        (Regata, w[2]),
        (Colete, w[3]),
        (Vestido, w[4]),
    ]);
    let cam_c = d.other(pal.roupa, &[pele]);
    let w = &pal.pernas;
    let pernas = if camisa == Vestido {
        Pernas::Saia
    } else {
        d.weighted(&[(Pernas::Calca, w[0]), (Pernas::Bermuda, w[1]), (Pernas::Saia, w[2])])
    };
    let per_c = d.other(pal.calca, &[cam_c]);
    let sapato = d.pick(pal.sapato);
    let w = &pal.acess;
    let acc = d.weighted(&[
        (Nada, w[0]),
        (Bone, w[1]),
        (Chapeu, w[2]),
        (Bolsa, w[3]),
        (Cachecol, w[4]),
        (Oculos, w[5]),
        (Bengala, w[6]),
        (Lenco, w[7]),
    ]);
    let acc_c = d.other(pal.acc, &[cam_c, cab_c]);
    Pecas {
        pele,
        cabelo,
        cab_c,
        camisa,
        cam_c,
        pernas,
        per_c,
        sapato,
        acc,
        acc_c,
        crianca: false,
    }
}

/// A roupa do papel por cima do sorteio (só o que identifica o papel; o
/// resto continua sorteado).
fn vestir(p: &mut Pecas, papel: &str, d: &mut Dado) {
    use Acc::*;
    use Cabelo::*;
    use Camisa::*;
    let moeda = d.f() < 0.5;
    let roupa = |p: &mut Pecas,
                 cam: Camisa,
                 cam_c: u32,
                 pernas: Option<(Pernas, u32)>,
                 acc: Acc,
                 acc_c: u32| {
        p.camisa = cam;
        p.cam_c = cam_c;
        if cam == Vestido {
            p.pernas = Pernas::Saia;
        } else if let Some((pe, c)) = pernas {
            p.pernas = pe;
            p.per_c = c;
        } else if p.pernas == Pernas::Saia && moeda {
            p.pernas = Pernas::Calca;
        }
        p.acc = acc;
        p.acc_c = acc_c;
    };
    let base = papel.trim_end_matches(|c: char| c.is_ascii_digit());
    match base {
        "guarda_portao" | "guarda_prefeitura" | "guarda_lirios" => {
            roupa(
                p,
                Jaqueta,
                MARINHO,
                Some((Pernas::Calca, MARINHO)),
                Bone,
                AZUL,
            );
            p.cabelo = Curto;
        }
        "prefeito" => {
            roupa(
                p,
                Colete,
                ROXO,
                Some((Pernas::Calca, ROXO_E)),
                Chapeu,
                MARINHO,
            );
        }
        "secretaria" => {
            roupa(p, Vestido, ROSADO, None, Oculos, MARINHO);
            p.cabelo = Coque;
        }
        "jardineiro" => roupa(
            p,
            Lisa,
            PETROLEO,
            Some((Pernas::Bermuda, MARINHO)),
            Chapeu,
            CREME,
        ),
        "sacerdotisa" => {
            roupa(p, Vestido, CREME, None, Nada, CREME);
            p.cabelo = Comprido;
        }
        "bibliotecario" => roupa(
            p,
            Colete,
            PETROLEO,
            Some((Pernas::Calca, MARINHO)),
            Oculos,
            MARINHO,
        ),
        "aprendiz" => roupa(p, Jaqueta, ROXO, None, Nada, CREME),
        "velho_da_luneta" => {
            roupa(
                p,
                Colete,
                AZUL,
                Some((Pernas::Calca, GASTO)),
                Bengala,
                BENGALA,
            );
            p.cabelo = Careca;
            p.cab_c = 0xc8c4b8;
        }
        "nobre" => {
            if d.f() < 0.5 {
                roupa(
                    p,
                    Vestido,
                    d.pick(&[ROSADO, ROXO, CREME]),
                    None,
                    Bolsa,
                    CREME,
                );
            } else {
                let a = d.pick(&[Chapeu, Bengala]);
                roupa(
                    p,
                    Jaqueta,
                    d.pick(&[ROXO, ROXO_E, MARINHO]),
                    Some((Pernas::Calca, ROXO_E)),
                    a,
                    MARINHO,
                );
            }
        }
        "mordomo" => {
            roupa(
                p,
                Jaqueta,
                MARINHO,
                Some((Pernas::Calca, MARINHO)),
                Nada,
                CREME,
            );
            p.cabelo = Curto;
        }
        "professora" => {
            roupa(p, Vestido, PETROLEO, None, Oculos, MARINHO);
            p.cabelo = Coque;
        }
        "crianca_rica" => {
            roupa(
                p,
                Colete,
                ROSADO,
                Some((Pernas::Bermuda, CREME)),
                Nada,
                CREME,
            );
            p.crianca = true;
        }
        "menino_de_rua" => {
            roupa(
                p,
                Regata,
                GASTO,
                Some((Pernas::Bermuda, TERRA)),
                Bone,
                ROXO_E,
            );
            p.crianca = true;
        }
        "catador" => roupa(p, Regata, TERRA, Some((Pernas::Calca, GASTO)), Bolsa, TERRA),
        "mendigo_sabe_tudo" => {
            roupa(
                p,
                Colete,
                GASTO,
                Some((Pernas::Calca, TERRA)),
                Bengala,
                BENGALA,
            );
            p.cabelo = Comprido;
            p.cab_c = 0xb8b0a0;
        }
        "lavadeira" => roupa(p, Vestido, AZUL, None, Lenco, CREME),
        // Vila do Cano (o esgoto): roupa gasta, remendada
        "mendigo_chefe" => {
            roupa(p, Jaqueta, TERRA, Some((Pernas::Calca, GASTO)), Chapeu, TERRA);
            p.cabelo = Comprido;
            p.cab_c = 0x9a9488;
        }
        "mendigo_cozinheira" => roupa(p, Vestido, GASTO, None, Lenco, TERRA),
        "mendigo_musico" => roupa(p, Colete, ROXO_E, Some((Pernas::Calca, TERRA)), Cachecol, ROSADO),
        "mendigo_velha" => {
            roupa(p, Vestido, ROSADO, None, Bengala, BENGALA);
            p.cabelo = Coque;
            p.cab_c = 0xd8d4cc;
        }
        "mendigo_menino" => {
            roupa(p, Regata, TERRA, Some((Pernas::Bermuda, GASTO)), Bone, PETROLEO);
            p.crianca = true;
        }
        "mendigo_contador" => roupa(p, Lisa, GASTO, Some((Pernas::Calca, TERRA)), Oculos, BENGALA),
        "curandeira" => {
            roupa(p, Vestido, ROXO_E, None, Bolsa, ROSADO);
            p.cabelo = Comprido;
        }
        "contrabandista" => roupa(
            p,
            Jaqueta,
            MARINHO,
            Some((Pernas::Calca, GASTO)),
            Chapeu,
            GASTO,
        ),
        "padaria" => roupa(p, Lisa, CREME, None, Lenco, ROSADO),
        "mercearia" => roupa(p, Colete, PETROLEO, None, Nada, CREME),
        "taverna" => roupa(
            p,
            Colete,
            ROXO_E,
            Some((Pernas::Calca, MARINHO)),
            Nada,
            CREME,
        ),
        "garcom" => roupa(
            p,
            Lisa,
            CREME,
            Some((Pernas::Calca, MARINHO)),
            Cachecol,
            ROXO,
        ),
        "peixaria" => roupa(
            p,
            Regata,
            AZUL,
            Some((Pernas::Bermuda, MARINHO)),
            Bone,
            CREME,
        ),
        "alfaiate" => roupa(p, Jaqueta, ROSADO, None, Oculos, MARINHO),
        "boticario" => roupa(p, Vestido, PETROLEO, None, Bolsa, ROSADO),
        "loja_moveis" => roupa(p, Lisa, ROXO, None, Nada, CREME),
        "correio" => roupa(
            p,
            Jaqueta,
            AZUL,
            Some((Pernas::Calca, MARINHO)),
            Bolsa,
            ROSADO,
        ),
        "banco" => roupa(
            p,
            Jaqueta,
            MARINHO,
            Some((Pernas::Calca, MARINHO)),
            Oculos,
            MARINHO,
        ),
        "ferreiro" => {
            roupa(p, Regata, TERRA, Some((Pernas::Calca, GASTO)), Nada, CREME);
            p.cabelo = d.pick(&[Careca, Curto]);
        }
        "serralheiro" => roupa(p, Colete, GASTO, None, Bone, PETROLEO),
        "moleiro" => roupa(p, Lisa, CREME, Some((Pernas::Calca, TERRA)), Chapeu, CREME),
        "inventor" => {
            roupa(p, Jaqueta, PETROLEO, None, Oculos, MARINHO);
            p.cabelo = Espetado;
        }
        "minerador" => roupa(
            p,
            Regata,
            GASTO,
            Some((Pernas::Calca, TERRA)),
            Bone,
            0xe0be66,
        ),
        "pescador" => roupa(
            p,
            Regata,
            d.pick(&[AZUL, CREME]),
            Some((Pernas::Bermuda, PETROLEO)),
            Chapeu,
            CREME,
        ),
        "barqueiro" => roupa(p, Lisa, AZUL, Some((Pernas::Calca, MARINHO)), Chapeu, CREME),
        "cocheiro" => roupa(p, Jaqueta, TERRA, None, Chapeu, MARINHO),
        "feirante" => {
            let a = d.pick(&[Lenco, Chapeu, Nada, Bolsa]);
            let c = d.other(&ACC, &[p.cam_c]);
            p.acc = a;
            p.acc_c = c;
        }
        "dona_da_horta" => roupa(p, Vestido, d.pick(&[ROSADO, AZUL]), None, Chapeu, CREME),
        "coveiro" => roupa(
            p,
            Jaqueta,
            GASTO,
            Some((Pernas::Calca, MARINHO)),
            Chapeu,
            MARINHO,
        ),
        "cartomante" => {
            roupa(p, Vestido, ROXO, None, Lenco, ROXO_E);
        }
        "mercador_deserto" => roupa(p, Vestido, 0xc89646, None, Lenco, 0xeadcb8),
        // Papéis das vilas: só cores da paleta da região (regioes.py).
        // Deserto: túnica e lenço cor de areia.
        "aguadeiro" => roupa(p, Regata, 0xeadcb8, Some((Pernas::Calca, 0x8a5a3a)), Chapeu, 0xc89646),
        "tecela" => roupa(p, Vestido, d.pick(&[0xb0603e, MARINHO]), None, Lenco, 0xeadcb8),
        "anciao_do_deserto" => {
            roupa(p, Vestido, 0xeadcb8, None, Bengala, BENGALA);
            p.cabelo = Careca;
        }
        "guarda_caravana" => roupa(p, Colete, 0xc89646, Some((Pernas::Calca, 0x6a4a36)), Lenco, 0xb0603e),
        "oleira" => roupa(p, Vestido, 0xb0603e, None, Lenco, 0xeadcb8),
        "morador_deserto" => roupa(p, d.pick(&[Vestido, Colete]), d.pick(&[0xeadcb8, 0xd8c08e, 0xc89646]), Some((Pernas::Calca, 0x8a5a3a)), Lenco, d.pick(&[0xb0603e, MARINHO, 0xeadcb8])),
        // Praia: roupa leve e clara, regata, bermuda, chapéu e boné.
        "pescadora" => roupa(p, Regata, AZUL, Some((Pernas::Bermuda, PETROLEO)), Chapeu, 0xe0be66),
        "rendeira" => roupa(p, Vestido, 0xecdfb8, None, Chapeu, 0xe0be66),
        "salva_vidas" => roupa(p, Regata, 0xd4786a, Some((Pernas::Bermuda, 0xd4786a)), Bone, 0xecdfb8),
        "menina_das_conchas" => roupa(p, Vestido, ROSADO, None, Chapeu, 0xe0be66),
        "velho_do_mar" => {
            roupa(p, Lisa, 0x6fb0b0, Some((Pernas::Bermuda, 0x4f7fa8)), Chapeu, 0xecdfb8);
            p.cabelo = Careca;
        }
        "peixeira" => roupa(p, Vestido, 0x6fb0b0, None, Chapeu, 0xe0be66),
        "morador_praia" => roupa(p, d.pick(&[Regata, Lisa]), d.pick(&[0xecdfb8, 0x6fb0b0, 0xe0be66, 0xd4786a]), Some((Pernas::Bermuda, d.pick(&[0x4f7fa8, PETROLEO]))), d.pick(&[Chapeu, Bone, Oculos]), 0xe0be66),
        // Pântano: roupa musgo e terra, botas, chapéu e bengala.
        "ribeirinho" => roupa(p, Jaqueta, 0x4f5e3c, Some((Pernas::Calca, 0x3e3428)), Chapeu, 0x8a7a5a),
        "erveira" => roupa(p, Vestido, 0x6e6a44, None, Bengala, BENGALA),
        "pescador_brejo" => roupa(p, Colete, 0x8a7a5a, Some((Pernas::Calca, 0x4a4e56)), Chapeu, 0x3e3428),
        "barqueira" => roupa(p, Jaqueta, 0x586470, Some((Pernas::Calca, 0x5e4636)), Chapeu, 0x6e6a44),
        "morador_brejo" => roupa(p, d.pick(&[Jaqueta, Colete, Lisa]), d.pick(&[0x4f5e3c, 0x6e6a44, 0x5e4636, 0x586470]), Some((Pernas::Calca, d.pick(&[0x3e3428, 0x4a4e56]))), d.pick(&[Chapeu, Nada, Bengala]), 0x8a7a5a),
        "palhaco" => roupa(
            p,
            Jaqueta,
            0xd4786a,
            Some((Pernas::Calca, 0xe0be66)),
            Chapeu,
            AZUL,
        ),
        _ => {}
    }
    // Lenço cobre o cabelo inteiro, então o corte não importa.
}

// --- Desenho (a mesma ordem de esboco1.py) -------------------------------

struct Spr(Vec<(i32, i32, u32)>);

impl Spr {
    fn put(&mut self, x: i32, y: i32, c: u32) {
        if let Some(p) = self.0.iter_mut().find(|p| p.0 == x && p.1 == y) {
            p.2 = c;
        } else {
            self.0.push((x, y, c));
        }
    }
    fn rect(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, c: u32) {
        for y in y0..=y1 {
            for x in x0..=x1 {
                self.put(x, y, c);
            }
        }
    }
}

fn dark(c: u32) -> u32 {
    let f = |v: u32| ((v as f64) * 0.78) as u32;
    f(c >> 16 & 255) << 16 | f(c >> 8 & 255) << 8 | f(c & 255)
}

fn head(s: &mut Spr, n: &Pecas, dy: i32) {
    let (k, h) = (n.pele, n.cab_c);
    s.rect(2, 2 + dy, 5, 5 + dy, k);
    match n.cabelo {
        Cabelo::Espetado => {
            for x in [2, 4, 5] {
                s.put(x, dy, h);
            }
            s.rect(2, 1 + dy, 5, 1 + dy, h);
            s.put(2, 2 + dy, h);
            s.put(2, 3 + dy, h);
            s.put(5, 2 + dy, h);
        }
        Cabelo::Curto => {
            s.rect(2, 1 + dy, 5, 1 + dy, h);
            s.put(2, 2 + dy, h);
        }
        Cabelo::Comprido => {
            s.rect(2, 1 + dy, 5, 1 + dy, h);
            s.rect(1, 2 + dy, 2, 6 + dy, h);
            s.put(5, 2 + dy, h);
        }
        Cabelo::Coque => {
            s.rect(1, dy, 2, dy, h);
            s.rect(2, 1 + dy, 5, 1 + dy, h);
            s.put(2, 2 + dy, h);
        }
        Cabelo::Franja => {
            s.rect(2, 1 + dy, 5, 1 + dy, h);
            s.put(2, 2 + dy, h);
            s.put(4, 2 + dy, h);
            s.put(5, 2 + dy, h);
        }
        Cabelo::Careca => {}
    }
    let c = n.acc_c;
    match n.acc {
        Acc::Bone => {
            s.rect(2, 1 + dy, 5, 1 + dy, c);
            s.put(3, dy, c);
            s.put(4, dy, c);
            s.put(6, 1 + dy, c);
        }
        Acc::Chapeu => {
            s.rect(2, -1 + dy, 5, dy, c);
            s.rect(1, 1 + dy, 6, 1 + dy, c);
        }
        Acc::Oculos => {
            s.put(4, 3 + dy, MARINHO);
            s.put(5, 3 + dy, MARINHO);
        }
        Acc::Lenco => {
            s.rect(2, dy, 5, 1 + dy, c);
            s.rect(1, 1 + dy, 2, 5 + dy, c);
            s.put(1, 6 + dy, c);
        }
        _ => {}
    }
    s.rect(3, 6 + dy, 4, 6 + dy, dark(k));
}

fn torso(s: &mut Spr, n: &Pecas, dy: i32, arm_l: i32, arm_r: i32) {
    let (k, c) = (n.pele, n.cam_c);
    s.rect(2, 7 + dy, 5, 11 + dy, c);
    let faixa = if c != CREME { CREME } else { AZUL };
    match n.camisa {
        Camisa::Jaqueta => s.rect(4, 8 + dy, 4, 11 + dy, faixa),
        Camisa::Colete => s.rect(3, 8 + dy, 4, 11 + dy, faixa),
        _ => {}
    }
    for (x, off) in [(1, arm_l), (6, arm_r)] {
        let (top, bot) = (8 + dy + off, 11 + dy + off);
        match n.camisa {
            Camisa::Regata | Camisa::Colete => s.rect(x, top, x, bot, k),
            Camisa::Lisa => {
                s.rect(x, top, x, top + 1, c);
                s.rect(x, top + 2, x, bot, k);
            }
            _ => {
                s.rect(x, top, x, bot - 1, c);
                s.put(x, bot, k);
            }
        }
    }
    if n.acc == Acc::Cachecol {
        s.rect(2, 7 + dy, 5, 7 + dy, n.acc_c);
        s.put(2, 8 + dy, n.acc_c);
    }
    if n.acc == Acc::Bolsa {
        let a = n.acc_c;
        s.put(5, 7 + dy, a);
        s.put(4, 8 + dy, a);
        s.put(3, 9 + dy, a);
        s.rect(1, 10 + dy, 2, 11 + dy, a);
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Passo {
    Parado,
    AbreA,
    AbreB,
    Junto,
}

fn legs(s: &mut Spr, n: &Pecas, top: i32, kind: Passo) {
    let (c, k, sh) = (n.per_c, n.pele, n.sapato);
    let saia = n.pernas == Pernas::Saia || n.camisa == Camisa::Vestido;
    let (leg, first) = if saia {
        let sc = if n.camisa == Camisa::Vestido {
            n.cam_c
        } else {
            c
        };
        s.rect(2, top, 5, top, sc);
        s.rect(1, top + 1, 6, top + 1, sc);
        (k, top + 2)
    } else {
        s.rect(2, top, 5, top, c);
        (if n.pernas == Pernas::Bermuda { k } else { c }, top + 1)
    };
    let col = |x: i32, a: i32| (a..16).map(move |y| (x, y));
    let cols: Vec<Vec<(i32, i32)>> = match kind {
        Passo::Parado => vec![col(2, first).collect(), col(5, first).collect()],
        Passo::Junto => vec![col(3, first).collect(), col(4, first).collect()],
        Passo::AbreA => vec![
            std::iter::once((2, first))
                .chain(col(1, first + 1))
                .collect(),
            col(5, first).collect(),
        ],
        Passo::AbreB => vec![
            col(2, first).collect(),
            std::iter::once((5, first))
                .chain(col(6, first + 1))
                .collect(),
        ],
    };
    for perna in cols {
        for (x, y) in perna {
            if y == 15 {
                s.put(x, y, sh);
            } else if n.pernas == Pernas::Bermuda && !saia && y == first && leg != c {
                s.put(x, y, c);
            } else {
                s.put(x, y, leg);
            }
        }
    }
    if n.acc == Acc::Bengala {
        s.rect(7, 10, 7, 15, BENGALA);
        s.put(6, 10, BENGALA);
    }
}

/// As poses: (dy do corpo, braço esquerdo, braço direito, pernas).
const POSES: [(i32, i32, i32, Passo); 6] = [
    (0, 0, 0, Passo::Parado),
    (1, 0, 0, Passo::Parado),
    (0, -1, 0, Passo::AbreA),
    (-1, 0, 0, Passo::Junto),
    (0, 0, -1, Passo::AbreB),
    (-1, 0, 0, Passo::Junto),
];
const PARADO: [usize; 4] = [0, 0, 1, 1];
const ANDA: [usize; 4] = [2, 3, 4, 5];

/// Um quadro: pixels (x de 0 a 7, y <= 0 com 0 na linha dos pés).
fn quadro(n: &Pecas, pose: usize) -> Vec<(i8, i8, u32)> {
    let (dy, al, ar, lk) = POSES[pose];
    let mut s = Spr(Vec::with_capacity(90));
    legs(&mut s, n, 12 + dy, lk);
    torso(&mut s, n, dy, al, ar);
    head(&mut s, n, dy);
    s.0.into_iter()
        .filter_map(|(x, y, c)| {
            let mut y = y - 15;
            if n.crianca {
                // Criança: tira uma linha do tronco e uma das pernas.
                if y == -7 || y == -2 {
                    return None;
                }
                if y < -7 {
                    y += 2;
                } else if y < -2 {
                    y += 1;
                }
            }
            Some((x as i8, y as i8, c))
        })
        .collect()
}

// --- Quem é quem -----------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Jeito {
    /// Fica no lugar (balcão, barraca, guarda).
    Fixo,
    /// Anda um pouco em volta de casa.
    Calmo,
    /// Anda bastante pelo bairro.
    Andarilho,
    /// Passante: atravessa a cidade.
    Passante,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum JeitoGato {
    /// Dorme quase sempre.
    Dorminhoco,
    /// Fica sentado no lugar (se lambe, deita).
    Sentado,
    /// Passeia em volta.
    Passeador,
    /// Anda atrás do chefe do bando (índice em `Povo::gente`).
    Bando(usize),
}

#[derive(Clone, Debug)]
pub enum Tipo {
    Npc {
        quadros: Vec<Vec<(i8, i8, u32)>>,
        jeito: Jeito,
    },
    Gato {
        pal: [u32; 3],
        jeito: JeitoGato,
    },
}

/// O que um gato está fazendo parado.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pose {
    Senta,
    Deita,
    Lambe,
    Dorme,
}

#[derive(Clone, Debug)]
pub struct Pessoa {
    /// Nome do ponto no mapa (npc_padaria, gato_de_rua2, passante7).
    pub id: String,
    /// Como aparece na fala ("Padeira", "Gato de rua").
    pub nome: String,
    pub fala: &'static str,
    pub tipo: Tipo,
    pub x: f64,
    pub y: f64,
    pub home: (f64, f64),
    pub face: i32,
    alvo: Option<(f64, f64)>,
    espera: f64,
    raio: f64,
    vel: f64,
    passo: f64,
    pub clock: f64,
    pub pose: Pose,
    preso: f64,
    /// O Prismo está do lado (para, olha e mostra o balão).
    pub perto: bool,
}

/// Distância em que o NPC repara no Prismo.
const PERTO: f64 = 30.0;
/// Distância para conversar com a tecla de ação.
pub const CONVERSA: f64 = 34.0;
/// Quantos passantes além dos NPCs com papel.
pub const PASSANTES: usize = 40;

fn nome_e_fala(papel: &str) -> (&'static str, &'static str) {
    let base = papel.trim_end_matches(|c: char| c.is_ascii_digit());
    match base {
        "prefeito" => (
            "Prefeito",
            "Rivera nunca esteve tão bem. Não ligue para o barulho no porão.",
        ),
        "secretaria" => (
            "Secretária",
            "O prefeito não recebe gatos. Nem com hora marcada.",
        ),
        "guarda_prefeitura" => (
            "Guarda",
            "Ninguém passa sem ordem do prefeito. Nem você, bichano.",
        ),
        "jardineiro" => (
            "Jardineiro",
            "Esse poço do jardim? O prefeito proibiu de mexer. Estranho.",
        ),
        "sacerdotisa" => (
            "Sacerdotisa",
            "Os cristais brilham mais quando o relógio da torre para.",
        ),
        "bibliotecario" => (
            "Bibliotecário",
            "Shhh. Tem um quadro aqui com um horário esquisito.",
        ),
        "aprendiz" => (
            "Aprendiz",
            "Um dia vou ler todos os livros da biblioteca. Um dia.",
        ),
        "velho_da_luneta" => (
            "Velho da luneta",
            "Da luneta eu vejo um X pintado num telhado lá na Baixada.",
        ),
        "nobre" => ("Nobre", "Gatos de rua aqui no Alto dos Lírios? Que coisa."),
        "mordomo" => (
            "Mordomo",
            "A patroa adora gatos. Mas só os de raça, infelizmente.",
        ),
        "professora" => (
            "Professora",
            "Na academia ensinamos esgrima. Você parece levar jeito.",
        ),
        "guarda_lirios" => (
            "Guarda",
            "O Alto dos Lírios é só para moradores. Circulando.",
        ),
        "crianca_rica" => ("Criança", "Gatinho! Mamãe, posso levar ele pra casa?"),
        "ferreiro" => (
            "Ferreiro",
            "Se precisar de uma espada melhor, já sabe onde me achar.",
        ),
        "serralheiro" => (
            "Serralheiro",
            "Grade enferrujada no esgoto? Só com a ferramenta certa.",
        ),
        "moleiro" => (
            "Moleiro",
            "As comportas do moinho mandam água pra cidade toda.",
        ),
        "minerador" => (
            "Minerador",
            "A mina velha foi fechada com tábuas. Tem coisa lá dentro.",
        ),
        "inventor" => (
            "Inventor",
            "Você viu um robozinho por aí? Ele fugiu de novo!",
        ),
        "padaria" => (
            "Padeira",
            "Pão quentinho! E o gato da padaria vive sumindo pelos telhados.",
        ),
        "mercearia" => (
            "Merceeiro",
            "Frutas frescas, sacos de farinha... e nada de peixe aqui.",
        ),
        "taverna" => (
            "Taverneiro",
            "Na taverna se ouve de tudo. Quase tudo é mentira.",
        ),
        "garcom" => ("Garçom", "Mesa pra um? Desculpa, gatos só no balcão."),
        "peixaria" => (
            "Peixeiro",
            "Peixe do cais, fresquinho. Sei que você quer um.",
        ),
        "alfaiate" => (
            "Alfaiate",
            "Uma capinha sob medida? Pra você faço desconto.",
        ),
        "boticario" => ("Boticária", "Ervas e poções. Essa aqui é boa pra arranhão."),
        "loja_moveis" => (
            "Moveleiro",
            "Móveis novos pro seu quarto! Venha ver quando quiser.",
        ),
        "correio" => (
            "Carteiro",
            "Carta pra prefeitura, carta pro banco... sempre os dois.",
        ),
        "banco" => (
            "Banqueiro",
            "O cofre é o lugar mais seguro da cidade. Por cima, pelo menos.",
        ),
        "cartomante" => (
            "Cartomante",
            "Vejo água onde não há água. E uma porta embaixo dela.",
        ),
        "feirante" => (
            "Feirante",
            "Olha a feira! Repara nas cores das barracas, freguês.",
        ),
        "coveiro" => (
            "Coveiro",
            "Tem uma lápide fora do lugar. Juro que não fui eu.",
        ),
        "dona_da_horta" => (
            "Dona da horta",
            "Cuidado com as galinhas, que elas não gostam de gato.",
        ),
        "vizinho" | "vizinha" => ("Vizinho", "Bom dia! Você é o gatinho da casa nova?"),
        "guarda_portao" => (
            "Guarda do portão",
            "Pra lá do portão é floresta. Cuidado com os monstros.",
        ),
        "cocheiro" => ("Cocheiro", "Os cavalos estão descansando. Volte outro dia."),
        "mercador_deserto" => (
            "Mercador do deserto",
            "Coisas raras de terras distantes. Olhe à vontade.",
        ),
        "aguadeiro" => ("Aguadeiro", "Água fresca do oásis! Quem nada lá volta limpinho."),
        "tecela" => ("Tecelã", "Esses panos aguentam o sol do meio-dia. Bonito, né?"),
        "anciao_do_deserto" => (
            "Ancião",
            "As ruínas lá de cima eram uma cidade como a nossa, há muito tempo.",
        ),
        "guarda_caravana" => (
            "Guarda da caravana",
            "No vale dos ossos, ande rápido e não olhe para trás.",
        ),
        "oleira" => ("Oleira", "Cada jarro desses guarda água por uma semana."),
        "morador_deserto" => ("Morador", "Bem-vindo à vila, gatinho. Aqui todo mundo se conhece."),
        "pescadora" => ("Pescadora", "O mar está calmo hoje. Bom dia para ir até as ilhas."),
        "rendeira" => ("Rendeira", "Cada renda leva uma semana. A paciência vem do mar."),
        "salva_vidas" => ("Salva-vidas", "Nadar até as ilhas pode, mas descanse na areia no caminho!"),
        "menina_das_conchas" => ("Menina", "Achei uma concha cor-de-rosa! Tem mais lá nas ilhas."),
        "velho_do_mar" => (
            "Velho do mar",
            "Na ilha mais longe tem um barco que o mar engoliu. Eu vi afundar.",
        ),
        "peixeira" => ("Peixeira", "Peixe fresquinho! Pra gato eu faço preço bom."),
        "morador_praia" => ("Morador", "Oi, gatinho! Aqui a gente vive do mar."),
        "ribeirinho" => ("Ribeirinho", "Ande pelas passarelas. Na água funda tem coisa que morde."),
        "erveira" => ("Erveira", "Essas ervas do brejo curam quase tudo. Quase."),
        "pescador_brejo" => ("Pescador", "Peixe de brejo é feio, mas é gostoso."),
        "barqueira" => ("Barqueira", "Quando a névoa baixa, nem eu acho o caminho de volta."),
        "morador_brejo" => ("Morador", "Pouca gente vem até aqui. Seja bem-vindo, gatinho."),
        "palhaco" => ("Palhaço", "O circo chegou! Mas o show é só à noite."),
        "pescador" => ("Pescador", "Peixe bom dá no fim da tarde. Quer um?"),
        "barqueiro" => ("Barqueiro", "Um dia levo você rio abaixo, até a praia."),
        "catador" => ("Catador", "O que é lixo pra eles é tesouro pra mim."),
        "lavadeira" => ("Lavadeira", "Cuidado com o varal! Acabei de estender tudo."),
        "menino_de_rua" => ("Menino", "Os gatos daqui andam em bando. Tenta acompanhar!"),
        "curandeira" => ("Curandeira", "Machucado? Eu cuido de bicho e de gente."),
        "mendigo_sabe_tudo" => (
            "Mendigo",
            "O chafariz seco esconde mais do que água, sabia?",
        ),
        "mendigo_chefe" => (
            "Hugo",
            "Bem-vindo à Vila do Cano. Aqui ninguém pergunta de onde você veio.",
        ),
        "mendigo_cozinheira" => (
            "Rosa",
            "Sopa de pedra de novo. Mas hoje tem um ossinho, quer?",
        ),
        "mendigo_musico" => (
            "Theo",
            "Eu toco pros ratos. Eles escutam melhor que o povo lá de cima.",
        ),
        "mendigo_velha" => (
            "Edith",
            "Eu morava na Rua das Flores. Desci atrás de um anel que caiu no ralo e fiquei.",
        ),
        "mendigo_menino" => (
            "Leo",
            "O galpão velho é dos gatos. Gente não entra, só gato.",
        ),
        "mendigo_contador" => (
            "Otis",
            "Já contei cada bueiro da cidade. Cada um solta uma luz diferente.",
        ),
        "contrabandista" => (
            "Contrabandista",
            "Não viu nada. Não ouviu nada. Os túneis não existem.",
        ),
        _ => ("Morador", "Bom dia!"),
    }
}

/// Passantes das vilas fora de Rivera: poucos, com fala do lugar.
const FALAS_DESERTO: [&str; 6] = [
    "Que calor! Vou descansar na sombra da palmeira.",
    "A caravana chega na lua cheia.",
    "Já nadou no oásis? A água é geladinha.",
    "Cuidado com os escorpiões perto das pedras.",
    "Oi, bichano! Veio de longe?",
    "Dizem que a areia esconde tesouros das ruínas.",
];

const FALAS_PRAIA: [&str; 6] = [
    "Que vento bom vem do mar!",
    "Já nadou até a ilha da torre?",
    "Cuidado com os caranguejos, eles beliscam.",
    "A maré hoje está mansinha.",
    "Oi, bichano! Quer um peixinho?",
    "Dizem que tem ruínas numa ilha lá longe.",
];

const FALAS_PANTANO: [&str; 5] = [
    "Esse barro gruda no pé que é uma beleza.",
    "Ouviu esse barulho? Deve ser só um sapo.",
    "Não saia da passarela, gatinho.",
    "A névoa da manhã esconde tudo por aqui.",
    "Na mata morta ninguém vai de noite.",
];

/// Quantos passantes e o que falam, conforme o lugar.
fn passantes_do(lugar: &str) -> (usize, &'static [&'static str]) {
    match lugar {
        "deserto" => (8, &FALAS_DESERTO),
        "praia" => (8, &FALAS_PRAIA),
        "pantano" => (6, &FALAS_PANTANO),
        "esgoto" => (0, &FALAS_PASSANTE),
        _ => (PASSANTES, &FALAS_PASSANTE),
    }
}

const FALAS_PASSANTE: [&str; 10] = [
    "Que dia bonito em Rivera!",
    "Você é o gatinho novo da cidade?",
    "Dizem que tem túneis embaixo da cidade.",
    "A feira da praça hoje está cheia.",
    "Já subiu a Escadaria Grande? Que vista!",
    "Ouvi o relógio da torre parar de novo.",
    "Oi, bichano!",
    "Estou atrasado! Licença, gatinho.",
    "O pão da padaria é o melhor da cidade.",
    "Na Baixada tem gato de rua pra todo lado.",
];

fn jeito_npc(papel: &str) -> Jeito {
    let base = papel.trim_end_matches(|c: char| c.is_ascii_digit());
    match base {
        "feirante" | "padaria" | "mercearia" | "taverna" | "peixaria" | "alfaiate"
        | "boticario" | "loja_moveis" | "banco" | "guarda_portao" | "guarda_prefeitura"
        | "guarda_lirios" | "secretaria" | "velho_da_luneta" | "mendigo_sabe_tudo" | "pescador"
        | "barqueiro" | "ferreiro" | "cartomante" | "mercador_deserto" | "aguadeiro"
        | "tecela" | "oleira" | "guarda_caravana" | "peixeira" | "rendeira" | "salva_vidas"
        | "erveira" | "mendigo_cozinheira" | "mendigo_musico" | "mendigo_contador" => Jeito::Fixo,
        "correio" | "menino_de_rua" | "catador" | "crianca_rica" | "jardineiro" | "garcom"
        | "contrabandista" | "aprendiz" => Jeito::Andarilho,
        _ => Jeito::Calmo,
    }
}

/// Pelagem e jeito de cada gato da cidade.
fn gato(nome: &str) -> (&'static str, [u32; 3], JeitoGato) {
    const LARANJA: [u32; 3] = [0xe8893f; 3];
    const CINZA: [u32; 3] = [0x8c95a3; 3];
    const PRETO: [u32; 3] = [0x2a2c4e; 3];
    const BRANCO: [u32; 3] = [0xfbf7ee; 3];
    const TRICOLOR: [u32; 3] = [0xfbf7ee, 0x2e2a2c, 0xb5652a];
    const CREME_G: [u32; 3] = [0xe7c48e; 3];
    const AMARELO: [u32; 3] = [0xf2b84b; 3];
    const MARROM: [u32; 3] = [0x8a6248; 3];
    match nome {
        "de_rua1" => ("Chefe do bando", PRETO, JeitoGato::Passeador),
        "de_rua2" => ("Gato de rua", CINZA, JeitoGato::Bando(0)),
        "de_rua3" => ("Gato de rua", MARROM, JeitoGato::Bando(0)),
        "de_rua4" => ("Gato de rua", TRICOLOR, JeitoGato::Bando(0)),
        "de_rua5" => ("Gato de rua", LARANJA, JeitoGato::Bando(0)),
        "de_mansao1" => ("Gato de mansão", BRANCO, JeitoGato::Sentado),
        "de_mansao2" => ("Gato de mansão", CREME_G, JeitoGato::Sentado),
        "da_padaria" => ("Gato da padaria", AMARELO, JeitoGato::Sentado),
        "do_cais" => ("Gato do cais", CINZA, JeitoGato::Passeador),
        "da_biblioteca" => ("Gato da biblioteca", PRETO, JeitoGato::Dorminhoco),
        "do_prefeito" => ("Gato do prefeito", LARANJA, JeitoGato::Dorminhoco),
        "praca1" => ("Gato da praça", TRICOLOR, JeitoGato::Passeador),
        "praca2" => ("Gato da praça", CREME_G, JeitoGato::Passeador),
        "do_telhado" => ("Gato do telhado", MARROM, JeitoGato::Sentado),
        // A gangue do galpão abandonado, embaixo da cidade
        "gangue1" => ("Gato da gangue", CINZA, JeitoGato::Dorminhoco),
        "gangue2" => ("Gato da gangue", LARANJA, JeitoGato::Sentado),
        "gangue3" => ("Gato da gangue", TRICOLOR, JeitoGato::Passeador),
        "gangue4" => ("Gato da gangue", BRANCO, JeitoGato::Dorminhoco),
        "gangue5" => ("Gato da gangue", MARROM, JeitoGato::Sentado),
        "gangue6" => ("Gato da gangue", CREME_G, JeitoGato::Passeador),
        _ => ("Gato", CINZA, JeitoGato::Passeador),
    }
}

/// O que o gato "diz" (os da gangue têm fala própria).
fn fala_do_gato(nome: &str, jeito: JeitoGato) -> &'static str {
    match nome {
        "gangue1" => "Zzz... (dorme em cima de um cano morno)",
        "gangue2" => "Fssst! Isso aqui é território da gangue.",
        "gangue3" => "Miau! (aponta o focinho pro lado da toca dos ratos)",
        "gangue4" => "Prrr... (ronrona no papelão quentinho)",
        "gangue5" => "Mrrau. (não tira o olho de você)",
        "gangue6" => "Mrrp? (cheira o seu cheiro de rua)",
        _ => fala_gato(jeito),
    }
}

fn fala_gato(jeito: JeitoGato) -> &'static str {
    match jeito {
        JeitoGato::Dorminhoco => "Zzz... (nem abriu o olho)",
        JeitoGato::Sentado => "Mrrr. (te olha de cima a baixo)",
        JeitoGato::Passeador => "Miau! (cheira o seu focinho)",
        JeitoGato::Bando(_) => "Fssst! (o bando não gosta de estranho)",
    }
}

// --- Andando ------------------------------------------------------------

/// Um ponto livre perto de (x, y), procurando em anéis.
pub fn livre_perto(room: &Room, x: f64, y: f64, max: f64) -> Option<(f64, f64)> {
    if room.open_at(x.round() as i32, y.round() as i32) {
        return Some((x, y));
    }
    let mut r = 3.0;
    while r <= max {
        let n = ((r * 0.8) as i32).max(6);
        for k in 0..n {
            let a = k as f64 / n as f64 * std::f64::consts::TAU;
            let (px, py) = (x + r * a.cos(), y + r * a.sin());
            if room.open_at(px.round() as i32, py.round() as i32) {
                return Some((px, py));
            }
        }
        r += 3.0;
    }
    None
}

/// Dá para ir em linha reta de a até b?
fn caminho_livre(room: &Room, a: (f64, f64), b: (f64, f64)) -> bool {
    let d = (b.0 - a.0).hypot(b.1 - a.1);
    let n = (d / 3.0).ceil().max(1.0) as i32;
    (1..=n).all(|i| {
        let t = i as f64 / n as f64;
        room.open_at(
            (a.0 + (b.0 - a.0) * t).round() as i32,
            (a.1 + (b.1 - a.1) * t).round() as i32,
        )
    })
}

impl Pessoa {
    fn new(
        id: String,
        nome: String,
        fala: &'static str,
        tipo: Tipo,
        x: f64,
        y: f64,
        d: &mut Dado,
    ) -> Pessoa {
        let (raio, vel) = match &tipo {
            Tipo::Npc { jeito, .. } => match jeito {
                Jeito::Fixo => (14.0, 16.0),
                Jeito::Calmo => (70.0, 20.0),
                Jeito::Andarilho => (180.0, 24.0),
                Jeito::Passante => (420.0, d.range(24.0, 32.0)),
            },
            Tipo::Gato { jeito, .. } => match jeito {
                JeitoGato::Dorminhoco => (0.0, 0.0),
                JeitoGato::Sentado => (24.0, 30.0),
                JeitoGato::Passeador => (110.0, 34.0),
                JeitoGato::Bando(_) => (400.0, 38.0),
            },
        };
        let pose = match &tipo {
            Tipo::Gato {
                jeito: JeitoGato::Dorminhoco,
                ..
            } => Pose::Dorme,
            _ => Pose::Senta,
        };
        Pessoa {
            id,
            nome,
            fala,
            tipo,
            x,
            y,
            home: (x, y),
            face: if d.f() < 0.5 { 1 } else { -1 },
            alvo: None,
            espera: d.range(0.0, 3.0),
            raio,
            vel,
            passo: 0.0,
            clock: d.range(0.0, 10.0),
            pose,
            preso: 0.0,
            perto: false,
        }
    }

    pub fn is_gato(&self) -> bool {
        matches!(self.tipo, Tipo::Gato { .. })
    }

    pub fn andando(&self) -> bool {
        self.alvo.is_some() && !self.perto
    }

    /// Escolhe para onde ir: um ponto livre, em linha reta, dentro do raio
    /// em volta de casa (ou em volta de `centro`, no bando).
    fn novo_alvo(&mut self, room: &Room, centro: (f64, f64), raio: f64) {
        for _ in 0..14 {
            let a = crate::rng::rnd() * std::f64::consts::TAU;
            let r = crate::rng::rnd_range(raio * 0.25, raio).max(8.0);
            let mut t = (centro.0 + r * a.cos(), centro.1 + r * a.sin() * 0.8);
            // Longe demais de casa: puxa de volta.
            if (t.0 - centro.0).hypot(t.1 - centro.1) > raio {
                t = centro;
            }
            let ok = room.open_at(t.0.round() as i32, t.1.round() as i32)
                && caminho_livre(room, (self.x, self.y), t);
            if ok && (t.0 - self.x).hypot(t.1 - self.y) > 6.0 {
                self.alvo = Some(t);
                return;
            }
        }
        self.espera = crate::rng::rnd_range(0.5, 1.5);
    }

    fn parar(&mut self, min: f64, max: f64) {
        self.alvo = None;
        self.espera = crate::rng::rnd_range(min, max);
        if self.is_gato() {
            let dorminhoco = matches!(
                self.tipo,
                Tipo::Gato {
                    jeito: JeitoGato::Dorminhoco,
                    ..
                }
            );
            self.pose = if dorminhoco {
                Pose::Dorme
            } else {
                let r = crate::rng::rnd();
                if r < 0.4 {
                    Pose::Senta
                } else if r < 0.65 {
                    Pose::Lambe
                } else if r < 0.9 {
                    Pose::Deita
                } else {
                    Pose::Dorme
                }
            };
        }
    }

    /// Anda até o alvo. Devolve false se bateu em algo.
    fn ir(&mut self, room: &Room, dt: f64) -> bool {
        let Some((tx, ty)) = self.alvo else {
            return true;
        };
        let (dx, dy) = (tx - self.x, ty - self.y);
        let d = dx.hypot(dy);
        if d < 1.5 {
            return true;
        }
        let k = (self.vel * dt).min(d) / d;
        let (nx, ny) = (self.x + dx * k, self.y + dy * k);
        if dx.abs() > 0.3 {
            self.face = if dx > 0.0 { 1 } else { -1 };
        }
        if !room.open_at(nx.round() as i32, ny.round() as i32) {
            return false;
        }
        self.passo += (nx - self.x).hypot(ny - self.y);
        self.x = nx;
        self.y = ny;
        true
    }

    fn chegou(&self) -> bool {
        self.alvo
            .map_or(true, |(tx, ty)| (tx - self.x).hypot(ty - self.y) < 1.5)
    }

    /// Um passo de tempo. `prismo`: onde o gato do jogador está (se alguém
    /// está jogando). `chefe`: a posição do chefe do bando.
    pub fn step(
        &mut self,
        room: &Room,
        prismo: Option<(f64, f64)>,
        chefe: Option<(f64, f64, bool)>,
        dt: f64,
    ) {
        self.clock += dt;
        // Perto do Prismo: para e olha para ele (o dorminhoco nem liga).
        let dorme = self.pose == Pose::Dorme && self.alvo.is_none();
        self.perto =
            !dorme && prismo.map_or(false, |(cx, cy)| (cx - self.x).hypot(cy - self.y) < PERTO);
        if self.perto {
            if let Some((cx, _)) = prismo {
                if (cx - self.x).abs() > 2.0 {
                    self.face = if cx > self.x { 1 } else { -1 };
                }
            }
            if self.is_gato() && self.alvo.is_some() {
                self.parar(1.0, 3.0);
                self.pose = Pose::Senta;
            }
            return;
        }
        if let Some((lx, ly, chefe_anda)) = chefe {
            // Bando: se o chefe se afasta, vai atrás; quando ele para, para
            // perto dele também.
            let longe = (lx - self.x).hypot(ly - self.y);
            if self.alvo.is_none() && (longe > 46.0 || (chefe_anda && longe > 28.0)) {
                self.espera = 0.0;
                self.novo_alvo(room, (lx, ly), 26.0);
                if self.alvo.is_some() {
                    self.vel = if longe > 90.0 { 62.0 } else { 40.0 };
                }
            }
        }
        if self.alvo.is_some() {
            if !self.ir(room, dt) {
                self.preso += dt;
                self.parar(0.6, 1.6);
            } else if self.chegou() {
                let (a, b) = match &self.tipo {
                    Tipo::Npc {
                        jeito: Jeito::Passante,
                        ..
                    } => (0.4, 2.5),
                    Tipo::Npc {
                        jeito: Jeito::Fixo, ..
                    } => (4.0, 10.0),
                    Tipo::Npc { .. } => (1.5, 6.0),
                    Tipo::Gato { .. } => (3.0, 9.0),
                };
                self.parar(a, b);
            }
            return;
        }
        if self.raio <= 0.0 || chefe.is_some() {
            return;
        }
        self.espera -= dt;
        if self.espera > 0.0 {
            return;
        }
        // Passante vai de um lugar a outro: o centro é onde está agora,
        // mas sem sair muito longe de onde nasceu.
        let centro = match &self.tipo {
            Tipo::Npc {
                jeito: Jeito::Passante,
                ..
            } => {
                let (hx, hy) = self.home;
                if (self.x - hx).hypot(self.y - hy) > self.raio {
                    self.home
                } else {
                    (self.x, self.y)
                }
            }
            _ => self.home,
        };
        let raio = match &self.tipo {
            Tipo::Npc {
                jeito: Jeito::Passante,
                ..
            } => 140.0,
            _ => self.raio,
        };
        self.novo_alvo(room, centro, raio);
    }

    /// Pixels em volta dos pés (dx, dy, cor), já na escala do mapa.
    pub fn pixels(&self, scale: i32) -> Vec<(i32, i32, u32)> {
        let s = scale.max(1);
        match &self.tipo {
            Tipo::Npc { quadros, .. } => {
                let i = if self.andando() {
                    ANDA[((self.passo / 5.0) as usize) % 4]
                } else {
                    PARADO[((self.clock / 0.45) as usize) % 4]
                };
                let mut out = Vec::with_capacity(quadros[i].len() * (s * s) as usize);
                for &(x, y, c) in &quadros[i] {
                    let x = if self.face < 0 {
                        7 - x as i32
                    } else {
                        x as i32
                    };
                    for yy in 0..s {
                        for xx in 0..s {
                            out.push(((x - 4) * s + xx, y as i32 * s + yy - (s - 1), c));
                        }
                    }
                }
                out
            }
            Tipo::Gato { pal, .. } => {
                let look = crate::casa::Look {
                    table: Table::simple(),
                    pal,
                    scale: s,
                };
                look.pixels(self.quadro_gato(), self.face)
            }
        }
    }

    fn quadro_gato(&self) -> &'static str {
        const WALK: [&str; 7] = [
            "r_walk2", "r_walk3", "r_walk4", "r_walk5", "r_walk6", "r_walk7", "r_walk8",
        ];
        const SLEEP: [&str; 4] = ["r_sleep9", "r_sleep10", "r_sleep11", "r_sleep10"];
        if self.andando() {
            return WALK[((self.passo / 42.0 * 7.0) as usize) % 7];
        }
        let t = self.clock;
        match self.pose {
            Pose::Senta => "r_walk1",
            Pose::Lambe => ["groom1", "groom2", "groom3", "groom2"][((t * 5.0) as usize) % 4],
            Pose::Deita => {
                if t % 4.0 < 0.5 {
                    "loaf2"
                } else {
                    "loaf"
                }
            }
            Pose::Dorme => SLEEP[((t / 0.7) as usize) % 4],
        }
    }

    /// Altura do desenho (pixels do mapa), para o balão ficar em cima.
    pub fn altura(&self, scale: i32) -> i32 {
        match &self.tipo {
            Tipo::Npc { quadros, .. } => {
                let top = quadros[0].iter().map(|p| p.1 as i32).min().unwrap_or(-15);
                (1 - top) * scale
            }
            Tipo::Gato { .. } => 12 * scale,
        }
    }
}

/// Todo mundo do mapa.
#[derive(Default)]
pub struct Povo {
    pub gente: Vec<Pessoa>,
}

impl Povo {
    /// Gente dos pontos `npc_*` e `gato_*` do mapa, mais os passantes (só
    /// em mapa que tem NPC). O gato secreto não aparece (ainda).
    pub fn do_mapa(room: &Room) -> Povo {
        let pal = paleta_do(room.data.name);
        let mut gente: Vec<Pessoa> = Vec::new();
        let pts = room.data.points;
        let mut chefe: Option<usize> = None;
        let mut bando: Vec<usize> = Vec::new();
        for &(n, x, y) in pts {
            let Some((x, y)) = livre_perto(room, x as f64, y as f64, 60.0) else {
                continue;
            };
            if let Some(papel) = n.strip_prefix("npc_") {
                let mut d = Dado::new(n, 1);
                let mut p = sortear(&mut d, pal);
                vestir(&mut p, papel, &mut d);
                let quadros = (0..POSES.len()).map(|i| quadro(&p, i)).collect();
                let (nome, fala) = nome_e_fala(papel);
                let tipo = Tipo::Npc {
                    quadros,
                    jeito: jeito_npc(papel),
                };
                gente.push(Pessoa::new(
                    n.to_string(),
                    nome.to_string(),
                    fala,
                    tipo,
                    x,
                    y,
                    &mut d,
                ));
            } else if let Some(g) = n.strip_prefix("gato_") {
                if g == "secreto" {
                    continue;
                }
                let mut d = Dado::new(n, 2);
                let (nome, pal, jeito) = gato(g);
                if g == "de_rua1" {
                    chefe = Some(gente.len());
                } else if matches!(jeito, JeitoGato::Bando(_)) {
                    bando.push(gente.len());
                }
                let tipo = Tipo::Gato { pal, jeito };
                gente.push(Pessoa::new(
                    n.to_string(),
                    nome.to_string(),
                    fala_do_gato(g, jeito),
                    tipo,
                    x,
                    y,
                    &mut d,
                ));
            }
        }
        // O bando segue o chefe (ou vira passeador, se não tem chefe).
        for i in bando {
            if let Tipo::Gato { jeito, .. } = &mut gente[i].tipo {
                *jeito = match chefe {
                    Some(c) => JeitoGato::Bando(c),
                    None => JeitoGato::Passeador,
                };
            }
            if chefe.is_none() {
                gente[i].raio = 110.0;
            }
        }
        // Passantes: nascem perto dos pontos da cidade (npc, gato, bicho).
        let lugares: Vec<(f64, f64)> = pts
            .iter()
            .filter(|p| {
                p.0.starts_with("npc_") || p.0.starts_with("bicho_") || p.0.starts_with("gato_")
            })
            .map(|p| (p.1 as f64, p.2 as f64))
            .collect();
        if gente.iter().any(|p| !p.is_gato()) && !lugares.is_empty() {
            let (quantos, falas) = passantes_do(room.data.name);
            for k in 0..quantos {
                let id = format!("passante{}", k + 1);
                let mut d = Dado::new(&id, 3);
                let (lx, ly) = lugares[(k * 7 + 3) % lugares.len()];
                let (ox, oy) = (d.range(-90.0, 90.0), d.range(-70.0, 70.0));
                let Some((x, y)) = livre_perto(room, lx + ox, ly + oy, 60.0) else {
                    continue;
                };
                let p = sortear(&mut d, pal);
                let quadros = (0..POSES.len()).map(|i| quadro(&p, i)).collect();
                let fala = falas[k % falas.len()];
                let tipo = Tipo::Npc {
                    quadros,
                    jeito: Jeito::Passante,
                };
                gente.push(Pessoa::new(
                    id,
                    "Passante".to_string(),
                    fala,
                    tipo,
                    x,
                    y,
                    &mut d,
                ));
            }
        }
        Povo { gente }
    }

    pub fn is_empty(&self) -> bool {
        self.gente.is_empty()
    }

    pub fn step(&mut self, room: &Room, prismo: Option<(f64, f64)>, dt: f64) {
        for i in 0..self.gente.len() {
            let chefe = match self.gente[i].tipo {
                Tipo::Gato {
                    jeito: JeitoGato::Bando(c),
                    ..
                } => self.gente.get(c).map(|l| (l.x, l.y, l.andando())),
                _ => None,
            };
            self.gente[i].step(room, prismo, chefe, dt);
        }
    }

    /// Quem está mais perto de (x, y), dentro de `max`.
    pub fn mais_perto(&self, x: f64, y: f64, max: f64) -> Option<usize> {
        self.gente
            .iter()
            .enumerate()
            .map(|(i, p)| (i, (p.x - x).hypot((p.y - y) * 1.3)))
            .filter(|p| p.1 < max)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|p| p.0)
    }
}
