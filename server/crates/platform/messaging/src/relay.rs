//! `Relay` — single-writer outbox relay (`PF-T12`, plan §5.11.2; ADR-05;
//! SAD v3.2 §17.2, §13.2; legacy K-08).
//!
//! One cycle: acquire/renew the writer lease (migrated `messaging.acquire_lease`
//! / `renew_lease` / `release_lease`), then in one transaction per schema
//! `{schema}.outbox_fetch(limit)` → `messaging.relay_batch(epoch, events)` →
//! `{schema}.outbox_ack(ids)`; commit; optionally publish `relay:wake` (a
//! Valkey failure does not affect correctness, E-10). A stale epoch is rejected
//! by `relay_batch` (E-03/E-04).

use std::fmt;
use std::sync::Arc;
use std::time::Duration;

use ums_db::lease::{HolderId, Lease, LeaseName};
use ums_db::ModulePool;

use crate::{MsgError, SchemaName, WakeNotifier};

/// Lease name used by the outbox relay in `messaging.writer_lease`.
pub const WRITER_LEASE_NAME: &str = "messaging.relay_writer";

/// Working lease TTL: longer than one poll interval so renewal can fail cleanly.
pub const DEFAULT_LEASE_TTL: Duration = Duration::from_secs(15);

/// Default `outbox_fetch(limit)` batch size.
pub const DEFAULT_RELAY_BATCH: usize = 100;

/// Configuration for one [`Relay`] instance.
#[derive(Debug, Clone)]
pub struct RelayConfig {
    /// Identity of this relay process (`messaging.acquire_lease(p_owner, ...)`).
    pub holder: HolderId,
    /// Module schemas whose outbox this relay drains.
    pub schemas: Vec<SchemaName>,
    /// Rows fetched per schema per cycle.
    pub batch: usize,
    /// Lease TTL.
    pub lease_ttl: Duration,
}

/// Outcome of one relay cycle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RelayOutcome {
    /// Another instance holds the writer lease; nothing was drained.
    NotLeader,
    /// The lease was lost before the batch committed; the batch rolled back.
    LeaseLost,
    /// The lease was held and one cycle completed.
    Drained {
        /// Fencing epoch of the held lease.
        epoch: i64,
        /// Outbox rows fetched across schemas.
        fetched: u64,
        /// New events appended to `messaging.event_log`.
        appended: u64,
        /// Outbox rows acknowledged.
        acked: u64,
    },
}

/// Epoch-fenced outbox relay.
pub struct Relay {
    pool: ModulePool,
    lease_name: LeaseName,
    config: RelayConfig,
    wake: Option<Arc<dyn WakeNotifier>>,
    lease: Option<Lease>,
}

impl fmt::Debug for Relay {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Relay")
            .field("lease_name", &self.lease_name)
            .field("holder", &self.config.holder)
            .field("schemas", &self.config.schemas)
            .field("batch", &self.config.batch)
            .field("epoch", &self.epoch())
            .finish_non_exhaustive()
    }
}

impl Relay {
    /// Build a relay over the relay pool (`app_relay`).
    ///
    /// # Errors
    /// Returns [`MsgError::InvalidEnvelope`] when the batch is zero or the
    /// lease name cannot be built.
    pub fn new(pool: ModulePool, config: RelayConfig) -> Result<Self, MsgError> {
        if config.batch == 0 {
            return Err(MsgError::InvalidEnvelope(
                "relay batch must be positive".to_string(),
            ));
        }
        let lease_name = LeaseName::new(WRITER_LEASE_NAME)
            .map_err(|err| MsgError::InvalidEnvelope(err.to_string()))?;
        Ok(Self {
            pool,
            lease_name,
            config,
            wake: None,
            lease: None,
        })
    }

    /// Attach a `relay:wake` notifier (optional; failures are ignored).
    #[must_use]
    pub fn with_wake(mut self, wake: Arc<dyn WakeNotifier>) -> Self {
        self.wake = Some(wake);
        self
    }

    /// Current fencing epoch while the lease is held.
    #[must_use]
    pub fn epoch(&self) -> Option<i64> {
        self.lease.as_ref().map(Lease::epoch)
    }

    /// Module schemas this relay drains.
    #[must_use]
    pub fn schemas(&self) -> &[SchemaName] {
        &self.config.schemas
    }

    /// Lease name this relay competes for.
    #[must_use]
    pub fn lease_name(&self) -> &LeaseName {
        &self.lease_name
    }

    /// Run one relay cycle (§5.11.2).
    ///
    /// # Errors
    /// Returns [`MsgError::NotLeader`] / [`MsgError::LeaseLost`] for lease
    /// outcomes and [`MsgError::Db`] for storage failures.
    pub async fn run_once(&mut self) -> Result<RelayOutcome, MsgError> {
        let _ = (&self.pool, &self.config, &self.wake, &self.lease);
        // RED STUB (PF-T12): contract only; green acquires/renews the writer
        // lease, drains each schema outbox in one transaction per §5.11.2,
        // consults the failpoints (MSG-E01/E02), and publishes relay:wake.
        Err(MsgError::Db(
            "Relay::run_once is not implemented yet (PF-T12 red)".to_string(),
        ))
    }

    /// Release the held lease (best effort).
    ///
    /// # Errors
    /// Returns [`MsgError::Db`] when the release call fails.
    pub async fn release(&mut self) -> Result<(), MsgError> {
        let _ = (&self.pool, &self.lease);
        // RED STUB (PF-T12): contract only; green calls messaging.release_lease.
        Err(MsgError::Db(
            "Relay::release is not implemented yet (PF-T12 red)".to_string(),
        ))
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used)]

    use ums_db::lease::HolderId;

    use super::{RelayConfig, DEFAULT_LEASE_TTL, DEFAULT_RELAY_BATCH, WRITER_LEASE_NAME};

    // trace: PF-T12, MSG-E03, SAD-17.4
    #[test]
    fn relay_defaults_and_lease_name_are_fixed() {
        assert_eq!(WRITER_LEASE_NAME, "messaging.relay_writer");
        assert_eq!(DEFAULT_RELAY_BATCH, 100);
        assert_eq!(DEFAULT_LEASE_TTL.as_secs(), 15);
        let holder = HolderId::new("relay-1").expect("holder");
        let config = RelayConfig {
            holder,
            schemas: Vec::new(),
            batch: DEFAULT_RELAY_BATCH,
            lease_ttl: DEFAULT_LEASE_TTL,
        };
        assert_eq!(config.batch, 100);
    }
}
