//! Error classification for `ums-object-store` (SAD §11.1, §15.4; plan §5.8).
//!
//! Every failure is classified so HTTP mapping can distinguish a transient
//! OpenBao Transit or S3 outage (`503` + `Retry-After`, `DEC-PF-15`) from a
//! rejected request (`400`), a missing object (`404`), an operation that is not
//! supported for the bucket (`400`, `DEC-PF-17`), and a non-transient backend
//! or envelope-integrity failure (`500`).

use std::fmt;

/// Working `Retry-After` value for an OpenBao Transit outage (`DEC-PF-15`).
pub const WRAP_RETRY_AFTER_SECONDS: u32 = 1;

/// Failure of a [`crate::KeyWrapper`] operation (OpenBao Transit wrap/unwrap).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WrapError {
    /// OpenBao Transit is unreachable or timed out; fail fast with `503` and
    /// `Retry-After` (`DEC-PF-15`, `OBJ-07`).
    Unavailable {
        /// Seconds to advertise in `Retry-After` (working value `1`).
        retry_after_seconds: u32,
    },
    /// The KEK does not exist, was destroyed, or belongs to another tenant.
    Rejected(String),
    /// Any other non-transient Transit failure.
    Backend(String),
}

impl WrapError {
    /// HTTP status for the upper mapping layer (`DEC-PF-15`).
    #[must_use]
    pub fn status(&self) -> u16 {
        match self {
            Self::Unavailable { .. } => 503,
            Self::Rejected(_) => 400,
            Self::Backend(_) => 500,
        }
    }

    /// Integer `Retry-After` seconds when the failure is transient.
    #[must_use]
    pub fn retry_after_seconds(&self) -> Option<u32> {
        match self {
            Self::Unavailable {
                retry_after_seconds,
            } => Some(*retry_after_seconds),
            Self::Rejected(_) | Self::Backend(_) => None,
        }
    }
}

impl fmt::Display for WrapError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unavailable {
                retry_after_seconds,
            } => write!(
                f,
                "object key wrapper unavailable (retry after {retry_after_seconds}s)"
            ),
            Self::Rejected(detail) => write!(f, "object key wrap rejected: {detail}"),
            Self::Backend(detail) => write!(f, "object key wrap backend error: {detail}"),
        }
    }
}

impl std::error::Error for WrapError {}

/// Failure of an [`crate::ObjectStore`] operation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StoreError {
    /// S3 or the object path is temporarily unavailable.
    Unavailable {
        /// Seconds to advertise in `Retry-After`.
        retry_after_seconds: u32,
    },
    /// The bucket name, key, or TTL was rejected (`400`).
    Rejected(String),
    /// The object does not exist (`404`).
    NotFound,
    /// The DEK wrap/unwrap failed; classification delegates to [`WrapError`].
    Wrap(WrapError),
    /// Non-transient backend or envelope-integrity failure (`500`).
    Backend(String),
    /// The operation is not supported for this bucket, for example a presigned
    /// URL on an encrypted bucket (`DEC-PF-17`).
    Unsupported(String),
}

impl StoreError {
    /// HTTP status for the upper mapping layer.
    #[must_use]
    pub fn status(&self) -> u16 {
        match self {
            Self::Unavailable { .. } => 503,
            Self::Rejected(_) | Self::Unsupported(_) => 400,
            Self::NotFound => 404,
            Self::Wrap(err) => err.status(),
            Self::Backend(_) => 500,
        }
    }

    /// Integer `Retry-After` seconds when the failure is transient.
    #[must_use]
    pub fn retry_after_seconds(&self) -> Option<u32> {
        match self {
            Self::Unavailable {
                retry_after_seconds,
            } => Some(*retry_after_seconds),
            Self::Wrap(err) => err.retry_after_seconds(),
            Self::Rejected(_) | Self::NotFound | Self::Backend(_) | Self::Unsupported(_) => None,
        }
    }
}

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unavailable {
                retry_after_seconds,
            } => write!(
                f,
                "object store unavailable (retry after {retry_after_seconds}s)"
            ),
            Self::Rejected(detail) => write!(f, "object store request rejected: {detail}"),
            Self::NotFound => f.write_str("object not found"),
            Self::Wrap(err) => write!(f, "{err}"),
            Self::Backend(detail) => write!(f, "object store backend error: {detail}"),
            Self::Unsupported(detail) => write!(f, "object store operation unsupported: {detail}"),
        }
    }
}

impl std::error::Error for StoreError {}

impl From<WrapError> for StoreError {
    fn from(err: WrapError) -> Self {
        Self::Wrap(err)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::unwrap_used)]

    use super::{StoreError, WrapError, WRAP_RETRY_AFTER_SECONDS};

    // trace: PF-T15, OBJ-07, DEC-PF-15, ADR-51, SAD-11.1
    #[test]
    fn wrap_error_classification_maps_outage_to_503_with_retry_after() {
        let unavailable = WrapError::Unavailable {
            retry_after_seconds: WRAP_RETRY_AFTER_SECONDS,
        };
        assert_eq!(unavailable.status(), 503);
        assert_eq!(unavailable.retry_after_seconds(), Some(1));

        let rejected = WrapError::Rejected("key destroyed".to_string());
        assert_eq!(rejected.status(), 400);
        assert_eq!(rejected.retry_after_seconds(), None);

        let backend = WrapError::Backend("unexpected".to_string());
        assert_eq!(backend.status(), 500);
        assert_eq!(backend.retry_after_seconds(), None);
    }

    // trace: PF-T15, OBJ-07, DEC-PF-15, DEC-PF-17, SAD-11.1
    #[test]
    fn store_error_classification_delegates_wrap_and_separates_transient_failures() {
        let unavailable = StoreError::Unavailable {
            retry_after_seconds: WRAP_RETRY_AFTER_SECONDS,
        };
        assert_eq!(unavailable.status(), 503);
        assert_eq!(unavailable.retry_after_seconds(), Some(1));

        let rejected = StoreError::Rejected("invalid key".to_string());
        assert_eq!(rejected.status(), 400);
        assert_eq!(rejected.retry_after_seconds(), None);

        let unsupported = StoreError::Unsupported("encrypted bucket".to_string());
        assert_eq!(unsupported.status(), 400);
        assert_eq!(unsupported.retry_after_seconds(), None);

        assert_eq!(StoreError::NotFound.status(), 404);
        assert_eq!(StoreError::NotFound.retry_after_seconds(), None);

        let backend = StoreError::Backend("integrity failure".to_string());
        assert_eq!(backend.status(), 500);
        assert_eq!(backend.retry_after_seconds(), None);

        let wrapped: StoreError = WrapError::Unavailable {
            retry_after_seconds: WRAP_RETRY_AFTER_SECONDS,
        }
        .into();
        assert_eq!(wrapped.status(), 503);
        assert_eq!(wrapped.retry_after_seconds(), Some(1));

        let wrapped_rejected: StoreError = WrapError::Rejected("wrong tenant".to_string()).into();
        assert_eq!(wrapped_rejected.status(), 400);
        assert_eq!(wrapped_rejected.retry_after_seconds(), None);
    }
}
