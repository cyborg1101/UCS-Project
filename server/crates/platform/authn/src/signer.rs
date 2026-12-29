//! In-memory ES256 access-token signing (plan §5.12; SAD §15.1; `ATH-14`).

use std::fmt;
use std::sync::Arc;

use p256::ecdsa::signature::Signer as _;
use p256::ecdsa::{Signature, SigningKey};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::SignError;
use crate::keys::{b64, KeySet};

/// The `cnf` confirmation claim binding an access token to the DPoP key.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Confirmation {
    /// RFC 7638 JWK thumbprint of the DPoP key.
    pub jkt: String,
}

/// Device kind recorded in the access token (`SAD §7.4.3`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DeviceKind {
    /// A personal device.
    Personal,
    /// An institutional device.
    Institutional,
}

/// Client kind recorded in the access token (`SAD §7.4.3`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ClientKind {
    /// Android mobile application.
    Android,
    /// Web application.
    Web,
    /// Proctor portal.
    Proctor,
}

/// Access token claims (ES256, 15-minute lifetime).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccessClaims {
    /// User id (subject).
    pub sub: Uuid,
    /// Tenant id.
    pub tid: Uuid,
    /// Role names assigned to the user.
    pub roles: Vec<String>,
    /// DPoP key confirmation (`cnf.jkt`).
    pub cnf: Confirmation,
    /// Issued at (Unix seconds).
    pub iat: i64,
    /// Expiry (Unix seconds).
    pub exp: i64,
    /// Token id, checked against the revocation list.
    pub jti: String,
    /// Device id, when the session is bound to one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub device_id: Option<Uuid>,
    /// Device kind.
    pub device_kind: DeviceKind,
    /// Loan session id, when the session came from a device loan.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub loan_session_id: Option<Uuid>,
    /// Client kind.
    pub client: ClientKind,
    /// Application version string.
    #[serde(default)]
    pub app_version: String,
}

/// In-memory ES256 access-token signer (`TokenSigner`, plan §5.12).
pub struct TokenSigner {
    key: Arc<KeySet>,
}

impl fmt::Debug for TokenSigner {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TokenSigner")
            .field("kid", &self.key.kid())
            .finish_non_exhaustive()
    }
}

impl TokenSigner {
    /// Build a signer over an in-memory key set; no I/O after construction.
    #[must_use]
    pub fn new(key: KeySet) -> Self {
        Self { key: Arc::new(key) }
    }

    /// The key id written into the JWS header.
    #[must_use]
    pub fn kid(&self) -> &str {
        self.key.kid()
    }

    /// Sign `claims` as an ES256 compact JWS.
    pub fn sign_access(&self, claims: &AccessClaims) -> Result<String, SignError> {
        let signing_key =
            SigningKey::from_slice(self.key.scalar()).map_err(|_| SignError::InvalidKey)?;
        let header = serde_json::json!({
            "alg": "ES256",
            "typ": "JWT",
            "kid": self.key.kid(),
        });
        let header_bytes = serde_json::to_vec(&header)
            .map_err(|error| SignError::InvalidClaims(error.to_string()))?;
        let payload_bytes = serde_json::to_vec(claims)
            .map_err(|error| SignError::InvalidClaims(error.to_string()))?;
        let signing_input = format!("{}.{}", b64(&header_bytes), b64(&payload_bytes));
        let signature: Signature = signing_key.sign(signing_input.as_bytes());
        let signature = signature.normalize_s().unwrap_or(signature);
        let signature_bytes = signature.to_bytes();
        Ok(format!(
            "{signing_input}.{}",
            b64(signature_bytes.as_slice())
        ))
    }
}
