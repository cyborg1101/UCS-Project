//! `ums-problem` — `application/problem+json` (RFC 9457) errors and their codes.
//!
//! PF-T03, plan §5.1 (SAD v3.2 §7.5, §11.1, §11.6, §12.4). The crate is layer 1:
//! it depends on no other `ums-*` crate.
//!
//! trace: PF-T03, PRB-01, PRB-02, PRB-03, PRB-04, PRB-05, K-06, SAD-7.5, SAD-11.1
#![forbid(unsafe_code)]

use std::fmt;
use std::str::FromStr;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

/// The media type of every problem document (SAD §11.1; `contracts/errors/error-codes.json`).
pub const PROBLEM_JSON: &str = "application/problem+json";

/// The RFC 9457 default `type` (no documentation base URL is fixed by the sources).
pub const DEFAULT_TYPE: &str = "about:blank";

/// The error-code registry, generated from `contracts/errors/error-codes.json` by
/// `cargo xtask gen` (CON-04: the snapshot is compared byte-for-byte; a hand edit
/// fails the gate). Including the generated file keeps exactly one source of truth.
/// `PRB-03` asserts it agrees with the JSON in both directions.
#[path = "../../../../../contracts/generated/rust/error_codes.rs"]
pub mod generated;

pub use generated::{ErrorCode, CODES, CODE_PATTERN};

/// True when `code` matches the registry's `^{MODULE}-{nnn}$` pattern
/// (`format.pattern`): a 3..=16 character uppercase prefix, `-`, three digits.
#[must_use]
pub fn code_matches_pattern(code: &str) -> bool {
    let mut parts = code.split('-');
    let (Some(prefix), Some(number), None) = (parts.next(), parts.next(), parts.next()) else {
        return false;
    };
    let prefix_ok = (3..=16).contains(&prefix.len())
        && prefix.starts_with(|c: char| c.is_ascii_uppercase())
        && prefix
            .chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit());
    let number_ok = number.len() == 3 && number.chars().all(|c| c.is_ascii_digit());
    prefix_ok && number_ok
}

/// A domain error that maps to exactly one registry code (SAD §7.5).
///
/// `Problem::from_error` never reads `Display`/`Debug`, so an internal message can
/// never reach `detail` (`PRB-02`, S-09).
pub trait DomainError: std::error::Error + Send + Sync + 'static {
    /// The registry entry this error maps to.
    fn code(&self) -> ErrorCode;
    /// The HTTP status repeated in the problem body.
    fn status(&self) -> http::StatusCode;
}

/// A Correlation-ID in ULID form (SAD §12.4): Crockford base32, 26 characters,
/// first character `0-7`. The same shape the envelope schema requires.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CorrelationId(String);

const CROCKFORD: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";

impl CorrelationId {
    /// Validate an incoming value (OBS-02: a valid incoming id is reused).
    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        let bytes = value.as_bytes();
        if bytes.len() != 26 {
            return None;
        }
        let first_ok = (b'0'..=b'7').contains(&bytes[0]);
        let rest_ok = bytes[1..]
            .iter()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
            && bytes.iter().all(|b| CROCKFORD.contains(b));
        (first_ok && rest_ok).then(|| Self(value.to_string()))
    }

    /// A fresh ULID-shaped id: 48-bit millisecond timestamp + 80 random bits.
    #[must_use]
    pub fn generate() -> Self {
        let millis = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_millis() as u64)
            & 0x0000_FFFF_FFFF_FFFF;
        let mut random = [0u8; 10];
        if getrandom::fill(&mut random).is_err() {
            // Fallback only if the OS source is unavailable: a valid id, not a secret.
            static NEXT: AtomicU64 = AtomicU64::new(0);
            let counter = NEXT.fetch_add(1, Ordering::Relaxed);
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |d| d.as_nanos() as u64);
            let seed = nanos ^ counter.rotate_left(17);
            random[..8].copy_from_slice(&seed.to_be_bytes());
            let tail = seed.rotate_left(31).to_be_bytes();
            random[8..].copy_from_slice(&tail[..2]);
        }
        let mut rand80: u128 = 0;
        for byte in random {
            rand80 = (rand80 << 8) | u128::from(byte);
        }
        let value = (u128::from(millis) << 80) | rand80;
        let mut out = [b'0'; 26];
        let mut v = value;
        for slot in out.iter_mut().rev() {
            *slot = CROCKFORD[(v & 31) as usize];
            v >>= 5;
        }
        Self(String::from_utf8_lossy(&out).into_owned())
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for CorrelationId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// A value that is not a valid ULID-shaped Correlation-ID.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvalidCorrelationId;

impl fmt::Display for InvalidCorrelationId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("not a ULID Correlation-ID (26 Crockford base32 characters, first 0-7)")
    }
}

impl std::error::Error for InvalidCorrelationId {}

impl FromStr for CorrelationId {
    type Err = InvalidCorrelationId;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s).ok_or(InvalidCorrelationId)
    }
}

/// The RFC 9457 body with the seven fields SAD §11.1 names, in that order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Problem {
    #[serde(rename = "type")]
    pub type_uri: String,
    pub title: String,
    pub status: u16,
    pub detail: String,
    pub instance: String,
    pub code: String,
    pub correlation_id: String,
}

fn reason_phrase(status: u16) -> String {
    http::StatusCode::from_u16(status)
        .ok()
        .and_then(|s| s.canonical_reason())
        .unwrap_or("Error")
        .to_string()
}

impl Problem {
    /// Convert a domain error. Only the registry's Arabic message is used;
    /// the error's own `Display` text is never copied (`PRB-02`, S-09).
    #[must_use]
    pub fn from_error<E: DomainError>(error: &E, cid: CorrelationId) -> Self {
        let code = error.code();
        let status = error.status().as_u16();
        let arabic = code.title_ar.map(str::to_string);
        Self {
            type_uri: DEFAULT_TYPE.to_string(),
            title: arabic.clone().unwrap_or_else(|| reason_phrase(status)),
            status,
            detail: arabic.unwrap_or_default(),
            instance: cid.to_string(),
            code: code.code.to_string(),
            correlation_id: cid.to_string(),
        }
    }

    /// 500 with no internal detail (SAD §7.5, S-09).
    ///
    /// `code` is empty until the registry carries an internal code: PF has only the
    /// `EXAM-012` format exemplar (no code is invented — `DR-01`). Tracked in the
    /// PF-T03 Issues record.
    #[must_use]
    pub fn internal(cid: CorrelationId) -> Self {
        Self {
            type_uri: DEFAULT_TYPE.to_string(),
            title: reason_phrase(500),
            status: 500,
            detail: String::new(),
            instance: cid.to_string(),
            code: String::new(),
            correlation_id: cid.to_string(),
        }
    }

    /// The JSON body (serialised with exactly the seven fields).
    #[must_use]
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    /// An HTTP response carrying the body and `application/problem+json`.
    #[must_use]
    pub fn into_response(&self) -> http::Response<String> {
        let mut response = http::Response::new(self.to_json());
        *response.status_mut() = http::StatusCode::from_u16(self.status)
            .unwrap_or(http::StatusCode::INTERNAL_SERVER_ERROR);
        response.headers_mut().insert(
            http::header::CONTENT_TYPE,
            http::HeaderValue::from_static(PROBLEM_JSON),
        );
        response
    }
}

#[cfg(test)]
mod tests {
    // Test bodies assert with `expect`/`unwrap` so a wrong value aborts that test with
    // its message. The workspace `deny` guards production paths; scoped to tests only.
    #![allow(clippy::expect_used, clippy::unwrap_used)]

    use super::{
        code_matches_pattern, DomainError, ErrorCode, Problem, CODES, CODE_PATTERN, PROBLEM_JSON,
    };
    use serde_json::Value;

    const REGISTRY_JSON: &str = include_str!("../../../../../contracts/errors/error-codes.json");

    fn registry() -> Value {
        serde_json::from_str(REGISTRY_JSON).expect("registry is JSON")
    }

    fn exemplar() -> ErrorCode {
        *CODES.first().expect("registry is non-empty")
    }

    #[derive(Debug)]
    struct TestError {
        internal: String,
        code: ErrorCode,
        status: http::StatusCode,
    }

    impl std::fmt::Display for TestError {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str(&self.internal)
        }
    }

    impl std::error::Error for TestError {}

    impl DomainError for TestError {
        fn code(&self) -> ErrorCode {
            self.code
        }
        fn status(&self) -> http::StatusCode {
            self.status
        }
    }

    // trace: PF-T03, PRB-01, SAD-11.1
    #[test]
    fn prb_01_problem_has_the_seven_fields_and_problem_json_content_type() {
        let cid = super::CorrelationId::generate();
        let err = TestError {
            internal: "sqlx::Error: relation \"exam.exam_paper\" does not exist".to_string(),
            code: exemplar(),
            status: http::StatusCode::FORBIDDEN,
        };
        let problem = Problem::from_error(&err, cid.clone());
        let value = serde_json::to_value(&problem).expect("serialises");
        let object = value.as_object().expect("object");
        let mut keys: Vec<&str> = object.keys().map(String::as_str).collect();
        keys.sort_unstable();
        assert_eq!(
            keys,
            [
                "code",
                "correlation_id",
                "detail",
                "instance",
                "status",
                "title",
                "type"
            ]
        );
        assert_eq!(problem.status, 403);
        assert_eq!(problem.correlation_id, cid.as_str());
        assert_eq!(problem.instance, cid.as_str());
        assert_eq!(value["status"], 403);

        let response = problem.into_response();
        assert_eq!(response.status(), 403);
        assert_eq!(
            response
                .headers()
                .get(http::header::CONTENT_TYPE)
                .expect("content-type"),
            PROBLEM_JSON
        );
        let body: Value = serde_json::from_str(response.body()).expect("body is JSON");
        assert!(body["type"].is_string());
    }

    // trace: PF-T03, PRB-02, S-09, SAD-7.5
    #[test]
    fn prb_02_internal_text_never_reaches_the_problem_body() {
        // Deterministic pseudo-random sweep (proptest is not a dependency yet; see
        // the PF-T03 record). Each iteration wraps an internal string and asserts
        // that neither the text nor SQL/table words appear in the serialised body.
        let mut state: u64 = 0x9E37_79B9_7F4A_7C15;
        let alphabet = b"abcdefghijklmnopqrstuvwxyz_0123456789";
        let cid = super::CorrelationId::generate();
        for round in 0..200u32 {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            let len = 8 + (state as usize % 24);
            let mut message = String::from("SELECT * FROM exam.exam_paper WHERE ");
            let mut s = state;
            for _ in 0..len {
                s = s
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1_442_695_040_888_963_407);
                message.push(alphabet[(s >> 33) as usize % alphabet.len()] as char);
            }
            let err = TestError {
                internal: format!("sqlx::Error: {message} (round {round})"),
                code: exemplar(),
                status: http::StatusCode::BAD_REQUEST,
            };
            let problem = Problem::from_error(&err, cid.clone());
            let json = problem.to_json();
            assert!(!json.contains(&message), "internal message leaked: {json}");
            assert!(!json.contains("sqlx"), "library name leaked: {json}");
            assert!(!json.contains("SELECT"), "SQL text leaked: {json}");
            assert!(!json.contains("exam_paper"), "table name leaked: {json}");
            assert!(
                problem.detail.is_empty(),
                "no Arabic message exists for the exemplar"
            );
        }
    }

    // trace: PF-T03, PRB-03, SAD-11.6
    #[test]
    fn prb_03_rust_codes_and_the_registry_agree_in_both_directions() {
        let doc = registry();
        let codes = doc["codes"].as_array().expect("codes array");
        assert_eq!(
            CODES.len(),
            codes.len(),
            "Rust CODES and JSON codes differ in count"
        );
        for entry in codes {
            let code = entry["code"].as_str().expect("code string");
            let module = entry["module"].as_str().expect("module string");
            let found = CODES.iter().find(|c| c.code == code);
            assert!(
                found.is_some(),
                "{code} is in the JSON but not in Rust CODES"
            );
            let found = found.expect("checked above");
            assert_eq!(found.module, module, "{code}: module differs");
            let status = entry["http_status"].as_u64().map(|s| s as u16);
            assert_eq!(found.http_status, status, "{code}: http_status differs");
            assert_eq!(
                found.title_ar,
                entry["title_ar"].as_str(),
                "{code}: title_ar differs"
            );
        }
        for entry in CODES {
            assert!(
                codes.iter().any(|c| c["code"].as_str() == Some(entry.code)),
                "{} is in Rust CODES but not in the JSON registry",
                entry.code
            );
        }
        assert_eq!(
            CODE_PATTERN,
            doc["format"]["pattern"].as_str().expect("pattern")
        );
        for entry in CODES {
            assert!(
                code_matches_pattern(entry.code),
                "{} does not match the registry pattern",
                entry.code
            );
        }
    }

    // trace: PF-T03, PRB-04, SAD-11.6 (negative proof lives in xtask `generate` tests)
    #[test]
    fn prb_04_the_registry_has_no_duplicate_codes_today() {
        let doc = registry();
        let codes = doc["codes"].as_array().expect("codes array");
        let mut seen = std::collections::BTreeSet::new();
        for entry in codes {
            let code = entry["code"].as_str().expect("code string");
            assert!(seen.insert(code), "{code} is duplicated in the registry");
        }
        let retired = doc["retired_codes"].as_array().expect("retired_codes");
        for code in retired {
            let code = code.as_str().expect("retired string");
            assert!(!seen.contains(code), "{code} is both retired and active");
        }
    }

    // trace: PF-T03, PRB-05, SAD-7.5, NFR-USE-005
    #[test]
    fn prb_05_every_assigned_code_has_an_arabic_title() {
        // Empty registry of assigned codes today: only the `format-exemplar` entry
        // exists (no http_status, no title). The loop is vacuous until P1 assigns
        // real codes; this test records that state instead of passing vacuously on
        // invented data (plan §5.1 PRB-05: record as NOT RUN until codes exist).
        let doc = registry();
        let codes = doc["codes"].as_array().expect("codes array");
        let assigned: Vec<&Value> = codes
            .iter()
            .filter(|entry| entry["binding"].as_str() == Some("assigned"))
            .collect();
        assert!(
            assigned.is_empty(),
            "PRB-05 becomes active once codes are assigned; re-enable the Arabic check in P1"
        );
        for entry in assigned {
            let title = entry["title_ar"].as_str().unwrap_or_default();
            assert!(
                !title.trim().is_empty(),
                "assigned code without an Arabic title"
            );
            assert!(
                title
                    .chars()
                    .any(|c| ('\u{0600}'..='\u{06FF}').contains(&c)),
                "title_ar is not Arabic: {title}"
            );
            assert!(
                entry["http_status"].as_u64().is_some(),
                "assigned code without status"
            );
        }
    }

    // trace: PF-T03, PRB-01, OBS-02, SAD-12.4
    #[test]
    fn correlation_id_round_trips_and_rejects_non_ulids() {
        let cid = super::CorrelationId::generate();
        assert_eq!(cid.as_str().len(), 26);
        assert!(super::CorrelationId::parse(cid.as_str()).is_some());
        assert_eq!(
            cid.as_str().parse::<super::CorrelationId>().ok(),
            Some(cid.clone())
        );
        for bad in [
            "",
            "not-a-ulid",
            "8ZZZZZZZZZZZZZZZZZZZZZZZZZ",
            "01ARZ3NDEKTSV4RRFFQ69G5FAi",
        ] {
            assert!(
                super::CorrelationId::parse(bad).is_none(),
                "{bad} must be rejected"
            );
        }
    }
}
