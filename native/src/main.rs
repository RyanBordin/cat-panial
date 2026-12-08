// Sem janela de console no Windows.
#![cfg_attr(windows, windows_subsystem = "windows")]

fn main() {
    // Sem console, um erro some calado: anota em erro.txt, na pasta do
    // Prismo (%APPDATA%\Prismo no Windows, ~/.config/prismo no Linux).
    #[cfg(any(windows, target_os = "linux"))]
    std::panic::set_hook(Box::new(|info| {
        if let Some(dir) = prismo::os::data_dir() {
            let _ = std::fs::create_dir_all(&dir);
            let _ = std::fs::write(dir.join("erro.txt"), info.to_string());
        }
        eprintln!("{info}");
    }));
    #[cfg(any(windows, target_os = "linux"))]
    prismo::app::run();
    #[cfg(not(any(windows, target_os = "linux")))]
    eprintln!("O Prismo roda no Windows e no Linux.");
}
