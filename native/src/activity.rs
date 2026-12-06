// Energia Automática: o gato acompanha o quanto o dono está usando o
// computador. Uma vez por segundo o app anota se houve mouse ou teclado no
// último segundo e meio (só o horário do último uso, nunca as teclas).

use std::collections::VecDeque;

/// Quantos segundos de histórico contam (3 minutos).
const WINDOW: usize = 180;
/// Parado há tanto tempo, o dono "saiu": o gato vai dormir no alto.
pub const AWAY_AFTER_SECS: f64 = 90.0;

#[derive(Default)]
pub struct Activity {
    samples: VecDeque<bool>,
}

impl Activity {
    pub fn push(&mut self, active: bool) {
        if self.samples.len() == WINDOW {
            self.samples.pop_front();
        }
        self.samples.push_back(active);
    }

    /// Fração dos últimos minutos com uso (0 a 1).
    pub fn fraction(&self) -> f64 {
        if self.samples.is_empty() {
            return 0.5;
        }
        self.samples.iter().filter(|&&a| a).count() as f64 / self.samples.len() as f64
    }

    /// Nível de energia (1 a 5) para o uso atual. Nos primeiros segundos,
    /// ainda sem histórico, fica no meio.
    pub fn level(&self) -> u8 {
        if self.samples.len() < 15 {
            return 3;
        }
        level_for(self.fraction())
    }
}

/// Usando muito (trabalhando, digitando): elétrico. Vendo vídeo: calmo.
pub fn level_for(a: f64) -> u8 {
    match a {
        a if a < 0.08 => 1,
        a if a < 0.2 => 2,
        a if a < 0.4 => 3,
        a if a < 0.6 => 4,
        _ => 5,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mais_uso_deixa_o_gato_mais_ativo() {
        assert_eq!(level_for(0.0), 1);
        assert_eq!(level_for(0.1), 2);
        assert_eq!(level_for(0.3), 3);
        assert_eq!(level_for(0.5), 4);
        assert_eq!(level_for(0.9), 5);
    }

    #[test]
    fn conta_so_os_ultimos_minutos() {
        let mut a = Activity::default();
        assert_eq!(a.level(), 3);
        for _ in 0..WINDOW {
            a.push(true);
        }
        assert_eq!(a.level(), 5);
        for _ in 0..WINDOW {
            a.push(false);
        }
        assert_eq!(a.level(), 1);
    }
}
