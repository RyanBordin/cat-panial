//! Prismo nativo: o gatinho pixel art que vive na tela.
//! A lógica (cérebro, bolinha, superfícies, quadros) não depende do sistema
//! e é testada com `cargo test`; a parte do Windows fica em `win/`, a do Linux em `linux/`, e o app
//! que junta tudo em `app.rs`.

pub mod activity;
pub mod ball;
pub mod bestiario;
pub mod brain;
pub mod casa;
pub mod cenario;
pub mod classes;
pub mod config;
pub mod controle_arte;
pub mod controles;
pub mod efeitos;
pub mod fonte;
pub mod frames;
pub mod layout;
pub mod masmorra;
pub mod mind;
pub mod monstros;
pub mod musica;
pub mod pack;
pub mod povo;
pub mod quest;
pub mod rng;
pub mod som;
pub mod tela_controles;
pub mod tempo;
pub mod tocador;
pub mod ui;
pub mod world;

pub mod pad;

#[cfg(any(windows, target_os = "linux"))]
pub mod app;
#[cfg(windows)]
pub mod win;
#[cfg(windows)]
pub use win as os;
#[cfg(target_os = "linux")]
pub mod linux;
#[cfg(target_os = "linux")]
pub use linux as os;
