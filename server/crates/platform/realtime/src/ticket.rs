//! WebSocket tickets: ES256 JWS with `exp` 30 s, single use (`RT-01`, `RT-02`,
//! `RT-04`; plan §5.13; SAD v3.2 §15.3, ADR-33).
//!
//! Red-phase stubs: the public API is fixed by `tests/rt_01_07.rs`; every
//! operation returns `RealtimeError::NotImplemented` until the green phase.
#![allow(dead_code)] // red-phase stubs; removed in the green phase

use std::fmt;
use std::time::Duration;

use chrono::{DateTime, Utc};
use p256::ecdsa::VerifyingKey;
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

impl ZeroizeOnDrop for TicketKey {}

impl TicketKey {
    /// Build a key from a 32-byte P-256 scalar.
    pub fn from_secret(
        kid: impl Into<String>,
        secret: Secret<Vec<u8>>,
    ) -> Result<Self, RealtimeError> {
        let _ = (kid, secret);
        Err(RealtimeError::NotImplemented("TicketKey::from_secret"))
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
        serde_json::Value::Null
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
        let _ = claims;
        Err(RealtimeError::NotImplemented("TicketSigner::sign"))
    }

    /// Issue a ticket for `request` at `now` with the 30 s lifetime.
    pub fn issue(
        &self,
        request: &TicketRequest,
        now: DateTime<Utc>,
    ) -> Result<(String, TicketClaims), RealtimeError> {
        let _ = (request, now);
        Err(RealtimeError::NotImplemented("TicketSigner::issue"))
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
        let _ = (ticket, now);
        Err(RealtimeError::NotImplemented("TicketVerifier::verify"))
    }
}

/// Authorize `channels` against the ticket claims (`RT-01`, `RT-03`).
pub fn authorize_channels(claims: &TicketClaims, channels: &[String]) -> Result<(), RealtimeError> {
    let _ = (claims, channels);
    Err(RealtimeError::NotImplemented("authorize_channels"))
}

/// Single-use ticket store port (`SET NX`; SAD §15.3).
#[async_trait::async_trait]
pub trait TicketUseStore: Send + Sync {
    /// Consume `jti` for `tid`; `Ok(false)` when it was already used.
    async fn consume(&self, tid: &Uuid, jti: &str, ttl: Duration) -> Result<bool, RealtimeError>;
}

/// Valkey-backed `SET NX EX` ticket store (through `ums-cache`).
pub struct ValkeyTicketUseStore {
    cache: std::sync::Arc<dyn Cache>,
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
    pub fn new(cache: std::sync::Arc<dyn Cache>, env: impl Into<String>) -> Self {
        Self {
            cache,
            env: env.into(),
        }
    }

    /// The cache key for one ticket.
    pub fn ticket_key(&self, tid: &Uuid, jti: &str) -> Result<CacheKey, RealtimeError> {
        let _ = (tid, jti);
        Err(RealtimeError::NotImplemented(
            "ValkeyTicketUseStore::ticket_key",
        ))
    }
}

#[async_trait::async_trait]
impl TicketUseStore for ValkeyTicketUseStore {
    async fn consume(&self, tid: &Uuid, jti: &str, ttl: Duration) -> Result<bool, RealtimeError> {
        let _ = (tid, jti, ttl);
        Err(RealtimeError::NotImplemented(
            "ValkeyTicketUseStore::consume",
        ))
    }
}

/// Build a `Ttl` for the remaining ticket lifetime, at least one second.
pub fn remaining_ticket_ttl(claims: &TicketClaims, now: DateTime<Utc>) -> Duration {
    let remaining = claims.exp.saturating_sub(now.timestamp());
    Duration::from_secs(u64::try_from(remaining.max(1)).unwrap_or(1))
}

#[allow(dead_code)]
fn _type_checks(_: Ttl) {}
