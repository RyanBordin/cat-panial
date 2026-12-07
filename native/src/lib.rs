//! Prismo nativo: o gatinho pixel art que vive na tela.
//! A lógica (cérebro, bolinha, superfícies, quadros) não depende do sistema
//! e é testada com `cargo test`; a parte do Windows fica em `win/`.

pub mod activity;
pub mod ball;
pub mod brain;
pub mod bestiario;
pub mod casa;
pub mod cenario;
pub mod classes;
pub mod config;
pub mod fonte;
pub mod frames;
pub mod layout;
pub mod mind;
pub mod monstros;
pub mod pack;
pub mod povo;
pub mod rng;
pub mod ui;
pub mod world;

#[cfg(windows)]
pub mod win;
