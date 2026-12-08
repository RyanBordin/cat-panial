// Quem está tocando som agora: pergunta ao PulseAudio (ou ao PipeWire, que
// responde igual) quais programas têm som saindo e não pausado. Só isso:
// nada do conteúdo do som. Sem o `pactl` instalado, desiste quieto.

use std::process::{Command, Stdio};

#[derive(Default)]
pub struct Audio {
    broken: bool,
}

impl Audio {
    pub fn playing(&mut self, own_pid: u32) -> Vec<u32> {
        if self.broken {
            return Vec::new();
        }
        let out = Command::new("pactl")
            .args(["list", "sink-inputs"])
            .env("LC_ALL", "C")
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .output();
        let Ok(out) = out else {
            self.broken = true;
            return Vec::new();
        };
        parse(&String::from_utf8_lossy(&out.stdout), own_pid)
    }
}

/// Os processos das entradas de som que não estão pausadas.
fn parse(text: &str, own_pid: u32) -> Vec<u32> {
    let mut out = Vec::new();
    let mut corked = false;
    let mut pid: Option<u32> = None;
    let mut flush = |corked: bool, pid: Option<u32>| {
        if let Some(p) = pid.filter(|&p| p != own_pid && !corked) {
            if !out.contains(&p) {
                out.push(p);
            }
        }
    };
    for line in text.lines() {
        let l = line.trim();
        if l.starts_with("Sink Input #") {
            flush(corked, pid.take());
            corked = false;
        } else if let Some(v) = l.strip_prefix("Corked:") {
            corked = v.trim() == "yes";
        } else if let Some(v) = l.strip_prefix("application.process.id = ") {
            pid = v.trim().trim_matches('"').parse().ok();
        }
    }
    flush(corked, pid);
    out
}

#[cfg(test)]
mod tests {
    #[test]
    fn le_o_pactl() {
        let t = "Sink Input #12\n\tCorked: no\n\tProperties:\n\t\tapplication.process.id = \"4321\"\n\
                 Sink Input #13\n\tCorked: yes\n\tProperties:\n\t\tapplication.process.id = \"99\"\n";
        assert_eq!(super::parse(t, 1), vec![4321]);
    }
}
