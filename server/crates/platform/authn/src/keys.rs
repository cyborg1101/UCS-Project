//! Signing and verification key management (plan §5.12; SAD §15.1; `ATH-07`,
//! `ATH-12.6`, `DEC-PF-01`, `DEC-PF-11`, `CFG-06`).

use std::fmt;
use std::sync::{Arc, PoisonError, RwLock};

use async_trait::async_trait;
use base64::Engine as _;
use chrono::{DateTime, Duration as ChronoDuration, Utc};
use p256::ecdsa::signature::Verifier as _;
use p256::ecdsa::{Signature, SigningKey, VerifyingKey};
use sha2::{Digest, Sha256};
use ums_config::{ConfigError, OpenBaoSource, Secret};
use ums_observability::metrics::Metrics;
use zeroize::ZeroizeOnDrop;

use crate::clock::AuthnClock;
use crate::error::{AuthnError, KeyError};

/// How long the previous signing key keeps verifying after a replacement
/// (SAD §15.1: 24 hours).
pub const PREVIOUS_KEY_VALIDITY: ChronoDuration = ChronoDuration::hours(24);

pub(crate) fn b64(bytes: &[u8]) -> String {
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes)
}

/// The `(x, y)` base64url coordinates of a P-256 public key.
fn point_coordinates(key: &VerifyingKey) -> (String, String) {
    let point = key.to_encoded_point(false);
    let bytes = point.as_bytes();
    let x = bytes.get(1..33).unwrap_or_default();
    let y = bytes.get(33..65).unwrap_or_default();
    (b64(x), b64(y))
}

/// RFC 7638 JWK thumbprint (`cnf.jkt`) of an EC P-256 public key.
pub(crate) fn jwk_thumbprint(x: &str, y: &str) -> String {
    // RFC 7638: required members only, lexicographically ordered, no spaces.
    let canonical = format!("{{\"crv\":\"P-256\",\"kty\":\"EC\",\"x\":\"{x}\",\"y\":\"{y}\"}}");
    let digest = Sha256::digest(canonical.as_bytes());
    b64(&digest)
}

/// One ES256 signing key set: key id, private scalar and public key.
///
/// The scalar lives in `Secret<Vec<u8>>`; the drop of `Secret` wipes it
/// (`CFG-06`). `KeySet` is the authn key type asserted `ZeroizeOnDrop`.
pub struct KeySet {
    kid: String,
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
        let signing = SigningKey::from_slice(secret.expose()).map_err(|_| {
            KeyError::InvalidKey("signing scalar is not a valid P-256 private key".to_string())
        })?;
        Ok(Self {
            kid: kid.into(),
            secret,
            verifying: *signing.verifying_key(),
        })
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

    /// The private scalar bytes; used only by [`crate::TokenSigner`].
    pub(crate) fn scalar(&self) -> &[u8] {
        self.secret.expose()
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

    /// The RFC 7638 JWK thumbprint (`cnf.jkt`).
    #[must_use]
    pub fn jkt(&self) -> String {
        let (x, y) = point_coordinates(&self.verifying);
        jwk_thumbprint(&x, &y)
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
        match self
            .source
            .transit_decrypt(&self.key_name, &self.wrapped)
            .await
        {
            Ok(secret) => KeySet::from_secret(self.kid.clone(), secret),
            Err(ConfigError::Unavailable { detail, .. }) => Err(KeyError::Unavailable(detail)),
            Err(ConfigError::Rejected { status, detail, .. }) => {
                Err(KeyError::Rejected { status, detail })
            }
            Err(error) => Err(KeyError::InvalidKey(error.to_string())),
        }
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
        let now = self.clock.now();
        let verify = VerifyKey {
            kid: next.kid().to_string(),
            key: next.verifying_key(),
        };
        let mut ring = self.inner.write().unwrap_or_else(PoisonError::into_inner);
        let old_current = std::mem::replace(&mut ring.current, verify);
        ring.previous = Some(PreviousKey {
            key: old_current,
            valid_until: now + PREVIOUS_KEY_VALIDITY,
        });
        // `next` (and its zeroizing scalar) drops here.
    }

    /// Verify a raw ES256 signature over `signing_input` with the key `kid`
    /// (current, or the previous key while it is valid).
    pub fn verify_jws(
        &self,
        kid: &str,
        signing_input: &[u8],
        signature: &[u8],
    ) -> Result<(), AuthnError> {
        let key = {
            let ring = self.inner.read().unwrap_or_else(PoisonError::into_inner);
            if ring.current.kid == kid {
                Some(ring.current.key)
            } else {
                ring.previous
                    .as_ref()
                    .filter(|previous| {
                        previous.key.kid == kid && self.clock.now() < previous.valid_until
                    })
                    .map(|previous| previous.key.key)
            }
        };
        let Some(key) = key else {
            return Err(AuthnError::InvalidToken("unknown or expired signing key"));
        };
        let signature = Signature::from_slice(signature)
            .map_err(|_| AuthnError::InvalidToken("malformed signature"))?;
        key.verify(signing_input, &signature)
            .map_err(|_| AuthnError::InvalidToken("signature verification failed"))
    }

    /// Load a new key set from `source` and install it atomically, or defer the
    /// rotation untouched and raise the OpenBao-rejected metric when the source
    /// is unavailable (`ATH-12.6`).
    pub async fn rotate_from(
        &self,
        source: &dyn SigningKeySource,
        metrics: &Metrics,
    ) -> RotationOutcome {
        match source.load_unwrapped().await {
            Ok(next) => {
                let kid = next.kid().to_string();
                self.replace(next);
                RotationOutcome::Replaced { kid }
            }
            Err(reason) => {
                metrics.inc_openbao_rejected();
                tracing::warn!(%reason, "signing-key rotation deferred; key source unavailable");
                RotationOutcome::Deferred { reason }
            }
        }
    }
}
