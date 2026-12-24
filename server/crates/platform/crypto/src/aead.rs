//! AES-256-GCM with a zeroizing 256-bit DEK.

use aes_gcm::aead::{Aead, KeyInit, Payload};
use aes_gcm::{Aes256Gcm, Nonce};
use ums_config::Secret;
use zeroize::{Zeroize, ZeroizeOnDrop};

use crate::CryptoError;

/// A 256-bit data encryption key.
///
/// No `Debug`, `Display`, `Serialize` or `Clone` (`CFG-07`); zeroized on drop
/// and on explicit `zeroize()` (`CFG-06`).
#[allow(missing_debug_implementations)]
pub struct Dek(Secret<[u8; 32]>);

impl Dek {
    /// Wrap raw key bytes.
    #[must_use]
    pub fn from_bytes(bytes: [u8; 32]) -> Self {
        Self(Secret::new(bytes))
    }

    /// Generate a random DEK from the operating system random source.
    pub fn generate() -> Result<Self, CryptoError> {
        let mut bytes = [0_u8; 32];
        getrandom::fill(&mut bytes).map_err(|_| CryptoError::RandomUnavailable)?;
        let dek = Self::from_bytes(bytes);
        // `[u8; 32]` is `Copy`: wipe the stack copy now that the `Secret` owns
        // its own bytes.
        bytes.zeroize();
        Ok(dek)
    }

    /// Borrow the raw DEK bytes for wrapping in a key-management service (for
    /// example OpenBao Transit, `ums-object-store`). Callers must not log or
    /// persist the bytes.
    #[must_use]
    pub fn expose_bytes(&self) -> &[u8; 32] {
        self.0.expose()
    }

    /// Build a DEK from unwrapped key bytes, accepting exactly 32 bytes. The
    /// consumed secret is zeroized on drop and the temporary stack copy is
    /// wiped before returning.
    ///
    /// # Errors
    /// Returns [`CryptoError::InvalidKey`] when the length is not 32 bytes.
    pub fn from_secret_bytes(bytes: Secret<Vec<u8>>) -> Result<Self, CryptoError> {
        let raw = bytes.expose();
        if raw.len() != 32 {
            return Err(CryptoError::InvalidKey);
        }
        let mut array = [0_u8; 32];
        array.copy_from_slice(raw);
        let dek = Self::from_bytes(array);
        array.zeroize();
        Ok(dek)
    }
}

impl Zeroize for Dek {
    fn zeroize(&mut self) {
        self.0.zeroize();
    }
}

impl ZeroizeOnDrop for Dek {}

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

/// Seal plaintext with AES-256-GCM using a fresh random 96-bit nonce.
///
/// The library cipher is dropped when this function returns; its expanded AES
/// round keys and GHASH subkey are zeroized on drop through the
/// `aes/zeroize` and `aes-gcm/zeroize` crate features.
pub fn aead_seal(dek: &Dek, aad: &[u8], plaintext: &[u8]) -> Result<Sealed, CryptoError> {
    let cipher = Aes256Gcm::new_from_slice(dek.0.expose()).map_err(|_| CryptoError::InvalidKey)?;
    let mut nonce = [0_u8; 12];
    getrandom::fill(&mut nonce).map_err(|_| CryptoError::RandomUnavailable)?;
    let ciphertext = cipher
        .encrypt(
            Nonce::from_slice(&nonce),
            Payload {
                msg: plaintext,
                aad,
            },
        )
        .map_err(|_| CryptoError::Encoding)?;
    Ok(Sealed::new(nonce, ciphertext))
}

/// Open an AES-256-GCM sealed value.
///
/// Any authentication failure (wrong key, nonce, AAD or ciphertext) maps to
/// [`CryptoError::DecryptionFailed`].
pub fn aead_open(dek: &Dek, aad: &[u8], sealed: &Sealed) -> Result<Vec<u8>, CryptoError> {
    let cipher = Aes256Gcm::new_from_slice(dek.0.expose()).map_err(|_| CryptoError::InvalidKey)?;
    cipher
        .decrypt(
            Nonce::from_slice(sealed.nonce()),
            Payload {
                msg: sealed.ciphertext(),
                aad,
            },
        )
        .map_err(|_| CryptoError::DecryptionFailed)
}
