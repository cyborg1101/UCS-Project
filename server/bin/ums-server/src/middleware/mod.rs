//! The `ums-server` middleware stack (PF-T17; SAD v3.2 §5.2, §7.1, §11.2, §15.1;
//! `DEC-PF-16` / ADR-52).
//!
//! Layer order, outermost first (plan §5.14):
//!
//! 1. Correlation-ID · 2. Body size limit · 3. Panic capture · 4. Concurrency quota ·
//! 5. Authentication (`ums-authn`) · 6. Tenant · 7. Rate limit (`ums-cache`) ·
//! 8. `Idempotency-Key` for `POST`/`PATCH`/`DELETE` · 9. Request timeout.
//!
//! trace: PF-T17, KRN-04, KRN-05, KRN-06, KRN-07, KRN-08, IDM-07, DEC-PF-16, ADR-52
#![forbid(unsafe_code)]

pub mod correlation;
pub mod quota;
pub mod stack;
pub mod tenant;

pub use stack::{stack, MiddlewareDeps, MiddlewareSettings};

use std::time::Duration;

/// Body-size limit for `/api` and `/sync` (SAD v3.2 §5.2, §11.2): 1 MB.
pub const BODY_LIMIT_API_BYTES: usize = 1_048_576;
/// Body-size limit for `/bff` (SAD v3.2 §5.2, §11.2): 256 KB.
pub const BODY_LIMIT_BFF_BYTES: usize = 262_144;
/// Body-size limit for the upload group (SAD v3.2 §5.2, §11.2): 25 MB.
pub const BODY_LIMIT_UPLOAD_BYTES: usize = 26_214_400;

/// Concurrency quota per instance (`DEC-PF-16`, SAD v3.2 §5.2, §7.1): 512 in-flight.
pub const CONCURRENCY_QUOTA_TOTAL: usize = 512;
/// Of those, reserved for the exam group (`DEC-PF-16`): 256.
pub const EXAM_QUOTA_RESERVED: usize = 256;

/// Default request timeout: the maximum configurable `statement_timeout` of SAD
/// v3.2 §13.3 (30 s). There is no other numeric source for a request timeout, so
/// the middleware keeps the database ceiling and never outlives it.
pub const DEFAULT_REQUEST_TIMEOUT: Duration = Duration::from_secs(30);

/// `Retry-After` value sent with a `503` (SAD v3.2 §11.3 headers row).
pub const RETRY_AFTER_SECONDS: &str = "1";

/// Request Correlation-ID header (SAD v3.2 §11.3; the legacy oracle reads
/// `x-correlation-id`, `legacy/ts-kernel/apps/api/src/context/request-context.middleware.ts`).
pub const CORRELATION_HEADER: &str = "x-correlation-id";
/// `Idempotency-Key` header (`IDM-07`, SAD v3.2 §11.3).
pub const IDEMPOTENCY_HEADER: &str = "idempotency-key";
/// `DPoP-Nonce` response header (SAD v3.2 §11.3).
pub const DPOP_NONCE_HEADER: &str = "dpop-nonce";

/// Whether `path` equals any of `prefixes` or continues it at a `/` boundary.
#[must_use]
pub fn matches_prefix(path: &str, prefixes: &[String]) -> bool {
    prefixes.iter().any(|prefix| {
        if path == prefix {
            return true;
        }
        if prefix.ends_with('/') {
            return path.starts_with(prefix.as_str());
        }
        path.len() > prefix.len()
            && path.starts_with(prefix.as_str())
            && path.as_bytes().get(prefix.len()) == Some(&b'/')
    })
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::unwrap_used)]

    use super::{matches_prefix, BODY_LIMIT_API_BYTES, BODY_LIMIT_BFF_BYTES};

    // trace: PF-T17, KRN-08, SAD-5.2, SAD-11.2
    #[test]
    fn body_limit_constants_match_sad_sizes() {
        assert_eq!(BODY_LIMIT_API_BYTES, 1024 * 1024);
        assert_eq!(BODY_LIMIT_BFF_BYTES, 256 * 1024);
        assert_eq!(super::BODY_LIMIT_UPLOAD_BYTES, 25 * 1024 * 1024);
    }

    // trace: PF-T17, KRN-06, SAD-7.1
    #[test]
    fn prefix_matching_respects_path_boundaries() {
        let prefixes = vec!["/health".to_string(), "/metrics".to_string()];
        assert!(matches_prefix("/health", &prefixes));
        assert!(matches_prefix("/health/ready", &prefixes));
        assert!(matches_prefix("/metrics", &prefixes));
        assert!(!matches_prefix("/healthz", &prefixes));
        assert!(!matches_prefix("/api/v1/probe", &prefixes));

        let exam = vec!["/bff/v1/exam/".to_string()];
        assert!(matches_prefix("/bff/v1/exam/01J9/key", &exam));
        assert!(!matches_prefix("/bff/v1/exam", &exam));
    }
}
