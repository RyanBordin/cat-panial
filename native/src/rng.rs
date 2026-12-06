// Sorteios do gato: um gerador simples (xorshift), sem dependências.

use std::cell::Cell;

thread_local! {
    static STATE: Cell<u64> = Cell::new(seed_from_time());
}

fn seed_from_time() -> u64 {
    let t = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(1);
    t | 1
}

/// Fixa a semente (para testes repetíveis).
pub fn seed(s: u64) {
    STATE.with(|c| c.set(s.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1));
}

/// Número aleatório em [0, 1).
pub fn rnd() -> f64 {
    STATE.with(|c| {
        let mut x = c.get();
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        c.set(x);
        (x.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 11) as f64 / (1u64 << 53) as f64
    })
}

pub fn rnd_range(a: f64, b: f64) -> f64 {
    a + rnd() * (b - a)
}

pub fn chance(p: f64) -> bool {
    rnd() < p
}
