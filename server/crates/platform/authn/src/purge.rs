//! Security-table purge (plan §5.12; SAD §12.5; `ATH-13`).
//!
//! RED phase: public contracts and compiling stubs only
//! (`// TODO(PF-T14 green)`).

use chrono::{DateTime, Duration as ChronoDuration, Utc};
use ums_db::ModulePool;

use crate::error::AuthnError;

/// `token_revocation` rows are deleted 24 h after `revoked_at` (`SAD §12.5`).
pub const REVOCATION_PURGE_AFTER: ChronoDuration = ChronoDuration::hours(24);

/// `dpop_jti_used` rows are deleted 10 min after use (`SAD §15.1`).
pub const JTI_PURGE_AFTER: ChronoDuration = ChronoDuration::minutes(10);

/// Counts deleted by one [`purge_security_tables`] run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PurgeReport {
    /// `identity.token_revocation` rows deleted.
    pub revocations_deleted: u64,
    /// `identity.dpop_jti_used` rows deleted.
    pub jtis_deleted: u64,
}

/// Delete expired rows from `identity.token_revocation` and
/// `identity.dpop_jti_used` with the injected clock `now`.
///
/// The delete runs through the Identity pool in a background transaction and
/// the owner-rights `identity.purge_security_tables(timestamptz)` function
/// (fixtures for PF, created by the real `identity/` migration in P1;
/// `DEC-PF-03` (b)). Scheduling is `KRN-09` (`PF-T16`).
pub async fn purge_security_tables(
    pool: &ModulePool,
    now: DateTime<Utc>,
) -> Result<PurgeReport, AuthnError> {
    let _ = (pool, now);
    Err(AuthnError::NotImplemented("purge_security_tables"))
}
