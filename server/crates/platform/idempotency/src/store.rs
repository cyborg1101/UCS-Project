//! Transaction-local idempotency operations (plan §5.9; SAD v3.2 §11.1, §12.3).
//!
//! RED phase (PFP-01): the signatures below are the accepted public contract;
//! every operation returns `IdemError::Db("not implemented")` until the
//! PF-T10 green commit implements the SQL.

use chrono::{DateTime, Utc};
use ums_db::{ModulePool, TenantTx};

use crate::{Claim, ClaimToken, IdemError, IdemKey, StoredResponse};

/// Claim `key` for `req_hash` inside the caller's `tenant_tx`.
///
/// # Errors
/// Returns `IdemError` when the key cannot be claimed.
pub async fn claim(
    _tx: &mut TenantTx,
    _key: &IdemKey,
    _req_hash: [u8; 32],
) -> Result<Claim, IdemError> {
    Err(IdemError::Db("not implemented".to_string()))
}

/// Attach the stored `response` to a token returned by `claim`.
///
/// # Errors
/// Returns `IdemError` when the completion cannot be persisted.
pub async fn complete(
    _tx: &mut TenantTx,
    _token: ClaimToken,
    _response: &StoredResponse,
) -> Result<(), IdemError> {
    Err(IdemError::Db("not implemented".to_string()))
}

/// Delete at most `batch` expired keys (`expires_at <= now`) using the
/// injected clock (`DEC-11`; scheduling is `KRN-09`).
///
/// # Errors
/// Returns `IdemError` when the purge fails.
pub async fn purge_expired(
    _pool: &ModulePool,
    _now: DateTime<Utc>,
    _batch: usize,
) -> Result<usize, IdemError> {
    Err(IdemError::Db("not implemented".to_string()))
}
