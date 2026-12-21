//! In-process benchmarking for the `--bench` mode of `main!`.

use std::hint::black_box;
use std::time::{Duration, Instant};

/// Keep sampling until this much time has been spent in the function under test...
const BUDGET: Duration = Duration::from_millis(500);
/// ...but always take at least this many samples, however slow it is...
const MIN_SAMPLES: usize = 3;
/// ...and never more than this many, however fast.
const MAX_SAMPLES: usize = 100_000;

/// Whether the process was started with `--bench`.
pub fn requested() -> bool {
    std::env::args().skip(1).any(|arg| arg == "--bench")
}

/// Calls `f` repeatedly and prints the fastest and median time of a single call, e.g.
/// `[bench] problem1: min 6.89ms, median 7.02ms, 72 samples`.
///
/// Each call is timed on its own, so a result's drop is not counted, but the clock's own
/// overhead (tens of nanoseconds) is: don't read much into times below a microsecond.
pub fn run<T>(name: &str, mut f: impl FnMut() -> T) {
    let mut samples = Vec::new();
    let mut spent = Duration::ZERO;
    while samples.len() < MIN_SAMPLES || (spent < BUDGET && samples.len() < MAX_SAMPLES) {
        let start = Instant::now();
        let result = black_box(f());
        let elapsed = start.elapsed();
        drop(result);
        samples.push(elapsed);
        spent += elapsed;
    }
    samples.sort_unstable();
    println!(
        "[bench] {}: min {:.2?}, median {:.2?}, {} samples",
        name,
        samples[0],
        samples[samples.len() / 2],
        samples.len()
    );
}
