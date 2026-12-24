//! Epoch-fenced leader leases backed by `kernel.leader_lease`
//! (PF-T08, SAD v3.2 §13.2; `DEC-PF-12`).
//!
//! The lease SQL functions are `SECURITY DEFINER` and owned by `owner_kernel`;
//! callers hold `EXECUTE` only and never touch the table directly. Lease
//! operations run on a background-profile transaction without tenant context.

use std::fmt;
use std::time::Duration;

use crate::pool::map_sqlx_error;
use crate::{DbError, ModulePool, TxProfile};

/// Maximum accepted lease-name length (matches the `kernel.leader_lease` CHECK).
pub const MAX_LEASE_NAME_LEN: usize = 64;
/// Maximum accepted holder-id length.
pub const MAX_HOLDER_ID_LEN: usize = 128;

/// Validated lease name, e.g. `kernel.audit_chainer`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct LeaseName(String);

impl LeaseName {
    /// Validate a lease name: lowercase identifier with `.`, `_` or `-`.
    pub fn new(value: &str) -> Result<Self, DbError> {
        let valid_len = !value.is_empty() && value.len() <= MAX_LEASE_NAME_LEN;
        let mut chars = value.chars();
        let valid_first = chars.next().is_some_and(|c| c.is_ascii_lowercase());
        let valid_rest = chars
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '_' | '-' | '.'));
        if valid_len && valid_first && valid_rest {
            Ok(Self(value.to_string()))
        } else {
            Err(DbError::InvalidLease(format!(
                "lease name must be 1..={MAX_LEASE_NAME_LEN} lowercase identifier characters"
            )))
        }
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
    /// Validate a holder id: non-empty, at most 128 characters, no whitespace.
    pub fn new(value: &str) -> Result<Self, DbError> {
        let valid = !value.is_empty()
            && value.len() <= MAX_HOLDER_ID_LEN
            && !value.chars().any(char::is_whitespace);
        if valid {
            Ok(Self(value.to_string()))
        } else {
            Err(DbError::InvalidLease(format!(
                "holder id must be 1..={MAX_HOLDER_ID_LEN} characters without whitespace"
            )))
        }
    }

    /// The wire value.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A held lease carrying its fencing epoch and the pool used to renew/release it.
#[derive(Clone)]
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
pub(crate) fn ttl_seconds(ttl: Duration) -> Result<i32, DbError> {
    let secs = ttl.as_secs();
    if secs == 0 || secs > i32::MAX as u64 {
        return Err(DbError::InvalidLease(format!(
            "lease ttl must be positive whole seconds, got {ttl:?}"
        )));
    }
    Ok(secs as i32)
}

/// Try to acquire `name` for `holder` with a `ttl`.
///
/// Returns `Ok(None)` when another live holder owns the lease.
pub async fn acquire(
    pool: &ModulePool,
    name: &LeaseName,
    holder: &HolderId,
    ttl: Duration,
) -> Result<Option<Lease>, DbError> {
    let ttl_seconds = ttl_seconds(ttl)?;
    let mut tx = pool.begin(TxProfile::Background).await?;
    let epoch: Option<i64> = sqlx::query_scalar("SELECT kernel.acquire_lease($1, $2, $3)")
        .bind(name.as_str())
        .bind(holder.as_str())
        .bind(ttl_seconds)
        .fetch_one(&mut *tx.inner)
        .await
        .map_err(map_sqlx_error)?;
    tx.commit().await?;
    Ok(epoch.map(|epoch| Lease {
        pool: pool.clone(),
        name: name.clone(),
        holder: holder.clone(),
        epoch,
        ttl_seconds,
    }))
}

/// Extend a held lease; returns `LeaseLost` when the epoch is stale or expired.
pub async fn renew(lease: &mut Lease) -> Result<(), DbError> {
    let pool = lease.pool.clone();
    let mut tx = pool.begin(TxProfile::Background).await?;
    let renewed: bool = sqlx::query_scalar("SELECT kernel.renew_lease($1, $2, $3)")
        .bind(lease.name.as_str())
        .bind(lease.epoch)
        .bind(lease.ttl_seconds)
        .fetch_one(&mut *tx.inner)
        .await
        .map_err(map_sqlx_error)?;
    if renewed {
        tx.commit().await?;
        Ok(())
    } else {
        let _ = tx.rollback().await;
        Err(DbError::LeaseLost)
    }
}

/// Release a held lease; returns `LeaseLost` when the epoch is stale.
pub async fn release(lease: Lease) -> Result<(), DbError> {
    let pool = lease.pool.clone();
    let mut tx = pool.begin(TxProfile::Background).await?;
    let released: bool = sqlx::query_scalar("SELECT kernel.release_lease($1, $2)")
        .bind(lease.name.as_str())
        .bind(lease.epoch)
        .fetch_one(&mut *tx.inner)
        .await
        .map_err(map_sqlx_error)?;
    if released {
        tx.commit().await?;
        Ok(())
    } else {
        let _ = tx.rollback().await;
        Err(DbError::LeaseLost)
    }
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
