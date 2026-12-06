// Sem janela de console no Windows.
#![cfg_attr(windows, windows_subsystem = "windows")]

fn main() {
    #[cfg(windows)]
    cat_panial::win::run();
    #[cfg(not(windows))]
    eprintln!("Por enquanto o Cat Panial nativo roda só no Windows. No Linux, use a versão em Electron (npm start).");
}
