// Sem janela de console no Windows.
#![cfg_attr(windows, windows_subsystem = "windows")]

fn main() {
    // Sem console, um erro some calado: anota em
    // %APPDATA%\Cat Panial\erro.txt para dar para ver o que houve.
    #[cfg(windows)]
    std::panic::set_hook(Box::new(|info| {
        if let Some(a) = std::env::var_os("APPDATA") {
            let dir = std::path::Path::new(&a).join("Cat Panial");
            let _ = std::fs::create_dir_all(&dir);
            let _ = std::fs::write(dir.join("erro.txt"), info.to_string());
        }
    }));
    #[cfg(windows)]
    cat_panial::win::run();
    #[cfg(not(windows))]
    eprintln!("Por enquanto o Cat Panial nativo roda só no Windows. No Linux, use a versão em Electron (npm start).");
}
