// Dia e noite pela hora de verdade do PC: de dia no mundo real é dia no
// jogo, de noite é noite. A noite vai das 18h às 6h; das 17h às 18h o céu
// vai alaranjando e das 6h às 7h amanhece. Dormir não passa o tempo.
//
// Para testar: em Configurações, "Período do dia" prende o jogo num período
// (Amanhecer, Dia, Tarde ou Noite); "Hora do PC" volta ao normal. A variável
// de ambiente PRISMO_HORA (ex.: 22 ou 17.5) ainda serve para uma hora exata.

use std::sync::atomic::{AtomicU8, Ordering};

/// Os períodos que dá para prender pelo menu: id no arquivo, nome no menu e
/// a hora que vale enquanto está preso (None = hora do PC).
pub const PERIODOS: [(&str, &str, Option<f64>); 5] = [
    ("real", "Hora do PC", None),
    ("amanhecer", "Amanhecer", Some(6.5)),
    ("dia", "Dia", Some(12.0)),
    ("tarde", "Tarde", Some(17.5)),
    ("noite", "Noite", Some(23.0)),
];

/// O período escolhido no menu (índice em PERIODOS).
static PERIODO: AtomicU8 = AtomicU8::new(0);

/// Prende o jogo num período (índice em PERIODOS; 0 = hora do PC).
pub fn escolhe_periodo(i: usize) {
    PERIODO.store((i % PERIODOS.len()) as u8, Ordering::Relaxed);
}

/// O período escolhido agora (índice em PERIODOS).
pub fn periodo() -> usize {
    PERIODO.load(Ordering::Relaxed) as usize % PERIODOS.len()
}

/// O índice do período pelo id do arquivo ("noite"...).
pub fn periodo_do_id(id: &str) -> Option<usize> {
    PERIODOS.iter().position(|p| p.0 == id)
}

/// Começo e fim da noite (horas).
pub const NOITE_COMECA: f64 = 18.0;
pub const NOITE_ACABA: f64 = 6.0;

/// A hora local agora, de 0 a 24 (com os minutos na fração).
pub fn hora() -> f64 {
    if let Some(h) = std::env::var("PRISMO_HORA")
        .ok()
        .and_then(|v| v.trim().replace(',', ".").parse::<f64>().ok())
        .filter(|h| h.is_finite())
    {
        return h.rem_euclid(24.0);
    }
    if let Some(h) = PERIODOS[periodo()].2 {
        return h;
    }
    hora_do_sistema()
}

#[cfg(windows)]
fn hora_do_sistema() -> f64 {
    use windows_sys::Win32::Foundation::SYSTEMTIME;
    use windows_sys::Win32::System::SystemInformation::GetLocalTime;
    // SAFETY: GetLocalTime só preenche a estrutura que passamos.
    let mut t: SYSTEMTIME = unsafe { std::mem::zeroed() };
    unsafe { GetLocalTime(&mut t) };
    t.wHour as f64 + t.wMinute as f64 / 60.0 + t.wSecond as f64 / 3600.0
}

#[cfg(target_os = "linux")]
fn hora_do_sistema() -> f64 {
    // SAFETY: time e localtime_r só escrevem nas variáveis daqui.
    unsafe {
        let agora = libc::time(std::ptr::null_mut());
        let mut tm: libc::tm = std::mem::zeroed();
        if libc::localtime_r(&agora, &mut tm).is_null() {
            return 12.0;
        }
        tm.tm_hour as f64 + tm.tm_min as f64 / 60.0 + tm.tm_sec as f64 / 3600.0
    }
}

#[cfg(not(any(windows, target_os = "linux")))]
fn hora_do_sistema() -> f64 {
    let s = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    ((s % 86_400) as f64) / 3600.0
}

/// É noite (18h às 6h)?
pub fn e_noite(h: f64) -> bool {
    h >= NOITE_COMECA || h < NOITE_ACABA
}

/// Cor que multiplica a cena em cada hora (canais de 0 a 1). Dia = branco
/// (nada muda).
const DIA: [f64; 3] = [1.0, 1.0, 1.0];
const TARDE: [f64; 3] = [1.0, 0.86, 0.74];
const NOITE: [f64; 3] = [0.36, 0.42, 0.72];
const AURORA: [f64; 3] = [0.82, 0.72, 0.86];

fn mistura(a: [f64; 3], b: [f64; 3], t: f64) -> [f64; 3] {
    let t = t.clamp(0.0, 1.0);
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

/// O tom do céu na hora `h`, ou None de dia.
pub fn tom(h: f64) -> Option<[f64; 3]> {
    let h = h.rem_euclid(24.0);
    let c = match h {
        h if (7.0..17.0).contains(&h) => return None,
        h if (17.0..17.5).contains(&h) => mistura(DIA, TARDE, (h - 17.0) / 0.5),
        h if (17.5..18.0).contains(&h) => mistura(TARDE, NOITE, (h - 17.5) / 0.5),
        h if (6.0..6.5).contains(&h) => mistura(NOITE, AURORA, (h - 6.0) / 0.5),
        h if (6.5..7.0).contains(&h) => mistura(AURORA, DIA, (h - 6.5) / 0.5),
        _ => NOITE,
    };
    Some(c)
}

/// Quanto a noite pesa (0 de dia, 1 de noite fechada): para as luzes.
pub fn escuridao(h: f64) -> f64 {
    match tom(h) {
        None => 0.0,
        Some(c) => ((1.0 - c[0]) / (1.0 - NOITE[0])).clamp(0.0, 1.0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn noite_das_18_as_6() {
        assert!(e_noite(18.0));
        assert!(e_noite(23.9));
        assert!(e_noite(0.0));
        assert!(e_noite(5.99));
        assert!(!e_noite(6.0));
        assert!(!e_noite(12.0));
        assert!(!e_noite(17.99));
    }

    #[test]
    fn dia_sem_tom_e_noite_fechada() {
        assert_eq!(tom(12.0), None);
        assert_eq!(tom(16.9), None);
        assert_eq!(tom(22.0), Some(NOITE));
        assert_eq!(tom(3.0), Some(NOITE));
        assert_eq!(escuridao(12.0), 0.0);
        assert_eq!(escuridao(23.0), 1.0);
        assert!(escuridao(17.6) > 0.0 && escuridao(17.6) < 1.0);
    }

    #[test]
    fn periodos_do_menu() {
        let h = |id: &str| PERIODOS[periodo_do_id(id).unwrap()].2.unwrap();
        assert_eq!(tom(h("dia")), None);
        assert!(!e_noite(h("dia")));
        assert!(!e_noite(h("tarde")) && tom(h("tarde")) == Some(TARDE));
        assert!(!e_noite(h("amanhecer")) && tom(h("amanhecer")) == Some(AURORA));
        assert!(e_noite(h("noite")) && escuridao(h("noite")) == 1.0);
        assert_eq!(PERIODOS[0].2, None);
    }
}
