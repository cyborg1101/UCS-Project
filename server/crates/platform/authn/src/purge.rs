//! Security-table purge (plan §5.12; SAD §12.5; `ATH-13`).

use chrono::{DateTime, Duration as ChronoDuration, Utc};
use serde::Deserialize;
use ums_db::{ModulePool, TxProfile};

use crate::error::{AuthnError, JtiError};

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

#[derive(Deserialize)]
struct PurgeResult {
    revocations_deleted: u64,
    jtis_deleted: u64,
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
    let db_error = |error: ums_db::DbError| AuthnError::Jti(JtiError::Db(error.to_string()));
    let mut tx = pool.begin(TxProfile::Background).await.map_err(db_error)?;
    let now_text = now.to_rfc3339();
    let result_text = tx
        .query_scalar_text_with(
            "SELECT identity.purge_security_tables($1::text::timestamptz)",
            &[&now_text],
        )
        .await
        .map_err(db_error)?;
    tx.commit().await.map_err(db_error)?;
    let text = result_text.ok_or_else(|| {
        AuthnError::Jti(JtiError::Db(
            "purge_security_tables returned NULL".to_string(),
        ))
    })?;
    let parsed: PurgeResult = serde_json::from_str(&text).map_err(|error| {
        AuthnError::Jti(JtiError::Db(format!(
            "purge_security_tables returned invalid JSON: {error}"
        )))
    })?;
    Ok(PurgeReport {
        revocations_deleted: parsed.revocations_deleted,
        jtis_deleted: parsed.jtis_deleted,
    })
}
