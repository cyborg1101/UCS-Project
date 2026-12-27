//! `authenticate()` and `RequestContext` (plan §5.12; SAD §15.1, §7.4.3;
//! `ATH-01..ATH-07`).
//!
//! RED phase: public contracts and compiling stubs only
//! (`// TODO(PF-T14 green)`).

use std::fmt;
use std::sync::Arc;

use chrono::{DateTime, Utc};
use ums_problem::CorrelationId;
use uuid::Uuid;

use crate::clock::AuthnClock;
use crate::error::AuthnError;
use crate::jti::JtiStore;
use crate::keys::VerificationKeys;
use crate::nonce::NonceIssuer;
use crate::revocation::RevocationList;
use crate::scope::{PermissionScope, PermissionScopeSource};
use crate::signer::{ClientKind, DeviceKind};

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

/// Verify the access token and DPoP proof and build the `RequestContext`
/// (`SAD §15.1`). On a missing or expired Nonce returns
/// [`AuthnError::NonceChallenge`] with a fresh `DPoP-Nonce` value.
pub async fn authenticate(
    req: &RequestParts,
    deps: &AuthnDeps,
) -> Result<RequestContext, AuthnError> {
    let _ = (req, deps);
    Err(AuthnError::NotImplemented("authenticate"))
}
