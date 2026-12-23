//! The error type shared by every `ums-crypto` operation.

use std::fmt;

/// A cryptographic operation failure. `code` is the stable machine-readable
/// name used by the contract vector expectations.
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
