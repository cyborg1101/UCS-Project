//! `authenticate()` and `RequestContext` (plan §5.12; SAD §15.1, §7.4.3;
//! `ATH-01..ATH-07`).

use std::fmt;
use std::sync::Arc;

use base64::Engine as _;
use chrono::{DateTime, Utc};
use p256::ecdsa::signature::Verifier as _;
use p256::ecdsa::{Signature, VerifyingKey};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use ums_problem::CorrelationId;
use uuid::Uuid;

use crate::clock::AuthnClock;
use crate::error::AuthnError;
use crate::jti::{JtiStore, DPOP_JTI_TTL};
use crate::keys::{b64, jwk_thumbprint, VerificationKeys};
use crate::nonce::NonceIssuer;
use crate::revocation::RevocationList;
use crate::scope::{PermissionScope, PermissionScopeSource};
use crate::signer::{AccessClaims, ClientKind, DeviceKind};

/// Access token lifetime (SAD §15.1: 15 minutes).
pub const ACCESS_TOKEN_LIFETIME_SECS: i64 = 900;

/// Accepted `iat` skew (SAD §15.1: ±300 seconds).
pub const MAX_IAT_SKEW_SECS: i64 = 300;

/// The request parts authentication needs, built by the HTTP middleware
/// (`PF-T17`). No tenant, user, role or ownership value is accepted from the
/// client here (`SAD §7.4.3`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RequestParts {
    /// HTTP method (`GET`, `POST`, ...).
    pub method: String,
    /// Request URI used for the DPoP `htu` check (scheme, host, path).
    pub uri: String,
    /// Raw `Authorization` header (`Bearer <token>`).
    pub authorization: Option<String>,
    /// Raw `DPoP` header (one compact JWS proof).
    pub dpop: Option<String>,
    /// Raw incoming correlation id (validated as a ULID, otherwise replaced).
    pub correlation_id: Option<String>,
    /// Raw `Idempotency-Key` header.
    pub idempotency_key: Option<String>,
}

/// The server-built request context (`SAD §7.4.3`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RequestContext {
    /// Correlation id (valid incoming ULID or a fresh server ULID).
    pub correlation_id: CorrelationId,
    /// Tenant id from the verified access token.
    pub tenant_id: Uuid,
    /// User id from the verified access token (`sub`).
    pub user_id: Uuid,
    /// Roles from the verified access token.
    pub roles: Vec<String>,
    /// Permission scope resolved from the scope source.
    pub permission_scope: PermissionScope,
    /// Device id from the verified access token.
    pub device_id: Option<Uuid>,
    /// Device kind from the verified access token.
    pub device_kind: DeviceKind,
    /// Loan session id from the verified access token.
    pub loan_session_id: Option<Uuid>,
    /// Client kind from the verified access token.
    pub client: ClientKind,
    /// Application version from the verified access token.
    pub app_version: String,
    /// Idempotency key parsed from the request header.
    pub idempotency_key: Option<Uuid>,
    /// Server time of the request (injected clock; never a client value).
    pub request_time_server: DateTime<Utc>,
}

/// Everything `authenticate` needs, wired by the composition root.
#[derive(Clone)]
pub struct AuthnDeps {
    /// Signing-key verifier (current + previous key).
    pub keys: Arc<VerificationKeys>,
    /// Nonce issuer/verifier.
    pub nonces: Arc<NonceIssuer>,
    /// In-memory revocation list.
    pub revocations: Arc<RevocationList>,
    /// `jti` single-use store.
    pub jti: Arc<dyn JtiStore>,
    /// Permission scope source.
    pub scopes: Arc<dyn PermissionScopeSource>,
    /// Injected clock.
    pub clock: Arc<dyn AuthnClock>,
}

impl fmt::Debug for AuthnDeps {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AuthnDeps").finish_non_exhaustive()
    }
}

#[derive(Deserialize)]
struct AccessHeader {
    alg: Option<String>,
    typ: Option<String>,
    kid: Option<String>,
}

#[derive(Deserialize)]
struct DpopHeader {
    typ: Option<String>,
    alg: Option<String>,
    jwk: Option<DpopJwk>,
}

#[derive(Deserialize)]
struct DpopJwk {
    kty: Option<String>,
    crv: Option<String>,
    x: Option<String>,
    y: Option<String>,
}

#[derive(Deserialize)]
struct DpopClaims {
    htm: Option<String>,
    htu: Option<String>,
    iat: Option<i64>,
    jti: Option<String>,
    nonce: Option<String>,
    ath: Option<String>,
}

fn b64_decode(text: &str) -> Option<Vec<u8>> {
    base64::engine::general_purpose::URL_SAFE_NO_PAD
        .decode(text)
        .ok()
}

/// Split a compact JWS into `(header, payload, signature)` base64url parts.
fn split_jws(jws: &str) -> Option<(&str, &str, &str)> {
    let mut parts = jws.split('.');
    let header = parts.next()?;
    let payload = parts.next()?;
    let signature = parts.next()?;
    if parts.next().is_some() || header.is_empty() || payload.is_empty() {
        return None;
    }
    Some((header, payload, signature))
}

fn bearer_token(authorization: &str) -> Option<&str> {
    let (scheme, token) = authorization.split_once(' ')?;
    if !scheme.eq_ignore_ascii_case("bearer") {
        return None;
    }
    let token = token.trim();
    (!token.is_empty()).then_some(token)
}

fn dpop_verifying_key(x: &[u8], y: &[u8]) -> Option<VerifyingKey> {
    if x.len() != 32 || y.len() != 32 {
        return None;
    }
    let mut sec1 = Vec::with_capacity(65);
    sec1.push(0x04);
    sec1.extend_from_slice(x);
    sec1.extend_from_slice(y);
    VerifyingKey::from_sec1_bytes(&sec1).ok()
}

fn verify_access_token(token: &str, deps: &AuthnDeps) -> Result<AccessClaims, AuthnError> {
    let (header_b64, payload_b64, signature_b64) =
        split_jws(token).ok_or(AuthnError::InvalidToken("malformed compact JWS"))?;
    let header_bytes =
        b64_decode(header_b64).ok_or(AuthnError::InvalidToken("header is not base64url"))?;
    let header: AccessHeader = serde_json::from_slice(&header_bytes)
        .map_err(|_| AuthnError::InvalidToken("header is not a JSON object"))?;
    if header.alg.as_deref() != Some("ES256") {
        return Err(AuthnError::InvalidToken(
            "unsupported access token algorithm",
        ));
    }
    if let Some(typ) = header.typ.as_deref() {
        if !typ.eq_ignore_ascii_case("JWT") && !typ.eq_ignore_ascii_case("at+jwt") {
            return Err(AuthnError::InvalidToken("unsupported access token type"));
        }
    }
    let kid = header
        .kid
        .as_deref()
        .filter(|kid| !kid.is_empty())
        .ok_or(AuthnError::InvalidToken("access token header has no kid"))?;
    let signature =
        b64_decode(signature_b64).ok_or(AuthnError::InvalidToken("signature is not base64url"))?;
    let signing_input = format!("{header_b64}.{payload_b64}");
    deps.keys
        .verify_jws(kid, signing_input.as_bytes(), &signature)?;

    let payload_bytes =
        b64_decode(payload_b64).ok_or(AuthnError::InvalidToken("payload is not base64url"))?;
    let claims: AccessClaims = serde_json::from_slice(&payload_bytes)
        .map_err(|_| AuthnError::InvalidToken("access token claims are malformed"))?;
    if claims.jti.is_empty() {
        return Err(AuthnError::InvalidToken("access token has no jti"));
    }
    Ok(claims)
}

fn verify_dpop_proof(
    proof: &str,
    token: &str,
    req: &RequestParts,
    now_ts: i64,
    deps: &AuthnDeps,
) -> Result<(String, String), AuthnError> {
    let (header_b64, payload_b64, signature_b64) =
        split_jws(proof).ok_or(AuthnError::InvalidProof("malformed compact JWS"))?;
    let header_bytes =
        b64_decode(header_b64).ok_or(AuthnError::InvalidProof("header is not base64url"))?;
    let header: DpopHeader = serde_json::from_slice(&header_bytes)
        .map_err(|_| AuthnError::InvalidProof("header is not a JSON object"))?;
    if header.typ.as_deref() != Some("dpop+jwt") {
        return Err(AuthnError::InvalidProof("typ must be dpop+jwt"));
    }
    if header.alg.as_deref() != Some("ES256") {
        return Err(AuthnError::InvalidProof("alg must be ES256"));
    }
    let jwk = header
        .jwk
        .ok_or(AuthnError::InvalidProof("header has no jwk"))?;
    if jwk.kty.as_deref() != Some("EC") || jwk.crv.as_deref() != Some("P-256") {
        return Err(AuthnError::InvalidProof("jwk must be an EC P-256 key"));
    }
    let x = jwk
        .x
        .as_deref()
        .ok_or(AuthnError::InvalidProof("jwk has no x"))?;
    let y = jwk
        .y
        .as_deref()
        .ok_or(AuthnError::InvalidProof("jwk has no y"))?;
    let x_bytes = b64_decode(x).ok_or(AuthnError::InvalidProof("jwk x is not base64url"))?;
    let y_bytes = b64_decode(y).ok_or(AuthnError::InvalidProof("jwk y is not base64url"))?;
    let verifying = dpop_verifying_key(&x_bytes, &y_bytes).ok_or(AuthnError::InvalidProof(
        "jwk is not a valid P-256 public key",
    ))?;
    let signature_bytes =
        b64_decode(signature_b64).ok_or(AuthnError::InvalidProof("signature is not base64url"))?;
    let signature = Signature::from_slice(&signature_bytes)
        .map_err(|_| AuthnError::InvalidProof("malformed signature"))?;
    let signing_input = format!("{header_b64}.{payload_b64}");
    verifying
        .verify(signing_input.as_bytes(), &signature)
        .map_err(|_| AuthnError::InvalidProof("signature verification failed"))?;

    let payload_bytes =
        b64_decode(payload_b64).ok_or(AuthnError::InvalidProof("payload is not base64url"))?;
    let claims: DpopClaims = serde_json::from_slice(&payload_bytes)
        .map_err(|_| AuthnError::InvalidProof("proof claims are malformed"))?;

    // Nonce: only the current window is accepted; anything else (missing,
    // previous window, stale) yields a 401 with a fresh DPoP-Nonce challenge
    // (`DEC-PF-06`).
    let nonce_ok = match claims.nonce.as_deref() {
        Some(nonce) => deps.nonces.is_valid(nonce)?,
        None => false,
    };
    if !nonce_ok {
        return Err(AuthnError::NonceChallenge {
            nonce: deps.nonces.current_nonce()?,
        });
    }

    let htm = claims
        .htm
        .as_deref()
        .ok_or(AuthnError::InvalidProof("proof has no htm"))?;
    if !htm.eq_ignore_ascii_case(&req.method) {
        return Err(AuthnError::InvalidProof(
            "htm does not match the request method",
        ));
    }
    let htu = claims
        .htu
        .as_deref()
        .ok_or(AuthnError::InvalidProof("proof has no htu"))?;
    if htu != req.uri {
        return Err(AuthnError::InvalidProof(
            "htu does not match the request URI",
        ));
    }
    let iat = claims
        .iat
        .ok_or(AuthnError::InvalidProof("proof has no iat"))?;
    if now_ts.abs_diff(iat) > u64::try_from(MAX_IAT_SKEW_SECS).unwrap_or(300) {
        return Err(AuthnError::InvalidProof("iat is outside the accepted skew"));
    }
    let jti = claims
        .jti
        .as_deref()
        .filter(|jti| !jti.is_empty())
        .ok_or(AuthnError::InvalidProof("proof has no jti"))?;
    let expected_ath = b64(&Sha256::digest(token.as_bytes()));
    if claims.ath.as_deref() != Some(expected_ath.as_str()) {
        return Err(AuthnError::InvalidProof(
            "ath does not match the access token",
        ));
    }

    // `cnf.jkt` must equal the RFC 7638 thumbprint of the DPoP key.
    let jkt = jwk_thumbprint(&b64(&x_bytes), &b64(&y_bytes));
    Ok((jkt, jti.to_string()))
}

/// Verify the access token and DPoP proof and build the `RequestContext`
/// (`SAD §15.1`). On a missing or expired Nonce returns
/// [`AuthnError::NonceChallenge`] with a fresh `DPoP-Nonce` value.
pub async fn authenticate(
    req: &RequestParts,
    deps: &AuthnDeps,
) -> Result<RequestContext, AuthnError> {
    let correlation_id = req
        .correlation_id
        .as_deref()
        .and_then(CorrelationId::parse)
        .unwrap_or_else(CorrelationId::generate);
    let idempotency_key = req
        .idempotency_key
        .as_deref()
        .and_then(|raw| Uuid::parse_str(raw.trim()).ok());

    let authorization = req
        .authorization
        .as_deref()
        .ok_or(AuthnError::MissingCredentials)?;
    let token = bearer_token(authorization).ok_or(AuthnError::MissingCredentials)?;
    let proof = req
        .dpop
        .as_deref()
        .map(str::trim)
        .filter(|proof| !proof.is_empty())
        .ok_or(AuthnError::MissingCredentials)?;

    let claims = verify_access_token(token, deps)?;

    let now = deps.clock.now();
    let now_ts = now.timestamp();
    if claims.exp <= now_ts {
        return Err(AuthnError::InvalidToken("access token expired"));
    }
    if claims.iat > now_ts.saturating_add(MAX_IAT_SKEW_SECS) {
        return Err(AuthnError::InvalidToken(
            "access token issued in the future",
        ));
    }
    if deps.revocations.is_revoked(&claims.jti) {
        return Err(AuthnError::Revoked);
    }

    let (proof_jkt, proof_jti) = verify_dpop_proof(proof, token, req, now_ts, deps)?;
    if proof_jkt != claims.cnf.jkt {
        return Err(AuthnError::ThumbprintMismatch);
    }

    let first_use = deps
        .jti
        .first_use(&claims.tid, &proof_jti, DPOP_JTI_TTL)
        .await?;
    if !first_use {
        return Err(AuthnError::JtiReused);
    }

    let permission_scope = deps.scopes.scope(&claims.tid, &claims.sub).await?;

    Ok(RequestContext {
        correlation_id,
        tenant_id: claims.tid,
        user_id: claims.sub,
        roles: claims.roles,
        permission_scope,
        device_id: claims.device_id,
        device_kind: claims.device_kind,
        loan_session_id: claims.loan_session_id,
        client: claims.client,
        app_version: claims.app_version,
        idempotency_key,
        request_time_server: now,
    })
}
