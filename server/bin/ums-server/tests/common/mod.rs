//! Shared helpers for the `ums-server` middleware tests (`PF-T17`).
//!
//! The authentication bed mirrors `server/crates/platform/authn/tests/common`
//! (`PF-T14`): the same in-memory `JtiStore`, permission-scope source, key set and
//! DPoP issuer, so the middleware is exercised through the real
//! `ums_authn::authenticate` and not a stand-in.
#![allow(dead_code, clippy::expect_used, clippy::unwrap_used, clippy::panic)]

use std::collections::HashSet;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use axum::body::Body;
use axum::http::{HeaderMap, Request, StatusCode};
use axum::Router;
use chrono::{DateTime, Utc};
use tower::ServiceExt;
use ums_authn::{
    AccessClaims, AuthnClock, AuthnDeps, ClientKind, Confirmation, DeviceKind, JtiError, JtiStore,
    KeySet, NonceIssuer, PermissionLevel, PermissionScope, PermissionScopeSource, RevocationList,
    ScopeError, TokenSigner, VerificationKeys,
};
use ums_cache::{LocalLru, RateLimitConfig, RateLimiter, SystemClock};
use ums_config::Secret;
use ums_observability::metrics::Metrics;
use ums_server::middleware::{stack, MiddlewareDeps, StackSettings};
use ums_test_kit::issuer::TestIssuer;
use uuid::Uuid;

/// Tenant of the standard access-token claims.
pub const TENANT_A: &str = "11111111-1111-4111-8111-111111111111";
/// A second tenant, used by negative tenant assertions.
pub const TENANT_B: &str = "22222222-2222-4222-8222-222222222222";
/// The user of the standard access-token claims.
pub const USER: &str = "00000000-0000-7000-8000-0000000000c1";
/// Device of the standard access-token claims.
pub const DEVICE: &str = "00000000-0000-7000-8000-0000000000d1";
/// Host the DPoP `htu` is bound to in the tests.
pub const HOST: &str = "api.example.test";
/// The frozen instant of the test clock.
pub const NOW: &str = "2027-01-01T10:00:00Z";
/// A fixed idempotency key.
pub const IDEMPOTENCY: &str = "0190b3c4-5d6e-7f80-9a1b-2c3d4e5f6071";
/// A fixed valid correlation ULID.
pub const CORRELATION: &str = "01JGZ0000000000000000000AB";

/// A frozen clock implementing [`AuthnClock`].
#[derive(Debug)]
pub struct FixedClock {
    at: Mutex<DateTime<Utc>>,
}

impl FixedClock {
    /// Frozen at the RFC 3339 instant `rfc3339`.
    pub fn new(rfc3339: &str) -> Arc<Self> {
        let at = DateTime::parse_from_rfc3339(rfc3339)
            .expect("valid RFC 3339 clock seed")
            .with_timezone(&Utc);
        Arc::new(Self { at: Mutex::new(at) })
    }
}

impl AuthnClock for FixedClock {
    fn now(&self) -> DateTime<Utc> {
        *self
            .at
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

/// In-memory single-use `jti` store.
#[derive(Debug, Default)]
pub struct FakeJtiStore {
    used: Mutex<HashSet<(Uuid, String)>>,
}

#[async_trait]
impl JtiStore for FakeJtiStore {
    async fn first_use(&self, tenant: &Uuid, jti: &str, _ttl: Duration) -> Result<bool, JtiError> {
        if jti.is_empty() {
            return Err(JtiError::InvalidJti);
        }
        let mut used = self
            .used
            .lock()
            .map_err(|_| JtiError::Unavailable("jti store poisoned".to_string()))?;
        Ok(used.insert((*tenant, jti.to_string())))
    }
}

/// A fixed permission-scope source.
#[derive(Debug)]
pub struct FakeScopeSource {
    scope: PermissionScope,
}

impl FakeScopeSource {
    /// Source returning the standard scope.
    pub fn new() -> Self {
        Self {
            scope: PermissionScope::new([
                ("finance".to_string(), PermissionLevel::ReadWrite),
                ("exams".to_string(), PermissionLevel::None),
            ]),
        }
    }
}

#[async_trait]
impl PermissionScopeSource for FakeScopeSource {
    async fn scope(&self, _tenant: &Uuid, _user: &Uuid) -> Result<PermissionScope, ScopeError> {
        Ok(self.scope.clone())
    }
}

/// A signing key set matching [`TestIssuer::with_seed`] for `seed`.
pub fn key_set(kid: &str, seed: u8) -> KeySet {
    KeySet::from_secret(kid, Secret::new(vec![seed; 32])).expect("valid P-256 test scalar")
}

/// An in-memory authentication bed with a real `ums_authn::authenticate` path.
pub struct TestBed {
    /// Injected clock.
    pub clock: Arc<FixedClock>,
    /// DPoP issuer (seed 1, kid `k1`).
    pub issuer: TestIssuer,
    /// Nonce issuer.
    pub nonces: Arc<NonceIssuer>,
    /// Dependencies handed to the middleware stack.
    pub deps: AuthnDeps,
    proofs: AtomicU64,
}

impl TestBed {
    /// A test bed frozen at `NOW`.
    pub fn new() -> Self {
        let clock = FixedClock::new(NOW);
        let issuer = TestIssuer::with_seed("k1", 1);
        let keys = Arc::new(VerificationKeys::new(key_set("k1", 1), clock.clone()));
        let nonces = Arc::new(NonceIssuer::new(
            Secret::new(b"test-nonce-root-secret".to_vec()),
            clock.clone(),
        ));
        let revocations = Arc::new(RevocationList::new(Arc::new(LocalLru::new(
            Duration::from_secs(600),
            256,
            Arc::new(SystemClock),
        ))));
        let deps = AuthnDeps {
            keys,
            nonces: nonces.clone(),
            revocations,
            jti: Arc::new(FakeJtiStore::default()),
            scopes: Arc::new(FakeScopeSource::new()),
            clock: clock.clone(),
        };
        Self {
            clock,
            issuer,
            nonces,
            deps,
            proofs: AtomicU64::new(0),
        }
    }

    /// The frozen instant.
    pub fn now(&self) -> DateTime<Utc> {
        *self
            .clock
            .at
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    fn next_jti(&self) -> String {
        let index = self.proofs.fetch_add(1, Ordering::SeqCst) + 1;
        format!("proof-jti-{index:06}")
    }

    /// A compact access token for `tenant` bound to the issuer's DPoP key.
    pub fn token_for(&self, tenant: Uuid) -> String {
        let iat = self.now().timestamp();
        let claims = AccessClaims {
            sub: Uuid::parse_str(USER).expect("user uuid"),
            tid: tenant,
            roles: vec!["student".to_string(), "exam_proctor".to_string()],
            cnf: Confirmation {
                jkt: self.issuer.jkt(),
            },
            iat,
            exp: iat + 900,
            jti: format!("access-jti-{}", iat),
            device_id: Some(Uuid::parse_str(DEVICE).expect("device uuid")),
            device_kind: DeviceKind::Personal,
            loan_session_id: None,
            client: ClientKind::Android,
            app_version: "1.4.2".to_string(),
        };
        TokenSigner::new(key_set("k1", 1))
            .sign_access(&claims)
            .expect("token signing succeeds")
    }

    /// A request builder with a valid token and DPoP proof for `method` `path`.
    pub fn builder(&self, method: &str, path: &str) -> Request<Body> {
        let token = self.token_for(Uuid::parse_str(TENANT_A).expect("tenant uuid"));
        let proof = self.proof(method, path, &token);
        Request::builder()
            .method(method)
            .uri(path)
            .header("host", HOST)
            .header("authorization", format!("Bearer {token}"))
            .header("dpop", proof)
            .body(Body::empty())
            .expect("request builds")
    }

    /// A DPoP proof for `method` on `path` for `token`, with the current nonce.
    pub fn proof(&self, method: &str, path: &str, token: &str) -> String {
        let uri = format!("https://{HOST}{path}");
        let nonce = self.nonces.current_nonce();
        self.issuer
            .sign_dpop_proof(
                method,
                &uri,
                self.now().timestamp(),
                &self.next_jti(),
                Some(&nonce),
                Some(&TestIssuer::ath(token)),
            )
            .expect("dpop proof signing succeeds")
    }

    /// An unauthenticated request for `method` `path`.
    pub fn anonymous(&self, method: &str, path: &str) -> Request<Body> {
        Request::builder()
            .method(method)
            .uri(path)
            .header("host", HOST)
            .body(Body::empty())
            .expect("request builds")
    }
}

/// A router wrapped by the §5.14 stack, plus the objects the assertions read.
pub struct Harness {
    /// The stack-wrapped router.
    pub app: Router,
    /// The authentication bed used to sign requests.
    pub bed: TestBed,
    /// The metrics registry the middleware writes to.
    pub metrics: Arc<Metrics>,
}

/// Wrap `router` with the stack using `settings` and `rate_limits`.
pub fn harness(router: Router, settings: StackSettings, rate_limits: RateLimitConfig) -> Harness {
    let bed = TestBed::new();
    let metrics = Arc::new(Metrics::new());
    let rate_limiter = Arc::new(RateLimiter::new(
        None,
        rate_limits,
        Arc::new(SystemClock),
        "test",
    ));
    let deps = MiddlewareDeps {
        authn: bed.deps.clone(),
        rate_limiter,
        metrics: metrics.clone(),
        settings,
    };
    Harness {
        app: stack(router, deps),
        bed,
        metrics,
    }
}

/// The response pieces the assertions need.
pub struct Reply {
    /// HTTP status.
    pub status: StatusCode,
    /// Response headers.
    pub headers: HeaderMap,
    /// Response body as text.
    pub body: String,
}

impl Reply {
    /// A header value as text, when present and visible.
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.get(name).and_then(|value| value.to_str().ok())
    }

    /// The `code` field of the `problem+json` body (`DEC-PF-19`).
    pub fn problem_code(&self) -> Option<String> {
        let body: serde_json::Value = serde_json::from_str(&self.body).ok()?;
        body.get("code")
            .and_then(|code| code.as_str())
            .map(str::to_string)
    }

    /// True when the response is `application/problem+json` with the seven
    /// RFC 9457 fields of SAD v3.2 §11.1.
    pub fn is_problem_json(&self) -> bool {
        let content_type = self.header("content-type").unwrap_or_default();
        if !content_type.starts_with("application/problem+json") {
            return false;
        }
        let body: serde_json::Value = match serde_json::from_str(&self.body) {
            Ok(body) => body,
            Err(_) => return false,
        };
        let object = match body.as_object() {
            Some(object) => object,
            None => return false,
        };
        [
            "type",
            "title",
            "status",
            "detail",
            "instance",
            "code",
            "correlation_id",
        ]
        .iter()
        .all(|field| object.contains_key(*field))
    }
}

/// Send one request through the stack and collect the response.
pub async fn send(app: &Router, request: Request<Body>) -> Reply {
    let response = app
        .clone()
        .oneshot(request)
        .await
        .expect("the stack always answers");
    let status = response.status();
    let headers = response.headers().clone();
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("response body");
    Reply {
        status,
        headers,
        body: String::from_utf8_lossy(&bytes).into_owned(),
    }
}
