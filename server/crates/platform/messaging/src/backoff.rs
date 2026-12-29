//! Consumer retry backoff (`PF-T13`, `DEC-PF-04`; legacy K-09 T08).
//!
//! Schedule: base 1 s, exponential x2, jitter ±30 %, cap 5 min applied after
//! jitter, dead-letter after 10 attempts. The ceiling is applied to the final
//! (post-jitter) value so the +30 % jitter can never push a retry past five
//! minutes.

use std::time::Duration;

/// Attempts before an event is dead-lettered (`DEC-PF-04`, SAD §17.5 `E-11`).
pub const MAX_ATTEMPTS: u32 = 10;
/// Base delay for attempt 1 (1 s).
pub const BASE_DELAY: Duration = Duration::from_secs(1);
/// Ceiling applied to the final, post-jitter delay (5 min).
pub const MAX_DELAY: Duration = Duration::from_secs(300);
/// Jitter percentage of the base (±30 %).
pub const JITTER_PERCENT: u32 = 30;

/// Configurable backoff policy (`DEC-PF-04`; `ConsumerConfig::backoff`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackoffPolicy {
    /// Delay for attempt 1 before jitter.
    pub base: Duration,
    /// Exponential growth factor per attempt.
    pub factor: u32,
    /// Jitter percentage of the base, applied symmetrically (`±jitter`).
    pub jitter_percent: u32,
    /// Ceiling applied to the final, post-jitter delay.
    pub cap: Duration,
    /// Attempts after which an event moves to `{schema}.dead_letter`.
    pub max_attempts: u32,
}

impl Default for BackoffPolicy {
    fn default() -> Self {
        Self {
            base: BASE_DELAY,
            factor: 2,
            jitter_percent: JITTER_PERCENT,
            cap: MAX_DELAY,
            max_attempts: MAX_ATTEMPTS,
        }
    }
}

impl BackoffPolicy {
    /// Delay before retrying `attempt` (1-based) with `unit` in `[0, 1)` as
    /// the random source (`DEC-PF-04`, legacy `backoffDelayMs`).
    ///
    /// The ceiling is applied to the final, post-jitter value so the +30 %
    /// jitter can never push a retry past five minutes.
    #[must_use]
    pub fn delay(&self, attempt: u32, unit: f64) -> Duration {
        let exponent = attempt.saturating_sub(1).min(40);
        let growth = u64::from(self.factor).saturating_pow(exponent);
        let cap_ms = u64::try_from(self.cap.as_millis()).unwrap_or(u64::MAX);
        let base_ms = u64::try_from(self.base.as_millis())
            .unwrap_or(cap_ms)
            .saturating_mul(growth)
            .min(cap_ms);
        let unit = if unit.is_finite() {
            unit.clamp(0.0, 1.0)
        } else {
            0.5
        };
        let jitter = base_ms as f64 * (f64::from(self.jitter_percent) / 100.0) * (unit * 2.0 - 1.0);
        let value = (base_ms as f64 + jitter).round().clamp(0.0, cap_ms as f64);
        Duration::from_millis(value as u64)
    }

    /// Effective sleep between poll cycles: the normal interval while healthy,
    /// the backoff while consecutive cycles fail (legacy `nextPollDelayMs`).
    #[must_use]
    pub fn poll_delay(&self, consecutive_failures: u32, normal: Duration, unit: f64) -> Duration {
        if consecutive_failures == 0 {
            normal
        } else {
            self.delay(consecutive_failures, unit)
        }
    }

    /// Whether `attempts` recorded failures have exhausted the retry budget.
    #[must_use]
    pub fn is_exhausted(&self, attempts: u32) -> bool {
        attempts >= self.max_attempts
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used)]

    use super::{BackoffPolicy, BASE_DELAY, JITTER_PERCENT, MAX_ATTEMPTS, MAX_DELAY};

    // trace: PF-T13, MSG-E11, K09-T08, DEC-PF-04
    #[test]
    fn backoff_defaults_match_decision_pf_04() {
        let policy = BackoffPolicy::default();
        assert_eq!(policy.base, BASE_DELAY);
        assert_eq!(policy.base.as_millis(), 1_000);
        assert_eq!(policy.factor, 2);
        assert_eq!(policy.jitter_percent, JITTER_PERCENT);
        assert_eq!(policy.jitter_percent, 30);
        assert_eq!(policy.cap, MAX_DELAY);
        assert_eq!(policy.cap.as_secs(), 300);
        assert_eq!(policy.max_attempts, MAX_ATTEMPTS);
        assert_eq!(policy.max_attempts, 10);
        assert!(!policy.is_exhausted(9));
        assert!(policy.is_exhausted(10));
    }

    // trace: PF-T13, K09-T08, DEC-PF-04
    #[test]
    fn backoff_grows_from_one_second_to_the_cap_and_never_exceeds_it() {
        let policy = BackoffPolicy::default();
        assert_eq!(policy.delay(1, 0.5).as_millis(), 1_000);
        assert_eq!(policy.delay(2, 0.5).as_millis(), 2_000);
        assert_eq!(policy.delay(3, 0.5).as_millis(), 4_000);

        // Jitter stays inside +-30 % of the base for the attempt.
        for unit in [0.0_f64, 0.25, 0.75, 0.999_999] {
            let value = policy.delay(4, unit).as_millis() as f64;
            assert!(
                (8_000.0 * 0.7..=8_000.0 * 1.3).contains(&value),
                "attempt 4 delay {value} ms outside 8000 +-30 %"
            );
        }

        // Never above the five-minute ceiling, however many attempts.
        assert!(policy.delay(50, 0.999_999) <= MAX_DELAY);
        assert!(policy.delay(MAX_ATTEMPTS, 0.5) <= MAX_DELAY);
        assert_eq!(policy.delay(MAX_ATTEMPTS, 0.5), MAX_DELAY);
    }

    // trace: PF-T13, K09-T08, DEC-PF-04
    #[test]
    fn poll_delay_uses_normal_interval_when_healthy_and_backoff_while_failing() {
        let policy = BackoffPolicy::default();
        let normal = std::time::Duration::from_millis(250);
        assert_eq!(policy.poll_delay(0, normal, 0.5), normal);
        assert_eq!(policy.poll_delay(1, normal, 0.5).as_millis(), 1_000);
        assert_eq!(policy.poll_delay(2, normal, 0.5).as_millis(), 2_000);
        assert_eq!(policy.poll_delay(3, normal, 0.5).as_millis(), 4_000);
        assert_eq!(policy.poll_delay(4, normal, 0.5).as_millis(), 8_000);
        assert!(policy.poll_delay(50, normal, 0.999_999) <= MAX_DELAY);
    }
}
