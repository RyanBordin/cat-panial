//! As classes dos gatinhos: cada pelagem com a sua arma principal, a defesa
//! e a habilidade do F.

use prismo::casa::{self, House, Input};
use prismo::classes::{self, Classe};
use prismo::monstros::{Kind, Mob};

fn casa_com(classe: Classe) -> Option<House> {
    let mut h = House::new()?;
    h.set_manual(true);
    h.set_classe(classe);
    let (w, hh) = (h.room.data.w as f64, h.room.data.h as f64);
    h.put_cat(w * 0.45, hh * 0.6);
    Some(h)
}

/// Um boneco de treino: o ogro preso não sai do lugar nem bate.
fn boneco(h: &mut House, dx: f64, dy: f64, hp: f64) {
    let mut m = Mob::new(Kind::Golem, h.cat.x + dx, h.cat.y + dy);
    m.hp = hp;
    m.stun = 1000.0;
    h.mobs.push(m);
}

fn passa(h: &mut House, s: f64) {
    let n = (s / 0.01).round() as i32;
    for _ in 0..n {
        h.step(0.01, &Input::default());
    }
}

#[test]
fn cada_pelagem_tem_sua_classe() {
    assert_eq!(Classe::da_cor("laranja"), Classe::Guerreiro);
    assert_eq!(Classe::da_cor("cinza"), Classe::Mago);
    assert_eq!(Classe::da_cor("preto"), Classe::Assassino);
    assert_eq!(Classe::da_cor("branco"), Classe::Curandeiro);
    assert_eq!(Classe::da_cor("creme"), Classe::Tanque);
    assert_eq!(Classe::da_cor("tricolor"), Classe::Arqueiro);
    assert_eq!(Classe::da_cor("amarelo"), Classe::Relampago);
    assert_eq!(Classe::da_cor("roxo"), Classe::Bruxo);
    // Toda pelagem do menu vira uma classe diferente.
    let mut vistas: Vec<Classe> = prismo::config::COLORS
        .iter()
        .map(|c| Classe::da_cor(c.0))
        .collect();
    vistas.dedup();
    assert_eq!(vistas.len(), 8);
    for c in classes::TODAS {
        assert!(c.rola(), "{c:?}");
    }
}

#[test]
fn todos_os_gatos_rolam() {
    for c in classes::TODAS {
        let Some(mut h) = casa_com(c) else { return };
        h.step(
            0.01,
            &Input {
                roll: true,
                dx: 1.0,
                ..Default::default()
            },
        );
        assert!(h.cat.rolling(), "{c:?}");
    }
}

#[test]
fn laranja_continua_com_o_arco_no_f() {
    let Some(mut h) = casa_com(Classe::Guerreiro) else {
        return;
    };
    h.step(
        0.01,
        &Input {
            aim: true,
            aim_dir: Some((1.0, 0.0)),
            ..Default::default()
        },
    );
    assert!(h.cat.aiming.is_some());
    h.step(
        0.01,
        &Input {
            aim: true,
            attack: true,
            aim_dir: Some((1.0, 0.0)),
            ..Default::default()
        },
    );
    assert_eq!(h.arrows.len(), 1);
    assert_eq!(h.arrows[0].dano, classes::ARCO_LARANJA);
}

#[test]
fn mago_atira_faisca_e_chove_estrelas() {
    let Some(mut h) = casa_com(Classe::Mago) else {
        return;
    };
    boneco(&mut h, 50.0, 0.0, 60.0);
    h.step(
        0.01,
        &Input {
            attack: true,
            look: Some((50.0, -12.0)),
            ..Default::default()
        },
    );
    assert!(h.arrows.iter().any(|a| a.magia), "sem faísca");
    passa(&mut h, 0.6);
    assert_eq!(h.mobs[0].hp, 60.0 - classes::MAGIA_DANO);
    // F: chuva de estrelas no mouse.
    let hp = h.mobs[0].hp;
    h.step(
        0.01,
        &Input {
            aim: true,
            look: Some((50.0, 0.0)),
            ..Default::default()
        },
    );
    assert_eq!(h.fx.chuvas.len(), 1);
    assert!(h.cat.f_cool > 11.0);
    passa(&mut h, 2.2);
    assert!(h.mobs[0].hp < hp, "nenhuma estrela pegou");
    // O mago apanha o dobro de um monstro forte.
    let lives = h.hud.lives;
    h.hurt_from(2, true);
    assert_eq!(h.hud.lives, lives - 2);
}

#[test]
fn assassino_some_e_volta_com_tudo() {
    let Some(mut h) = casa_com(Classe::Assassino) else {
        return;
    };
    boneco(&mut h, 14.0, 0.0, 60.0);
    h.step(
        0.01,
        &Input {
            aim: true,
            ..Default::default()
        },
    );
    assert!(h.cat.hidden());
    passa(&mut h, 0.1);
    h.step(
        0.01,
        &Input {
            attack: true,
            look: Some((14.0, -12.0)),
            ..Default::default()
        },
    );
    passa(&mut h, 0.3);
    assert_eq!(h.mobs[0].hp, 60.0 - classes::SOMBRA_GOLPE);
    assert!(!h.cat.hidden(), "o golpe tira da sombra");
    // Botão direito: passo sombrio (não bloqueia, pula).
    let x0 = h.cat.x;
    passa(&mut h, 0.3);
    h.step(
        0.01,
        &Input {
            guard: true,
            dx: -1.0,
            ..Default::default()
        },
    );
    assert!(h.cat.invulnerable());
    passa(&mut h, 0.3);
    assert!(x0 - h.cat.x > 30.0, "andou só {}", x0 - h.cat.x);
}

#[test]
fn curandeiro_bolha_e_bencao() {
    let Some(mut h) = casa_com(Classe::Curandeiro) else {
        return;
    };
    h.hud.hurt_by(4);
    let lives = h.hud.lives;
    h.step(
        0.01,
        &Input {
            aim: true,
            ..Default::default()
        },
    );
    assert_eq!(h.hud.lives, lives + 1);
    // Na recarga, só com a barra cheia.
    h.step(0.01, &Input::default());
    h.step(
        0.01,
        &Input {
            aim: true,
            ..Default::default()
        },
    );
    assert_eq!(h.hud.lives, lives + 1);
    h.cat.bencao = 1.0;
    h.step(0.01, &Input::default());
    h.step(
        0.01,
        &Input {
            aim: true,
            ..Default::default()
        },
    );
    assert_eq!(h.hud.lives, lives + 2);
    // Bolha: segura tudo, mas acaba em 2,5 s.
    let hold = Input {
        guard: true,
        ..Default::default()
    };
    h.step(0.01, &hold);
    assert!(h.cat.guarding);
    assert!(!h.hurt_by(2));
    for _ in 0..300 {
        h.step(0.01, &hold);
    }
    assert!(!h.cat.guarding, "a bolha não acabou");
}

#[test]
fn tanque_casca_e_paozinho() {
    let Some(mut h) = casa_com(Classe::Tanque) else {
        return;
    };
    assert_eq!(h.cat.casca, classes::CASCA_MAX);
    let lives = h.hud.lives;
    assert!(!h.hurt_by(2));
    assert_eq!(h.cat.casca, classes::CASCA_MAX - 1);
    assert_eq!(h.hud.lives, lives);
    boneco(&mut h, 30.0, 0.0, 60.0);
    h.hit_cool = 0.0;
    h.step(
        0.01,
        &Input {
            aim: true,
            ..Default::default()
        },
    );
    assert!(h.cat.pao > 0.0 && h.cat.invulnerable());
    assert_eq!(h.cat.frame(), "loaf");
    passa(&mut h, 3.2);
    assert_eq!(h.mobs[0].hp, 60.0 - classes::PAO_ONDA_DANO);
}

#[test]
fn arqueiro_carrega_a_flecha_e_deixa_armadilha() {
    let Some(mut h) = casa_com(Classe::Arqueiro) else {
        return;
    };
    // Clique rápido: flecha leve.
    h.step(
        0.01,
        &Input {
            attack: true,
            attack_held: true,
            look: Some((60.0, 0.0)),
            ..Default::default()
        },
    );
    h.step(0.01, &Input::default());
    assert_eq!(h.arrows.len(), 1);
    assert_eq!(h.arrows[0].dano, classes::FLECHA_LEVE);
    // Segurando 1 s: flecha carregada que atravessa.
    passa(&mut h, 0.5);
    let held = Input {
        attack_held: true,
        look: Some((60.0, 0.0)),
        ..Default::default()
    };
    h.step(
        0.01,
        &Input {
            attack: true,
            ..held
        },
    );
    for _ in 0..110 {
        h.step(0.01, &held);
    }
    h.step(0.01, &Input::default());
    let a = h.arrows.last().unwrap();
    assert_eq!(a.dano, classes::FLECHA_CARREGADA);
    assert!(a.fura);
    // Direito: pula para trás e deixa a armadilha.
    let x0 = h.cat.x;
    h.step(
        0.01,
        &Input {
            guard: true,
            look: Some((60.0, 0.0)),
            ..Default::default()
        },
    );
    assert_eq!(h.fx.armadilhas.len(), 1);
    passa(&mut h, 0.4);
    assert!(x0 - h.cat.x > 30.0, "pulou só {}", x0 - h.cat.x);
}

#[test]
fn relampago_pula_entre_monstros_e_corre_como_trovao() {
    let Some(mut h) = casa_com(Classe::Relampago) else {
        return;
    };
    boneco(&mut h, 14.0, 0.0, 60.0);
    boneco(&mut h, 40.0, 10.0, 60.0);
    h.step(
        0.01,
        &Input {
            attack: true,
            look: Some((14.0, -12.0)),
            ..Default::default()
        },
    );
    passa(&mut h, 0.3);
    assert!(h.mobs[0].hp < 60.0);
    assert!(h.mobs[1].hp < 60.0, "o raio não pulou");
    // F: corrida trovão.
    let x0 = h.cat.x;
    h.step(
        0.01,
        &Input {
            aim: true,
            look: Some((200.0, -12.0)),
            ..Default::default()
        },
    );
    assert!(h.cat.invulnerable());
    passa(&mut h, 0.3);
    assert!(h.cat.x - x0 > 40.0, "correu só {}", h.cat.x - x0);
}

#[test]
fn bruxo_junta_gotas_e_chama_fantasmas() {
    let Some(mut h) = casa_com(Classe::Bruxo) else {
        return;
    };
    // Sem gotas, o casulo não segura.
    h.step(
        0.01,
        &Input {
            guard: true,
            ..Default::default()
        },
    );
    assert!(!h.cat.guarding);
    boneco(&mut h, 18.0, 0.0, 200.0);
    for _ in 0..4 {
        h.mobs[0].inv = 0.0;
        h.step(
            0.01,
            &Input {
                attack: true,
                look: Some((18.0, -12.0)),
                ..Default::default()
            },
        );
        passa(&mut h, 0.5);
    }
    assert!(
        h.cat.gotas >= 1,
        "dano {} gotas {}",
        h.cat.gotas_dano,
        h.cat.gotas
    );
    h.step(
        0.01,
        &Input {
            guard: true,
            ..Default::default()
        },
    );
    assert!(h.cat.guarding);
    h.step(0.01, &Input::default());
    h.step(
        0.01,
        &Input {
            aim: true,
            ..Default::default()
        },
    );
    assert_eq!(h.fx.fantasmas.len(), classes::FANTASMAS);
    // Três gotas: o golpe que tiraria vida some.
    h.cat.gotas = classes::GOTAS_MAX;
    h.hit_cool = 0.0;
    let lives = h.hud.lives;
    assert!(!h.hurt_by(2));
    assert_eq!(h.hud.lives, lives);
    assert_eq!(h.cat.gotas, 0);
    assert!(casa::MAX_LIVES >= lives);
}

/// Prévia: cada classe usando as três coisas (CLASSES_FILME=pasta).
#[test]
#[ignore]
fn classes_filme() {
    let Some(dir) = std::env::var_os("CLASSES_FILME") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    std::fs::create_dir_all(&dir).unwrap();
    for c in classes::TODAS {
        let Some(mut h) = casa_com(c) else { return };
        for (k, dx) in [(0, 30.0), (1, 50.0), (2, 70.0)] {
            boneco(&mut h, dx, (k as f64 - 1.0) * 14.0, 400.0);
        }
        let mut frames = Vec::new();
        let look = Some((50.0, -12.0));
        let plan: Vec<Input> = (0..150)
            .map(|i| match i {
                5 => Input {
                    attack: true,
                    attack_held: true,
                    look,
                    ..Default::default()
                },
                6..=30 => Input {
                    attack_held: c == Classe::Arqueiro,
                    look,
                    ..Default::default()
                },
                40 => Input {
                    attack: true,
                    look,
                    ..Default::default()
                },
                60..=85 => Input {
                    guard: true,
                    look,
                    ..Default::default()
                },
                95..=97 => Input {
                    aim: true,
                    look,
                    ..Default::default()
                },
                _ => Input {
                    look,
                    ..Default::default()
                },
            })
            .collect();
        for inp in &plan {
            h.step(1.0 / 30.0, inp);
            frames.push(snapshot(&h));
        }
        let name = format!("{:?}", c).to_lowercase();
        write_frames(&dir.join(name), &frames);
    }
}

fn snapshot(h: &House) -> (i32, i32, Vec<u32>) {
    let cor = prismo::config::COLORS
        .iter()
        .find(|c| Classe::da_cor(c.0) == h.cat.classe)
        .map_or(0xe8893f, |c| c.2);
    let pal = [cor; 3];
    let look = casa::Look {
        table: prismo::layout::Table::simple(),
        pal: &pal,
        scale: casa::HOUSE_SCALE,
    };
    let mut buf = Vec::new();
    casa::render_world(h, &look, &mut buf);
    let (vx, vy, vw, vh) = h.view();
    // Os monstros (sem o pacote, um bloco no lugar do corpo).
    for m in &h.mobs {
        let b = m.body();
        let c = if m.flash > 0.0 {
            0xffffff
        } else if m.stun > 0.0 {
            0x8a8a5c
        } else {
            0x5a8a3c
        };
        for y in b.1 as i32..b.3 as i32 {
            for x in b.0 as i32..b.2 as i32 {
                let (x, y) = (x - vx, y - vy);
                if x >= 0 && y >= 0 && x < vw && y < vh {
                    buf[(y * vw + x) as usize] = c;
                }
            }
        }
    }
    casa::render_fx(h, &mut buf);
    (vw, vh, buf)
}

fn write_frames(dir: &std::path::Path, frames: &[(i32, i32, Vec<u32>)]) {
    std::fs::create_dir_all(dir).unwrap();
    for (i, (w, h, px)) in frames.iter().enumerate() {
        let mut ppm = format!("P6 {w} {h} 255\n").into_bytes();
        for p in px {
            ppm.extend_from_slice(&[(p >> 16) as u8, (p >> 8) as u8, *p as u8]);
        }
        std::fs::write(dir.join(format!("{i:03}.ppm")), ppm).unwrap();
    }
}

#[test]
fn tem_mapa_para_testar() {
    // Sem a pasta de mapas os testes acima não rodam nada.
    if std::env::var_os("PRISMO_MAPAS").is_some() {
        assert!(House::new().is_some());
    }
}

#[test]
fn defesa_vira_para_o_mouse() {
    for c in [
        Classe::Guerreiro,
        Classe::Tanque,
        Classe::Mago,
        Classe::Relampago,
    ] {
        let Some(mut h) = casa_com(c) else { return };
        let esq = Input {
            guard: true,
            look: Some((-40.0, 0.0)),
            ..Default::default()
        };
        h.step(0.01, &esq);
        assert!(h.cat.guarding, "{c:?}");
        assert_eq!(h.cat.face, -1, "{c:?} não virou para o mouse");
        // Segurando a defesa, o mouse passa para o outro lado: vira junto,
        // mesmo andando para a esquerda.
        h.step(
            0.01,
            &Input {
                look: Some((40.0, 0.0)),
                dx: -1.0,
                ..esq
            },
        );
        assert!(h.cat.guarding, "{c:?}");
        assert_eq!(h.cat.face, 1, "{c:?} ficou travado");
    }
}

#[test]
fn escudo_so_segura_de_frente() {
    let Some(mut h) = casa_com(Classe::Guerreiro) else {
        return;
    };
    let guard = Input {
        guard: true,
        look: Some((40.0, 0.0)),
        ..Default::default()
    };
    h.step(0.01, &guard);
    assert_eq!(h.cat.face, 1);
    let x = h.cat.x;
    let vidas = h.hud.lives;
    assert!(
        !h.hurt_from_at(2, false, Some(x + 20.0)),
        "de frente segura"
    );
    assert_eq!(h.hud.lives, vidas);
    assert!(
        h.hurt_from_at(2, false, Some(x - 20.0)),
        "pelas costas passa"
    );
    assert!(h.hud.lives < vidas);
    assert!(h.cat.guarding, "continua defendendo");
}

#[test]
fn habilidades_saem_para_o_mouse() {
    // Passo sombrio do preto: vai para o mouse, não para onde anda.
    let Some(mut h) = casa_com(Classe::Assassino) else {
        return;
    };
    let x0 = h.cat.x;
    h.step(
        0.01,
        &Input {
            guard: true,
            dx: 1.0,
            look: Some((-60.0, 0.0)),
            ..Default::default()
        },
    );
    passa(&mut h, 0.3);
    assert!(x0 - h.cat.x > 20.0, "andou {}", x0 - h.cat.x);
    // F de quem não mira (bênção, pãozinho): vira para o mouse.
    for c in [Classe::Curandeiro, Classe::Tanque, Classe::Bruxo] {
        let Some(mut h) = casa_com(c) else { return };
        h.step(
            0.01,
            &Input {
                aim: true,
                look: Some((-40.0, 0.0)),
                ..Default::default()
            },
        );
        assert_eq!(h.cat.face, -1, "{c:?}");
    }
}

/// A recarga do F vai para a borda da gema, na cor da pelagem.
#[test]
fn recarga_do_f_vai_para_a_gema() {
    let Some(mut h) = casa_com(Classe::Mago) else {
        return;
    };
    h.cat.f_cool = Classe::Mago.recarga_f() / 2.0;
    h.step(0.001, &Input::default());
    assert!((h.hud.recarga - 0.5).abs() < 0.01, "{}", h.hud.recarga);
    assert_eq!(h.hud.cor, 0x8c95a3);
    // O guerreiro não tem recarga no F: a borda fica sempre cheia.
    h.set_classe(Classe::Guerreiro);
    h.step(0.001, &Input::default());
    assert_eq!(h.hud.recarga, 1.0);
}
