//! `KRN-04`, `KRN-05`, `KRN-06`, `KRN-08` and `IDM-07` acceptance tests for the
//! `ums-server` middleware stack (`PF-T17`; plan §5.14, §5.15; `DEC-PF-16` /
//! ADR-52; SAD v3.2 §5.2, §7.1, §11.1, §11.2).
//!
//! Every test builds the real stack with a real `ums_authn::authenticate`, a real
//! `ums_cache::RateLimiter` (local fallback, no Valkey) and the real metrics
//! registry; only the routes are probe handlers.
#![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)]

mod common;

use std::sync::Arc;
use std::time::Duration;

use axum::body::Body;
use axum::extract::State;
use axum::http::{HeaderValue, Request, StatusCode};
use axum::routing::{get, post};
use axum::{Json, Router};
use common::{harness, send, HOST, IDEMPOTENCY, TENANT_A, TENANT_B};
use serde_json::json;
use tokio::sync::{watch, Barrier};
use ums_cache::{RateLimitClass, RateLimitConfig};
use ums_server::middleware::tenant::TenantContext;
use ums_server::middleware::StackSettings;

async fn ok() -> &'static str {
    "ok"
}

fn body_request(method: &str, path: &str, len: usize) -> Request<Body> {
    Request::builder()
        .method(method)
        .uri(path)
        .header("host", HOST)
        .header("content-length", len.to_string())
        .body(Body::from(vec![b'a'; len]))
        .expect("request builds")
}

fn with_header(
    mut request: Request<Body>,
    name: &'static str,
    value: &'static str,
) -> Request<Body> {
    request
        .headers_mut()
        .insert(name, HeaderValue::from_static(value));
    request
}

// trace: PF-T17, KRN-04, DEC-PF-16, ADR-52, SAD-7.1
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn krn_04_257th_non_exam_request_gets_503_while_an_exam_route_is_still_served() {
    #[derive(Clone)]
    struct HoldState {
        entered: Arc<Barrier>,
        release: Arc<watch::Sender<bool>>,
    }

    async fn hold(State(state): State<HoldState>) -> &'static str {
        state.entered.wait().await;
        let mut receiver = state.release.subscribe();
        let _ = receiver.wait_for(|released| *released).await;
        "held"
    }

    let entered = Arc::new(Barrier::new(257));
    let (release, _) = watch::channel(false);
    let release = Arc::new(release);
    let router = Router::new()
        .route("/api/v1/probe", get(hold))
        .route("/api/v1/ping", get(ok))
        .route("/sync/v1/probe", get(ok))
        .with_state(HoldState {
            entered: entered.clone(),
            release: release.clone(),
        });

    let settings = StackSettings {
        public_prefixes: vec![
            "/api/v1/probe".to_string(),
            "/api/v1/ping".to_string(),
            "/sync/v1/probe".to_string(),
        ],
        ..StackSettings::default()
    };
    let harness = harness(router, settings, RateLimitConfig::new());

    // 256 concurrent non-exam requests hold every general permit (DEC-PF-16).
    let mut tasks = Vec::with_capacity(256);
    for _ in 0..256 {
        let app = harness.app.clone();
        let bed_request = harness.bed.anonymous("GET", "/api/v1/probe");
        tasks.push(tokio::spawn(async move { send(&app, bed_request).await }));
    }
    entered.wait().await;

    // The 257th non-exam request is refused with 503 + Retry-After.
    let refused = send(&harness.app, harness.bed.anonymous("GET", "/api/v1/probe")).await;
    assert_eq!(refused.status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(refused.header("retry-after"), Some("1"));
    assert!(refused.is_problem_json(), "the 503 body is problem+json");
    assert_eq!(
        refused.problem_code().as_deref(),
        Some("KERNEL-004"),
        "DEC-PF-19: the quota refusal carries the registered code"
    );

    // The exam group keeps its 256 reserved permits while the general pool is full.
    let exam = send(&harness.app, harness.bed.anonymous("GET", "/sync/v1/probe")).await;
    assert_eq!(
        exam.status,
        StatusCode::OK,
        "an exam route is served while the general quota is exhausted"
    );

    release.send_replace(true);
    for task in tasks {
        let reply = task.await.expect("probe task");
        assert_eq!(reply.status, StatusCode::OK, "every held request completes");
    }
    let after = send(&harness.app, harness.bed.anonymous("GET", "/api/v1/ping")).await;
    assert_eq!(
        after.status,
        StatusCode::OK,
        "a general permit returns once the held requests end"
    );
}

// trace: PF-T17, KRN-05, SAD-7.5, S-09
#[tokio::test]
async fn krn_05_a_handler_panic_returns_500_increments_the_metric_and_the_process_survives() {
    async fn panics() -> &'static str {
        panic!("deliberate probe panic for KRN-05");
    }

    let router = Router::new()
        .route("/api/v1/panic", get(panics))
        .route("/api/v1/probe", get(ok));
    let settings = StackSettings {
        public_prefixes: vec!["/api/v1/panic".to_string(), "/api/v1/probe".to_string()],
        ..StackSettings::default()
    };
    let harness = harness(router, settings, RateLimitConfig::new());

    let first = send(&harness.app, harness.bed.anonymous("GET", "/api/v1/panic")).await;
    assert_eq!(first.status, StatusCode::INTERNAL_SERVER_ERROR);
    assert!(first.is_problem_json(), "the 500 body is problem+json");
    assert!(
        !first.body.contains("deliberate probe panic"),
        "the panic message must never reach the response body (S-09)"
    );
    assert_eq!(
        first.problem_code().as_deref(),
        Some(""),
        "no error code is assigned to a 500 yet (ISSUE-PF17-01)"
    );
    assert_eq!(harness.metrics.captured_panics_total(), 1);
    assert!(
        harness
            .metrics
            .render_prometheus()
            .contains("ucs_captured_panics_total 1"),
        "the captured-panic metric is exposed"
    );

    let second = send(&harness.app, harness.bed.anonymous("GET", "/api/v1/panic")).await;
    assert_eq!(second.status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(harness.metrics.captured_panics_total(), 2);

    let alive = send(&harness.app, harness.bed.anonymous("GET", "/api/v1/probe")).await;
    assert_eq!(
        alive.status,
        StatusCode::OK,
        "the process keeps serving after a captured panic"
    );
}

// trace: PF-T17, KRN-06, SAD-7.1, SAD-11.2, ADR-52
#[tokio::test]
async fn krn_06_an_unauthenticated_request_consumes_nothing_from_the_rate_limit() {
    let router = Router::new().route("/api/v1/probe", get(ok).post(ok));
    let rate_limits = RateLimitConfig::new().with_override(TENANT_A, RateLimitClass::Api, 2);
    let harness = harness(router, StackSettings::default(), rate_limits);

    let unauthenticated = send(&harness.app, harness.bed.anonymous("GET", "/api/v1/probe")).await;
    assert_eq!(
        unauthenticated.status,
        StatusCode::UNAUTHORIZED,
        "authentication is layer 5 and rejects before the rate limit (layer 7)"
    );
    assert!(unauthenticated.is_problem_json());

    for attempt in 1..=2 {
        let reply = send(&harness.app, harness.bed.builder("GET", "/api/v1/probe")).await;
        assert_eq!(
            reply.status,
            StatusCode::OK,
            "authenticated request {attempt} still has its full allowance of 2"
        );
    }

    let limited = send(&harness.app, harness.bed.builder("GET", "/api/v1/probe")).await;
    assert_eq!(limited.status, StatusCode::TOO_MANY_REQUESTS);
    assert!(limited.is_problem_json(), "the 429 body is problem+json");
    assert_eq!(limited.problem_code().as_deref(), Some("KERNEL-003"));
    let retry_after: u32 = limited
        .header("retry-after")
        .expect("Retry-After on 429 (SAD §11.3)")
        .parse()
        .expect("Retry-After is a number of seconds");
    assert!(retry_after >= 1);
}

// trace: PF-T17, KRN-08, SAD-5.2, SAD-11.1, SAD-11.2
#[tokio::test]
async fn krn_08_a_body_over_the_limit_is_rejected_with_413_problem_json() {
    let router = Router::new()
        .route("/api/v1/probe", post(ok))
        .route("/bff/v1/probe", post(ok))
        .route("/api/v1/files/upload", post(ok));
    let harness = harness(router, StackSettings::default(), RateLimitConfig::new());

    // 1 MB for /api: one byte over is rejected before authentication runs.
    let over_api = send(
        &harness.app,
        body_request("POST", "/api/v1/probe", 1_048_577),
    )
    .await;
    assert_eq!(over_api.status, StatusCode::PAYLOAD_TOO_LARGE);
    assert!(over_api.is_problem_json(), "the 413 body is problem+json");
    assert_eq!(
        over_api.problem_code().as_deref(),
        Some("KERNEL-002"),
        "DEC-PF-19: the body-limit refusal carries the registered code"
    );
    assert!(
        over_api.header("x-correlation-id").is_some(),
        "the correlation id is echoed on a middleware rejection"
    );

    // The limit is inclusive: exactly 1 MB passes the body layer and then meets
    // authentication (401), so it is not a 413.
    let at_api_limit = send(
        &harness.app,
        body_request("POST", "/api/v1/probe", 1_048_576),
    )
    .await;
    assert_eq!(at_api_limit.status, StatusCode::UNAUTHORIZED);

    // 256 KB for /bff.
    let over_bff = send(&harness.app, body_request("POST", "/bff/v1/probe", 262_145)).await;
    assert_eq!(over_bff.status, StatusCode::PAYLOAD_TOO_LARGE);
    assert!(over_bff.is_problem_json());
    let at_bff_limit = send(&harness.app, body_request("POST", "/bff/v1/probe", 262_144)).await;
    assert_ne!(at_bff_limit.status, StatusCode::PAYLOAD_TOO_LARGE);

    // 25 MB for the upload group (configured in ums-config): a body over 1 MB is
    // not refused by the body layer on the upload route.
    let over_one_mb_upload = send(
        &harness.app,
        body_request("POST", "/api/v1/files/upload", 1_048_577),
    )
    .await;
    assert_eq!(
        over_one_mb_upload.status,
        StatusCode::UNAUTHORIZED,
        "the upload group uses the 25 MB limit, not the 1 MB /api limit"
    );
}

// trace: PF-T17, IDM-07, SAD-11.1, K10-HTTP.4
#[tokio::test]
async fn idm_07_a_write_without_an_idempotency_key_is_rejected_with_problem_json() {
    let router = Router::new().route("/api/v1/item", get(ok).post(ok).patch(ok).delete(ok));
    let harness = harness(router, StackSettings::default(), RateLimitConfig::new());

    for method in ["POST", "PATCH", "DELETE"] {
        let reply = send(&harness.app, harness.bed.builder(method, "/api/v1/item")).await;
        assert_eq!(
            reply.status,
            StatusCode::BAD_REQUEST,
            "{method} without Idempotency-Key"
        );
        assert!(reply.is_problem_json(), "the 400 body is problem+json");
        assert_eq!(
            reply.problem_code().as_deref(),
            Some("KERNEL-001"),
            "DEC-PF-19: a missing Idempotency-Key carries the registered code"
        );
    }

    let blank = with_header(
        harness.bed.builder("POST", "/api/v1/item"),
        "idempotency-key",
        "   ",
    );
    let reply = send(&harness.app, blank).await;
    assert_eq!(
        reply.status,
        StatusCode::BAD_REQUEST,
        "a blank Idempotency-Key is rejected as missing"
    );

    let with_key = with_header(
        harness.bed.builder("POST", "/api/v1/item"),
        "idempotency-key",
        IDEMPOTENCY,
    );
    let reply = send(&harness.app, with_key).await;
    assert_eq!(
        reply.status,
        StatusCode::OK,
        "a write with a valid Idempotency-Key reaches the handler"
    );

    let read = send(&harness.app, harness.bed.builder("GET", "/api/v1/item")).await;
    assert_eq!(read.status, StatusCode::OK, "GET needs no Idempotency-Key");
}

// trace: PF-T17, SAD-12.4, SAD-11.3, OBS-02
#[tokio::test]
async fn correlation_id_is_reused_when_valid_and_replaced_otherwise() {
    let router = Router::new().route("/api/v1/probe", get(ok));
    let settings = StackSettings {
        public_prefixes: vec!["/api/v1/probe".to_string()],
        ..StackSettings::default()
    };
    let harness = harness(router, settings, RateLimitConfig::new());

    let valid = with_header(
        harness.bed.anonymous("GET", "/api/v1/probe"),
        "x-correlation-id",
        "01JGZ0000000000000000000AB",
    );
    let reply = send(&harness.app, valid).await;
    assert_eq!(
        reply.header("x-correlation-id"),
        Some("01JGZ0000000000000000000AB")
    );

    let invalid = with_header(
        harness.bed.anonymous("GET", "/api/v1/probe"),
        "x-correlation-id",
        "not-a-ulid",
    );
    let reply = send(&harness.app, invalid).await;
    let echoed = reply.header("x-correlation-id").expect("a fresh id");
    assert_ne!(echoed, "not-a-ulid");
    assert_eq!(echoed.len(), 26, "the generated id is a ULID");
}

// trace: PF-T17, KRN-06, SAD-7.4.3, SAD-15.1
#[tokio::test]
async fn tenant_comes_from_the_verified_token_and_never_from_a_client_header() {
    async fn tenant_probe(request: axum::extract::Request) -> Json<serde_json::Value> {
        let tenant = request
            .extensions()
            .get::<TenantContext>()
            .map(|context| context.tenant_id.to_string());
        Json(json!({ "tenant_id": tenant }))
    }

    let router = Router::new().route("/api/v1/tenant", get(tenant_probe));
    let harness = harness(router, StackSettings::default(), RateLimitConfig::new());

    let spoofed = with_header(
        harness.bed.builder("GET", "/api/v1/tenant"),
        "x-tenant-id",
        TENANT_B,
    );
    let reply = send(&harness.app, spoofed).await;
    assert_eq!(reply.status, StatusCode::OK);
    let body: serde_json::Value = serde_json::from_str(&reply.body).expect("json body");
    assert_eq!(
        body["tenant_id"], TENANT_A,
        "the tenant layer publishes the token tenant, not the X-Tenant-Id header"
    );
}

// trace: PF-T17, SAD-15.1, DEC-PF-06, SAD-11.3
#[tokio::test]
async fn a_nonce_challenge_returns_401_with_a_fresh_dpop_nonce_header() {
    let router = Router::new().route("/api/v1/probe", get(ok));
    let harness = harness(router, StackSettings::default(), RateLimitConfig::new());

    let token = harness
        .bed
        .token_for(uuid::Uuid::parse_str(TENANT_A).expect("tenant"));
    let stale_proof = harness
        .bed
        .issuer
        .sign_dpop_proof(
            "GET",
            &format!("https://{HOST}/api/v1/probe"),
            harness.bed.now().timestamp(),
            "proof-without-nonce",
            None,
            Some(&ums_test_kit::issuer::TestIssuer::ath(&token)),
        )
        .expect("proof signs");
    let request = Request::builder()
        .method("GET")
        .uri("/api/v1/probe")
        .header("host", HOST)
        .header("authorization", format!("Bearer {token}"))
        .header("dpop", stale_proof)
        .body(Body::empty())
        .expect("request builds");

    let reply = send(&harness.app, request).await;
    assert_eq!(reply.status, StatusCode::UNAUTHORIZED);
    assert!(reply.is_problem_json());
    assert!(
        reply.header("dpop-nonce").is_some(),
        "a Nonce challenge carries a fresh DPoP-Nonce (DEC-PF-06)"
    );
}

// trace: PF-T17, KRN-06, SAD-15.1, S-09
#[tokio::test]
async fn a_legitimate_request_with_a_query_string_authenticates_with_a_bare_path_htu() {
    let router = Router::new().route("/api/v1/probe", get(ok));
    let harness = harness(router, StackSettings::default(), RateLimitConfig::new());

    let token = harness
        .bed
        .token_for(uuid::Uuid::parse_str(TENANT_A).expect("tenant"));
    let proof = harness.bed.proof("GET", "/api/v1/probe", &token);
    let request = Request::builder()
        .method("GET")
        .uri("/api/v1/probe?page=2")
        .header("host", HOST)
        .header("authorization", format!("Bearer {token}"))
        .header("dpop", proof)
        .body(Body::empty())
        .expect("request builds");

    let reply = send(&harness.app, request).await;
    assert_eq!(
        reply.status,
        StatusCode::OK,
        "RFC 9449 htu excludes the query string; a query must not fail DPoP"
    );
}

// trace: PF-T17, S-09, KRN-06, SAD-15.1
#[tokio::test]
async fn a_non_canonical_path_is_refused_400_and_never_classified_public() {
    let router = Router::new()
        .route("/health", get(ok))
        .route("/api/v1/probe", get(ok));
    let harness = harness(router, StackSettings::default(), RateLimitConfig::new());

    for path in [
        "/health/../api/v1/probe",
        "/api//v1/probe",
        "/api/./v1/probe",
    ] {
        let reply = send(&harness.app, harness.bed.anonymous("GET", path)).await;
        assert_eq!(reply.status, StatusCode::BAD_REQUEST, "{path}");
        assert!(reply.is_problem_json(), "{path} body is problem+json");
        assert_eq!(
            reply.problem_code().as_deref(),
            Some("KERNEL-001"),
            "{path} carries the registered 400 code"
        );
        assert!(
            reply.header("x-correlation-id").is_some(),
            "{path} echoes the correlation id"
        );
    }

    let canonical = send(&harness.app, harness.bed.anonymous("GET", "/health")).await;
    assert_eq!(
        canonical.status,
        StatusCode::OK,
        "the canonical public probe is still served"
    );
}

// trace: PF-T17, IDM-07, KRN-06, SAD-7.1
#[tokio::test]
async fn a_public_probe_prefix_does_not_exempt_a_post() {
    let router = Router::new().route("/health", get(ok).post(ok));
    let harness = harness(router, StackSettings::default(), RateLimitConfig::new());

    let post = send(&harness.app, harness.bed.anonymous("POST", "/health")).await;
    assert_eq!(
        post.status,
        StatusCode::UNAUTHORIZED,
        "a write under a public prefix still needs credentials"
    );
    assert!(post.is_problem_json());
}

// trace: PF-T17, DEC-PF-21, SAD-7.5, SAD-13.3
#[tokio::test]
async fn a_handler_that_exceeds_the_request_timeout_gets_504_with_the_timeout_code() {
    async fn slow() -> &'static str {
        tokio::time::sleep(Duration::from_secs(5)).await;
        "too late"
    }

    let router = Router::new().route("/api/v1/slow", get(slow));
    let settings = StackSettings {
        public_prefixes: vec!["/api/v1/slow".to_string()],
        config: ums_config::MiddlewareSettings::new(
            ums_config::RouteGroups::default(),
            Duration::from_millis(50),
        ),
        ..StackSettings::default()
    };
    let harness = harness(router, settings, RateLimitConfig::new());

    let reply = send(&harness.app, harness.bed.anonymous("GET", "/api/v1/slow")).await;
    assert_eq!(
        reply.status,
        StatusCode::GATEWAY_TIMEOUT,
        "DEC-PF-21: a timed-out request answers 504"
    );
    assert!(reply.is_problem_json());
    assert_eq!(reply.problem_code().as_deref(), Some("KERNEL-005"));
    assert!(reply.header("x-correlation-id").is_some());
}
