//! S-07 outage-continuity harnesses (`ATH-12.2`, `ATH-12.3`, `ATH-12.4`; plan
//! §5.16, §7.2; SAD v3.2 §15.9, §15.12).
//!
//! Test-only drivers for the long `S-07` Compose run (`PF-T20`). None of them
//! holds an OpenBao client or a `SigningKeySource`: after startup the issuance,
//! refresh and write paths have no OpenBao dependency, so the counting
//! decorator sees zero calls on these paths.

use std::fmt;
use std::sync::Arc;

use base64::Engine as _;
use chrono::{DateTime, Utc};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use ums_authn::{
    AccessClaims, AuthnError, ClientKind, Confirmation, DeviceKind, RevocationList, SignError,
    TokenSigner, VerificationKeys, ACCESS_TOKEN_LIFETIME_SECS,
};
use ums_db::{tenant_tx, DbError, ModulePool, TenantTx, TxContext, TxProfile};
use ums_idempotency::{Claim, IdemKey, StoredResponse};
use ums_messaging::{outbox_write, Envelope, SchemaName};
use ums_problem::CorrelationId;
use uuid::Uuid;

fn b64_decode(text: &str) -> Option<Vec<u8>> {
    base64::engine::general_purpose::URL_SAFE_NO_PAD
        .decode(text)
        .ok()
}

/// One access token produced by [`IssuanceHarness`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IssuedToken {
    /// The compact ES256 JWS.
    pub token: String,
    /// The claims that were signed.
    pub claims: AccessClaims,
    /// The signing key id written into the JWS header.
    pub kid: String,
}

/// Token signing continuity harness (`ATH-12.2`): signs new access tokens with
/// the in-memory [`TokenSigner`] and verifies them through the same
/// [`VerificationKeys`] an `api` instance uses. Holds no OpenBao client.
#[derive(Debug)]
pub struct IssuanceHarness {
    signer: TokenSigner,
    verifier: VerificationKeys,
}

impl IssuanceHarness {
    /// Build the harness over the in-memory signer and verifier.
    #[must_use]
    pub fn new(signer: TokenSigner, verifier: VerificationKeys) -> Self {
        Self { signer, verifier }
    }

    /// The signing key id.
    #[must_use]
    pub fn kid(&self) -> &str {
        self.signer.kid()
    }

    /// Sign one access token at `now` and verify the produced token with
    /// [`VerificationKeys`] before returning it.
    pub fn issue(
        &self,
        tenant_id: Uuid,
        user_id: Uuid,
        roles: Vec<String>,
        dpop_jkt: impl Into<String>,
        now: DateTime<Utc>,
        jti: impl Into<String>,
    ) -> Result<IssuedToken, SignError> {
        let iat = now.timestamp();
        let claims = AccessClaims {
            sub: user_id,
            tid: tenant_id,
            roles,
            cnf: Confirmation {
                jkt: dpop_jkt.into(),
            },
            iat,
            exp: iat.saturating_add(ACCESS_TOKEN_LIFETIME_SECS),
            jti: jti.into(),
            device_id: None,
            device_kind: DeviceKind::Personal,
            loan_session_id: None,
            client: ClientKind::Web,
            app_version: "s07-harness".to_string(),
        };
        let token = self.signer.sign_access(&claims)?;
        let verified = self.verify(&token).map_err(|_| {
            SignError::InvalidClaims(
                "signed token did not verify with VerificationKeys".to_string(),
            )
        })?;
        if verified != claims {
            return Err(SignError::InvalidClaims(
                "verified claims differ from signed claims".to_string(),
            ));
        }
        Ok(IssuedToken {
            token,
            claims,
            kid: self.signer.kid().to_string(),
        })
    }

    /// Verify a compact ES256 access token with [`VerificationKeys`] and
    /// decode its claims.
    pub fn verify(&self, token: &str) -> Result<AccessClaims, AuthnError> {
        let mut parts = token.split('.');
        let header_b64 = parts
            .next()
            .ok_or(AuthnError::InvalidToken("malformed compact JWS"))?;
        let payload_b64 = parts
            .next()
            .ok_or(AuthnError::InvalidToken("malformed compact JWS"))?;
        let signature_b64 = parts
            .next()
            .ok_or(AuthnError::InvalidToken("malformed compact JWS"))?;
        if parts.next().is_some() {
            return Err(AuthnError::InvalidToken("malformed compact JWS"));
        }
        let header_bytes =
            b64_decode(header_b64).ok_or(AuthnError::InvalidToken("header is not base64url"))?;
        #[derive(Deserialize)]
        struct Header {
            alg: Option<String>,
            kid: Option<String>,
        }
        let header: Header = serde_json::from_slice(&header_bytes)
            .map_err(|_| AuthnError::InvalidToken("header is not a JSON object"))?;
        if header.alg.as_deref() != Some("ES256") {
            return Err(AuthnError::InvalidToken(
                "unsupported access token algorithm",
            ));
        }
        let kid = header
            .kid
            .as_deref()
            .filter(|kid| !kid.is_empty())
            .ok_or(AuthnError::InvalidToken("access token header has no kid"))?;
        let signature = b64_decode(signature_b64)
            .ok_or(AuthnError::InvalidToken("signature is not base64url"))?;
        let signing_input = format!("{header_b64}.{payload_b64}");
        self.verifier
            .verify_jws(kid, signing_input.as_bytes(), &signature)?;
        let payload_bytes =
            b64_decode(payload_b64).ok_or(AuthnError::InvalidToken("payload is not base64url"))?;
        serde_json::from_slice(&payload_bytes)
            .map_err(|_| AuthnError::InvalidToken("access token claims are malformed"))
    }
}

/// Result of one refresh cycle (`ATH-12.3`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefreshOutcome {
    /// The newly signed access token.
    pub access_token: String,
    /// The claims of the new access token.
    pub claims: AccessClaims,
    /// The rotated fixture refresh id.
    pub refresh_jti: String,
    /// The new fixture generation.
    pub generation: i32,
}

/// Refresh harness failure.
#[derive(Debug)]
pub enum RefreshError {
    /// No fixture refresh session exists for the tenant and session id.
    MissingSession,
    /// The session is revoked either in the fixture store or in the
    /// in-memory revocation list.
    Revoked,
    /// Signing the new access token failed.
    Sign(SignError),
    /// The database transaction failed.
    Db(DbError),
    /// The fixture store did not have the expected shape.
    Store(String),
}

impl fmt::Display for RefreshError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingSession => f.write_str("fixture refresh session not found"),
            Self::Revoked => f.write_str("refresh session revoked"),
            Self::Sign(error) => write!(f, "sign access token: {error}"),
            Self::Db(error) => write!(f, "database error: {error}"),
            Self::Store(reason) => write!(f, "fixture refresh store: {reason}"),
        }
    }
}

impl std::error::Error for RefreshError {}

/// Refresh continuity harness (`ATH-12.3`): reads state from the fixture
/// refresh store in PostgreSQL, checks the revocation list, rotates the
/// fixture row and signs a new access token in one `tenant_tx`. Holds no
/// OpenBao client.
#[derive(Debug)]
pub struct RefreshHarness {
    pool: Arc<ModulePool>,
    issuance: IssuanceHarness,
    revocations: Arc<RevocationList>,
}

impl RefreshHarness {
    /// Build the harness over the Identity module pool, the issuance harness
    /// and the in-memory revocation list.
    #[must_use]
    pub fn new(
        pool: Arc<ModulePool>,
        issuance: IssuanceHarness,
        revocations: Arc<RevocationList>,
    ) -> Self {
        Self {
            pool,
            issuance,
            revocations,
        }
    }

    /// The underlying issuance harness.
    #[must_use]
    pub fn issuance(&self) -> &IssuanceHarness {
        &self.issuance
    }

    /// Run one refresh cycle for `session_id` at `now`.
    pub async fn refresh_once(
        &self,
        tenant_id: Uuid,
        session_id: &str,
        now: DateTime<Utc>,
        access_jti: &str,
    ) -> Result<RefreshOutcome, RefreshError> {
        let new_refresh_jti = format!("{access_jti}-refresh");
        let ctx = TxContext {
            tenant_id,
            user_id: None,
            correlation_id: CorrelationId::generate(),
            profile: TxProfile::Background,
        };
        let session_id = session_id.to_string();
        let updated_at = now.to_rfc3339();
        let tenant_text = tenant_id.to_string();
        let result = tenant_tx(
            &self.pool,
            &ctx,
            async |tx: &mut TenantTx| -> Result<Result<RefreshOutcome, RefreshError>, DbError> {
                let existing = tx
                    .query_scalar_i64_with(
                        "SELECT count(*)::bigint FROM identity.fixture_refresh_session \
                          WHERE session_id = $1",
                        &[&session_id],
                    )
                    .await?;
                if existing == 0 {
                    return Ok(Err(RefreshError::MissingSession));
                }
                let row = tx
                    .query_scalar_text_with(
                        "SELECT coalesce(( \
                            SELECT user_id::text || chr(31) || refresh_jti || chr(31) || \
                                   generation::text || chr(31) || revoked::text \
                              FROM identity.fixture_refresh_session \
                             WHERE session_id = $1 \
                             FOR UPDATE), '')",
                        &[&session_id],
                    )
                    .await?
                    .unwrap_or_default();
                if row.is_empty() {
                    return Ok(Err(RefreshError::MissingSession));
                }
                let mut parts = row.splitn(4, '\u{1f}');
                let user_id_text = parts.next().unwrap_or_default();
                let old_refresh_jti = parts.next().unwrap_or_default();
                let generation_text = parts.next().unwrap_or_default();
                let revoked_text = parts.next().unwrap_or_default();
                if revoked_text == "true" {
                    return Ok(Err(RefreshError::Revoked));
                }
                if self.revocations.is_revoked(old_refresh_jti) {
                    return Ok(Err(RefreshError::Revoked));
                }
                let user_id = Uuid::parse_str(user_id_text).map_err(|_| DbError::QueryFailed)?;
                let generation: i32 = generation_text.parse().map_err(|_| DbError::QueryFailed)?;
                let issued = match self.issuance.issue(
                    tenant_id,
                    user_id,
                    vec!["student".to_string()],
                    "s07-refresh-jkt",
                    now,
                    access_jti.to_string(),
                ) {
                    Ok(issued) => issued,
                    Err(error) => return Ok(Err(RefreshError::Sign(error))),
                };
                let rows = tx
                    .execute_with(
                        "UPDATE identity.fixture_refresh_session \
                            SET refresh_jti = $1, generation = generation + 1, \
                                updated_at = $2::text::timestamptz \
                          WHERE tenant_id = $3::text::uuid AND session_id = $4",
                        &[&new_refresh_jti, &updated_at, &tenant_text, &session_id],
                    )
                    .await?;
                if rows != 1 {
                    return Ok(Err(RefreshError::Store(
                        "fixture refresh session was not updated".to_string(),
                    )));
                }
                Ok(Ok(RefreshOutcome {
                    access_token: issued.token,
                    claims: issued.claims,
                    refresh_jti: new_refresh_jti.clone(),
                    generation: generation + 1,
                }))
            },
        )
        .await;
        match result {
            Ok(inner) => inner,
            Err(error) => Err(RefreshError::Db(error)),
        }
    }
}

/// Result of one test write route call (`ATH-12.4`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WriteOutcome {
    /// HTTP status stored for the idempotency key.
    pub status: u16,
    /// Response body bytes (identical on replay).
    pub body: Vec<u8>,
    /// Whether this response was served from the stored idempotency row.
    pub replayed: bool,
}

impl WriteOutcome {
    /// The `event_id` carried by the response body, when present.
    #[must_use]
    pub fn event_id(&self) -> Option<Uuid> {
        #[derive(Deserialize)]
        struct Body {
            event_id: Option<Uuid>,
        }
        serde_json::from_slice::<Body>(&self.body)
            .ok()
            .and_then(|body| body.event_id)
    }
}

/// Test write route failure.
#[derive(Debug)]
pub enum WriteRouteError {
    /// The idempotency key was rejected (`ums-idempotency` rules).
    InvalidKey(String),
    /// The same key was presented with a different payload.
    Conflict,
    /// The database transaction failed.
    Db(DbError),
    /// The payload could not be serialised.
    Store(String),
}

impl fmt::Display for WriteRouteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidKey(reason) => write!(f, "invalid idempotency key: {reason}"),
            Self::Conflict => f.write_str("idempotency key conflict"),
            Self::Db(error) => write!(f, "database error: {error}"),
            Self::Store(reason) => write!(f, "write route: {reason}"),
        }
    }
}

impl std::error::Error for WriteRouteError {}

/// Deterministic UUIDv7-shaped event id for `(tenant, key, payload hash)`.
fn derive_event_id(tenant_id: Uuid, idempotency_key: &str, request_hash: &[u8; 32]) -> Uuid {
    let mut hasher = Sha256::new();
    hasher.update(tenant_id.as_bytes());
    hasher.update(b":event:");
    hasher.update(idempotency_key.as_bytes());
    hasher.update(b":");
    hasher.update(request_hash);
    let digest = hasher.finalize();
    let mut bytes = [0_u8; 16];
    bytes.copy_from_slice(&digest[..16]);
    // RFC 9562 version 7 shape: deterministic, non-nil, with the version and
    // variant nibbles set (the internal event key is UUIDv7, SAD §12.4).
    bytes[6] = (bytes[6] & 0x0f) | 0x70;
    bytes[8] = (bytes[8] & 0x3f) | 0x80;
    Uuid::from_bytes(bytes)
}

/// Test write route (`ATH-12.4`): one idempotent write inside a `tenant_tx`
/// that commits the `ums-idempotency` claim, the `ums-messaging` outbox row
/// and the stored response together. The relay and consumer legs are wired
/// in `PF-T20`/`PF-T13`; this harness produces the outbox events and returns
/// identical responses on replay. Holds no OpenBao client.
#[derive(Debug)]
pub struct TestWriteRoute {
    pool: Arc<ModulePool>,
    schema: SchemaName,
}

impl TestWriteRoute {
    /// Build the route over the module pool that owns `schema` and its outbox.
    #[must_use]
    pub fn new(pool: Arc<ModulePool>, schema: SchemaName) -> Self {
        Self { pool, schema }
    }

    /// Perform one idempotent write for `tenant_id` at `now`.
    pub async fn write_once(
        &self,
        tenant_id: Uuid,
        idempotency_key: &str,
        payload: serde_json::Value,
        now: DateTime<Utc>,
    ) -> Result<WriteOutcome, WriteRouteError> {
        let key = IdemKey::new(idempotency_key)
            .map_err(|error| WriteRouteError::InvalidKey(error.to_string()))?;
        let payload_bytes = serde_json::to_vec(&payload)
            .map_err(|error| WriteRouteError::Store(error.to_string()))?;
        let request_hash: [u8; 32] = Sha256::digest(&payload_bytes).into();
        let event_id = derive_event_id(tenant_id, idempotency_key, &request_hash);
        let ctx = TxContext {
            tenant_id,
            user_id: None,
            correlation_id: CorrelationId::generate(),
            profile: TxProfile::Background,
        };
        let schema = self.schema.clone();
        let result = tenant_tx(
            &self.pool,
            &ctx,
            async |tx: &mut TenantTx| -> Result<Result<WriteOutcome, WriteRouteError>, DbError> {
                let claim = ums_idempotency::claim(tx, &key, request_hash)
                    .await
                    .map_err(|_| DbError::QueryFailed)?;
                match claim {
                    Claim::Replay(stored) => Ok(Ok(WriteOutcome {
                        status: stored.status,
                        body: stored.body,
                        replayed: true,
                    })),
                    Claim::Conflict => Ok(Err(WriteRouteError::Conflict)),
                    Claim::Fresh(token) => {
                        let envelope = Envelope {
                            event_id,
                            event_type: format!("{}.s07_write_recorded", schema.as_str()),
                            schema_version: 1,
                            tenant_id,
                            occurred_at: now,
                            correlation_id: CorrelationId::generate().as_str().to_string(),
                            producer: schema.as_str().to_string(),
                            payload: serde_json::json!({
                                "eventId": event_id.to_string(),
                                "write": payload,
                            }),
                            aggregate_id: Some(event_id),
                            aggregate_seq: Some(1),
                        };
                        outbox_write(tx, &schema, &envelope)
                            .await
                            .map_err(|_| DbError::QueryFailed)?;
                        let body = serde_json::to_vec(&serde_json::json!({
                            "event_id": event_id.to_string(),
                            "status": "accepted",
                        }))
                        .map_err(|_| DbError::QueryFailed)?;
                        ums_idempotency::complete(
                            tx,
                            token,
                            &StoredResponse {
                                status: 200,
                                body: body.clone(),
                            },
                        )
                        .await
                        .map_err(|_| DbError::QueryFailed)?;
                        Ok(Ok(WriteOutcome {
                            status: 200,
                            body,
                            replayed: false,
                        }))
                    }
                }
            },
        )
        .await;
        match result {
            Ok(inner) => inner,
            Err(error) => Err(WriteRouteError::Db(error)),
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used)]

    use super::*;
    use ums_authn::{KeySet, SystemClock};
    use ums_config::Secret;

    fn key(kid: &str, seed: u8) -> KeySet {
        KeySet::from_secret(kid, Secret::new(vec![seed; 32])).expect("valid P-256 test scalar")
    }

    // trace: PF-T14, ATH-12.2, SAD-15.9, SAD-15.12
    #[test]
    fn ath_12_2_issuance_harness_signs_and_verifies_without_openbao() {
        let verifier = VerificationKeys::new(key("k1", 1), Arc::new(SystemClock));
        let harness = IssuanceHarness::new(TokenSigner::new(key("k1", 1)), verifier);
        let now = DateTime::parse_from_rfc3339("2026-12-27T12:00:00Z")
            .expect("valid instant")
            .with_timezone(&Utc);
        let tenant = Uuid::parse_str("11111111-1111-4111-8111-111111111111").expect("tenant");
        let user = Uuid::parse_str("00000000-0000-7000-8000-0000000000c1").expect("user");
        let issued = harness
            .issue(
                tenant,
                user,
                vec!["student".to_string()],
                "s07-jkt",
                now,
                "tok-s07-1",
            )
            .expect("issue token");
        assert_eq!(issued.kid, "k1");
        let verified = harness.verify(&issued.token).expect("verify token");
        assert_eq!(verified, issued.claims);
        assert_eq!(verified.tid, tenant);
        assert_eq!(verified.sub, user);
        assert_eq!(
            verified.exp.saturating_sub(verified.iat),
            ACCESS_TOKEN_LIFETIME_SECS
        );
        let mut tampered = issued.token;
        tampered.push('x');
        assert!(harness.verify(&tampered).is_err());
    }
}
