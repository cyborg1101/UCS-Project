//! Shared test helpers for `ums-authn` acceptance tests (`PF-T14`).
#![allow(dead_code, clippy::expect_used, clippy::unwrap_used, clippy::panic)]

use std::collections::HashSet;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use base64::Engine as _;
use chrono::{DateTime, Duration as ChronoDuration, Utc};
use serde_json::Value;
use ums_authn::{
    AccessClaims, AuthnClock, AuthnDeps, ClientKind, Confirmation, DeviceKind, JtiError, JtiStore,
    KeySet, NonceIssuer, PermissionLevel, PermissionScope, PermissionScopeSource, RequestParts,
    RevocationList, ScopeError, TokenSigner, VerificationKeys,
};
use ums_cache::{LocalLru, SystemClock};
use ums_config::Secret;
use ums_test_kit::issuer::TestIssuer;
use uuid::Uuid;

/// First development tenant.
pub const TENANT_A: &str = "11111111-1111-4111-8111-111111111111";
/// Second development tenant.
pub const TENANT_B: &str = "22222222-2222-4222-8222-222222222222";
/// A test user id.
pub const USER: &str = "00000000-0000-7000-8000-0000000000c1";
/// A second test user id.
pub const USER_B: &str = "00000000-0000-7000-8000-0000000000c2";
/// Request URI used for DPoP `htu`.
pub const URI: &str = "https://api.example.test/v1/me";
/// Request method used for DPoP `htm`.
pub const METHOD: &str = "GET";
/// A fixed valid incoming correlation ULID.
pub const CORRELATION: &str = "01JGZ0000000000000000000AB";
/// A fixed idempotency key.
pub const IDEMPOTENCY: &str = "0190b3c4-5d6e-7f80-9a1b-2c3d4e5f6071";

/// A frozen, manually advanced clock implementing [`AuthnClock`].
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

    /// The frozen instant.
    pub fn now(&self) -> DateTime<Utc> {
        *self
            .at
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Move the clock forward without sleeping.
    pub fn advance(&self, by: ChronoDuration) {
        let mut at = self
            .at
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        *at += by;
    }
}

impl AuthnClock for FixedClock {
    fn now(&self) -> DateTime<Utc> {
        self.now()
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

/// A fixed permission-scope source with a call counter.
#[derive(Debug)]
pub struct FakeScopeSource {
    scope: Mutex<PermissionScope>,
    calls: AtomicUsize,
}

impl FakeScopeSource {
    /// Source returning `scope`.
    pub fn new(scope: PermissionScope) -> Self {
        Self {
            scope: Mutex::new(scope),
            calls: AtomicUsize::new(0),
        }
    }

    /// Number of `scope()` calls served.
    pub fn calls(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }

    /// Replace the scope returned by later calls.
    pub fn set(&self, scope: PermissionScope) {
        *self
            .scope
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = scope;
    }
}

#[async_trait]
impl PermissionScopeSource for FakeScopeSource {
    async fn scope(&self, _tenant: &Uuid, _user: &Uuid) -> Result<PermissionScope, ScopeError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        let scope = self
            .scope
            .lock()
            .map_err(|_| ScopeError::Unavailable("scope source poisoned".to_string()))?;
        Ok(scope.clone())
    }
}

/// The standard permission scope used by tests (`SAD §7.4.3` shape).
pub fn standard_scope() -> PermissionScope {
    PermissionScope::new([
        ("finance".to_string(), PermissionLevel::ReadWrite),
        ("exams".to_string(), PermissionLevel::None),
    ])
}

/// A signing key set matching [`TestIssuer::with_seed`] for `seed`.
pub fn key_set(kid: &str, seed: u8) -> KeySet {
    KeySet::from_secret(kid, Secret::new(vec![seed; 32])).expect("valid P-256 test scalar")
}

/// Standard access-token claims for `issuer` at `now`.
pub fn standard_claims(issuer: &TestIssuer, now: DateTime<Utc>, jti: &str) -> AccessClaims {
    let iat = now.timestamp();
    AccessClaims {
        sub: Uuid::parse_str(USER).expect("user uuid"),
        tid: Uuid::parse_str(TENANT_A).expect("tenant uuid"),
        roles: vec!["student".to_string(), "exam_proctor".to_string()],
        cnf: Confirmation { jkt: issuer.jkt() },
        iat,
        exp: iat + 900,
        jti: jti.to_string(),
        device_id: Some(
            Uuid::parse_str("00000000-0000-7000-8000-0000000000d1").expect("device uuid"),
        ),
        device_kind: DeviceKind::Personal,
        loan_session_id: None,
        client: ClientKind::Android,
        app_version: "1.4.2".to_string(),
    }
}

/// A full in-memory authentication test bed.
pub struct TestBed {
    /// Injected clock.
    pub clock: Arc<FixedClock>,
    /// DPoP issuer with seed 1 and kid `k1`.
    pub issuer: TestIssuer,
    /// Nonce issuer.
    pub nonces: Arc<NonceIssuer>,
    /// In-memory revocation list.
    pub revocations: Arc<RevocationList>,
    /// Fake single-use store.
    pub jti: Arc<FakeJtiStore>,
    /// Fake permission-scope source.
    pub scopes: Arc<FakeScopeSource>,
    /// Dependencies handed to `authenticate`.
    pub deps: AuthnDeps,
}

impl TestBed {
    /// A test bed frozen at `now` (RFC 3339).
    pub fn new(now: &str) -> Self {
        let clock = FixedClock::new(now);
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
        let jti = Arc::new(FakeJtiStore::default());
        let scopes = Arc::new(FakeScopeSource::new(standard_scope()));
        let deps = AuthnDeps {
            keys,
            nonces: nonces.clone(),
            revocations: revocations.clone(),
            jti: jti.clone(),
            scopes: scopes.clone(),
            clock: clock.clone(),
        };
        Self {
            clock,
            issuer,
            nonces,
            revocations,
            jti,
            scopes,
            deps,
        }
    }

    /// The current instant.
    pub fn now(&self) -> DateTime<Utc> {
        self.clock.now()
    }

    /// A signer over the seed-1 key `k1`.
    pub fn signer(&self) -> TokenSigner {
        TokenSigner::new(key_set("k1", 1))
    }

    /// Sign `claims` as an access token.
    pub fn token(&self, claims: &AccessClaims) -> String {
        self.signer()
            .sign_access(claims)
            .expect("token signing succeeds")
    }

    /// Claims bound to the seed-1 issuer/DPoP key.
    pub fn claims(&self, token_jti: &str) -> AccessClaims {
        standard_claims(&self.issuer, self.now(), token_jti)
    }

    /// A DPoP proof for `token` at the current clock with the standard request.
    pub fn proof(&self, token: &str, nonce: Option<&str>, proof_jti: &str) -> String {
        self.issuer
            .sign_dpop_proof(
                METHOD,
                URI,
                self.now().timestamp(),
                proof_jti,
                nonce,
                Some(&TestIssuer::ath(token)),
            )
            .expect("dpop proof signing succeeds")
    }

    /// `RequestParts` for `method`, `uri`, `token` and `proof`.
    pub fn request_parts(&self, method: &str, uri: &str, token: &str, proof: &str) -> RequestParts {
        RequestParts {
            method: method.to_string(),
            uri: uri.to_string(),
            authorization: Some(format!("Bearer {token}")),
            dpop: Some(proof.to_string()),
            correlation_id: Some(CORRELATION.to_string()),
            idempotency_key: Some(IDEMPOTENCY.to_string()),
        }
    }

    /// A complete valid request: token, proof (with the current Nonce) and parts.
    pub fn valid_request(&self, token_jti: &str, proof_jti: &str) -> RequestParts {
        let claims = self.claims(token_jti);
        let token = self.token(&claims);
        let nonce = self.nonces.current_nonce().expect("current nonce");
        let proof = self.proof(&token, Some(&nonce), proof_jti);
        self.request_parts(METHOD, URI, &token, &proof)
    }
}

/// Base64url (no padding) encoding used by compact JWS.
pub fn b64(bytes: &[u8]) -> String {
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes)
}

/// Base64url (no padding) decoding used by compact JWS.
pub fn unb64(text: &str) -> Vec<u8> {
    base64::engine::general_purpose::URL_SAFE_NO_PAD
        .decode(text)
        .expect("valid base64url")
}

/// Split a compact JWS into `(signing_input, signature bytes)`.
pub fn signing_input_and_signature(jws: &str) -> (Vec<u8>, Vec<u8>) {
    let parts: Vec<&str> = jws.split('.').collect();
    assert_eq!(parts.len(), 3, "compact JWS has three parts: {jws}");
    let signing_input = format!("{}.{}", parts[0], parts[1]).into_bytes();
    let signature = unb64(parts[2]);
    (signing_input, signature)
}

/// Decode the JSON header of a compact JWS.
pub fn jws_header(jws: &str) -> Value {
    let parts: Vec<&str> = jws.split('.').collect();
    assert_eq!(parts.len(), 3, "compact JWS has three parts: {jws}");
    serde_json::from_slice(&unb64(parts[0])).expect("header is JSON")
}

/// Decode the JSON payload of a compact JWS.
pub fn jws_payload(jws: &str) -> Value {
    let parts: Vec<&str> = jws.split('.').collect();
    assert_eq!(parts.len(), 3, "compact JWS has three parts: {jws}");
    serde_json::from_slice(&unb64(parts[1])).expect("payload is JSON")
}

/// Build a compact JWS with arbitrary header/payload and a raw signature.
pub fn raw_jws(header: &Value, payload: &Value, signature: &[u8]) -> String {
    let header_b64 = b64(&serde_json::to_vec(header).expect("header serialises"));
    let payload_b64 = b64(&serde_json::to_vec(payload).expect("payload serialises"));
    format!("{header_b64}.{payload_b64}.{}", b64(signature))
}
