//! `verify_chain` — library wrapper over the migrated
//! `audit.verify_chain(tenant, from, to)` function (plan §5.10; SAD v3.2
//! §15.5; `AUD-03`, `AUD-04`).
//!
//! The operator-facing export/verification CLI belongs to P5 and is not built
//! here. In PF this is a library function exercised by tests.

use std::fmt;

use ums_db::{ModulePool, TxProfile};
use uuid::Uuid;

use crate::AuditError;

/// Verdict returned by `audit.verify_chain`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChainStatus {
    /// The checked segment recomputes to the stored hashes.
    Ok,
    /// The first broken chain position (`BROKEN:<pos>`).
    Broken {
        /// Chain position reported by the database.
        position: i64,
    },
}

/// Result of verifying a chain segment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChainReport {
    /// Tenant chain checked (`None` = owner chain).
    pub tenant: Option<Uuid>,
    /// First chain position checked (1 when unbounded).
    pub from: i64,
    /// Last chain position checked (`None` = open-ended).
    pub to: Option<i64>,
    /// Verdict.
    pub status: ChainStatus,
}

impl ChainReport {
    /// Whether the segment verified cleanly.
    #[must_use]
    pub fn is_ok(&self) -> bool {
        matches!(self.status, ChainStatus::Ok)
    }

    /// The first broken chain position, when the segment is broken.
    #[must_use]
    pub fn broken_at(&self) -> Option<i64> {
        match self.status {
            ChainStatus::Ok => None,
            ChainStatus::Broken { position } => Some(position),
        }
    }

    /// Parse the database text result (`OK` or `BROKEN:<pos>`).
    ///
    /// # Errors
    /// Returns [`AuditError::Db`] for any other value.
    pub fn parse(
        tenant: Option<Uuid>,
        from: Option<i64>,
        to: Option<i64>,
        raw: &str,
    ) -> Result<Self, AuditError> {
        let status = if raw == "OK" {
            ChainStatus::Ok
        } else if let Some(position) = raw.strip_prefix("BROKEN:") {
            let position = position.parse::<i64>().map_err(|_| {
                AuditError::Db(format!("verify_chain returned malformed position: {raw}"))
            })?;
            ChainStatus::Broken { position }
        } else {
            return Err(AuditError::Db(format!(
                "verify_chain returned unexpected verdict: {raw}"
            )));
        };
        Ok(Self {
            tenant,
            from: from.unwrap_or(1),
            to,
            status,
        })
    }
}

impl fmt::Display for ChainStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Ok => f.write_str("OK"),
            Self::Broken { position } => write!(f, "BROKEN:{position}"),
        }
    }
}

/// Verify a tenant chain segment using the `app_audit_chainer` (or
/// `audit_reader`/`reporting_reader`) pool.
///
/// # Errors
/// Returns [`AuditError::Db`] when the database call fails or returns an
/// unparseable verdict.
pub async fn verify_chain(
    pool: &ModulePool,
    tenant: Option<Uuid>,
    from: Option<i64>,
    to: Option<i64>,
) -> Result<ChainReport, AuditError> {
    let tenant_text = tenant.map(|id| id.to_string()).unwrap_or_default();
    let from_text = from.map(|value| value.to_string()).unwrap_or_default();
    let to_text = to.map(|value| value.to_string()).unwrap_or_default();
    let mut tx = pool
        .begin(TxProfile::Background)
        .await
        .map_err(|err| AuditError::Db(err.to_string()))?;
    let raw = tx
        .query_scalar_text_with(
            "SELECT audit.verify_chain(NULLIF($1::text, '')::uuid, \
             NULLIF($2::text, '')::bigint, NULLIF($3::text, '')::bigint)",
            &[tenant_text.as_str(), from_text.as_str(), to_text.as_str()],
        )
        .await;
    match raw {
        Ok(Some(verdict)) => {
            tx.commit()
                .await
                .map_err(|err| AuditError::Db(err.to_string()))?;
            ChainReport::parse(tenant, from, to, &verdict)
        }
        Ok(None) => {
            let _ = tx.rollback().await;
            Err(AuditError::Db(
                "audit.verify_chain returned no verdict".to_string(),
            ))
        }
        Err(err) => {
            let _ = tx.rollback().await;
            Err(AuditError::Db(err.to_string()))
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::unwrap_used)]

    use uuid::Uuid;

    use super::{ChainReport, ChainStatus};

    // trace: PF-T11, AUD-03, AUD-04, SAD-15.5
    #[test]
    fn parses_ok_and_broken_verdicts() {
        let ok = ChainReport::parse(None, None, None, "OK").expect("OK parses");
        assert!(ok.is_ok());
        assert_eq!(ok.from, 1);
        assert_eq!(ok.broken_at(), None);

        let tenant = Uuid::nil();
        let broken =
            ChainReport::parse(Some(tenant), Some(2), Some(5), "BROKEN:3").expect("BROKEN parses");
        assert!(!broken.is_ok());
        assert_eq!(broken.broken_at(), Some(3));
        assert_eq!(broken.status, ChainStatus::Broken { position: 3 });
        assert_eq!(broken.from, 2);
        assert_eq!(broken.to, Some(5));

        assert!(ChainReport::parse(None, None, None, "MAYBE").is_err());
        assert!(ChainReport::parse(None, None, None, "BROKEN:not-a-number").is_err());
    }

    // trace: PF-T11, AUD-04, SAD-15.5
    #[test]
    fn chain_status_display_round_trips_the_verdict() {
        assert_eq!(ChainStatus::Ok.to_string(), "OK");
        assert_eq!(ChainStatus::Broken { position: 4 }.to_string(), "BROKEN:4");
    }
}
