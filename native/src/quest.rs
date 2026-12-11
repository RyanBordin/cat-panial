// O progresso das quests: um conjunto de flags (palavras) salvo em
// quest.txt, uma por linha, ao lado da aventura. Uma flag ligada não
// desliga mais, menos as de item (a vara volta para a loja se o guarda
// pegar o gato pescando de dia).

use std::collections::BTreeSet;

/// O gato preto (BMO) entrou para a turma: a pelagem preta aparece no menu.
pub const PRETO_LIBERADO: &str = "preto_liberado";

/// A pelagem que só existe depois da quest do gato preto.
pub const COR_PRETO: &str = "preto";

/// Raio em volta do Prismo (px do mapa) em que um humano acordado impede de
/// virar o gato preto: 7,5 tiles de 16 px, quase 2 s andando.
pub const RAIO_HUMANOS: f64 = 120.0;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Quest {
    flags: BTreeSet<String>,
}

impl Quest {
    pub fn tem(&self, flag: &str) -> bool {
        self.flags.contains(flag)
    }

    /// Liga a flag. Devolve true se ela era nova (para salvar).
    pub fn liga(&mut self, flag: &str) -> bool {
        self.flags.insert(flag.to_string())
    }

    pub fn desliga(&mut self, flag: &str) -> bool {
        self.flags.remove(flag)
    }

    pub fn to_text(&self) -> String {
        let mut s = String::new();
        for f in &self.flags {
            s.push_str(f);
            s.push('\n');
        }
        s
    }

    pub fn from_text(text: &str) -> Quest {
        let flags = text
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty() && !l.starts_with('#'))
            .filter(|l| l.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'))
            .map(str::to_string)
            .collect();
        Quest { flags }
    }

    /// A pelagem `cor` pode ser escolhida (sem contar humanos por perto)?
    pub fn cor_liberada(&self, cor: &str) -> bool {
        cor != COR_PRETO || self.tem(PRETO_LIBERADO)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ida_e_volta_do_arquivo() {
        let mut q = Quest::default();
        assert!(!q.cor_liberada("preto"));
        assert!(q.cor_liberada("laranja"));
        assert!(q.liga(PRETO_LIBERADO));
        assert!(!q.liga(PRETO_LIBERADO));
        let q2 = Quest::from_text(&q.to_text());
        assert_eq!(q, q2);
        assert!(q2.cor_liberada("preto"));
    }

    #[test]
    fn ignora_lixo() {
        let q = Quest::from_text("# comentário\n\n preto_liberado \nalgo com espaço\n");
        assert!(q.tem(PRETO_LIBERADO));
        assert!(!q.tem("algo com espaço"));
    }
}
