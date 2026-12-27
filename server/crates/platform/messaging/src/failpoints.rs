//! Failpoints for `MSG-E01`/`MSG-E02` (`DEC-PF-13`, approved 2026-12-18).
//!
//! The Cargo feature `failpoints` is enabled in test builds only; no external
//! library is used. The release build must not enable the feature (CI checks
//! the release profile).

use std::sync::atomic::{AtomicBool, Ordering};

/// A crash point the relay consults inside its cycle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Failpoint {
    /// `MSG-E01`: after `outbox_fetch`, before `relay_batch`.
    AfterOutboxFetch,
    /// `MSG-E02`: after `relay_batch`, before commit.
    BeforeCommit,
}

static AFTER_OUTBOX_FETCH: AtomicBool = AtomicBool::new(false);
static BEFORE_COMMIT: AtomicBool = AtomicBool::new(false);

fn flag(fp: Failpoint) -> &'static AtomicBool {
    match fp {
        Failpoint::AfterOutboxFetch => &AFTER_OUTBOX_FETCH,
        Failpoint::BeforeCommit => &BEFORE_COMMIT,
    }
}

/// Arm a failpoint for the next cycle.
pub fn arm(fp: Failpoint) {
    flag(fp).store(true, Ordering::SeqCst);
}

/// Disarm every failpoint.
pub fn disarm_all() {
    AFTER_OUTBOX_FETCH.store(false, Ordering::SeqCst);
    BEFORE_COMMIT.store(false, Ordering::SeqCst);
}

/// Whether `fp` is armed.
#[must_use]
pub fn is_armed(fp: Failpoint) -> bool {
    flag(fp).load(Ordering::SeqCst)
}

/// Take (and disarm) `fp`: true when the relay should crash here.
pub fn take(fp: Failpoint) -> bool {
    flag(fp).swap(false, Ordering::SeqCst)
}

#[cfg(test)]
mod tests {
    use super::{arm, disarm_all, is_armed, take, Failpoint};

    // trace: PF-T12, MSG-E01, MSG-E02, DEC-PF-13
    #[test]
    fn armed_failpoint_is_taken_once_then_disarmed() {
        disarm_all();
        assert!(!is_armed(Failpoint::AfterOutboxFetch));
        arm(Failpoint::AfterOutboxFetch);
        assert!(is_armed(Failpoint::AfterOutboxFetch));
        assert!(take(Failpoint::AfterOutboxFetch));
        assert!(!is_armed(Failpoint::AfterOutboxFetch));
        assert!(!take(Failpoint::AfterOutboxFetch));
    }
}
