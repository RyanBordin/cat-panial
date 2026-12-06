// Necessidades do gato: cada coisa que ele faz tem um motivo. Brincar,
// explorar, chamar atenção e se limpar são "barrinhas" de 0 a 1 que sobem com
// o tempo (mais rápido nos níveis agitados) e descem quando ele faz o que
// resolve. O sono continua sendo o `tired` do cérebro.
//
// As barrinhas não mandam sozinhas: elas mudam o peso de cada escolha, então
// o gato continua imprevisível, mas um gato entediado explora mais, um gato
// carente vem ficar perto de você e um gato que foi pego no colo se limpa.

use crate::rng::rnd;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Needs {
    /// Vontade de brincar (botes, caçar o ponteiro, a bolinha).
    pub play: f64,
    /// Curiosidade: vontade de ir para outros lugares e ver janelas novas.
    pub curiosity: f64,
    /// Carência: sobe enquanto ninguém dá atenção pra ele.
    pub attention: f64,
    /// Vontade de se limpar (sobe depois de ser pego, de brincar e ao acordar).
    pub groom: f64,
}

/// Quanto cada barrinha sobe por segundo, do nível 1 (preguiçoso) ao 5.
const PLAY_RATE: [f64; 5] = [
    1.0 / 900.0,
    1.0 / 420.0,
    1.0 / 200.0,
    1.0 / 120.0,
    1.0 / 80.0,
];
const CURIOSITY_RATE: [f64; 5] = [
    1.0 / 400.0,
    1.0 / 220.0,
    1.0 / 120.0,
    1.0 / 80.0,
    1.0 / 50.0,
];
/// Uns 8 minutos sem atenção e ele fica bem carente (igual em todos os níveis).
const ATTENTION_RATE: f64 = 1.0 / 480.0;
const GROOM_RATE: f64 = 1.0 / 600.0;

impl Needs {
    pub fn new() -> Self {
        Needs {
            play: rnd() * 0.4,
            curiosity: 0.2 + rnd() * 0.4,
            attention: rnd() * 0.3,
            groom: rnd() * 0.3,
        }
    }

    /// Passa o tempo. Dormindo, só a carência fica parada e o resto sobe
    /// devagar; com o dono longe não tem a quem pedir atenção; com o dono
    /// assistindo alguma coisa, a vontade de brincar quase não sobe.
    pub fn grow(&mut self, dt: f64, energy: u8, sleeping: bool, away: bool, quiet: bool) {
        let i = (energy.clamp(1, 5) - 1) as usize;
        let k = if sleeping { 0.25 } else { 1.0 };
        let play = if quiet { 0.3 } else { 1.0 };
        self.play = (self.play + PLAY_RATE[i] * k * play * dt).min(1.0);
        self.curiosity = (self.curiosity + CURIOSITY_RATE[i] * k * dt).min(1.0);
        if !sleeping && !away {
            self.attention = (self.attention + ATTENTION_RATE * dt).min(1.0);
        }
        self.groom = (self.groom + GROOM_RATE * k * dt).min(1.0);
    }

    pub fn ease(v: &mut f64, by: f64) {
        *v = (*v - by).max(0.0);
    }

    pub fn bump(v: &mut f64, by: f64) {
        *v = (*v + by).min(1.0);
    }
}

impl Default for Needs {
    fn default() -> Self {
        Needs::new()
    }
}

/// Escolhe uma opção com chance proporcional ao peso. O que sobra até 1
/// (se a soma for menor) fica para `None`: "nada em especial, só passear".
pub fn weighted<T: Copy>(options: &[(T, f64)]) -> Option<T> {
    let total: f64 = options.iter().map(|o| o.1.max(0.0)).sum();
    let mut r = rnd() * total.max(1.0);
    for &(v, w) in options {
        let w = w.max(0.0);
        if r < w {
            return Some(v);
        }
        r -= w;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn agitado_fica_com_vontade_de_brincar_mais_rapido() {
        let mut calm = Needs {
            play: 0.0,
            curiosity: 0.0,
            attention: 0.0,
            groom: 0.0,
        };
        let mut wild = calm;
        for _ in 0..600 {
            calm.grow(0.1, 1, false, false, false);
            wild.grow(0.1, 5, false, false, false);
        }
        assert!(wild.play > calm.play * 3.0);
        assert!(wild.curiosity > calm.curiosity * 3.0);
    }

    #[test]
    fn sem_ninguem_por_perto_nao_fica_carente() {
        let mut n = Needs {
            play: 0.0,
            curiosity: 0.0,
            attention: 0.0,
            groom: 0.0,
        };
        for _ in 0..600 {
            n.grow(1.0, 3, false, true, false);
        }
        assert_eq!(n.attention, 0.0);
        for _ in 0..600 {
            n.grow(1.0, 3, false, false, false);
        }
        assert!(n.attention > 0.9);
    }

    #[test]
    fn assistindo_video_ele_quase_nao_quer_brincar() {
        let mut a = Needs {
            play: 0.0,
            curiosity: 0.0,
            attention: 0.0,
            groom: 0.0,
        };
        let mut b = a;
        for _ in 0..100 {
            a.grow(1.0, 4, false, false, true);
            b.grow(1.0, 4, false, false, false);
        }
        assert!(a.play < b.play * 0.5);
    }

    #[test]
    fn sorteio_respeita_os_pesos() {
        crate::rng::seed(7);
        let mut hits = [0; 3];
        for _ in 0..10_000 {
            match weighted(&[(0, 0.5), (1, 0.2)]) {
                Some(i) => hits[i] += 1,
                None => hits[2] += 1,
            }
        }
        assert!((4500..5500).contains(&hits[0]));
        assert!((1500..2500).contains(&hits[1]));
        assert!((2500..3500).contains(&hits[2]));
    }
}
