//! Shared exponential retry delays with jitter.

use std::time::Duration;

use rand::Rng;

const INITIAL_DELAY_MS: u64 = 200;
/// Cap for a single retry delay so an unbounded retry budget cannot stall for hours.
const MAX_DELAY_MS: u64 = 5_000;

/// Return a retry delay starting at 200 ms and doubling on each subsequent attempt,
/// with up to 10% jitter, capped at 5 s. Attempts zero and one both use the initial delay.
pub fn backoff(attempt: u64) -> Duration {
    // 200 ms * 2^5 = 6.4 s already exceeds the 5 s cap, so clamp the exponent.
    let shift = attempt.saturating_sub(1).min(5);
    let base = INITIAL_DELAY_MS.saturating_mul(1u64 << shift);
    let jitter = rand::rng().random_range(0.9..1.1);
    Duration::from_millis(((base as f64 * jitter) as u64).min(MAX_DELAY_MS))
}
