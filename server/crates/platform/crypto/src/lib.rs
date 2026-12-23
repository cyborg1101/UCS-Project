//! `ums-crypto` — deterministic CBOR, COSE, DEK/KEK, and HMAC.
//!
//! `PF-T04` RED STUB: the public API exists so the failing `CRY-01..05` and
//! `CRY-07` tests compile, but the behaviour is deliberately wrong. It is
//! replaced in the following green commit.
#![forbid(unsafe_code)]
#![allow(unused_crate_dependencies)]

use std::fmt;

use ums_config::Secret;

/// A cryptographic operation failure. `code` is the stable vector name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CryptoError {
    /// Input is not a valid deterministic CBOR / COSE value.
    Malformed,
    /// COSE `alg` is missing or is not ES256 (-7).
    UnsupportedAlg,
    /// COSE `kid` does not match the expected key id.
    WrongKid,
    /// Signature verification failed.
    BadSignature,
    /// Key material is invalid or a derivation request exceeded its limit.
    InvalidKey,
    /// Serialization or encoding failed.
    Encoding,
    /// AEAD authentication failed (wrong key, nonce, AAD or ciphertext).
    DecryptionFailed,
    /// The operating system random source failed.
    RandomUnavailable,
}

impl CryptoError {
    /// Stable machine-readable error code used by vector expectations.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::Malformed => "malformed",
            Self::UnsupportedAlg => "unsupported_alg",
            Self::WrongKid => "wrong_kid",
            Self::BadSignature => "bad_signature",
            Self::InvalidKey => "invalid_key",
            Self::Encoding => "encoding_error",
            Self::DecryptionFailed => "decryption_failed",
            Self::RandomUnavailable => "random_unavailable",
        }
    }
}

impl fmt::Display for CryptoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

impl std::error::Error for CryptoError {}

/// Encode a serializable value as RFC 8949 §4.2.1 deterministic CBOR.
pub fn cbor_deterministic_encode<T: serde::Serialize>(_value: &T) -> Result<Vec<u8>, CryptoError> {
    Err(CryptoError::Malformed)
}

/// Decode CBOR and re-encode it as RFC 8949 §4.2.1 deterministic CBOR.
pub fn cbor_deterministic_reencode(_cbor: &[u8]) -> Result<Vec<u8>, CryptoError> {
    Err(CryptoError::Malformed)
}

/// A P-256 public key used to verify ES256 COSE signatures.
#[derive(Debug, Clone)]
pub struct P256PublicKey;

impl P256PublicKey {
    /// Build a key from its affine `x` and `y` coordinates (32 bytes each).
    pub fn from_xy(_x: &[u8], _y: &[u8]) -> Result<Self, CryptoError> {
        Ok(Self)
    }

    /// Build a key from SEC1 encoded bytes.
    pub fn from_sec1_bytes(_bytes: &[u8]) -> Result<Self, CryptoError> {
        Ok(Self)
    }
}

/// The payload of a verified `COSE_Sign1` message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifiedPayload {
    payload: Vec<u8>,
}

impl VerifiedPayload {
    /// Borrow the verified payload bytes.
    #[must_use]
    pub fn as_bytes(&self) -> &[u8] {
        &self.payload
    }

    /// Consume and return the verified payload bytes.
    #[must_use]
    pub fn into_bytes(self) -> Vec<u8> {
        self.payload
    }
}

/// Verify a tagged `COSE_Sign1` (tag 18) with ES256.
pub fn cose_sign1_verify(
    _msg: &[u8],
    _public_key: &P256PublicKey,
    _expected_kid: &[u8],
) -> Result<VerifiedPayload, CryptoError> {
    Err(CryptoError::Malformed)
}

/// Compute HMAC-SHA256.
#[must_use]
pub fn hmac_sha256(_key: &Secret<Vec<u8>>, _data: &[u8]) -> [u8; 32] {
    [0_u8; 32]
}

/// Verify a full or truncated-left HMAC-SHA256 tag in constant time.
#[must_use]
pub fn hmac_sha256_verify(_key: &Secret<Vec<u8>>, _data: &[u8], _tag: &[u8]) -> bool {
    false
}

/// HKDF-SHA256 extract step (RFC 5869 §2.2).
#[must_use]
pub fn hkdf_sha256_extract(_salt: &[u8], _ikm: &Secret<Vec<u8>>) -> Secret<[u8; 32]> {
    Secret::new([0_u8; 32])
}

/// HKDF-SHA256 expand step (RFC 5869 §2.3).
pub fn hkdf_sha256_expand(
    _prk: &Secret<[u8; 32]>,
    _info: &[u8],
    out: &mut [u8],
) -> Result<(), CryptoError> {
    out.fill(0);
    Ok(())
}

/// Derive a 32-byte key with HKDF-SHA256.
pub fn hkdf_sha256(
    _ikm: &Secret<Vec<u8>>,
    _salt: &[u8],
    _info: &[u8],
) -> Result<Secret<[u8; 32]>, CryptoError> {
    Ok(Secret::new([0_u8; 32]))
}

/// A 256-bit data encryption key. RED STUB: not zeroizing and printable.
#[derive(Debug, Clone, serde::Serialize)]
pub struct Dek([u8; 32]);

impl Dek {
    /// Wrap raw key bytes.
    #[must_use]
    pub fn from_bytes(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }

    /// Generate a random DEK.
    pub fn generate() -> Result<Self, CryptoError> {
        Ok(Self([0_u8; 32]))
    }
}

impl fmt::Display for Dek {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:02x?}", self.0)
    }
}

/// An AES-256-GCM ciphertext with its nonce.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sealed {
    nonce: [u8; 12],
    ciphertext: Vec<u8>,
}

impl Sealed {
    /// Assemble a sealed value from its parts.
    #[must_use]
    pub fn new(nonce: [u8; 12], ciphertext: Vec<u8>) -> Self {
        Self { nonce, ciphertext }
    }

    /// The 12-byte AEAD nonce.
    #[must_use]
    pub fn nonce(&self) -> &[u8; 12] {
        &self.nonce
    }

    /// The ciphertext (including the authentication tag).
    #[must_use]
    pub fn ciphertext(&self) -> &[u8] {
        &self.ciphertext
    }
}

/// Seal plaintext with AES-256-GCM using a fresh random nonce.
pub fn aead_seal(_dek: &Dek, _aad: &[u8], pt: &[u8]) -> Result<Sealed, CryptoError> {
    Ok(Sealed::new([0_u8; 12], pt.to_vec()))
}

/// Open an AES-256-GCM sealed value.
pub fn aead_open(_dek: &Dek, _aad: &[u8], _sealed: &Sealed) -> Result<Vec<u8>, CryptoError> {
    Err(CryptoError::DecryptionFailed)
}
