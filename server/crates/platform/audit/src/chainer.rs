//! `Chainer` — epoch-fenced audit chainer (`PF-T11`, plan §5.10;
//! `DEC-PF-12`, ADR-49; SAD v3.2 §15.5, §13.2).
//!
//! `DEC-PF-12`: the lease lives in `kernel.leader_lease` and is acquired
//! through the scheduler's `app_kernel` pool; `audit.chain_pending(...)` runs
//! on the `app_audit_chainer` pool (whose role holds only `EXECUTE` on
//! `audit.chain_pending` and `audit.verify_chain`). The loop runs every two
//! seconds; the scheduler wiring belongs to `PF-T19`.

use std::fmt;
use std::time::Duration;

use ums_db::lease::{HolderId, Lease, LeaseName};
use ums_db::ModulePool;
use uuid::Uuid;

use crate::AuditError;

/// Interval of the chainer loop (SAD v3.2 §15.5: every two seconds).
pub const CHAIN_INTERVAL: Duration = Duration::from_secs(2);

/// Working lease TTL: longer than one interval so renewal can fail cleanly
/// (`DEC-PF-12`, `kernel.leader_lease`).
pub const DEFAULT_LEASE_TTL: Duration = Duration::from_secs(15);

/// Maximum pending entries sealed per tenant per call
/// (`audit.chain_pending(p_tenant, p_limit)` default).
pub const DEFAULT_CHAIN_BATCH: i32 = 1000;

/// Lease name used by the audit chainer (`DEC-PF-12`).
pub const DEFAULT_CHAIN_LEASE: &str = "kernel.audit_chainer";

/// Outcome of one chainer tick.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChainerOutcome {
    /// Another instance holds the lease; this instance is idle.
    NotLeader,
    /// The lease was fenced (renewal failed); nothing was chained.
    LeaseLost,
    /// The lease was held and `audit.chain_pending` sealed `sealed` entries
    /// under fencing `epoch`; `failed` tenants raised an error during the tick
    /// (the remaining tenants still ran, as in the legacy loop).
    Linked {
        /// Entries sealed during this tick (summed over tenants).
        sealed: u64,
        /// Tenants that failed during this tick.
        failed: u32,
        /// Fencing epoch of the held lease.
        epoch: i64,
    },
}

/// Epoch-fenced audit chainer.
pub struct Chainer {
    lease_pool: ModulePool,
    chainer_pool: ModulePool,
    lease_name: LeaseName,
    holder: HolderId,
    lease_ttl: Duration,
    batch: i32,
    lease: Option<Lease>,
}

impl fmt::Debug for Chainer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Chainer")
            .field("lease_name", &self.lease_name)
            .field("holder", &self.holder)
            .field("lease_ttl", &self.lease_ttl)
            .field("batch", &self.batch)
            .field("epoch", &self.epoch())
            .finish_non_exhaustive()
    }
}

impl Chainer {
    /// Build a chainer over the scheduler lease pool (`app_kernel`) and the
    /// chainer pool (`app_audit_chainer`).
    ///
    /// # Errors
    /// Returns [`AuditError::InvalidEntry`] when `batch` is not positive or a
    /// lease name cannot be built.
    pub fn new(
        lease_pool: ModulePool,
        chainer_pool: ModulePool,
        holder: HolderId,
        lease_ttl: Duration,
        batch: i32,
    ) -> Result<Self, AuditError> {
        if batch <= 0 {
            return Err(AuditError::InvalidEntry(
                "chain batch must be positive".to_string(),
            ));
        }
        let lease_name = LeaseName::new(DEFAULT_CHAIN_LEASE)
            .map_err(|err| AuditError::InvalidEntry(err.to_string()))?;
        Ok(Self {
            lease_pool,
            chainer_pool,
            lease_name,
            holder,
            lease_ttl,
            batch,
            lease: None,
        })
    }

    /// Lease name this chainer competes for.
    #[must_use]
    pub fn lease_name(&self) -> &LeaseName {
        &self.lease_name
    }

    /// Identity of this chainer instance.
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

    /// Run one tick for the owner chain (`None`) or one tenant's chain.
    ///
    /// # Errors
    /// Returns [`AuditError::Db`] on a lease or database failure.
    pub async fn run_once(&mut self, tenant: Option<Uuid>) -> Result<ChainerOutcome, AuditError> {
        let _ = (
            &self.lease_pool,
            &self.chainer_pool,
            self.lease_ttl,
            self.batch,
            tenant,
        );
        // RED STUB (PF-T11): contract only; green acquires/renews the lease
        // and executes audit.chain_pending(...) on the chainer pool.
        Err(AuditError::Db(
            "audit chainer is not implemented yet (PF-T11 red)".to_string(),
        ))
    }

    /// Run one tick over every listed tenant chain.
    ///
    /// A failure for one tenant is counted and the next tenant still runs
    /// (legacy `AuditChainService`). Tenant enumeration is wired by `PF-T19`.
    ///
    /// # Errors
    /// Returns [`AuditError::Db`] on a lease failure.
    pub async fn run_tenants(&mut self, tenants: &[Uuid]) -> Result<ChainerOutcome, AuditError> {
        let _ = tenants;
        // RED STUB (PF-T11): contract only.
        Err(AuditError::Db(
            "audit chainer is not implemented yet (PF-T11 red)".to_string(),
        ))
    }

    /// Release the held lease (graceful shutdown).
    ///
    /// # Errors
    /// Returns [`AuditError::Db`] when the release call fails.
    pub async fn release_lease(&mut self) -> Result<(), AuditError> {
        self.lease.take();
        // RED STUB (PF-T11): contract only.
        Ok(())
    }
}

/// Seal pending entries for one chain (`None` = owner chain) by calling the
/// existing `audit.chain_pending(p_tenant, p_limit)` function on `pool`.
///
/// # Errors
/// Returns [`AuditError::InvalidEntry`] for a non-positive `batch`, and
/// [`AuditError::Db`] when the database call fails.
pub async fn chain_pending(
    pool: &ModulePool,
    tenant: Option<Uuid>,
    batch: i32,
) -> Result<u64, AuditError> {
    if batch <= 0 {
        return Err(AuditError::InvalidEntry(
            "chain batch must be positive".to_string(),
        ));
    }
    let _ = (pool, tenant);
    // RED STUB (PF-T11): contract only.
    Err(AuditError::Db(
        "audit.chain_pending is not implemented yet (PF-T11 red)".to_string(),
    ))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::unwrap_used)]

    use ums_db::lease::HolderId;

    use super::DEFAULT_CHAIN_BATCH;

    // trace: PF-T11, AUD-05, DEC-PF-12, SAD-13.2
    #[test]
    fn holder_and_lease_constants_are_valid_inputs() {
        let batch: i32 = DEFAULT_CHAIN_BATCH;
        assert!(batch > 0, "the default chain batch is positive");
        assert!(HolderId::new("chainer-1").is_ok());
        assert!(HolderId::new("has space").is_err());
    }
}
