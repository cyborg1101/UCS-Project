//! `ums-test-kit` — Testcontainers and test data (dev-dependency only).
//!
//! Phase 0 scope (SAD v3.2 §10.3, plan NI-05): types, traits, and dependency
//! edges only. No behaviour, no I/O, no domain rules.
//!
//! PF-T02 scope: the injected clock (`TK-05`) is built first because it needs no
//! container; container-backed parts (`TestDb`, `TestIssuer`, the OpenBao counting
//! decorator) follow in the same task on a Docker-enabled runner (`DEC-17`).
#![forbid(unsafe_code)]
// Phase 0 crates encode SAD §10.3/§10.5 dependency edges with no logic (plan
// RST-02/RST-03, NI-05); the edges are real and are enforced by `xtask
// check-arch`, so declared-but-unreferenced dependencies are intentional.
#![allow(unused_crate_dependencies)]

/// Structural marker for a capability owned by `ums-test-kit` (no logic in Phase 0).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TestKitCapability;

/// Capability marker used by `xtask check-arch` to prove the crate is a real unit.
pub const CAPABILITY: &str = "test-kit";

/// An injected clock so time-based tests never sleep (plan §7.2, `TK-05`).
pub mod clock {
    use std::time::{Duration, SystemTime};

    /// The clock port: production code reads time through this trait so a test can
    /// inject `TestClock` instead of sleeping.
    pub trait Clock: Send + Sync + std::fmt::Debug {
        /// The current instant as seen by the code under test.
        fn now(&self) -> SystemTime;
    }

    /// A controllable clock for tests (`TK-05`).
    ///
    /// Starts frozen at its seed instant; [`TestClock::advance`] moves it forward
    /// without sleeping. The instant is kept behind a `Mutex` so one clock can be
    /// shared across threads (the trait requires `Send + Sync`) and still be
    /// advanced from a test body.
    #[derive(Debug)]
    pub struct TestClock {
        at: std::sync::Mutex<SystemTime>,
    }

    impl TestClock {
        /// A clock frozen at `start` until `advance` is called.
        #[must_use]
        pub fn new(start: SystemTime) -> Self {
            Self {
                at: std::sync::Mutex::new(start),
            }
        }

        /// Move the clock forward by `by` without sleeping.
        pub fn advance(&self, by: Duration) {
            let mut at = self
                .at
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            // `SystemTime + Duration` is the std addition for an instant; it
            // panics only if the resulting instant overflows the platform clock.
            *at += by;
        }
    }

    impl Clock for TestClock {
        fn now(&self) -> SystemTime {
            *self
                .at
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::clock::{Clock, TestClock};
    use std::time::{Duration, Instant, UNIX_EPOCH};

    // trace: PF-T02, TK-05, SAD-22.1
    #[test]
    fn tk_05_injected_clock_advances_without_sleep() {
        let start = UNIX_EPOCH + Duration::from_secs(1_700_000_000);
        let clock = TestClock::new(start);

        assert_eq!(
            clock.now(),
            start,
            "a fresh clock starts at its seed instant"
        );

        // An hour is advanced; the wall clock must not wait for it.
        let wall = Instant::now();
        clock.advance(Duration::from_secs(3_600));
        assert_eq!(
            clock.now(),
            start + Duration::from_secs(3_600),
            "advance() must move now() by exactly the requested duration"
        );
        assert!(
            wall.elapsed() < Duration::from_millis(250),
            "advance() slept for {:?}",
            wall.elapsed()
        );
    }
}
