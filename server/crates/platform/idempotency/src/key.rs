//! Validated idempotency key (`IdemKey`).
//!
//! The legacy oracle trims the `Idempotency-Key` header and rejects an
//! empty/blank value with `IDEMPOTENCY_KEY_MISSING` (400). The Rust newtype
//! keeps that rule and adds a defensive bound (1..=255 bytes) and a rejection
//! of control characters; neither is present in the oracle (recorded in the
//! PF-T10 handoff).

use crate::IdemError;

/// Maximum accepted key length in bytes (matches the table CHECK).
pub const MAX_KEY_LEN: usize = 255;

/// A validated, non-empty idempotency key.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct IdemKey(String);

impl IdemKey {
    /// Validate `value` as an idempotency key.
    ///
    /// # Errors
    /// Returns `IdemError::InvalidKey` when `value` is empty or whitespace-only,
    /// longer than [`MAX_KEY_LEN`] bytes, or contains a control character.
    pub fn new(value: &str) -> Result<Self, IdemError> {
        if value.trim().is_empty() {
            return Err(IdemError::InvalidKey(
                "idempotency key must not be empty".to_string(),
            ));
        }
        if value.len() > MAX_KEY_LEN {
            return Err(IdemError::InvalidKey(format!(
                "idempotency key exceeds {MAX_KEY_LEN} bytes"
            )));
        }
        if value.chars().any(char::is_control) {
            return Err(IdemError::InvalidKey(
                "idempotency key contains a control character".to_string(),
            ));
        }
        Ok(Self(value.to_string()))
    }

    /// The wire value.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::unwrap_used)]

    use super::{IdemKey, MAX_KEY_LEN};
    use crate::IdemError;

    // trace: PF-T10, IDM-01, K10-T01, SAD-11.1
    #[test]
    fn accepts_typical_and_max_length_keys() {
        let key = IdemKey::new("idempotency-key-01").expect("valid key");
        assert_eq!(key.as_str(), "idempotency-key-01");

        let max = "k".repeat(MAX_KEY_LEN);
        let key = IdemKey::new(&max).expect("max-length key");
        assert_eq!(key.as_str(), max);
    }

    // trace: PF-T10, K10-T01, SAD-11.1
    #[test]
    fn rejects_empty_blank_overlong_and_control_keys() {
        let overlong = "k".repeat(MAX_KEY_LEN + 1);
        for bad in ["", "   ", overlong.as_str(), "a\nb", "a\u{0}b"] {
            let err = IdemKey::new(bad).expect_err("must be rejected");
            assert!(
                matches!(err, IdemError::InvalidKey(_)),
                "{bad:?} produced {err:?}"
            );
            assert_eq!(err.status(), 400);
        }
    }
}
