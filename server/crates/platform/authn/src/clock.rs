//! Injected clock for authentication (plan §5.12; `ATH-05`, `ATH-06`, `ATH-07`).

use std::fmt;

use chrono::{DateTime, Utc};

/// The clock port: authentication reads time through this trait so tests can
/// inject a frozen clock instead of sleeping.
pub trait AuthnClock: Send + Sync + fmt::Debug {
    /// The current instant as seen by authentication.
    fn now(&self) -> DateTime<Utc>;
}

/// Wall-clock implementation of [`AuthnClock`].
#[derive(Debug, Default, Clone, Copy)]
pub struct SystemClock;

impl AuthnClock for SystemClock {
    fn now(&self) -> DateTime<Utc> {
        Utc::now()
    }
}
