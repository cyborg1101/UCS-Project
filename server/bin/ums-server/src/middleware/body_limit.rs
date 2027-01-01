//! Layer 2 — Body size limit (SAD v3.2 §5.2, §11.2; `DEC-PF-20`; `KRN-08`).
//!
//! Second line of defence behind Nginx: 25 MB for the configured upload prefixes,
//! 256 KB for `/bff`, 1 MB for `/api`, `/sync` and every other path. A body over
//! the limit is refused with `413` `problem+json` (`KERNEL-002`) before the
//! authentication layer runs, so an over-limit request costs no cryptography.
//!
//! The layer buffers the accepted body (bounded by the limit) so that a chunked
//! body without a `Content-Length` is bounded too; a declared `Content-Length`
//! over the limit is refused without reading anything.
//!
//! trace: PF-T17, KRN-08, DEC-PF-20, SAD-5.2, SAD-11.2

use std::sync::Arc;

use axum::body::Body;
use axum::extract::{Request, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::middleware::Next;
use axum::response::Response;
use ums_config::RouteGroups;

use crate::middleware::correlation::Correlation;
use crate::middleware::stack::StackState;
use crate::middleware::{
    problem, BODY_LIMIT_API_BYTES, BODY_LIMIT_BFF_BYTES, BODY_LIMIT_UPLOAD_BYTES,
};

/// The body-size limit for `path` (`DEC-PF-20`, SAD v3.2 §5.2).
#[must_use]
pub fn limit_for(routes: &RouteGroups, path: &str) -> usize {
    if routes.is_upload(path) {
        BODY_LIMIT_UPLOAD_BYTES
    } else if path == "/bff" || path.starts_with("/bff/") {
        BODY_LIMIT_BFF_BYTES
    } else {
        BODY_LIMIT_API_BYTES
    }
}

fn declared_length(headers: &HeaderMap) -> Option<u64> {
    headers
        .get(header::CONTENT_LENGTH)
        .and_then(|value| value.to_str().ok())
        .and_then(|text| text.trim().parse::<u64>().ok())
}

/// Layer 2: refuse a body over the route-group limit with `413` `problem+json`.
pub async fn layer(State(state): State<Arc<StackState>>, request: Request, next: Next) -> Response {
    let correlation_id = Correlation::of(request.extensions());
    let limit = limit_for(state.settings.config.routes(), request.uri().path());
    let limit_u64 = u64::try_from(limit).unwrap_or(u64::MAX);

    if declared_length(request.headers()).is_some_and(|length| length > limit_u64) {
        return problem::response(StatusCode::PAYLOAD_TOO_LARGE, &correlation_id);
    }

    let (parts, body) = request.into_parts();
    match axum::body::to_bytes(body, limit).await {
        Ok(bytes) => {
            next.run(Request::from_parts(parts, Body::from(bytes)))
                .await
        }
        Err(_) => problem::response(StatusCode::PAYLOAD_TOO_LARGE, &correlation_id),
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::unwrap_used)]

    use ums_config::RouteGroups;

    use super::limit_for;
    use crate::middleware::{BODY_LIMIT_API_BYTES, BODY_LIMIT_BFF_BYTES, BODY_LIMIT_UPLOAD_BYTES};

    // trace: PF-T17, KRN-08, DEC-PF-20, SAD-5.2
    #[test]
    fn the_route_group_decides_the_limit() {
        let routes = RouteGroups::default();
        assert_eq!(limit_for(&routes, "/api/v1/probe"), BODY_LIMIT_API_BYTES);
        assert_eq!(limit_for(&routes, "/sync/v1/batch"), BODY_LIMIT_API_BYTES);
        assert_eq!(
            limit_for(&routes, "/bff/v1/student/home"),
            BODY_LIMIT_BFF_BYTES
        );
        assert_eq!(limit_for(&routes, "/bff"), BODY_LIMIT_BFF_BYTES);
        assert_eq!(
            limit_for(&routes, "/api/v1/files/upload"),
            BODY_LIMIT_UPLOAD_BYTES
        );
        assert_eq!(
            limit_for(&routes, "/bff/v1/files/receipt"),
            BODY_LIMIT_UPLOAD_BYTES
        );
        // A path outside every configured group takes the 1 MB default.
        assert_eq!(limit_for(&routes, "/health/ready"), BODY_LIMIT_API_BYTES);
    }
}
