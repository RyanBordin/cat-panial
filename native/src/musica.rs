//! As músicas do Prismo, escritas em MML (o jeito clássico de escrever
//! música de videogame em texto) e acordes. Cada bioma tem seu tema.
//! Tudo é composição original; o clima é de aventura calma.

use crate::som::{hz, Nota, Onda, Som};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tema {
    Casa,
    Floresta,
    Masmorra,
}

pub const TEMAS: &[(Tema, &str, &str)] = &[
    (Tema::Casa, "tema-casa", "Casa (o quarto do gatinho)"),
    (Tema::Floresta, "tema-floresta", "Floresta (aventura)"),
    (Tema::Masmorra, "tema-masmorra", "Caverna e masmorra"),
];

/// Como um canal soa.
#[derive(Clone, Copy)]
pub struct Inst {
    pub onda: Onda,
    pub vol: f32,
    pub ataque: f32,
    pub queda: f32,
    pub sus: f32,
    pub rel: f32,
    /// Quanto da duração a nota fica apertada (1 = ligada, 0.5 = picada).
    pub legato: f32,
    pub vib: f32,
}

impl Inst {
    const fn new(onda: Onda, vol: f32) -> Inst {
        Inst { onda, vol, ataque: 0.005, queda: 0.0, sus: 1.0, rel: 0.05, legato: 0.9, vib: 0.0 }
    }
    const fn env(mut self, ataque: f32, queda: f32, sus: f32, rel: f32) -> Inst {
        self.ataque = ataque;
        self.queda = queda;
        self.sus = sus;
        self.rel = rel;
        self
    }
    const fn legato(mut self, l: f32) -> Inst {
        self.legato = l;
        self
    }
    const fn vib(mut self, v: f32) -> Inst {
        self.vib = v;
        self
    }
    fn nota(&self, t: f32, dur: f32, midi: f32, vol: f32) -> Nota {
        let mut n = Nota::new(t, dur * self.legato, hz(midi), self.onda, self.vol * vol)
            .env(self.ataque, self.queda, self.sus, self.rel);
        if self.vib > 0.0 && dur > 0.3 {
            n = n.vibrato(self.vib, 5.5);
        }
        n
    }
}

/// Lê MML: notas `a`..`g` (`+`/`#` sustenido, `-` bemol), duração depois
/// (4 = semínima, 8 = colcheia, `.` pontua), `^8` liga mais tempo, `r` pausa,
/// `o4` oitava, `<` `>` desce/sobe oitava, `l8` duração padrão, `v8`
/// volume (0..10), `[ ... ]2` repete. `|` é só para separar compassos.
/// Devolve as notas e quanto tempo deu.
pub fn mml(texto: &str, bpm: f32, inst: Inst, t0: f32) -> (Vec<Nota>, f32) {
    let txt = expande(texto);
    let c: Vec<char> = txt.chars().collect();
    let semi = 60.0 / bpm; // uma semínima
    let mut i = 0;
    let mut t = t0;
    let mut oit = 4i32;
    let mut padrao = 4.0f32;
    let mut vol = 1.0f32;
    let mut out = Vec::new();
    let num = |c: &[char], i: &mut usize| -> Option<f32> {
        let ini = *i;
        while *i < c.len() && c[*i].is_ascii_digit() {
            *i += 1;
        }
        if *i > ini {
            c[ini..*i].iter().collect::<String>().parse().ok()
        } else {
            None
        }
    };
    let dur = |c: &[char], i: &mut usize, padrao: f32| -> f32 {
        let d = num(c, i).unwrap_or(padrao);
        let mut s = 4.0 / d;
        let mut extra = s / 2.0;
        while *i < c.len() && c[*i] == '.' {
            s += extra;
            extra /= 2.0;
            *i += 1;
        }
        s
    };
    while i < c.len() {
        let ch = c[i].to_ascii_lowercase();
        i += 1;
        match ch {
            'a'..='g' | 'r' => {
                let mut semis = match ch {
                    'c' => 0,
                    'd' => 2,
                    'e' => 4,
                    'f' => 5,
                    'g' => 7,
                    'a' => 9,
                    'b' => 11,
                    _ => 0,
                };
                while i < c.len() && matches!(c[i], '+' | '#' | '-') {
                    semis += if c[i] == '-' { -1 } else { 1 };
                    i += 1;
                }
                let mut s = dur(&c, &mut i, padrao);
                while i < c.len() && c[i] == '^' {
                    i += 1;
                    s += dur(&c, &mut i, padrao);
                }
                let d = s * semi;
                if ch != 'r' {
                    let midi = (oit + 1) * 12 + semis;
                    out.push(inst.nota(t, d, midi as f32, vol));
                }
                t += d;
            }
            'o' => oit = num(&c, &mut i).unwrap_or(4.0) as i32,
            '<' => oit -= 1,
            '>' => oit += 1,
            'l' => padrao = num(&c, &mut i).unwrap_or(4.0),
            'v' => vol = num(&c, &mut i).unwrap_or(10.0) / 10.0,
            _ => {}
        }
    }
    (out, t - t0)
}

/// Abre as repetições `[ ... ]n`.
fn expande(s: &str) -> String {
    let c: Vec<char> = s.chars().collect();
    fn rec(c: &[char], i: &mut usize) -> String {
        let mut out = String::new();
        while *i < c.len() {
            let ch = c[*i];
            *i += 1;
            if ch == '[' {
                let dentro = rec(c, i);
                let ini = *i;
                while *i < c.len() && c[*i].is_ascii_digit() {
                    *i += 1;
                }
                let n: usize = c[ini..*i].iter().collect::<String>().parse().unwrap_or(2);
                for _ in 0..n {
                    out.push_str(&dentro);
                }
            } else if ch == ']' {
                return out;
            } else {
                out.push(ch);
            }
        }
        out
    }
    let mut i = 0;
    rec(&c, &mut i)
}

/// Um acorde como "Am", "F", "C7", "Bb", "F#m": nota da base e intervalos.
fn acorde(s: &str) -> (i32, Vec<i32>) {
    let b = s.as_bytes();
    let mut raiz: i32 = match b[0] {
        b'C' => 0,
        b'D' => 2,
        b'E' => 4,
        b'F' => 5,
        b'G' => 7,
        b'A' => 9,
        _ => 11,
    };
    let mut resto = &s[1..];
    if resto.starts_with('#') {
        raiz += 1;
        resto = &resto[1..];
    } else if resto.starts_with('b') {
        raiz -= 1;
        resto = &resto[1..];
    }
    let mut iv = if resto.starts_with('m') && !resto.starts_with("maj") {
        resto = &resto[1..];
        vec![0, 3, 7]
    } else if resto.starts_with("sus") {
        resto = &resto[3..];
        vec![0, 5, 7]
    } else {
        vec![0, 4, 7]
    };
    if resto.starts_with("maj7") {
        iv.push(11);
    } else if resto.starts_with('7') {
        iv.push(10);
    }
    (raiz.rem_euclid(12), iv)
}

/// Acompanhamento: `seq` tem um compasso por palavra ("Am:D" divide o
/// compasso ao meio); `padrao` é (nota do acorde, semicolcheias), onde 0 é a
/// base, 1 a terça, 2 a quinta, 3 a oitava... e `None` é pausa. `baixo` é a
/// nota MIDI mais grave permitida para a base.
fn acomp(
    seq: &str,
    bpm: f32,
    compasso: u32,
    padrao: &[(Option<i32>, u32)],
    baixo: i32,
    inst: Inst,
    t0: f32,
) -> (Vec<Nota>, f32) {
    let semi16 = 15.0 / bpm;
    let mut t = t0;
    let mut out = Vec::new();
    for barra in seq.split_whitespace() {
        let partes: Vec<&str> = barra.split(':').collect();
        let cada = compasso / partes.len() as u32;
        for p in partes {
            let (raiz, iv) = acorde(p);
            let base = baixo + (raiz - baixo).rem_euclid(12);
            let mut usado = 0;
            for &(idx, len) in padrao.iter().cycle() {
                if usado >= cada {
                    break;
                }
                let len = len.min(cada - usado);
                if let Some(k) = idx {
                    let n = iv.len() as i32;
                    let m = base + iv[k.rem_euclid(n) as usize] + 12 * k.div_euclid(n);
                    out.push(inst.nota(t + usado as f32 * semi16, len as f32 * semi16, m as f32, 1.0));
                }
                usado += len;
            }
            t += cada as f32 * semi16;
        }
    }
    (out, t - t0)
}

/// Bateria bem leve: um caractere por semicolcheia. `k` bumbo, `s` caixa
/// macia, `h` chimbal, `.` nada.
fn bateria(padrao: &str, compassos: u32, bpm: f32, vol: f32, t0: f32) -> Vec<Nota> {
    let semi16 = 15.0 / bpm;
    let p: Vec<char> = padrao.chars().filter(|c| !c.is_whitespace()).collect();
    let mut out = Vec::new();
    for b in 0..compassos {
        for (i, ch) in p.iter().enumerate() {
            let t = t0 + (b as usize * p.len() + i) as f32 * semi16;
            match ch {
                'k' => out.push(
                    Nota::new(t, 0.05, 140.0, Onda::Triangulo, 0.5 * vol).ate(45.0).env(0.001, 0.0, 1.0, 0.06),
                ),
                's' => out.push(Nota::new(t, 0.03, 2600.0, Onda::Ruido, 0.16 * vol).ate(1400.0).env(0.002, 0.0, 1.0, 0.09)),
                'h' => out.push(Nota::new(t, 0.008, 11000.0, Onda::Ruido, 0.09 * vol).env(0.001, 0.0, 1.0, 0.025)),
                _ => {}
            }
        }
    }
    out
}

fn tema(partes: Vec<Vec<Nota>>, dur: f32, eco: f32) -> Som {
    let mut s = Som::new(partes.into_iter().flatten().collect());
    s.dur = dur;
    s.laco = Some(0.0);
    s.eco = eco;
    s
}

pub fn som(t: Tema) -> Som {
    match t {
        Tema::Casa => casa(),
        Tema::Floresta => floresta(),
        Tema::Masmorra => masmorra(),
    }
}

/// O quarto: valsinha de caixinha de música, em Fá maior.
fn casa() -> Som {
    let bpm = 92.0;
    let melodia = "o5 l4 c f a | a4. g8 f | d f b- | a2 g | c f a | >c4. <b-8 a | b- a g | f2. |
                   f b- >d | c2 <a | g b- >d | c4. <b-8 g | a >d f | d4. c8 <b- | g e g | f2. |";
    let acordes = "F Dm Bb C F Dm Gm:C F Bb F Gm C Dm Bb C F";
    let caixinha = Inst::new(Onda::Seno, 0.30).env(0.004, 0.35, 0.25, 0.4).legato(0.85);
    let brilho = Inst::new(Onda::Pulso(0.125), 0.045).env(0.004, 0.25, 0.1, 0.2).legato(0.7);
    let baixo = Inst::new(Onda::Triangulo, 0.30).env(0.005, 0.4, 0.5, 0.15).legato(0.8);
    let pa = Inst::new(Onda::Pulso(0.25), 0.045).env(0.005, 0.12, 0.3, 0.08).legato(0.5);
    let mut partes = Vec::new();
    let mut t = 0.0;
    for volta in 0..2 {
        let (m, d) = mml(melodia, bpm, caixinha, t);
        partes.push(m);
        let oit = if volta == 0 { "o6 " } else { "o5 " };
        partes.push(mml(&format!("{oit}{}", &melodia[3..]), bpm, brilho, t).0);
        partes.push(acomp(acordes, bpm, 12, &[(Some(0), 4), (None, 8)], 41, baixo, t).0);
        partes.push(acomp(acordes, bpm, 12, &[(None, 4), (Some(1), 4), (Some(1), 4)], 60, pa, t).0);
        partes.push(acomp(acordes, bpm, 12, &[(None, 4), (Some(2), 4), (Some(2), 4)], 60, pa, t).0);
        if volta == 1 {
            // Na segunda volta, um contracanto de colcheias bem de leve.
            let arp = Inst::new(Onda::Triangulo, 0.10).env(0.004, 0.15, 0.3, 0.1).legato(0.6);
            partes.push(acomp(acordes, bpm, 12, &[(Some(3), 2), (Some(4), 2), (Some(5), 2)], 60, arp, t).0);
        }
        t += d;
    }
    tema(partes, t, 0.25)
}

/// A floresta: o tema de aventura, em Sol maior, andando.
fn floresta() -> Som {
    let bpm = 100.0;
    let a = "o5 l8 d4. g b4 a g | e4. d <b4 >d4 | c4. e g4 e c | d2 r4 f+ a |
             b4. a g4 d4 | e4 g f+ e4 <b4 | >c4 e4 d4 f+4 | g2. r4 |";
    let b = "o5 l8 e4. g >c4 <b a | a4. f+ d4 e f+ | f+4. d <b4 >d f+ | e2 r4 g a |
             b4. a g4 e g | a4. g f+4 d4 | e4 c4 <a4 >c4 | d2 f+4 a4 |";
    let acordes = "G Em C D G Em Am:D G C D Bm Em C D Am D";
    let lider = Inst::new(Onda::Pulso(0.5), 0.13).env(0.01, 0.15, 0.7, 0.08).legato(0.88).vib(0.25);
    let lider2 = Inst::new(Onda::Pulso(0.25), 0.12).env(0.01, 0.15, 0.7, 0.08).legato(0.88).vib(0.25);
    let dobra = Inst::new(Onda::Pulso(0.125), 0.05).env(0.01, 0.15, 0.6, 0.08).legato(0.85);
    let arp = Inst::new(Onda::Pulso(0.125), 0.07).env(0.003, 0.1, 0.4, 0.05).legato(0.6);
    let baixo = Inst::new(Onda::Triangulo, 0.34).env(0.005, 0.2, 0.7, 0.05).legato(0.85);
    let mut partes = Vec::new();
    let mut t = 0.0;
    for volta in 0..2 {
        let ab = format!("{a} {b}");
        let (m, d) = mml(&ab, bpm, if volta == 0 { lider } else { lider2 }, t);
        partes.push(m);
        if volta == 1 {
            partes.push(mml(&format!("< {}", ab.replace("o5", "o4")), bpm, dobra, t).0);
        }
        partes.push(
            acomp(acordes, bpm, 16, &[(Some(0), 2), (Some(2), 2), (Some(4), 2), (Some(2), 2)], 55, arp, t).0,
        );
        partes.push(
            acomp(acordes, bpm, 16, &[(Some(0), 6), (Some(2), 2), (Some(3), 4), (Some(2), 4)], 40, baixo, t).0,
        );
        let bat = if volta == 0 { "k...h...s...h..." } else { "k...h.h.s...h..h" };
        partes.push(bateria(bat, 16, bpm, 0.8, t));
        t += d;
    }
    tema(partes, t, 0.3)
}

/// Caverna e masmorra: Lá menor, devagar, arpejos com eco e gotas.
fn masmorra() -> Som {
    let bpm = 72.0;
    let acordes = "Am F G Em Am F Dm E";
    let melodia = "o4 l4 a2 >c <b | a2 f2 | g4. a8 b2 | e1 | a2 >c e | d2 c <a | f e d f | e2 g+2 |";
    let arp = Inst::new(Onda::Pulso(0.25), 0.06).env(0.003, 0.12, 0.3, 0.12).legato(0.5);
    let baixo = Inst::new(Onda::Triangulo, 0.32).env(0.05, 0.5, 0.7, 0.4).legato(0.95);
    let lider = Inst::new(Onda::Pulso(0.5), 0.10).env(0.04, 0.3, 0.6, 0.25).legato(0.92).vib(0.3);
    let sombra = Inst::new(Onda::Triangulo, 0.10).env(0.04, 0.3, 0.6, 0.25).legato(0.92);
    let mut partes = Vec::new();
    let mut t = 0.0;
    for volta in 0..3 {
        let padrao: &[(Option<i32>, u32)] = &[
            (Some(0), 2),
            (Some(1), 2),
            (Some(2), 2),
            (Some(3), 2),
            (Some(4), 2),
            (Some(3), 2),
            (Some(2), 2),
            (Some(1), 2),
        ];
        let (a, d) = acomp(acordes, bpm, 16, padrao, 52, arp, t);
        partes.push(a);
        partes.push(acomp(acordes, bpm, 16, &[(Some(0), 16)], 33, baixo, t).0);
        if volta >= 1 {
            partes.push(mml(melodia, bpm, lider, t).0);
        }
        if volta == 2 {
            partes.push(mml(&melodia.replacen("o4", "o3", 1), bpm, sombra, t).0);
        }
        // Gotas pingando no escuro.
        for (i, &(quando, alt)) in [(3.1f32, 96.0f32), (9.7, 93.0), (15.2, 98.0), (21.9, 91.0)].iter().enumerate() {
            let q = t + quando + volta as f32 * 0.7 + i as f32 * 0.13;
            partes.push(vec![Nota::new(q, 0.03, hz(alt), Onda::Seno, 0.12).ate(hz(alt - 7.0)).env(0.001, 0.0, 1.0, 0.12)]);
        }
        t += d;
    }
    tema(partes, t, 0.55)
}
