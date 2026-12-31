//! P-05 outside-transaction guard (PF-T07, SAD §11.3).
//!
//! The task-local flag is raised by `tenant_tx` (PF-T08) for the lifetime of
//! the transaction future. `assert_outside_tx` panics in development/test and
//! records the canonical metric plus an error log in production.

use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::OnceLock;

use ums_observability::metrics::{Metrics, P05_VIOLATIONS_TOTAL};

tokio::task_local! {
    pub(crate) static IN_TX: ();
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

/// Whether the current task is inside a `tenant_tx` transaction.
#[must_use]
pub(crate) fn in_transaction() -> bool {
    IN_TX.try_with(|()| ()).is_ok()
}

#[allow(clippy::panic)] // P-05 requires a panic in development/test (SAD §11.3)
fn panic_p05(op: &'static str) -> ! {
    panic!("P-05 violation: {op} called inside a transaction");
}

/// Proof token that a future runs inside [`in_tx_scope`]. Only this crate can
/// construct it; [`crate::TenantTx::from_tx`] requires one so a caller that
/// opens its own transaction cannot bypass the P-05 in-transaction flag.
#[derive(Debug, Clone, Copy)]
pub struct InTxScope(());

/// Scope the closure's future as "inside a transaction" for the P-05 guard
/// (`PF-T13` consumer batch: the transaction is opened by the caller, not by
/// `tenant_tx`, but handler effects run inside it). The closure receives the
/// [`InTxScope`] token required by [`crate::TenantTx::from_tx`].
pub async fn in_tx_scope<F, Fut, T>(f: F) -> T
where
    F: FnOnce(InTxScope) -> Fut,
    Fut: std::future::Future<Output = T>,
{
    IN_TX.scope((), f(InTxScope(()))).await
}

/// Assert that an adapter (S3, AI, SMTP, FCM) is called outside a transaction.
///
/// SAD §11.3 P-05: panics in development/test and records a metric plus an
/// alert log in production.
pub fn assert_outside_tx(op: &'static str) {
    if !in_transaction() {
        return;
    }
    match p05_mode() {
        P05Mode::Panic => panic_p05(op),
        P05Mode::Record => {
            p05_metrics().inc_p05_violation();
            tracing::error!(
                op,
                metric = P05_VIOLATIONS_TOTAL,
                "P-05 violation: transaction-unsafe adapter called inside a transaction"
            );
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::unwrap_used)]

    use super::{assert_outside_tx, p05_metrics, p05_mode, set_p05_mode, P05Mode, IN_TX};

    static MODE_LOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

    // trace: PF-T07, DB-T08, SAD-11.3, P-05
    #[tokio::test]
    #[should_panic(expected = "P-05 violation")]
    async fn db_t08_assert_outside_tx_inside_transaction_panics_in_test_mode() {
        let _guard = MODE_LOCK.lock().await;
        set_p05_mode(P05Mode::Panic);
        IN_TX
            .scope((), async {
                assert_outside_tx("object-store:put");
            })
            .await;
    }

    // trace: PF-T07, DB-T08, SAD-11.3, P-05
    #[tokio::test]
    async fn assert_outside_tx_outside_a_transaction_does_not_panic() {
        let _guard = MODE_LOCK.lock().await;
        set_p05_mode(P05Mode::Panic);
        assert_outside_tx("object-store:get");
    }

    // trace: PF-T07, DB-T08, K04-T05.3, SAD-11.3
    #[tokio::test]
    async fn p05_record_mode_increments_metric_and_does_not_panic() {
        let _guard = MODE_LOCK.lock().await;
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
