//! Messaging error classification (SAD v3.2 §11.1; legacy K-08 oracle).
//!
//! Error codes are not in `contracts/errors/error-codes.json` yet (the registry
//! holds only the `EXAM-012` exemplar), so this module classifies locally and
//! records the registry gap in the PF-T12 handoff.

use std::fmt;

use ums_db::DbError;

/// Retry hint for transient database failures (seconds).
pub const RETRY_AFTER_SECONDS: u32 = 1;

/// Classification of `ums-messaging` failures.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MsgError {
    /// A schema name is not a safe, approved module schema (ISSUE-011 parity).
    InvalidSchema(String),
    /// The envelope failed local validation (`MSG-T02`).
    InvalidEnvelope(String),
    /// Another relay instance holds the writer lease.
    NotLeader,
    /// The writer lease was lost (renewal failed or the epoch was stale).
    LeaseLost,
    /// The database call failed; the caller may retry after `Retry-After`.
    Db(String),
}

impl MsgError {
    /// Stable machine-readable classification used by tests and mapping.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::InvalidSchema(_) => "messaging_invalid_schema",
            Self::InvalidEnvelope(_) => "messaging_invalid_envelope",
            Self::NotLeader => "messaging_not_leader",
            Self::LeaseLost => "messaging_lease_lost",
            Self::Db(_) => "messaging_db",
        }
    }

    /// HTTP status for the upper mapping layer (SAD v3.2 §11.1).
    #[must_use]
    pub fn status(&self) -> u16 {
        match self {
            Self::InvalidSchema(_) | Self::InvalidEnvelope(_) => 400,
            Self::NotLeader => 409,
            Self::LeaseLost => 409,
            Self::Db(_) => 503,
        }
    }

    /// Integer `Retry-After` seconds when the failure is transient.
    #[must_use]
    pub fn retry_after_seconds(&self) -> Option<u32> {
        match self {
            Self::Db(_) => Some(RETRY_AFTER_SECONDS),
            Self::InvalidSchema(_)
            | Self::InvalidEnvelope(_)
            | Self::NotLeader
            | Self::LeaseLost => None,
        }
    }
}

impl From<DbError> for MsgError {
    fn from(error: DbError) -> Self {
        match error {
            DbError::LeaseLost => Self::LeaseLost,
            other => Self::Db(other.to_string()),
        }
    }
}

impl fmt::Display for MsgError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidSchema(detail) => write!(f, "invalid messaging schema: {detail}"),
            Self::InvalidEnvelope(detail) => write!(f, "invalid event envelope: {detail}"),
            Self::NotLeader => write!(f, "another relay instance holds the writer lease"),
            Self::LeaseLost => write!(f, "the relay writer lease was lost"),
            Self::Db(detail) => write!(f, "messaging storage error: {detail}"),
        }
    }
}

impl std::error::Error for MsgError {}

#[cfg(test)]
mod tests {
    use super::MsgError;

    // trace: PF-T12, MSG-T02, SAD-11.1
    #[test]
    fn invalid_schema_is_classified_400() {
        let err = MsgError::InvalidSchema("bad name".to_string());
        assert_eq!(err.code(), "messaging_invalid_schema");
        assert_eq!(err.status(), 400);
        assert_eq!(err.retry_after_seconds(), None);
    }

    // trace: PF-T12, MSG-E03, SAD-17.4
    #[test]
    fn lease_loss_and_not_leader_are_conflicts() {
        assert_eq!(MsgError::NotLeader.status(), 409);
        assert_eq!(MsgError::LeaseLost.status(), 409);
        assert_eq!(MsgError::LeaseLost.retry_after_seconds(), None);
    }

    // trace: PF-T12, MSG-E03, SAD-17.4
    #[test]
    fn db_lease_loss_maps_to_lease_lost_conflict() {
        let mapped = super::MsgError::from(ums_db::DbError::LeaseLost);
        assert_eq!(mapped, super::MsgError::LeaseLost);
        assert_eq!(mapped.status(), 409);
        assert_eq!(mapped.code(), "messaging_lease_lost");
    }

    // trace: PF-T12, SAD-11.1
    #[test]
    fn db_failure_is_retryable_503_with_retry_after() {
        let err = MsgError::Db("unavailable".to_string());
        assert_eq!(err.code(), "messaging_db");
        assert_eq!(err.status(), 503);
        assert_eq!(err.retry_after_seconds(), Some(1));
    }
}
