// A saída de som no Linux: o exe é estático (sem libasound nem
// libpulse), então o som vai por um cano para o tocador do sistema:
// `pacat` (PulseAudio ou PipeWire), `pw-cat` ou `aplay`. Sem nenhum deles,
// o jogo fica mudo e segue normal.

use std::io::Write;
use std::os::unix::io::AsRawFd;
use std::process::{Command, Stdio};

const TOCADORES: [(&str, &[&str]); 3] = [
    (
        "pacat",
        &[
            "--playback",
            "--raw",
            "--format=s16le",
            "--rate=44100",
            "--channels=1",
            "--latency-msec=60",
            "--client-name=Prismo",
        ],
    ),
    (
        "pw-cat",
        &[
            "--playback",
            "--rate",
            "44100",
            "--channels",
            "1",
            "--format",
            "s16",
            "--latency",
            "60ms",
            "-",
        ],
    ),
    (
        "aplay",
        &[
            "-q",
            "-t",
            "raw",
            "-f",
            "S16_LE",
            "-r",
            "44100",
            "-c",
            "1",
            "--buffer-time=80000",
            "-",
        ],
    ),
];

pub fn som_inicia() {
    let _ = std::thread::Builder::new().name("som".into()).spawn(|| {
        let mut amostras = vec![0i16; 512];
        let mut buf = Vec::new();
        let mut bytes = vec![0u8; 1024];
        for (prog, args) in TOCADORES {
            let filho = Command::new(prog)
                .args(args)
                .stdin(Stdio::piped())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn();
            let Ok(mut filho) = filho else { continue };
            let Some(mut cano) = filho.stdin.take() else {
                continue;
            };
            // Cano curtinho: o som sai logo depois de pedido (sem atraso).
            unsafe {
                libc::fcntl(cano.as_raw_fd(), libc::F_SETPIPE_SZ, 4096);
            }
            let mut tocou = false;
            loop {
                crate::tocador::preenche(&mut amostras, &mut buf);
                for (i, a) in amostras.iter().enumerate() {
                    bytes[i * 2..i * 2 + 2].copy_from_slice(&a.to_le_bytes());
                }
                if cano.write_all(&bytes).is_err() {
                    break;
                }
                tocou = true;
            }
            let _ = filho.kill();
            let _ = filho.wait();
            if tocou {
                // Tocou e o tocador caiu: tenta de novo daqui a pouco.
                std::thread::sleep(std::time::Duration::from_secs(2));
            }
        }
    });
}
