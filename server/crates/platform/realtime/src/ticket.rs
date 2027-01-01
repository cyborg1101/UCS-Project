//! WebSocket tickets: ES256 JWS with `exp` 30 s, single use (`RT-01`, `RT-02`,
//! `RT-04`; plan §5.13; SAD v3.2 §15.3, ADR-33).
//!
//! `TicketSigner` is in-memory and never calls OpenBao after startup
//! (`ATH-12.8`); the verification key is loaded at startup. Single use is
//! enforced with `SET NX EX` through `ums-cache` (`RT-02`, `RT-07`).

use std::fmt;
use std::sync::Arc;
use std::time::Duration;

use base64::Engine as _;
use chrono::{DateTime, Utc};
use p256::ecdsa::signature::{Signer as _, Verifier as _};
use p256::ecdsa::{Signature, SigningKey, VerifyingKey};
use serde::{Deserialize, Serialize};
use ums_cache::{Cache, CacheKey, Ttl};
use ums_config::Secret;
use uuid::Uuid;
use zeroize::ZeroizeOnDrop;

use crate::error::RealtimeError;

/// Ticket lifetime (`exp` 30 s; SAD §15.3).
pub const TICKET_TTL_SECS: i64 = 30;
/// Maximum connection lifetime before close code `4001` (15 minutes; SAD §15.3).
pub const MAX_CONNECTION_SECS: u64 = 900;
/// Server ping interval (25 s; SAD §15.3, Nginx `proxy_read_timeout 75s`).
pub const PING_INTERVAL_SECS: u64 = 25;
/// Close code: connection lifetime ended, reconnect with a new ticket.
pub const CLOSE_CODE_LIFETIME: u16 = 4001;
/// Close code: unauthorized channel requested.
pub const CLOSE_CODE_UNAUTHORIZED: u16 = 4003;
/// Accepted future `iat` skew in seconds (clock jitter only).
const MAX_IAT_FUTURE_SKEW_SECS: i64 = 5;
/// Maximum channels per ticket or subscribe frame (`contracts/realtime/ws-messages.schema.json` `maxItems: 32`).
pub const MAX_CHANNELS: usize = 32;

fn b64(bytes: &[u8]) -> String {
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes)
}

fn b64_decode(text: &str) -> Option<Vec<u8>> {
    base64::engine::general_purpose::URL_SAFE_NO_PAD
        .decode(text)
        .ok()
}

/// The `(x, y)` base64url coordinates of a P-256 public key.
fn point_coordinates(key: &VerifyingKey) -> (String, String) {
    let point = key.to_encoded_point(false);
    let bytes = point.as_bytes();
    let x = bytes.get(1..33).unwrap_or_default();
    let y = bytes.get(33..65).unwrap_or_default();
    (b64(x), b64(y))
}

/// ES256 ticket signing/verification key set.
///
/// The private scalar lives in `Secret<Vec<u8>>` and wipes on drop (`CFG-06`).
pub struct TicketKey {
    kid: String,
    secret: Secret<Vec<u8>>,
    verifying: VerifyingKey,
}

impl fmt::Debug for TicketKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TicketKey")
            .field("kid", &self.kid)
            .finish_non_exhaustive()
    }
}

// `CFG-06`: the only secret material is the `Secret<Vec<u8>>` scalar, which
// zeroizes on drop.
impl ZeroizeOnDrop for TicketKey {}

impl TicketKey {
    /// Build a key from a 32-byte P-256 scalar.
    pub fn from_secret(
        kid: impl Into<String>,
        secret: Secret<Vec<u8>>,
    ) -> Result<Self, RealtimeError> {
        let kid = kid.into();
        if kid.is_empty() {
            return Err(RealtimeError::InvalidKey(
                "key id must not be empty".to_string(),
            ));
        }
        let signing = SigningKey::from_slice(secret.expose()).map_err(|_| {
            RealtimeError::InvalidKey("ticket scalar is not a valid P-256 private key".to_string())
        })?;
        Ok(Self {
            kid,
            secret,
            verifying: *signing.verifying_key(),
        })
    }

    /// The key id written into the JWS header.
    #[must_use]
    pub fn kid(&self) -> &str {
        &self.kid
    }

    /// The public verifying key.
    #[must_use]
    pub fn verifying_key(&self) -> VerifyingKey {
        self.verifying
    }

    /// The public JWK (`kty`, `crv`, `x`, `y`, `kid`, `alg`, `use`).
    #[must_use]
    pub fn public_jwk(&self) -> serde_json::Value {
        let (x, y) = point_coordinates(&self.verifying);
        serde_json::json!({
            "kty": "EC",
            "crv": "P-256",
            "x": x,
            "y": y,
            "kid": self.kid,
            "alg": "ES256",
            "use": "sig",
        })
    }

    /// The private scalar bytes; used only by [`TicketSigner`].
    pub(crate) fn scalar(&self) -> &[u8] {
        self.secret.expose()
    }
}

/// Ticket claims (JWS ES256 payload).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TicketClaims {
    /// Ticket id; single use through `SET NX jti`.
    pub jti: String,
    /// Tenant id.
    pub tid: Uuid,
    /// User (or proctor access) id.
    pub sub: Uuid,
    /// Access-token `jti` of the session; revocation closes the connection
    /// (`RT-05`).
    pub session: String,
    /// Exam scope, when the ticket is for one exam (`RT-02`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exam: Option<Uuid>,
    /// Channels the issuer authorizes this connection to subscribe to.
    pub channels: Vec<String>,
    /// Issued at (Unix seconds).
    pub iat: i64,
    /// Expiry (Unix seconds); `exp` 30 s.
    pub exp: i64,
}

/// Input to [`TicketSigner::issue`]; `iat`/`exp` are set from the injected
/// clock and the 30 s lifetime.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TicketRequest {
    /// Ticket id (single use).
    pub jti: String,
    /// Tenant id.
    pub tid: Uuid,
    /// User (or proctor access) id.
    pub sub: Uuid,
    /// Access-token `jti` of the session.
    pub session: String,
    /// Exam scope.
    pub exam: Option<Uuid>,
    /// Authorized channels.
    pub channels: Vec<String>,
}

fn validate_jti(jti: &str) -> Result<(), RealtimeError> {
    if jti.is_empty() || jti.len() > 128 {
        return Err(RealtimeError::InvalidTicket(
            "jti must be 1..=128 characters",
        ));
    }
    let ok = jti
        .bytes()
        .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'));
    if !ok {
        return Err(RealtimeError::InvalidTicket("jti has invalid characters"));
    }
    Ok(())
}

fn validate_channels(channels: &[String]) -> Result<(), RealtimeError> {
    if channels.is_empty() || channels.len() > MAX_CHANNELS {
        return Err(RealtimeError::InvalidTicket(
            "ticket must carry 1..=32 channels",
        ));
    }
    if channels
        .iter()
        .any(|channel| channel.is_empty() || channel.len() > 256)
    {
        return Err(RealtimeError::InvalidTicket("ticket channel is invalid"));
    }
    Ok(())
}

/// In-memory ES256 ticket signer (plan §5.13; SAD §15.3, ADR-33).
pub struct TicketSigner {
    key: TicketKey,
}

impl fmt::Debug for TicketSigner {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TicketSigner")
            .field("kid", &self.key.kid)
            .finish_non_exhaustive()
    }
}

impl TicketSigner {
    /// Build a signer over an in-memory key; no I/O after construction.
    #[must_use]
    pub fn new(key: TicketKey) -> Self {
        Self { key }
    }

    /// The key id written into the JWS header.
    #[must_use]
    pub fn kid(&self) -> &str {
        &self.key.kid
    }

    /// Sign explicit `claims` as an ES256 compact JWS.
    pub fn sign(&self, claims: &TicketClaims) -> Result<String, RealtimeError> {
        let signing_key = SigningKey::from_slice(self.key.scalar())
            .map_err(|_| RealtimeError::InvalidKey("invalid ticket scalar".to_string()))?;
        let header = serde_json::json!({
            "alg": "ES256",
            "typ": "JWT",
            "kid": self.key.kid,
        });
        let header_bytes = serde_json::to_vec(&header)
            .map_err(|_| RealtimeError::InvalidTicket("cannot encode ticket header"))?;
        let payload_bytes = serde_json::to_vec(claims)
            .map_err(|_| RealtimeError::InvalidTicket("cannot encode ticket claims"))?;
        let signing_input = format!("{}.{}", b64(&header_bytes), b64(&payload_bytes));
        let signature: Signature = signing_key.sign(signing_input.as_bytes());
        let signature = signature.normalize_s().unwrap_or(signature);
        Ok(format!(
            "{signing_input}.{}",
            b64(signature.to_bytes().as_slice())
        ))
    }

    /// Issue a ticket for `request` at `now` with the 30 s lifetime.
    pub fn issue(
        &self,
        request: &TicketRequest,
        now: DateTime<Utc>,
    ) -> Result<(String, TicketClaims), RealtimeError> {
        validate_jti(&request.jti)?;
        if request.session.is_empty() {
            return Err(RealtimeError::InvalidTicket("ticket has no session"));
        }
        validate_channels(&request.channels)?;
        let iat = now.timestamp();
        let claims = TicketClaims {
            jti: request.jti.clone(),
            tid: request.tid,
            sub: request.sub,
            session: request.session.clone(),
            exam: request.exam,
            channels: request.channels.clone(),
            iat,
            exp: iat.saturating_add(TICKET_TTL_SECS),
        };
        let ticket = self.sign(&claims)?;
        Ok((ticket, claims))
    }
}

/// ES256 ticket verifier with the verification key loaded at startup.
#[derive(Clone)]
pub struct TicketVerifier {
    kid: String,
    verifying: VerifyingKey,
}

impl fmt::Debug for TicketVerifier {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TicketVerifier")
            .field("kid", &self.kid)
            .finish_non_exhaustive()
    }
}

#[derive(Deserialize)]
struct TicketHeader {
    alg: Option<String>,
    typ: Option<String>,
    kid: Option<String>,
}

/// Only `alg`, `typ` and `kid` are allowed in the ticket header; any other
/// member (`jku`, `x5u`, `jwk`, `x5c`, `crit`, ...) is rejected, including
/// explicit JSON `null` values.
fn parse_ticket_header(bytes: &[u8]) -> Result<TicketHeader, RealtimeError> {
    let value: serde_json::Value = serde_json::from_slice(bytes)
        .map_err(|_| RealtimeError::InvalidTicket("header is not a JSON object"))?;
    let object = value
        .as_object()
        .ok_or(RealtimeError::InvalidTicket("header is not a JSON object"))?;
    for key in object.keys() {
        if !matches!(key.as_str(), "alg" | "typ" | "kid") {
            return Err(RealtimeError::InvalidTicket(
                "unsupported ticket header member",
            ));
        }
    }
    serde_json::from_value(value).map_err(|_| RealtimeError::InvalidTicket("header is malformed"))
}

fn split_jws(jws: &str) -> Option<(&str, &str, &str)> {
    let mut parts = jws.split('.');
    let header = parts.next()?;
    let payload = parts.next()?;
    let signature = parts.next()?;
    if parts.next().is_some() || header.is_empty() || payload.is_empty() || signature.is_empty() {
        return None;
    }
    Some((header, payload, signature))
}

impl TicketVerifier {
    /// Build a verifier from the startup ticket key.
    #[must_use]
    pub fn new(key: &TicketKey) -> Self {
        Self {
            kid: key.kid.clone(),
            verifying: key.verifying,
        }
    }

    /// The key id accepted in the JWS header.
    #[must_use]
    pub fn kid(&self) -> &str {
        &self.kid
    }

    /// Verify `ticket` at `now` and return its claims.
    pub fn verify(&self, ticket: &str, now: DateTime<Utc>) -> Result<TicketClaims, RealtimeError> {
        let (header_b64, payload_b64, signature_b64) =
            split_jws(ticket).ok_or(RealtimeError::InvalidTicket("malformed compact JWS"))?;
        let header_bytes = b64_decode(header_b64)
            .ok_or(RealtimeError::InvalidTicket("header is not base64url"))?;
        let header = parse_ticket_header(&header_bytes)?;
        if header.alg.as_deref() != Some("ES256") {
            return Err(RealtimeError::InvalidTicket("unsupported ticket algorithm"));
        }
        if let Some(typ) = header.typ.as_deref() {
            if !typ.eq_ignore_ascii_case("JWT") {
                return Err(RealtimeError::InvalidTicket("unsupported ticket typ"));
            }
        }
        let kid = header
            .kid
            .as_deref()
            .ok_or(RealtimeError::InvalidTicket("ticket header has no kid"))?;
        if kid != self.kid {
            return Err(RealtimeError::InvalidTicket("unknown ticket key id"));
        }
        let signature_bytes = b64_decode(signature_b64)
            .ok_or(RealtimeError::InvalidTicket("signature is not base64url"))?;
        let signature = Signature::from_slice(&signature_bytes)
            .map_err(|_| RealtimeError::InvalidTicket("malformed signature"))?;
        let signing_input = format!("{header_b64}.{payload_b64}");
        self.verifying
            .verify(signing_input.as_bytes(), &signature)
            .map_err(|_| RealtimeError::InvalidTicket("signature verification failed"))?;

        let payload_bytes = b64_decode(payload_b64)
            .ok_or(RealtimeError::InvalidTicket("payload is not base64url"))?;
        let claims: TicketClaims = serde_json::from_slice(&payload_bytes)
            .map_err(|_| RealtimeError::InvalidTicket("ticket claims are malformed"))?;
        validate_jti(&claims.jti)?;
        if claims.session.is_empty() {
            return Err(RealtimeError::InvalidTicket("ticket has no session"));
        }
        validate_channels(&claims.channels)?;
        let now_ts = now.timestamp();
        if claims.exp <= now_ts {
            return Err(RealtimeError::ExpiredTicket);
        }
        if claims.iat > now_ts.saturating_add(MAX_IAT_FUTURE_SKEW_SECS) {
            return Err(RealtimeError::InvalidTicket("ticket issued in the future"));
        }
        let lifetime = claims.exp.saturating_sub(claims.iat);
        if lifetime <= 0 {
            return Err(RealtimeError::InvalidTicket(
                "ticket lifetime is not positive",
            ));
        }
        if lifetime > TICKET_TTL_SECS {
            return Err(RealtimeError::InvalidTicket("ticket lifetime exceeds 30 s"));
        }
        Ok(claims)
    }
}

/// Authorize `channels` against the ticket claims (`RT-01`, `RT-03`).
///
/// A channel must be listed in the ticket's authorized channels and match the
/// ticket's exam/tenant scope when the channel names one.
pub fn authorize_channels(claims: &TicketClaims, channels: &[String]) -> Result<(), RealtimeError> {
    if channels.is_empty() || channels.len() > MAX_CHANNELS {
        return Err(RealtimeError::UnauthorizedChannel(
            "channel list must be 1..=32 entries".to_string(),
        ));
    }
    for channel in channels {
        if channel.is_empty() || !claims.channels.iter().any(|allowed| allowed == channel) {
            return Err(RealtimeError::UnauthorizedChannel(channel.clone()));
        }
        if let Some(rest) = channel.strip_prefix("exam:") {
            let expected = claims.exam.map(|exam| exam.to_string());
            if expected.as_deref() != Some(rest) {
                return Err(RealtimeError::UnauthorizedChannel(channel.clone()));
            }
        }
        if let Some(rest) = channel.strip_prefix("tenant:") {
            let tenant = rest.split(':').next().unwrap_or_default();
            if tenant != claims.tid.to_string() {
                return Err(RealtimeError::UnauthorizedChannel(channel.clone()));
            }
        }
    }
    Ok(())
}

/// Single-use ticket store port (`SET NX`; SAD §15.3).
#[async_trait::async_trait]
pub trait TicketUseStore: Send + Sync {
    /// Consume `jti` for `tid`; `Ok(false)` when it was already used.
    async fn consume(&self, tid: &Uuid, jti: &str, ttl: Duration) -> Result<bool, RealtimeError>;
}

/// Valkey-backed `SET NX EX` ticket store (through `ums-cache`).
pub struct ValkeyTicketUseStore {
    cache: Arc<dyn Cache>,
    env: String,
}

impl fmt::Debug for ValkeyTicketUseStore {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ValkeyTicketUseStore")
            .field("env", &self.env)
            .finish_non_exhaustive()
    }
}

impl ValkeyTicketUseStore {
    /// Build a store over the cache port for cache-key environment `env`.
    #[must_use]
    pub fn new(cache: Arc<dyn Cache>, env: impl Into<String>) -> Self {
        Self {
            cache,
            env: env.into(),
        }
    }

    /// The cache key for one ticket (`{env}:realtime:{tenant}:ws_ticket:{jti}:v1`).
    pub fn ticket_key(&self, tid: &Uuid, jti: &str) -> Result<CacheKey, RealtimeError> {
        CacheKey::new(&self.env, "realtime", &tid.to_string(), "ws_ticket", jti, 1)
            .map_err(RealtimeError::from)
    }
}

#[async_trait::async_trait]
impl TicketUseStore for ValkeyTicketUseStore {
    async fn consume(&self, tid: &Uuid, jti: &str, ttl: Duration) -> Result<bool, RealtimeError> {
        let key = self.ticket_key(tid, jti)?;
        let ttl = Ttl::new(ttl).map_err(RealtimeError::from)?;
        self.cache
            .set_nx_ex(&key, b"used", ttl)
            .await
            .map_err(RealtimeError::from)
    }
}

/// Build a `Ttl` for the remaining ticket lifetime, at least one second.
#[must_use]
pub fn remaining_ticket_ttl(claims: &TicketClaims, now: DateTime<Utc>) -> Duration {
    let remaining = claims.exp.saturating_sub(now.timestamp());
    Duration::from_secs(u64::try_from(remaining.max(1)).unwrap_or(1))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)]

    use super::*;

    fn key(kid: &str) -> TicketKey {
        let mut scalar = [0x11u8; 32];
        scalar[0] = 0x2a;
        scalar[31] = 0x37;
        TicketKey::from_secret(kid, Secret::new(scalar.to_vec())).expect("valid key")
    }

    fn now() -> DateTime<Utc> {
        DateTime::parse_from_rfc3339("2027-01-01T12:00:00Z")
            .expect("valid instant")
            .with_timezone(&Utc)
    }

    fn claims() -> TicketClaims {
        TicketClaims {
            jti: "jti-unit-1".to_string(),
            tid: Uuid::parse_str("11111111-1111-4111-8111-111111111111").expect("tenant"),
            sub: Uuid::parse_str("00000000-0000-7000-8000-0000000000c1").expect("user"),
            session: "session-1".to_string(),
            exam: Some(Uuid::parse_str("019a6f0a-1b22-7c55-8d10-6a0e4b77c9aa").expect("exam")),
            channels: vec!["exam:019a6f0a-1b22-7c55-8d10-6a0e4b77c9aa".to_string()],
            iat: now().timestamp(),
            exp: now().timestamp() + TICKET_TTL_SECS,
        }
    }

    // trace: PF-T18, RT-01, RT-02, SAD-15.3, ADR-33
    #[test]
    fn ticket_round_trips_and_enforces_expiry_and_single_lifetime() {
        let signer = TicketSigner::new(key("k1"));
        let verifier = TicketVerifier::new(&key("k1"));
        let claims = claims();
        let ticket = signer.sign(&claims).expect("sign");
        assert_eq!(verifier.verify(&ticket, now()).expect("verify"), claims);
        assert_eq!(
            verifier.verify(&ticket, now() + chrono::Duration::seconds(31)),
            Err(RealtimeError::ExpiredTicket)
        );

        let mut too_long = claims.clone();
        too_long.exp = too_long.iat + TICKET_TTL_SECS + 1;
        let long_ticket = signer.sign(&too_long).expect("sign");
        assert!(matches!(
            verifier.verify(&long_ticket, now()),
            Err(RealtimeError::InvalidTicket(_))
        ));
    }

    // trace: PF-T18, RT-02, ATH-02, SAD-15.3, DEC-PF-01
    #[test]
    fn ticket_rejects_alg_none_hs256_jku_x5u_wrong_kid_and_bad_signature() {
        let signer = TicketSigner::new(key("k1"));
        let verifier = TicketVerifier::new(&key("k1"));
        let claims = claims();
        let ticket = signer.sign(&claims).expect("sign");
        let (header_b64, payload_b64, sig_b64) = split_jws(&ticket).expect("jws");
        let payload = b64_decode(payload_b64).expect("payload");

        for (alg, extra) in [
            ("none", serde_json::json!({})),
            ("HS256", serde_json::json!({})),
            (
                "ES256",
                serde_json::json!({"jku": "https://evil.example/jwks"}),
            ),
            (
                "ES256",
                serde_json::json!({"x5u": "https://evil.example/cert"}),
            ),
            ("ES256", serde_json::json!({"jku": null})),
            ("ES256", serde_json::json!({"jwk": {"kty": "EC"}})),
            ("ES256", serde_json::json!({"crit": ["exp"]})),
        ] {
            let mut header = serde_json::json!({"alg": alg, "typ": "JWT", "kid": "k1"});
            if let (Some(map), Some(extra_map)) = (header.as_object_mut(), extra.as_object()) {
                for (name, value) in extra_map {
                    map.insert(name.clone(), value.clone());
                }
            }
            let forged = format!(
                "{}.{}.{}",
                b64(&serde_json::to_vec(&header).expect("header")),
                b64(&payload),
                sig_b64
            );
            assert!(
                matches!(
                    verifier.verify(&forged, now()),
                    Err(RealtimeError::InvalidTicket(_))
                ),
                "alg={alg} extra={extra} must be rejected"
            );
        }

        // Wrong kid.
        let mut wrong_kid = serde_json::json!({"alg": "ES256", "typ": "JWT", "kid": "k2"});
        if let Some(map) = wrong_kid.as_object_mut() {
            map.insert("typ".to_string(), serde_json::json!("JWT"));
        }
        let forged = format!(
            "{}.{}.{}",
            b64(&serde_json::to_vec(&wrong_kid).expect("header")),
            b64(&payload),
            sig_b64
        );
        assert!(matches!(
            verifier.verify(&forged, now()),
            Err(RealtimeError::InvalidTicket(_))
        ));

        // Tampered payload: the signature no longer verifies.
        let tampered_payload = String::from_utf8(payload)
            .expect("utf8")
            .replace("jti-unit-1", "jti-unit-2");
        let tampered = format!(
            "{}.{}.{}",
            header_b64,
            b64(tampered_payload.as_bytes()),
            sig_b64
        );
        assert!(matches!(
            verifier.verify(&tampered, now()),
            Err(RealtimeError::InvalidTicket(_))
        ));
    }

    // trace: PF-T18, RT-01, RT-03, SAD-15.3
    #[test]
    fn authorize_channels_enforces_ticket_channels_and_exam_tenant_scope() {
        let claims = claims();
        let allowed = claims.channels.clone();
        assert!(authorize_channels(&claims, &allowed).is_ok());
        assert!(matches!(
            authorize_channels(
                &claims,
                &["exam:019a6f0a-1b22-7c55-8d10-6a0e4b77c9ab".to_string()]
            ),
            Err(RealtimeError::UnauthorizedChannel(_))
        ));
        let mut wrong_tenant = claims.clone();
        wrong_tenant.channels = vec![
            "tenant:22222222-2222-4222-8222-222222222222:exam:019a6f0a-1b22-7c55-8d10-6a0e4b77c9aa"
                .to_string(),
        ];
        assert!(matches!(
            authorize_channels(&wrong_tenant, &wrong_tenant.channels),
            Err(RealtimeError::UnauthorizedChannel(_))
        ));
        let too_many: Vec<String> = (0..=MAX_CHANNELS)
            .map(|index| format!("exam:{index}"))
            .collect();
        assert!(matches!(
            authorize_channels(&claims, &too_many),
            Err(RealtimeError::UnauthorizedChannel(_))
        ));
    }

    // trace: PF-T18, RT-04, SAD-15.3
    #[test]
    fn remaining_ttl_is_at_least_one_second() {
        let claims = claims();
        assert_eq!(
            remaining_ticket_ttl(&claims, now()),
            Duration::from_secs(30)
        );
        assert_eq!(
            remaining_ticket_ttl(&claims, now() + chrono::Duration::seconds(40)),
            Duration::from_secs(1)
        );
    }
}
