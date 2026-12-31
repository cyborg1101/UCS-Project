//! Epoch-fenced timer leader (`PF-T16`, plan §5.14; SAD v3.2 §7.6, §13.2;
//! `ADR-0001`).
//!
//! One leader holds the `kernel.leader_lease` lease `kernel.timers` through the
//! scheduler's `app_kernel` pool. A tick publishes every due job through the
//! migrated `kernel.publish_due_jobs` inside the same transaction that renews
//! the lease by its fencing epoch; a frozen leader resuming after expiry is
//! rejected (`LeaseLost`) and writes nothing (`KRN-02`).

use std::fmt;
use std::time::Duration;

use ums_db::lease::{HolderId, Lease, LeaseName};
use ums_db::ModulePool;

use crate::KernelError;

/// Lease name the timer leader competes for.
pub const DEFAULT_TIMER_LEASE: &str = "kernel.timers";

/// Default lease TTL (`kernel.leader_lease`; `DEC-PF-12` value).
pub const DEFAULT_LEASE_TTL: Duration = Duration::from_secs(15);

/// Maximum jobs published per tick (`publish_due_jobs(p_limit)` default).
pub const DEFAULT_PUBLISH_BATCH: i32 = 100;

/// Outcome of one timer tick.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TimerOutcome {
    /// Another instance holds the lease; this instance is idle.
    NotLeader,
    /// The lease was fenced (renewal failed); nothing was published.
    LeaseLost,
    /// The lease was held and `publish_due_jobs` published `published` jobs
    /// under fencing `epoch`.
    Published {
        /// Jobs published during this tick.
        published: u32,
        /// Fencing epoch of the held lease.
        epoch: i64,
    },
}

/// Epoch-fenced timer leader over `kernel.leader_lease`.
pub struct TimerLeader {
    lease_pool: ModulePool,
    lease_name: LeaseName,
    holder: HolderId,
    lease_ttl: Duration,
    batch: i32,
    lease: Option<Lease>,
}

impl fmt::Debug for TimerLeader {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TimerLeader")
            .field("lease_name", &self.lease_name)
            .field("holder", &self.holder)
            .field("lease_ttl", &self.lease_ttl)
            .field("batch", &self.batch)
            .field("epoch", &self.epoch())
            .finish_non_exhaustive()
    }
}

impl TimerLeader {
    /// Build a timer leader over the scheduler lease pool (`app_kernel`).
    ///
    /// # Errors
    /// Returns [`KernelError::InvalidArgument`] when `batch` is not positive or
    /// `lease_ttl` is shorter than one second.
    pub fn new(
        lease_pool: ModulePool,
        holder: HolderId,
        lease_ttl: Duration,
        batch: i32,
    ) -> Result<Self, KernelError> {
        if batch <= 0 {
            return Err(KernelError::InvalidArgument(
                "publish batch must be positive".to_string(),
            ));
        }
        if lease_ttl.as_secs() == 0 {
            return Err(KernelError::InvalidArgument(
                "lease ttl must be at least one whole second".to_string(),
            ));
        }
        let lease_name = LeaseName::new(DEFAULT_TIMER_LEASE)
            .map_err(|err| KernelError::InvalidArgument(err.to_string()))?;
        Ok(Self {
            lease_pool,
            lease_name,
            holder,
            lease_ttl,
            batch,
            lease: None,
        })
    }

    /// Lease name this leader competes for.
    #[must_use]
    pub fn lease_name(&self) -> &LeaseName {
        &self.lease_name
    }

    /// Identity of this leader instance.
    #[must_use]
    pub fn holder(&self) -> &HolderId {
        &self.holder
    }

    /// Current fencing epoch while the lease is held.
    #[must_use]
    pub fn epoch(&self) -> Option<i64> {
        self.lease.as_ref().map(Lease::epoch)
    }

    /// Whether this instance currently holds the lease.
    #[must_use]
    pub fn is_leader(&self) -> bool {
        self.lease.is_some()
    }

    /// Run one tick: acquire or renew the lease and publish due jobs.
    ///
    /// # Errors
    /// Returns [`KernelError::Db`] on a database failure.
    pub async fn run_once(&mut self) -> Result<TimerOutcome, KernelError> {
        let _ = &self.lease_pool;
        Err(KernelError::NotImplemented("timer leader tick"))
    }

    /// Release the held lease (graceful shutdown).
    ///
    /// # Errors
    /// Returns [`KernelError::Db`] when the release call fails.
    pub async fn release_lease(&mut self) -> Result<(), KernelError> {
        let _ = self.lease.take();
        Err(KernelError::NotImplemented("timer leader release"))
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used)]

    use super::{TimerOutcome, DEFAULT_LEASE_TTL, DEFAULT_PUBLISH_BATCH, DEFAULT_TIMER_LEASE};
    use std::time::Duration;
    use ums_db::lease::{HolderId, LeaseName};

    // trace: PF-T16, KRN-01, KRN-02, SAD-13.2
    #[test]
    fn timer_constants_are_valid_inputs() {
        let batch = DEFAULT_PUBLISH_BATCH;
        let ttl = DEFAULT_LEASE_TTL;
        assert!(batch > 0, "the default publish batch is positive");
        assert!(
            ttl >= Duration::from_secs(1),
            "the lease ttl is whole seconds"
        );
        assert!(LeaseName::new(DEFAULT_TIMER_LEASE).is_ok());
        assert!(HolderId::new("timer-1").is_ok());
        let outcome = TimerOutcome::NotLeader;
        assert_eq!(
            outcome,
            TimerOutcome::NotLeader,
            "timer outcome is comparable"
        );
    }
}
