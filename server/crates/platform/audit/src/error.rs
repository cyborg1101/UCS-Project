//! Audit error classification (SAD v3.2 §11.1, §15.5; legacy K-07 oracle).
//!
//! `contracts/errors/error-codes.json` carries no audit codes yet; the
//! crate-level codes below are documented in the PF-T11 handoff and recorded
//! as a registry gap in `docs/where_we_are/.../ums-audit/Issues.md`.

use std::fmt;

use ums_object_store::StoreError;

/// Working `Retry-After` value for a transient database failure.
pub const RETRY_AFTER_SECONDS: u32 = 1;

/// Classification of `ums-audit` failures.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AuditError {
    /// An invalid audit entry or chainer configuration (`400`).
    InvalidEntry(String),
    /// A database failure; the caller may retry (`503` + `Retry-After`).
    Db(String),
    /// An object-store or KEK failure for the WORM anchor; the
    /// classification is delegated to [`StoreError`].
    Store(StoreError),
}

impl AuditError {
    /// Stable machine-readable classification used by tests and mapping.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::InvalidEntry(_) => "AUDIT_INVALID_ENTRY",
            Self::Db(_) => "audit_db",
            Self::Store(_) => "audit_store",
        }
    }

    /// HTTP status for the upper mapping layer.
    #[must_use]
    pub fn status(&self) -> u16 {
        match self {
            Self::InvalidEntry(_) => 400,
            Self::Db(_) => 503,
            Self::Store(error) => error.status(),
        }
    }

    /// Integer `Retry-After` seconds when the failure is transient.
    #[must_use]
    pub fn retry_after_seconds(&self) -> Option<u32> {
        match self {
            Self::InvalidEntry(_) => None,
            Self::Db(_) => Some(RETRY_AFTER_SECONDS),
            Self::Store(error) => error.retry_after_seconds(),
        }
    }
}

impl fmt::Display for AuditError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidEntry(detail) => write!(f, "invalid audit entry: {detail}"),
            Self::Db(detail) => write!(f, "audit database error: {detail}"),
            Self::Store(error) => write!(f, "audit anchor store error: {error}"),
        }
    }
}

impl std::error::Error for AuditError {}

impl From<StoreError> for AuditError {
    fn from(error: StoreError) -> Self {
        Self::Store(error)
    }
}

#[cfg(test)]
mod tests {
    use super::AuditError;
    use ums_object_store::StoreError;

    // trace: PF-T11, SAD-11.1, SAD-15.5
    #[test]
    fn invalid_entry_is_classified_400_without_retry_after() {
        let err = AuditError::InvalidEntry("blank action".to_string());
        assert_eq!(err.code(), "AUDIT_INVALID_ENTRY");
        assert_eq!(err.status(), 400);
        assert_eq!(err.retry_after_seconds(), None);
        assert!(err.to_string().contains("blank action"));
    }

    // trace: PF-T11, SAD-11.1, SAD-15.5
    #[test]
    fn db_failure_is_retryable_503_and_store_failure_delegates_classification() {
        let db = AuditError::Db("unavailable".to_string());
        assert_eq!(db.status(), 503);
        assert_eq!(db.retry_after_seconds(), Some(1));

        let store = AuditError::Store(StoreError::Unavailable {
            retry_after_seconds: 2,
        });
        assert_eq!(store.status(), 503);
        assert_eq!(store.retry_after_seconds(), Some(2));
    }
}
