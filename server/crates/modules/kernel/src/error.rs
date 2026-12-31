//! Error classification of `ums-kernel` (PF-T16, SAD v3.2 §11.1).
//!
//! Error codes are not in `contracts/errors/error-codes.json` yet (the registry
//! holds only the `EXAM-012` exemplar), so this module classifies locally and
//! records the registry gap in the PF-T16 handoff.

use std::fmt;

use ums_db::DbError;

/// Retry hint for transient database failures (seconds).
pub const RETRY_AFTER_SECONDS: u32 = 1;

/// Classification of `ums-kernel` failures.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KernelError {
    /// A supplied argument is invalid (bad identifier, non-positive batch).
    InvalidArgument(String),
    /// The database call failed; the caller may retry after `Retry-After`.
    Db(String),
    /// The capability is not implemented yet (red-phase stub, PF-T16).
    NotImplemented(&'static str),
}

impl KernelError {
    /// Stable machine-readable classification used by tests and mapping.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::InvalidArgument(_) => "kernel_invalid_argument",
            Self::Db(_) => "kernel_db",
            Self::NotImplemented(_) => "kernel_not_implemented",
        }
    }

    /// HTTP status for the upper mapping layer (SAD v3.2 §11.1).
    #[must_use]
    pub fn status(&self) -> u16 {
        match self {
            Self::InvalidArgument(_) => 400,
            Self::Db(_) => 503,
            Self::NotImplemented(_) => 501,
        }
    }

    /// Integer `Retry-After` seconds when the failure is transient.
    #[must_use]
    pub fn retry_after_seconds(&self) -> Option<u32> {
        match self {
            Self::Db(_) => Some(RETRY_AFTER_SECONDS),
            Self::InvalidArgument(_) | Self::NotImplemented(_) => None,
        }
    }
}

impl From<DbError> for KernelError {
    fn from(error: DbError) -> Self {
        Self::Db(error.to_string())
    }
}

impl fmt::Display for KernelError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidArgument(detail) => write!(f, "invalid kernel argument: {detail}"),
            Self::Db(detail) => write!(f, "kernel database error: {detail}"),
            Self::NotImplemented(what) => write!(f, "kernel capability not implemented: {what}"),
        }
    }
}

impl std::error::Error for KernelError {}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used)]

    use super::KernelError;

    // trace: PF-T16, KRN-01, SAD-11.1
    #[test]
    fn error_classification_is_stable() {
        assert_eq!(
            KernelError::InvalidArgument("x".to_string()).code(),
            "kernel_invalid_argument"
        );
        assert_eq!(KernelError::Db("x".to_string()).status(), 503);
        assert_eq!(
            KernelError::Db("x".to_string()).retry_after_seconds(),
            Some(1)
        );
        assert_eq!(KernelError::InvalidArgument("x".to_string()).status(), 400);
        assert_eq!(
            KernelError::InvalidArgument("x".to_string()).retry_after_seconds(),
            None
        );
    }
}
