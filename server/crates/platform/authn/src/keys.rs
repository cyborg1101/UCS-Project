//! Signing and verification key management (plan §5.12; SAD §15.1; `ATH-07`,
//! `ATH-12.6`, `DEC-PF-01`, `DEC-PF-11`, `CFG-06`).
//!
//! RED phase: public contracts and compiling stubs only
//! (`// TODO(PF-T14 green)`); key verification and rotation are not implemented yet.

use std::fmt;
use std::sync::{Arc, RwLock};

use async_trait::async_trait;
use chrono::{DateTime, Duration as ChronoDuration, Utc};
use p256::ecdsa::VerifyingKey;
use ums_config::{OpenBaoSource, Secret};
use ums_observability::metrics::Metrics;
use zeroize::ZeroizeOnDrop;

use crate::clock::AuthnClock;
use crate::error::{AuthnError, KeyError};

/// How long the previous signing key keeps verifying after a replacement
/// (SAD §15.1: 24 hours).
pub const PREVIOUS_KEY_VALIDITY: ChronoDuration = ChronoDuration::hours(24);

/// One ES256 signing key set: key id, private scalar and public key.
///
/// The scalar lives in `Secret<Vec<u8>>`; the drop of `Secret` wipes it
/// (`CFG-06`). `KeySet` is the authn key type asserted `ZeroizeOnDrop`.
pub struct KeySet {
    kid: String,
    // TODO(PF-T14 green): read by TokenSigner; kept in the red stub contract.
    #[allow(dead_code)]
    secret: Secret<Vec<u8>>,
    verifying: VerifyingKey,
}

impl fmt::Debug for KeySet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("KeySet")
            .field("kid", &self.kid)
            .finish_non_exhaustive()
    }
}

// `CFG-06`: the only secret material is the `Secret<Vec<u8>>` scalar, which
// zeroizes on drop.
impl ZeroizeOnDrop for KeySet {}

impl KeySet {
    /// Build a key set from a 32-byte P-256 scalar.
    pub fn from_secret(kid: impl Into<String>, secret: Secret<Vec<u8>>) -> Result<Self, KeyError> {
        let _ = (kid, secret);
        Err(KeyError::NotImplemented("KeySet::from_secret"))
    }

    /// The key id written into the JWS header and looked up by verifiers.
    #[must_use]
    pub fn kid(&self) -> &str {
        &self.kid
    }

    /// The public verifying key of this key set.
    #[must_use]
    pub fn verifying_key(&self) -> VerifyingKey {
        self.verifying
    }

    /// The public JWK (`kty`, `crv`, `x`, `y`, `kid`, `alg`, `use`).
    #[must_use]
    pub fn public_jwk(&self) -> serde_json::Value {
        serde_json::Value::Null
    }

    /// The RFC 7638 JWK thumbprint (`cnf.jkt`).
    #[must_use]
    pub fn jkt(&self) -> String {
        String::new()
    }
}

/// Source of signing keys unwrapped once at startup (OpenBao Transit).
#[async_trait]
pub trait SigningKeySource: Send + Sync {
    /// Load and unwrap the current signing key set.
    async fn load_unwrapped(&self) -> Result<KeySet, KeyError>;
}

/// OpenBao Transit-backed `SigningKeySource`: decrypts the wrapped key scalar
/// stored for `key_name` with `wrapped` ciphertext.
pub struct OpenBaoSigningKeySource {
    source: Arc<OpenBaoSource>,
    key_name: String,
    kid: String,
    wrapped: String,
}

impl fmt::Debug for OpenBaoSigningKeySource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OpenBaoSigningKeySource")
            .field("key_name", &self.key_name)
            .field("kid", &self.kid)
            .finish_non_exhaustive()
    }
}

impl OpenBaoSigningKeySource {
    /// Build a source that unwraps `wrapped` with Transit key `key_name`.
    #[must_use]
    pub fn new(
        source: Arc<OpenBaoSource>,
        key_name: impl Into<String>,
        kid: impl Into<String>,
        wrapped: impl Into<String>,
    ) -> Self {
        Self {
            source,
            key_name: key_name.into(),
            kid: kid.into(),
            wrapped: wrapped.into(),
        }
    }
}

#[async_trait]
impl SigningKeySource for OpenBaoSigningKeySource {
    async fn load_unwrapped(&self) -> Result<KeySet, KeyError> {
        let _ = (&self.source, &self.key_name, &self.kid, &self.wrapped);
        Err(KeyError::NotImplemented(
            "OpenBaoSigningKeySource::load_unwrapped",
        ))
    }
}

/// Result of one rotation attempt (`ATH-12.6`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RotationOutcome {
    /// The new key set was atomically installed as current; the old current
    /// key remains valid for verification for [`PREVIOUS_KEY_VALIDITY`].
    Replaced {
        /// Key id of the new current key.
        kid: String,
    },
    /// The key source was unavailable; nothing was applied and the current and
    /// previous keys keep verifying.
    Deferred {
        /// Classification of the key-source failure.
        reason: KeyError,
    },
}

struct VerifyKey {
    kid: String,
    // TODO(PF-T14 green): verified by `VerificationKeys::verify_jws`.
    #[allow(dead_code)]
    key: VerifyingKey,
}

struct PreviousKey {
    key: VerifyKey,
    valid_until: DateTime<Utc>,
}

struct KeyRing {
    current: VerifyKey,
    previous: Option<PreviousKey>,
}

/// The verification key set: a current key and, after a replacement, the
/// previous key valid for 24 h (SAD §15.1; `DEC-PF-11`).
pub struct VerificationKeys {
    inner: RwLock<KeyRing>,
    clock: Arc<dyn AuthnClock>,
}

impl fmt::Debug for VerificationKeys {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("VerificationKeys")
            .field("current_kid", &self.current_kid())
            .finish_non_exhaustive()
    }
}

impl VerificationKeys {
    /// Build the verifier with `initial` as the current key.
    #[must_use]
    pub fn new(initial: KeySet, clock: Arc<dyn AuthnClock>) -> Self {
        let current = VerifyKey {
            kid: initial.kid().to_string(),
            key: initial.verifying_key(),
        };
        Self {
            inner: RwLock::new(KeyRing {
                current,
                previous: None,
            }),
            clock,
        }
    }

    /// Key id of the current verification key.
    #[must_use]
    pub fn current_kid(&self) -> String {
        self.inner
            .read()
            .map(|ring| ring.current.kid.clone())
            .unwrap_or_default()
    }

    /// Key id of the previous key while it is still valid for verification.
    #[must_use]
    pub fn previous_kid(&self) -> Option<String> {
        self.inner.read().ok().and_then(|ring| {
            ring.previous
                .as_ref()
                .filter(|previous| self.clock.now() < previous.valid_until)
                .map(|previous| previous.key.kid.clone())
        })
    }

    /// Atomically replace the current key set; the old current key remains
    /// valid for verification for 24 h (`DEC-PF-11`).
    pub fn replace(&self, next: KeySet) {
        let _ = next;
    }

    /// Verify a raw ES256 signature over `signing_input` with the key `kid`
    /// (current, or the previous key while it is valid).
    pub fn verify_jws(
        &self,
        kid: &str,
        signing_input: &[u8],
        signature: &[u8],
    ) -> Result<(), AuthnError> {
        let _ = (kid, signing_input, signature);
        Err(AuthnError::NotImplemented("VerificationKeys::verify_jws"))
    }

    /// Load a new key set from `source` and install it atomically, or defer the
    /// rotation untouched and raise the OpenBao-rejected metric when the source
    /// is unavailable (`ATH-12.6`).
    pub async fn rotate_from(
        &self,
        source: &dyn SigningKeySource,
        metrics: &Metrics,
    ) -> RotationOutcome {
        let _ = (source, metrics);
        RotationOutcome::Deferred {
            reason: KeyError::NotImplemented("VerificationKeys::rotate_from"),
        }
    }
}
