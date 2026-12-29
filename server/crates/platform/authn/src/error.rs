//! Error types for `ums-authn` (plan §5.12; SAD §15.1, §7.4.3).

use std::fmt;

use http::StatusCode;

/// Failure of an authentication request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AuthnError {
    /// No `Authorization: Bearer` token or no `DPoP` proof header was supplied.
    MissingCredentials,
    /// The access token failed verification (expired, wrong signature, wrong
    /// algorithm or unknown key). The reason is a fixed static diagnostic.
    InvalidToken(&'static str),
    /// The access token `cnf.jkt` does not match the DPoP key thumbprint.
    ThumbprintMismatch,
    /// The DPoP proof failed verification (`typ`, `alg`, `htm`, `htu`, `iat`,
    /// `ath`, missing or malformed `jwk`).
    InvalidProof(&'static str),
    /// A fresh `DPoP-Nonce` must be retried (missing, expired or previous-window
    /// nonce, `DEC-PF-06`).
    NonceChallenge { nonce: String },
    /// The proof `jti` was already used (`ATH-03`, `ATH-08`).
    JtiReused,
    /// The access token is revoked (`ATH-09`/`ATH-10`).
    Revoked,
    /// The `jti` store failed.
    Jti(JtiError),
    /// The permission scope source failed.
    Scope(ScopeError),
    /// Signing/verification key material failed.
    Key(KeyError),
    /// Red-phase stub.
    NotImplemented(&'static str),
}

impl AuthnError {
    /// HTTP status to return for this failure.
    ///
    /// Authentication failures are `401`; a missing or expired Nonce is also
    /// `401` and carries a fresh `DPoP-Nonce` header (`challenge_nonce`).
    #[must_use]
    pub fn status(&self) -> StatusCode {
        match self {
            Self::MissingCredentials
            | Self::InvalidToken(_)
            | Self::ThumbprintMismatch
            | Self::InvalidProof(_)
            | Self::NonceChallenge { .. }
            | Self::JtiReused
            | Self::Revoked => StatusCode::UNAUTHORIZED,
            Self::Jti(_) | Self::Scope(_) => StatusCode::SERVICE_UNAVAILABLE,
            Self::Key(_) | Self::NotImplemented(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    /// Whether this failure is an authentication `401`.
    #[must_use]
    pub fn is_unauthorized(&self) -> bool {
        self.status() == StatusCode::UNAUTHORIZED
    }

    /// The fresh `DPoP-Nonce` value to send in the `DPoP-Nonce` response header.
    #[must_use]
    pub fn challenge_nonce(&self) -> Option<&str> {
        match self {
            Self::NonceChallenge { nonce } => Some(nonce),
            _ => None,
        }
    }
}

impl fmt::Display for AuthnError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingCredentials => f.write_str("missing credentials"),
            Self::InvalidToken(reason) => write!(f, "invalid access token: {reason}"),
            Self::ThumbprintMismatch => f.write_str("access token cnf.jkt does not match DPoP key"),
            Self::InvalidProof(reason) => write!(f, "invalid DPoP proof: {reason}"),
            Self::NonceChallenge { .. } => f.write_str("a fresh DPoP nonce is required"),
            Self::JtiReused => f.write_str("DPoP proof jti already used"),
            Self::Revoked => f.write_str("access token revoked"),
            Self::Jti(err) => write!(f, "{err}"),
            Self::Scope(err) => write!(f, "{err}"),
            Self::Key(err) => write!(f, "{err}"),
            Self::NotImplemented(what) => write!(f, "{what} is not implemented yet"),
        }
    }
}

impl std::error::Error for AuthnError {}

impl From<KeyError> for AuthnError {
    fn from(err: KeyError) -> Self {
        Self::Key(err)
    }
}

impl From<JtiError> for AuthnError {
    fn from(err: JtiError) -> Self {
        Self::Jti(err)
    }
}

impl From<ScopeError> for AuthnError {
    fn from(err: ScopeError) -> Self {
        Self::Scope(err)
    }
}

/// Failure loading or using signing/verification key material.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeyError {
    /// OpenBao Transit (or the key source) is unreachable or timed out.
    Unavailable(String),
    /// The source rejected the request (destroyed/missing key, bad token).
    Rejected { status: u16, detail: String },
    /// The key material is malformed.
    InvalidKey(String),
    /// Red-phase stub.
    NotImplemented(&'static str),
}

impl fmt::Display for KeyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unavailable(detail) => write!(f, "key source unavailable: {detail}"),
            Self::Rejected { status, detail } => {
                write!(f, "key source rejected (HTTP {status}): {detail}")
            }
            Self::InvalidKey(detail) => write!(f, "invalid key material: {detail}"),
            Self::NotImplemented(what) => write!(f, "{what} is not implemented yet"),
        }
    }
}

impl std::error::Error for KeyError {}

/// Failure signing an access token.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SignError {
    /// The claims cannot be serialised.
    InvalidClaims(String),
    /// The signing key is malformed.
    InvalidKey,
    /// Red-phase stub.
    NotImplemented(&'static str),
}

impl fmt::Display for SignError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidClaims(detail) => write!(f, "invalid access claims: {detail}"),
            Self::InvalidKey => f.write_str("invalid signing key"),
            Self::NotImplemented(what) => write!(f, "{what} is not implemented yet"),
        }
    }
}

impl std::error::Error for SignError {}

/// Failure of the `jti` single-use store.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JtiError {
    /// Both Valkey and PostgreSQL are unavailable.
    Unavailable(String),
    /// PostgreSQL rejected or failed the statement.
    Db(String),
    /// The `jti` value is invalid (empty).
    InvalidJti,
    /// Red-phase stub.
    NotImplemented(&'static str),
}

impl fmt::Display for JtiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unavailable(detail) => write!(f, "jti store unavailable: {detail}"),
            Self::Db(detail) => write!(f, "jti database error: {detail}"),
            Self::InvalidJti => f.write_str("jti must not be empty"),
            Self::NotImplemented(what) => write!(f, "{what} is not implemented yet"),
        }
    }
}

impl std::error::Error for JtiError {}

/// Failure of the permission-scope source.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScopeError {
    /// The Identity backend failed.
    Unavailable(String),
    /// A cached scope payload could not be decoded.
    InvalidPayload(String),
    /// Red-phase stub.
    NotImplemented(&'static str),
}

impl fmt::Display for ScopeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unavailable(detail) => write!(f, "permission scope source unavailable: {detail}"),
            Self::InvalidPayload(detail) => write!(f, "invalid permission scope payload: {detail}"),
            Self::NotImplemented(what) => write!(f, "{what} is not implemented yet"),
        }
    }
}

impl std::error::Error for ScopeError {}
