//! Os efeitos sonoros do jogo, todos feitos de notas (veja `som.rs`).

use crate::som::{hz, Nota, Onda, Som};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Efeito {
    Golpe1,
    Golpe2,
    Golpe3,
    Acerto,
    MonstroMorre,
    MonstroAlerta,
    MonstroAtaca,
    Dano,
    Desmaio,
    Flecha,
    Magia,
    Escudo,
    Rolada,
    Dash,
    CentelhaSurge,
    Cura,
    EscadaAbre,
    DescerEscada,
    Recorde,
    PassoGrama,
    PassoPedra,
    PassoMadeira,
    Pulo,
    DescerAlto,
    Splash,
    Nadar,
    Porta,
    Miado,
    Ronron,
    Comer,
    Bolinha,
    SeixoCospe,
    PedraBate,
    MenuMover,
    MenuConfirma,
    MenuVolta,
    Pausa,
}

/// Todos, com o nome que aparece nas prévias.
pub const TODOS: &[(Efeito, &str, &str)] = &[
    (Efeito::Golpe1, "golpe-1", "Combate"),
    (Efeito::Golpe2, "golpe-2", "Combate"),
    (Efeito::Golpe3, "golpe-3", "Combate"),
    (Efeito::Acerto, "acerto", "Combate"),
    (Efeito::MonstroMorre, "monstro-morre", "Combate"),
    (Efeito::MonstroAlerta, "monstro-alerta", "Combate"),
    (Efeito::MonstroAtaca, "monstro-ataca", "Combate"),
    (Efeito::Dano, "dano", "Combate"),
    (Efeito::Desmaio, "desmaio", "Combate"),
    (Efeito::Flecha, "flecha", "Combate"),
    (Efeito::Magia, "magia", "Combate"),
    (Efeito::Escudo, "escudo", "Combate"),
    (Efeito::Rolada, "rolada", "Combate"),
    (Efeito::Dash, "investida", "Combate"),
    (Efeito::CentelhaSurge, "centelha-surge", "Luz e masmorra"),
    (Efeito::Cura, "cura", "Luz e masmorra"),
    (Efeito::EscadaAbre, "escada-abre", "Luz e masmorra"),
    (Efeito::DescerEscada, "descer-escada", "Luz e masmorra"),
    (Efeito::Recorde, "recorde", "Luz e masmorra"),
    (Efeito::PassoGrama, "passo-grama", "Andar e mundo"),
    (Efeito::PassoPedra, "passo-pedra", "Andar e mundo"),
    (Efeito::PassoMadeira, "passo-madeira", "Andar e mundo"),
    (Efeito::Pulo, "subir", "Andar e mundo"),
    (Efeito::DescerAlto, "descer", "Andar e mundo"),
    (Efeito::Splash, "agua-entra", "Andar e mundo"),
    (Efeito::Nadar, "nadar", "Andar e mundo"),
    (Efeito::Porta, "porta", "Andar e mundo"),
    (Efeito::SeixoCospe, "seixo-cospe", "Andar e mundo"),
    (Efeito::PedraBate, "pedra-bate", "Andar e mundo"),
    (Efeito::Miado, "miado", "Gatinho"),
    (Efeito::Ronron, "ronron", "Gatinho"),
    (Efeito::Comer, "comer", "Gatinho"),
    (Efeito::Bolinha, "bolinha", "Gatinho"),
    (Efeito::MenuMover, "menu-mover", "Menu"),
    (Efeito::MenuConfirma, "menu-confirma", "Menu"),
    (Efeito::MenuVolta, "menu-volta", "Menu"),
    (Efeito::Pausa, "pausa", "Menu"),
];

use Onda::*;

fn n(t: f32, dur: f32, midi: f32, onda: Onda, vol: f32) -> Nota {
    Nota::new(t, dur, hz(midi), onda, vol)
}
fn r(t: f32, dur: f32, f0: f32, f1: f32, vol: f32) -> Nota {
    Nota::new(t, dur, f0, Ruido, vol).ate(f1)
}
fn deslize(t: f32, dur: f32, f0: f32, f1: f32, onda: Onda, vol: f32) -> Nota {
    Nota::new(t, dur, f0, onda, vol).ate(f1)
}

/// Um arpejo: as notas `midis` uma atrás da outra, a cada `passo`.
fn arpejo(t: f32, passo: f32, midis: &[f32], onda: Onda, vol: f32, rel: f32) -> Vec<Nota> {
    midis
        .iter()
        .enumerate()
        .map(|(i, &m)| n(t + i as f32 * passo, passo * 0.8, m, onda, vol).env(0.003, 0.0, 1.0, rel))
        .collect()
}

pub fn som(e: Efeito) -> Som {
    let v: Vec<Nota> = match e {
        Efeito::Golpe1 | Efeito::Golpe2 | Efeito::Golpe3 => {
            let k = match e {
                Efeito::Golpe1 => 1.0,
                Efeito::Golpe2 => 1.15,
                _ => 0.85,
            };
            let mut v = vec![
                r(0.0, 0.05, 7000.0 * k, 1800.0 * k, 0.42).env(0.015, 0.0, 1.0, 0.07),
                deslize(0.0, 0.03, 900.0 * k, 500.0 * k, Pulso(0.125), 0.10)
                    .env(0.002, 0.0, 1.0, 0.04),
            ];
            if e == Efeito::Golpe3 {
                // O terceiro golpe do combo é mais pesado.
                v.push(
                    deslize(0.0, 0.06, 220.0, 90.0, Pulso(0.5), 0.22).env(0.002, 0.0, 1.0, 0.06),
                );
                v.push(r(0.03, 0.06, 3000.0, 600.0, 0.25).env(0.01, 0.0, 1.0, 0.08));
            }
            v
        }
        Efeito::Acerto => vec![
            deslize(0.0, 0.04, 700.0, 140.0, Pulso(0.5), 0.30).env(0.001, 0.0, 1.0, 0.05),
            r(0.0, 0.03, 9000.0, 2000.0, 0.35).env(0.001, 0.0, 1.0, 0.06),
            n(0.0, 0.02, 96.0, Pulso(0.25), 0.08).env(0.001, 0.0, 1.0, 0.03),
        ],
        Efeito::MonstroMorre => {
            let mut v = vec![r(0.0, 0.12, 5000.0, 300.0, 0.38).env(0.005, 0.0, 1.0, 0.22)];
            v.extend(arpejo(
                0.02,
                0.05,
                &[79.0, 74.0, 67.0, 62.0, 55.0],
                Pulso(0.25),
                0.13,
                0.04,
            ));
            v
        }
        Efeito::MonstroAlerta => arpejo(0.0, 0.06, &[69.0, 76.0], Pulso(0.25), 0.14, 0.05),
        Efeito::MonstroAtaca => vec![
            deslize(0.0, 0.16, 150.0, 85.0, Serra, 0.20)
                .env(0.02, 0.0, 1.0, 0.08)
                .vibrato(1.5, 18.0),
            r(0.0, 0.14, 900.0, 300.0, 0.12).env(0.02, 0.0, 1.0, 0.08),
        ],
        Efeito::Dano => vec![
            deslize(0.0, 0.05, hz(81.0), hz(76.0), Pulso(0.5), 0.22).env(0.001, 0.0, 1.0, 0.01),
            deslize(0.06, 0.10, hz(77.0), hz(65.0), Pulso(0.5), 0.22).env(0.001, 0.0, 1.0, 0.06),
            r(0.0, 0.08, 4000.0, 900.0, 0.22).env(0.001, 0.0, 1.0, 0.06),
        ],
        Efeito::Desmaio => {
            let mut v = Vec::new();
            for (i, m) in [72.0, 71.0, 70.0, 69.0].iter().enumerate() {
                v.push(n(i as f32 * 0.22, 0.17, *m, Pulso(0.25), 0.16).env(0.005, 0.1, 0.6, 0.05));
            }
            v.push(
                n(0.9, 0.9, 64.0, Pulso(0.25), 0.16)
                    .env(0.01, 0.3, 0.6, 0.6)
                    .vibrato(0.4, 5.0),
            );
            v.push(n(0.9, 0.9, 52.0, Triangulo, 0.30).env(0.01, 0.3, 0.7, 0.6));
            v.push(n(0.9, 0.9, 55.0, Triangulo, 0.15).env(0.01, 0.3, 0.7, 0.6));
            v
        }
        Efeito::Flecha => vec![
            r(0.0, 0.06, 8000.0, 2500.0, 0.25).env(0.01, 0.0, 1.0, 0.06),
            deslize(0.0, 0.02, 1300.0, 700.0, Pulso(0.25), 0.12).env(0.001, 0.0, 1.0, 0.06),
        ],
        Efeito::Magia => {
            let mut v = vec![
                deslize(0.0, 0.16, 400.0, 1700.0, Pulso(0.125), 0.13)
                    .env(0.01, 0.0, 1.0, 0.08)
                    .vibrato(2.0, 22.0),
                deslize(0.0, 0.16, 800.0, 3400.0, Seno, 0.08).env(0.01, 0.0, 1.0, 0.08),
            ];
            v.extend(arpejo(
                0.12,
                0.035,
                &[88.0, 93.0, 96.0],
                Pulso(0.25),
                0.06,
                0.06,
            ));
            v
        }
        Efeito::Escudo => vec![
            n(0.0, 0.01, 90.0, Pulso(0.5), 0.14).env(0.001, 0.04, 0.0, 0.15),
            n(0.0, 0.01, 95.0, Pulso(0.25), 0.10).env(0.001, 0.05, 0.0, 0.18),
            n(0.0, 0.01, 73.0, Triangulo, 0.25).env(0.001, 0.05, 0.0, 0.12),
            r(0.0, 0.02, 10000.0, 6000.0, 0.22).env(0.001, 0.0, 1.0, 0.04),
        ],
        Efeito::Rolada => vec![
            r(0.0, 0.12, 1300.0, 500.0, 0.20).env(0.04, 0.0, 1.0, 0.08),
            r(0.15, 0.02, 900.0, 900.0, 0.12).env(0.001, 0.0, 1.0, 0.03),
        ],
        Efeito::Dash => vec![
            r(0.0, 0.12, 1800.0, 6000.0, 0.22).env(0.02, 0.0, 1.0, 0.08),
            deslize(0.0, 0.10, 200.0, 500.0, Pulso(0.25), 0.10).env(0.01, 0.0, 1.0, 0.05),
        ],
        Efeito::CentelhaSurge => {
            let mut v = arpejo(0.0, 0.045, &[84.0, 88.0, 91.0, 96.0], Seno, 0.14, 0.12);
            v.extend(arpejo(
                0.02,
                0.045,
                &[96.0, 100.0, 103.0],
                Pulso(0.125),
                0.04,
                0.08,
            ));
            v
        }
        Efeito::Cura => {
            // Sobe brilhando, com um eco de leve no fim.
            let mut v = arpejo(
                0.0,
                0.055,
                &[72.0, 76.0, 79.0, 84.0, 88.0],
                Pulso(0.25),
                0.13,
                0.06,
            );
            v.extend(arpejo(
                0.0,
                0.055,
                &[60.0, 64.0, 67.0, 72.0, 76.0],
                Triangulo,
                0.18,
                0.06,
            ));
            v.push(
                n(0.28, 0.25, 91.0, Seno, 0.12)
                    .env(0.005, 0.1, 0.5, 0.35)
                    .vibrato(0.3, 7.0),
            );
            v.push(n(0.28, 0.25, 96.0, Seno, 0.06).env(0.005, 0.1, 0.5, 0.35));
            v.extend(arpejo(
                0.45,
                0.055,
                &[84.0, 88.0, 91.0],
                Pulso(0.125),
                0.04,
                0.06,
            ));
            v
        }
        Efeito::EscadaAbre => {
            // O "segredo revelado": sobe em degraus, meio misterioso, e abre num acorde.
            let mut v = Vec::new();
            let grupos: [[f32; 3]; 4] = [
                [62.0, 69.0, 74.0],
                [63.0, 70.0, 75.0],
                [65.0, 72.0, 77.0],
                [67.0, 74.0, 79.0],
            ];
            for (g, notas) in grupos.iter().enumerate() {
                for (i, m) in notas.iter().enumerate() {
                    let t = g as f32 * 0.21 + i as f32 * 0.06;
                    v.push(n(t, 0.05, *m, Pulso(0.25), 0.14).env(0.002, 0.0, 1.0, 0.05));
                    v.push(n(t + 0.09, 0.04, *m, Pulso(0.25), 0.04).env(0.002, 0.0, 1.0, 0.04));
                }
            }
            let t = 0.88;
            for (m, vol) in [(79.0, 0.13), (83.0, 0.10), (86.0, 0.10), (91.0, 0.06)] {
                v.push(
                    n(t, 0.5, m, Pulso(0.125), vol)
                        .env(0.01, 0.3, 0.6, 0.6)
                        .vibrato(0.25, 6.0),
                );
            }
            v.push(n(t, 0.6, 55.0, Triangulo, 0.30).env(0.01, 0.3, 0.7, 0.6));
            // A pedra arrastando por baixo.
            v.push(r(0.0, 0.8, 260.0, 120.0, 0.16).env(0.2, 0.0, 1.0, 0.3));
            v
        }
        Efeito::DescerEscada => {
            let mut v = Vec::new();
            for (i, m) in [76.0, 72.0, 69.0, 64.0, 60.0].iter().enumerate() {
                let t = i as f32 * 0.1;
                v.push(n(t, 0.05, *m, Pulso(0.5), 0.12).env(0.002, 0.0, 1.0, 0.04));
                v.push(r(t, 0.015, 1500.0, 900.0, 0.12).env(0.001, 0.0, 1.0, 0.02));
            }
            v.push(deslize(0.5, 0.3, 300.0, 90.0, Triangulo, 0.25).env(0.01, 0.0, 1.0, 0.2));
            v
        }
        Efeito::Recorde => {
            let mut v = arpejo(0.0, 0.08, &[72.0, 76.0, 79.0], Pulso(0.25), 0.14, 0.04);
            v.push(
                n(0.26, 0.35, 84.0, Pulso(0.25), 0.14)
                    .env(0.005, 0.15, 0.6, 0.3)
                    .vibrato(0.3, 6.0),
            );
            v.push(n(0.26, 0.35, 79.0, Pulso(0.125), 0.08).env(0.005, 0.15, 0.6, 0.3));
            v.push(n(0.26, 0.35, 48.0, Triangulo, 0.3).env(0.005, 0.15, 0.6, 0.3));
            v
        }
        Efeito::PassoGrama => vec![r(0.0, 0.02, 5000.0, 2500.0, 0.10).env(0.006, 0.0, 1.0, 0.03)],
        Efeito::PassoPedra => vec![
            r(0.0, 0.01, 1800.0, 1200.0, 0.14).env(0.001, 0.0, 1.0, 0.025),
            n(0.0, 0.005, 60.0, Triangulo, 0.10).env(0.001, 0.0, 1.0, 0.02),
        ],
        Efeito::PassoMadeira => vec![
            n(0.0, 0.006, 52.0, Triangulo, 0.22).env(0.001, 0.0, 1.0, 0.035),
            r(0.0, 0.008, 1200.0, 800.0, 0.08).env(0.001, 0.0, 1.0, 0.02),
        ],
        Efeito::Pulo => {
            vec![deslize(0.0, 0.08, 280.0, 760.0, Pulso(0.5), 0.14).env(0.003, 0.0, 1.0, 0.04)]
        }
        Efeito::DescerAlto => vec![
            deslize(0.0, 0.10, 700.0, 260.0, Pulso(0.5), 0.12).env(0.003, 0.0, 1.0, 0.03),
            r(0.12, 0.02, 1200.0, 600.0, 0.15).env(0.001, 0.0, 1.0, 0.04),
        ],
        Efeito::Splash => vec![
            r(0.0, 0.12, 6000.0, 900.0, 0.28).env(0.005, 0.0, 1.0, 0.18),
            deslize(0.02, 0.08, 500.0, 1400.0, Seno, 0.10).env(0.01, 0.0, 1.0, 0.05),
        ],
        Efeito::Nadar => vec![
            r(0.0, 0.08, 1600.0, 700.0, 0.10).env(0.03, 0.0, 1.0, 0.08),
            deslize(0.03, 0.04, 700.0, 1100.0, Seno, 0.05).env(0.01, 0.0, 1.0, 0.03),
        ],
        Efeito::Porta => vec![
            deslize(0.0, 0.06, 180.0, 110.0, Pulso(0.5), 0.15).env(0.002, 0.0, 1.0, 0.06),
            r(0.0, 0.05, 900.0, 300.0, 0.18).env(0.002, 0.0, 1.0, 0.08),
            deslize(0.08, 0.10, 240.0, 330.0, Pulso(0.25), 0.05).env(0.02, 0.0, 1.0, 0.05),
        ],
        Efeito::Miado => vec![
            // "mi" sobe, "au" desce: duas notas que se encostam.
            deslize(0.0, 0.10, 560.0, 900.0, Pulso(0.25), 0.15).env(0.03, 0.0, 1.0, 0.02),
            deslize(0.10, 0.22, 900.0, 520.0, Pulso(0.25), 0.15)
                .env(0.01, 0.0, 1.0, 0.08)
                .vibrato(0.5, 9.0),
            deslize(0.0, 0.10, 1120.0, 1800.0, Seno, 0.05).env(0.03, 0.0, 1.0, 0.02),
            deslize(0.10, 0.22, 1800.0, 1040.0, Seno, 0.05).env(0.01, 0.0, 1.0, 0.08),
        ],
        Efeito::Ronron => (0..8)
            .map(|i| r(i as f32 * 0.09, 0.05, 160.0, 120.0, 0.18).env(0.02, 0.0, 1.0, 0.02))
            .collect(),
        Efeito::Comer => (0..3)
            .map(|i| {
                r(
                    i as f32 * 0.11,
                    0.025,
                    3500.0 - i as f32 * 400.0,
                    1500.0,
                    0.16,
                )
                .env(0.001, 0.0, 1.0, 0.04)
            })
            .collect(),
        Efeito::Bolinha => {
            vec![deslize(0.0, 0.03, 520.0, 260.0, Triangulo, 0.3).env(0.001, 0.0, 1.0, 0.05)]
        }
        Efeito::SeixoCospe => vec![
            deslize(0.0, 0.05, 260.0, 900.0, Pulso(0.5), 0.15).env(0.002, 0.0, 1.0, 0.03),
            r(0.02, 0.03, 3000.0, 6000.0, 0.15).env(0.002, 0.0, 1.0, 0.04),
        ],
        Efeito::PedraBate => vec![
            r(0.0, 0.02, 1400.0, 500.0, 0.22).env(0.001, 0.0, 1.0, 0.06),
            n(0.0, 0.005, 48.0, Triangulo, 0.2).env(0.001, 0.0, 1.0, 0.05),
        ],
        Efeito::MenuMover => vec![n(0.0, 0.015, 84.0, Pulso(0.5), 0.08).env(0.001, 0.0, 1.0, 0.02)],
        Efeito::MenuConfirma => arpejo(0.0, 0.06, &[79.0, 86.0], Pulso(0.25), 0.11, 0.06),
        Efeito::MenuVolta => arpejo(0.0, 0.06, &[81.0, 74.0], Pulso(0.25), 0.10, 0.05),
        Efeito::Pausa => arpejo(
            0.0,
            0.07,
            &[84.0, 79.0, 84.0, 91.0],
            Pulso(0.125),
            0.11,
            0.05,
        ),
    };
    Som::new(v)
}
