//! Epoch-fenced leader leases backed by `kernel.leader_lease`
//! (PF-T08, SAD v3.2 §13.2; `DEC-PF-12`).
//!
//! RED stub: the public surface exists so the acceptance tests compile; the
//! lease SQL functions and validation are not implemented yet.

use std::fmt;
use std::time::Duration;

use crate::{DbError, ModulePool};

/// Maximum accepted lease-name length (matches the `kernel.leader_lease` CHECK).
pub const MAX_LEASE_NAME_LEN: usize = 64;
/// Maximum accepted holder-id length.
pub const MAX_HOLDER_ID_LEN: usize = 128;

/// Validated lease name, e.g. `kernel.audit_chainer`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct LeaseName(String);

impl LeaseName {
    /// Validate a lease name.
    ///
    /// RED stub: accepts any value.
    pub fn new(value: &str) -> Result<Self, DbError> {
        Ok(Self(value.to_string()))
    }

    /// The wire name.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Identity of the instance competing for a lease.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct HolderId(String);

impl HolderId {
    /// Validate a holder id.
    ///
    /// RED stub: accepts any value.
    pub fn new(value: &str) -> Result<Self, DbError> {
        Ok(Self(value.to_string()))
    }

    /// The wire value.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A held lease carrying its fencing epoch and the pool used to renew/release it.
#[derive(Clone)]
#[allow(dead_code)] // RED stub: fields are populated by the green implementation.
pub struct Lease {
    pool: ModulePool,
    name: LeaseName,
    holder: HolderId,
    epoch: i64,
    ttl_seconds: i32,
}

impl fmt::Debug for Lease {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Lease")
            .field("name", &self.name)
            .field("holder", &self.holder)
            .field("epoch", &self.epoch)
            .finish_non_exhaustive()
    }
}

impl Lease {
    /// Lease name.
    #[must_use]
    pub fn name(&self) -> &LeaseName {
        &self.name
    }

    /// Holder that acquired the lease.
    #[must_use]
    pub fn holder(&self) -> &HolderId {
        &self.holder
    }

    /// Fencing epoch returned by the acquire function.
    #[must_use]
    pub fn epoch(&self) -> i64 {
        self.epoch
    }
}

/// Convert a lease TTL to whole seconds, rejecting zero or out-of-range values.
///
/// RED stub: always rejects.
#[allow(dead_code)] // used by the green implementation and unit tests
pub(crate) fn ttl_seconds(_ttl: Duration) -> Result<i32, DbError> {
    Err(DbError::InvalidLease(
        "lease ttl is not implemented yet".to_string(),
    ))
}

/// Try to acquire `name` for `holder` with a `ttl`.
///
/// Returns `Ok(None)` when another live holder owns the lease.
///
/// RED stub: returns `QueryFailed`.
pub async fn acquire(
    _pool: &ModulePool,
    _name: &LeaseName,
    _holder: &HolderId,
    _ttl: Duration,
) -> Result<Option<Lease>, DbError> {
    Err(DbError::QueryFailed)
}

/// Extend a held lease; returns `LeaseLost` when the epoch is stale or expired.
///
/// RED stub: returns `QueryFailed`.
pub async fn renew(_lease: &mut Lease) -> Result<(), DbError> {
    Err(DbError::QueryFailed)
}

/// Release a held lease; returns `LeaseLost` when the epoch is stale.
///
/// RED stub: returns `QueryFailed`.
pub async fn release(_lease: Lease) -> Result<(), DbError> {
    Err(DbError::QueryFailed)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::unwrap_used)]

    use std::time::Duration;

    use super::{ttl_seconds, HolderId, LeaseName, MAX_HOLDER_ID_LEN, MAX_LEASE_NAME_LEN};

    // trace: PF-T08, DB-T14, SAD-13.2
    #[test]
    fn lease_names_are_bounded_lowercase_identifiers() {
        assert!(LeaseName::new("audit_chainer").is_ok());
        assert!(LeaseName::new("kernel.leader-lease.v1").is_ok());
        let too_long = "a".repeat(MAX_LEASE_NAME_LEN + 1);
        for bad in [
            "",
            "Audit",
            "1lease",
            "a b",
            "a;drop",
            "a/b",
            too_long.as_str(),
        ] {
            assert!(
                LeaseName::new(bad).is_err(),
                "{bad:?} must be rejected as a lease name"
            );
        }
    }

    // trace: PF-T08, DB-T14, SAD-13.2
    #[test]
    fn holder_ids_are_bounded_non_empty_values() {
        assert!(HolderId::new("scheduler-1").is_ok());
        assert!(HolderId::new("01JGZ0000000000000000000AB").is_ok());
        let too_long = "h".repeat(MAX_HOLDER_ID_LEN + 1);
        for bad in ["", "   ", "holder with space", too_long.as_str()] {
            assert!(
                HolderId::new(bad).is_err(),
                "{bad:?} must be rejected as a holder id"
            );
        }
    }

    // trace: PF-T08, DB-T14, SAD-13.2
    #[test]
    fn lease_ttl_is_positive_whole_seconds() {
        assert_eq!(ttl_seconds(Duration::from_secs(15)), Ok(15));
        assert!(ttl_seconds(Duration::ZERO).is_err());
        assert!(ttl_seconds(Duration::from_millis(999)).is_err());
        assert!(ttl_seconds(Duration::from_secs(u64::from(u32::MAX) + 1)).is_err());
    }
}
