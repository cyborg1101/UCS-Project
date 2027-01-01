//! `application/problem+json` responses for the middleware refusals
//! (SAD v3.2 §11.1, §7.5; `DEC-PF-19`; S-09).
//!
//! The code of each refusal comes from the registry
//! (`contracts/errors/error-codes.json`, generated into `ums_problem::CODES`):
//! `KERNEL-001` 400, `KERNEL-002` 413, `KERNEL-003` 429, `KERNEL-004` 503,
//! `KERNEL-005` 504. `title` and `detail` are the registry's Arabic message
//! (NFR-USE-005); no internal message, panic text or SQL text is ever placed in
//! the body (SAD v3.2 §7.5).
//!
//! trace: PF-T17, DEC-PF-19, SAD-11.1, SAD-7.5, S-09

use axum::body::Body;
use axum::http::{header, HeaderName, HeaderValue, StatusCode};
use axum::response::Response;
use ums_problem::{CorrelationId, ErrorCode, Problem, CODES, DEFAULT_TYPE, PROBLEM_JSON};

/// The registry entry of a middleware refusal status, when the registry has one.
#[must_use]
pub fn code_for(status: StatusCode) -> Option<&'static ErrorCode> {
    CODES
        .iter()
        .find(|entry| entry.module == "KERNEL" && entry.http_status == Some(status.as_u16()))
}

/// A `problem+json` response for `status` carrying the request correlation id.
///
/// A `500` is [`Problem::internal`]: no detail and no code (the registry has no
/// 500 code yet, ISSUE-PF17-01).
#[must_use]
pub fn response(status: StatusCode, correlation_id: &CorrelationId) -> Response {
    if status == StatusCode::INTERNAL_SERVER_ERROR {
        return from_problem(&Problem::internal(correlation_id.clone()));
    }
    let code = code_for(status);
    let arabic = code.and_then(|entry| entry.title_ar).map(str::to_string);
    let problem = Problem {
        type_uri: DEFAULT_TYPE.to_string(),
        title: arabic
            .clone()
            .unwrap_or_else(|| status.canonical_reason().unwrap_or("Error").to_string()),
        status: status.as_u16(),
        detail: arabic.unwrap_or_default(),
        instance: correlation_id.as_str().to_string(),
        code: code.map(|entry| entry.code.to_string()).unwrap_or_default(),
        correlation_id: correlation_id.as_str().to_string(),
    };
    from_problem(&problem)
}

/// Add the `Retry-After` header (SAD v3.2 §11.3: sent with `429` and `503`).
#[must_use]
pub fn with_retry_after(mut response: Response, seconds: &str) -> Response {
    if let Ok(value) = HeaderValue::from_str(seconds) {
        response.headers_mut().insert(header::RETRY_AFTER, value);
    }
    response
}

/// Add a response header whose value is already a safe ASCII token.
pub(crate) fn insert_header(response: &mut Response, name: &'static str, value: &str) {
    if let Ok(header_value) = HeaderValue::from_str(value) {
        response
            .headers_mut()
            .insert(HeaderName::from_static(name), header_value);
    }
}

fn from_problem(problem: &Problem) -> Response {
    let mut response = Response::new(Body::from(problem.to_json()));
    *response.status_mut() =
        StatusCode::from_u16(problem.status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
    response
        .headers_mut()
        .insert(header::CONTENT_TYPE, HeaderValue::from_static(PROBLEM_JSON));
    response
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::unwrap_used)]

    use axum::http::StatusCode;

    use super::code_for;

    // trace: PF-T17, DEC-PF-19, SAD-11.1
    #[test]
    fn each_middleware_status_maps_to_its_registered_kernel_code() {
        for (status, code) in [
            (StatusCode::BAD_REQUEST, "KERNEL-001"),
            (StatusCode::PAYLOAD_TOO_LARGE, "KERNEL-002"),
            (StatusCode::TOO_MANY_REQUESTS, "KERNEL-003"),
            (StatusCode::SERVICE_UNAVAILABLE, "KERNEL-004"),
            (StatusCode::GATEWAY_TIMEOUT, "KERNEL-005"),
        ] {
            let entry = code_for(status).expect("a registered KERNEL code");
            assert_eq!(entry.code, code);
            assert!(
                entry.title_ar.is_some_and(|title| !title.is_empty()),
                "{code} carries the Arabic message required by NFR-USE-005"
            );
        }
        assert!(code_for(StatusCode::INTERNAL_SERVER_ERROR).is_none());
    }
}
