//! Idempotency error classification (SAD v3.2 §11.1; legacy K-10 oracle).
//!
//! The codes come from the legacy oracle (`IDEMPOTENCY_KEY_MISSING`,
//! `IDEMPOTENCY_KEY_REUSED`) because `contracts/errors/error-codes.json` has
//! no idempotency codes yet (plan §5.9 `[TBC: added to error-codes.json per
//! the oracle]`). The registry gap is recorded in the PF-T10 handoff.

use std::fmt;

/// Classification of `ums-idempotency` failures.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IdemError {
    /// Same key with a different request hash. Legacy oracle
    /// `IdempotencyKeyReused`: `IDEMPOTENCY_KEY_REUSED`, HTTP 422 (K10-T03).
    Conflict(String),
    /// A missing, blank, over-long or control-character key (`IdemKey::new`).
    /// Legacy oracle `IdempotencyKeyMissing`: `IDEMPOTENCY_KEY_MISSING`, 400.
    InvalidKey(String),
    /// Storage failure; the caller may retry after `Retry-After` (503).
    Db(String),
}

impl IdemError {
    /// Stable machine-readable classification used by tests and mapping.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::Conflict(_) => "IDEMPOTENCY_KEY_REUSED",
            Self::InvalidKey(_) => "IDEMPOTENCY_KEY_MISSING",
            Self::Db(_) => "idempotency_db",
        }
    }

    /// HTTP status for the upper mapping layer (SAD v3.2 §11.1).
    #[must_use]
    pub fn status(&self) -> u16 {
        match self {
            Self::Conflict(_) => 422,
            Self::InvalidKey(_) => 400,
            Self::Db(_) => 503,
        }
    }

    /// Integer `Retry-After` seconds when the failure is transient.
    #[must_use]
    pub fn retry_after_seconds(&self) -> Option<u32> {
        match self {
            Self::Db(_) => Some(1),
            Self::Conflict(_) | Self::InvalidKey(_) => None,
        }
    }
}

impl fmt::Display for IdemError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Conflict(detail) => {
                write!(
                    f,
                    "idempotency key reused with a different request: {detail}"
                )
            }
            Self::InvalidKey(detail) => write!(f, "invalid idempotency key: {detail}"),
            Self::Db(detail) => write!(f, "idempotency storage error: {detail}"),
        }
    }
}

impl std::error::Error for IdemError {}

#[cfg(test)]
mod tests {
    use super::IdemError;

    // trace: PF-T10, IDM-02, K10-T03, SAD-11.1
    #[test]
    fn conflict_is_classified_with_the_legacy_reused_code_and_status() {
        let err = IdemError::Conflict("key".to_string());
        assert_eq!(err.code(), "IDEMPOTENCY_KEY_REUSED");
        assert_eq!(err.status(), 422);
        assert_eq!(err.retry_after_seconds(), None);
        assert!(err.to_string().contains("different request"));
    }

    // trace: PF-T10, K10-T01, SAD-11.1
    #[test]
    fn invalid_key_is_classified_400() {
        let err = IdemError::InvalidKey("empty".to_string());
        assert_eq!(err.code(), "IDEMPOTENCY_KEY_MISSING");
        assert_eq!(err.status(), 400);
        assert_eq!(err.retry_after_seconds(), None);
    }

    // trace: PF-T10, SAD-11.1
    #[test]
    fn db_failure_is_retryable_503_with_retry_after() {
        let err = IdemError::Db("unavailable".to_string());
        assert_eq!(err.code(), "idempotency_db");
        assert_eq!(err.status(), 503);
        assert_eq!(err.retry_after_seconds(), Some(1));
    }
}
