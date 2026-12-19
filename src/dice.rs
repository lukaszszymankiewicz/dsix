use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static STATE: AtomicU64 = AtomicU64::new(0); // 0 means "not seeded yet"

// xorshift generator, returns a number from 0 to n - 1
pub fn random_below(n: usize) -> usize {
    let mut x = STATE.load(Ordering::Relaxed);
    if x == 0 {
        x = seed();
    }

    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    STATE.store(x, Ordering::Relaxed);

    return (x % n as u64) as usize;
}

fn seed() -> u64 {
    let nanos = match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(elapsed) => elapsed.as_nanos() as u64,
        Err(_) => 0,
    };
    return nanos | 1; // xorshift must never start at 0
}

pub fn throw_k6_dice() -> usize {
    return random_below(6);
}
