//! Small helpers for the effects: random numbers and CPU usage.

use std::{
    fs,
    sync::atomic::{AtomicU64, Ordering},
    thread,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

static SEED: AtomicU64 = AtomicU64::new(0);

/// SplitMix64, enough for lighting effects.
fn random_u64() -> u64 {
    if SEED.load(Ordering::Relaxed) == 0 {
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos() as u64;
        let _ = SEED.compare_exchange(0, now | 1, Ordering::SeqCst, Ordering::SeqCst);
    }
    let mut z = SEED.fetch_add(0x9E37_79B9_7F4A_7C15, Ordering::Relaxed).wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// Random integer in `[min, max]` (inclusive).
pub fn random_range(min: i64, max: i64) -> i64 {
    if max <= min {
        return min;
    }
    min + (random_u64() % ((max - min + 1) as u64)) as i64
}

/// Random number in `[0, 1)`.
pub fn random_f64() -> f64 {
    (random_u64() >> 11) as f64 / (1u64 << 53) as f64
}

/// Fisher-Yates shuffle
pub fn shuffle<T>(v: &mut [T]) {
    for i in (1..v.len()).rev() {
        v.swap(i, random_range(0, i as i64) as usize);
    }
}

pub fn sleep_ms(ms: u64) {
    thread::sleep(Duration::from_millis(ms));
}

/// `(active, total)` CPU time
fn read_cpu() -> (u64, u64) {
    let stat = fs::read_to_string("/proc/stat").unwrap_or_default();
    let vals: Vec<u64> = stat
        .lines()
        .next()
        .unwrap_or_default()
        .split_whitespace()
        .skip(1)
        .take(7)
        .filter_map(|v| v.parse().ok())
        .collect();
    if vals.len() < 7 {
        return (0, 0);
    }
    let total: u64 = vals.iter().sum();
    (total - vals[3] - vals[4], total)
}

/// CPU usage ratio (0..1) sampled over `interval_ms`.
pub fn cpu_use_rate(interval_ms: u64) -> f64 {
    let (a1, t1) = read_cpu();
    sleep_ms(interval_ms);
    let (a2, t2) = read_cpu();
    if t2 <= t1 { 0.0 } else { a2.saturating_sub(a1) as f64 / (t2 - t1) as f64 }
}
