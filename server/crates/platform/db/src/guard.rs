//! P-05 outside-transaction guard (PF-T07, SAD §11.3).
//!
//! RED stub: the task-local marker exists so the unit test compiles, but
//! `assert_outside_tx` is a no-op and is not re-exported yet.

use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::OnceLock;

use ums_observability::metrics::Metrics;

tokio::task_local! {
    static IN_TX: ();
}

/// How `assert_outside_tx` reacts to a violation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum P05Mode {
    /// Panic (development and test; DB-T08).
    Panic,
    /// Record metric and alert log (production; K04-T05.3).
    Record,
}

const MODE_PANIC: u8 = 0;
const MODE_RECORD: u8 = 1;

static P05_MODE: AtomicU8 = AtomicU8::new(if cfg!(debug_assertions) {
    MODE_PANIC
} else {
    MODE_RECORD
});

static P05_METRICS: OnceLock<Metrics> = OnceLock::new();

/// The shared P-05 metrics registry (canonical `ucs_p05_violations_total`).
#[must_use]
pub fn p05_metrics() -> &'static Metrics {
    P05_METRICS.get_or_init(Metrics::new)
}

/// Current P-05 violation mode.
#[must_use]
pub fn p05_mode() -> P05Mode {
    if P05_MODE.load(Ordering::Relaxed) == MODE_RECORD {
        P05Mode::Record
    } else {
        P05Mode::Panic
    }
}

/// Override the P-05 violation mode (configuration / tests).
pub fn set_p05_mode(mode: P05Mode) {
    let value = match mode {
        P05Mode::Panic => MODE_PANIC,
        P05Mode::Record => MODE_RECORD,
    };
    P05_MODE.store(value, Ordering::Relaxed);
}

/// Assert that an adapter (S3, AI, SMTP, FCM) is called outside a transaction.
///
/// SAD §11.3 P-05: panics in development/test and records a metric plus an
/// alert log in production.
pub fn assert_outside_tx(_op: &'static str) {
    let _ = IN_TX.try_with(|()| ());
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::unwrap_used)]

    use super::{assert_outside_tx, p05_metrics, p05_mode, set_p05_mode, P05Mode, IN_TX};

    // trace: PF-T07, DB-T08, SAD-11.3, P-05
    #[tokio::test]
    #[should_panic(expected = "P-05 violation")]
    async fn db_t08_assert_outside_tx_inside_transaction_panics_in_test_mode() {
        set_p05_mode(P05Mode::Panic);
        IN_TX
            .scope((), async {
                assert_outside_tx("object-store:put");
            })
            .await;
    }

    // trace: PF-T07, DB-T08, K04-T05.3, SAD-11.3
    #[tokio::test]
    async fn p05_record_mode_increments_metric_and_does_not_panic() {
        set_p05_mode(P05Mode::Record);
        assert_eq!(p05_mode(), P05Mode::Record);
        let before = p05_metrics().render_prometheus();
        IN_TX
            .scope((), async {
                assert_outside_tx("object-store:put");
            })
            .await;
        let after = p05_metrics().render_prometheus();
        assert_ne!(before, after, "record mode must increment the metric");
        assert!(after.contains("ucs_p05_violations_total"));
        set_p05_mode(P05Mode::Panic);
    }
}
