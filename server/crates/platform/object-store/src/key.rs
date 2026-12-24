//! Object key validation (plan §5.8).
//!
//! Keys are relative paths inside a bucket. Absolute paths, `..` segments,
//! backslashes, control characters, empty segments and over-long keys are
//! rejected before any S3 request is made.

use std::fmt;

use crate::StoreError;

/// Maximum accepted key length in bytes.
pub const MAX_KEY_BYTES: usize = 1024;

/// A validated relative object key.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Key(String);

impl Key {
    /// Validate `key` and return it, or [`StoreError::Rejected`].
    pub fn new(key: &str) -> Result<Self, StoreError> {
        validate_key(key).map_err(StoreError::Rejected)?;
        Ok(Self(key.to_string()))
    }

    /// The key string.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Key {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

fn validate_key(key: &str) -> Result<(), String> {
    if key.is_empty() {
        return Err("object key must not be empty".to_string());
    }
    if key.len() > MAX_KEY_BYTES {
        return Err(format!(
            "object key must be at most {MAX_KEY_BYTES} bytes (got {})",
            key.len()
        ));
    }
    if key.starts_with('/') {
        return Err("object key must be relative (no leading '/')".to_string());
    }
    if key.contains('\\') {
        return Err("object key must not contain '\\'".to_string());
    }
    if key.chars().any(char::is_control) {
        return Err("object key must not contain control characters".to_string());
    }
    for segment in key.split('/') {
        if segment.is_empty() {
            return Err("object key must not contain empty segments".to_string());
        }
        if segment == "." || segment == ".." {
            return Err("object key must not contain '.' or '..' segments".to_string());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::unwrap_used)]

    use super::{Key, MAX_KEY_BYTES};
    use crate::StoreError;

    // trace: PF-T15, OBJ-01, SAD-18.7
    #[test]
    fn key_accepts_relative_paths_and_rejects_unsafe_keys() {
        let key = Key::new("papers/2026/obj-01.bin").expect("valid relative key");
        assert_eq!(key.as_str(), "papers/2026/obj-01.bin");
        assert_eq!(key.to_string(), "papers/2026/obj-01.bin");
        assert!(Key::new("a").is_ok());

        let long = "a".repeat(MAX_KEY_BYTES);
        assert!(
            Key::new(&long).is_ok(),
            "a key of exactly MAX_KEY_BYTES is valid"
        );
        let too_long = "a".repeat(MAX_KEY_BYTES + 1);
        assert!(
            matches!(Key::new(&too_long), Err(StoreError::Rejected(_))),
            "a key over MAX_KEY_BYTES must be rejected"
        );

        for invalid in [
            "",
            "/absolute/key",
            "../escape",
            "a/../b",
            "./relative",
            "a/./b",
            "a//b",
            "trailing/",
            "back\\slash",
            "control\nchar",
            "null\0char",
        ] {
            let err = Key::new(invalid).expect_err("unsafe key must be rejected");
            assert!(
                matches!(&err, StoreError::Rejected(_)),
                "expected StoreError::Rejected for {invalid:?}, got {err:?}"
            );
            assert_eq!(err.status(), 400);
        }
    }
}
