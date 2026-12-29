//! `ums-test-kit` — Testcontainers and test data (dev-dependency only).
//!
//! PF-T02 scope (plan §7.2): the injected clock (`TK-05`), the shared migrate
//! chain applied to a fresh database per test (`TK-01`), PgBouncer with `[users]`
//! pool sizes per SP-01 (`TK-02`), sealed OpenBao (`TK-03`), `TestIssuer` for
//! ES256 tokens and DPoP proofs (`TK-04`), the OpenBao counting decorator
//! (`TK-06`), the two development tenants, and the digest-pinned containers.
//! `ums-test-kit` stays a dev-dependency only (`check-arch`).
#![forbid(unsafe_code)]
// Phase 0 crates encode SAD §10.3/§10.5 dependency edges; declared-but-unused
// dependencies remain intentional for the platform edges.
#![allow(unused_crate_dependencies)]

/// Structural marker for a capability owned by `ums-test-kit`.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TestKitCapability;

/// Capability marker used by `xtask check-arch` to prove the crate is a real unit.
pub const CAPABILITY: &str = "test-kit";

/// The error type shared by the test kit.
pub type TestKitResult<T> = Result<T, Box<dyn std::error::Error + Send + Sync + 'static>>;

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

pub mod containers;
pub mod db;
pub mod environment;
pub mod fixtures;
pub mod identity;
pub mod issuer;
pub mod jose;
pub mod openbao;
pub mod s07;
pub mod seaweedfs;
pub mod tenants;
pub mod valkey;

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
