//! Cache key format and validation (SAD 14.2).
//!
//! Format: `{env}:{module}:{tenant_id}:{entity}:{id}:v{n}`.

use std::fmt;

use crate::CacheError;

/// A validated cache key in the SAD 14.2 format.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CacheKey(String);

impl CacheKey {
    /// Build `{env}:{module}:{tenant_id}:{entity}:{id}:v{n}` (SAD 14.2).
    ///
    /// Rejects an empty or colon-containing segment, or `version == 0`, with
    /// `CacheError::InvalidKey`.
    pub fn new(
        env: &str,
        module: &str,
        tenant_id: &str,
        entity: &str,
        id: &str,
        version: u32,
    ) -> Result<Self, CacheError> {
        let segments = [
            ("env", env),
            ("module", module),
            ("tenant_id", tenant_id),
            ("entity", entity),
            ("id", id),
        ];
        for (name, value) in segments {
            if value.is_empty() {
                return Err(CacheError::InvalidKey(format!(
                    "{name} segment must not be empty"
                )));
            }
            if value.contains(':') {
                return Err(CacheError::InvalidKey(format!(
                    "{name} segment must not contain ':'"
                )));
            }
        }
        if version == 0 {
            return Err(CacheError::InvalidKey(
                "version must be at least 1".to_string(),
            ));
        }
        Ok(Self(format!(
            "{env}:{module}:{tenant_id}:{entity}:{id}:v{version}"
        )))
    }

    /// The formatted key string.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for CacheKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::unwrap_used)]

    use super::CacheKey;
    use crate::{CacheError, Ttl};
    use std::time::Duration;

    const TENANT: &str = "11111111-1111-4111-8111-111111111111";
    const PAPER_ID: &str = "00000000-0000-7000-8000-0000000000a1";

    // trace: PF-T09, CCH-09, SAD-14.2
    #[test]
    fn cch_09_ttl_rejects_zero_and_accepts_positive() {
        assert_eq!(
            Ttl::new(Duration::ZERO),
            Err(CacheError::InvalidTtl),
            "a TTL-less write must be rejected"
        );
        let ttl = Ttl::new(Duration::from_secs(1)).expect("a one-second TTL is valid");
        assert_eq!(ttl.as_secs(), 1);
        assert_eq!(ttl.as_duration(), Duration::from_secs(1));
    }

    // trace: PF-T09, CCH-09, SAD-14.2
    #[test]
    fn cache_key_new_rejects_invalid_segments_and_formats_valid_key() {
        assert!(
            matches!(
                CacheKey::new("test", "exam", TENANT, "paper", PAPER_ID, 0),
                Err(CacheError::InvalidKey(_))
            ),
            "version 0 must be rejected"
        );
        assert!(
            matches!(
                CacheKey::new("", "exam", TENANT, "paper", PAPER_ID, 1),
                Err(CacheError::InvalidKey(_))
            ),
            "an empty env segment must be rejected"
        );
        assert!(
            matches!(
                CacheKey::new("test", "exam", TENANT, "pa:per", PAPER_ID, 1),
                Err(CacheError::InvalidKey(_))
            ),
            "a colon-containing segment must be rejected"
        );

        let key = CacheKey::new("test", "exam", TENANT, "paper", PAPER_ID, 1)
            .expect("a valid key must be accepted");
        assert_eq!(
            key.as_str(),
            format!("test:exam:{TENANT}:paper:{PAPER_ID}:v1")
        );
        assert_eq!(key.to_string(), key.as_str());
    }
}
