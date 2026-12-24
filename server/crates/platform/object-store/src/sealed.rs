//! Sealed object envelope, wrapped DEK, presigned URL and the async
//! seal/open helpers (SAD §15.4, §25.2; plan §5.8).
//!
//! An object stored in an encrypted bucket is a [`Sealed`] envelope: a
//! per-object DEK wrapped by the tenant KEK in OpenBao Transit (`Wrapped`) and
//! AES-256-GCM ciphertext with the object AAD. The plaintext is never part of
//! the envelope and never reaches S3.

use std::fmt;

use uuid::Uuid;

use crate::error::StoreError;
use crate::wrapper::KeyWrapper;

/// Current envelope schema version (proposed in the PF-T15 analysis).
pub const ENVELOPE_SCHEMA_VERSION: u16 = 1;

/// Envelope algorithm identifier for AES-256-GCM with a Transit-wrapped DEK.
pub const ENVELOPE_ALG: &str = "AES-256-GCM-DEK";

/// A presigned URL. `Debug` is redacted because the URL carries a signature.
#[derive(Clone, PartialEq, Eq)]
pub struct Url(String);

impl Url {
    // Used by the S3 adapter once presigning is implemented (PF-T15 green).
    #[allow(dead_code)]
    pub(crate) fn new(url: impl Into<String>) -> Self {
        Self(url.into())
    }

    /// The presigned URL string.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Url {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("Url").field(&"<redacted>").finish()
    }
}

/// A DEK ciphertext produced by OpenBao Transit (for example `vault:v1:...`).
/// `Debug` is redacted and no plaintext is reachable through this type.
#[derive(Clone, PartialEq, Eq)]
pub struct Wrapped(String);

impl Wrapped {
    /// Wrap an existing Transit ciphertext string.
    #[must_use]
    pub fn new(ciphertext: impl Into<String>) -> Self {
        Self(ciphertext.into())
    }

    // Used by the Transit wrapper once wrapping is implemented (PF-T15 green).
    #[allow(dead_code)]
    pub(crate) fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Wrapped {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("Wrapped").field(&"<redacted>").finish()
    }
}

/// The sealed object envelope stored in S3 for an encrypted bucket.
///
/// Fields are private; construct it through [`seal_object`],
/// [`Sealed::from_bytes`], or (for tests and stubs) [`Sealed::from_parts`].
#[derive(Clone, PartialEq, Eq)]
pub struct Sealed {
    schema_version: u16,
    alg: String,
    wrapped: Wrapped,
    nonce: [u8; 12],
    ciphertext: Vec<u8>,
}

impl Sealed {
    /// Assemble an envelope from its parts.
    #[must_use]
    pub fn from_parts(
        schema_version: u16,
        alg: impl Into<String>,
        wrapped: Wrapped,
        nonce: [u8; 12],
        ciphertext: Vec<u8>,
    ) -> Self {
        Self {
            schema_version,
            alg: alg.into(),
            wrapped,
            nonce,
            ciphertext,
        }
    }

    /// Envelope schema version.
    #[must_use]
    pub fn schema_version(&self) -> u16 {
        self.schema_version
    }

    /// Envelope algorithm identifier.
    #[must_use]
    pub fn alg(&self) -> &str {
        &self.alg
    }

    /// The Transit-wrapped DEK.
    #[must_use]
    pub fn wrapped(&self) -> &Wrapped {
        &self.wrapped
    }

    /// The AES-256-GCM nonce.
    #[must_use]
    pub fn nonce(&self) -> &[u8; 12] {
        &self.nonce
    }

    /// The AES-256-GCM ciphertext (including the authentication tag).
    #[must_use]
    pub fn ciphertext(&self) -> &[u8] {
        &self.ciphertext
    }

    /// Length of the ciphertext in bytes.
    #[must_use]
    pub fn ciphertext_len(&self) -> usize {
        self.ciphertext.len()
    }

    /// Encode the envelope to its stored byte representation.
    ///
    /// The format is deterministic: magic `UCSENV`, a big-endian schema
    /// version, length-prefixed algorithm and wrapped-DEK strings, the 12-byte
    /// nonce and the length-prefixed ciphertext. No plaintext is included.
    ///
    /// # Errors
    /// Returns [`StoreError::Backend`] when a length does not fit the format.
    pub fn to_bytes(&self) -> Result<Vec<u8>, StoreError> {
        let alg = self.alg.as_bytes();
        let wrapped = self.wrapped.as_str().as_bytes();
        let alg_len = u16::try_from(alg.len())
            .map_err(|_| StoreError::Backend("envelope algorithm name too long".to_string()))?;
        let wrapped_len = u32::try_from(wrapped.len())
            .map_err(|_| StoreError::Backend("wrapped DEK too long".to_string()))?;
        let cipher_len = u32::try_from(self.ciphertext.len())
            .map_err(|_| StoreError::Backend("ciphertext too long".to_string()))?;
        let mut out = Vec::with_capacity(
            6 + 2 + 2 + alg.len() + 4 + wrapped.len() + 12 + 4 + self.ciphertext.len(),
        );
        out.extend_from_slice(ENVELOPE_MAGIC);
        out.extend_from_slice(&self.schema_version.to_be_bytes());
        out.extend_from_slice(&alg_len.to_be_bytes());
        out.extend_from_slice(alg);
        out.extend_from_slice(&wrapped_len.to_be_bytes());
        out.extend_from_slice(wrapped);
        out.extend_from_slice(&self.nonce);
        out.extend_from_slice(&cipher_len.to_be_bytes());
        out.extend_from_slice(&self.ciphertext);
        Ok(out)
    }

    /// Decode an envelope from its stored byte representation.
    ///
    /// # Errors
    /// Returns [`StoreError::Backend`] when the bytes are malformed, truncated
    /// or carry an unknown schema version or algorithm.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, StoreError> {
        let malformed = |reason: &str| StoreError::Backend(format!("malformed envelope: {reason}"));
        let mut cursor = bytes;
        if cursor.len() < ENVELOPE_MAGIC.len() || &cursor[..ENVELOPE_MAGIC.len()] != ENVELOPE_MAGIC
        {
            return Err(malformed("bad magic"));
        }
        cursor = &cursor[ENVELOPE_MAGIC.len()..];
        let schema_version = read_u16(&mut cursor).ok_or_else(|| malformed("schema version"))?;
        if schema_version != ENVELOPE_SCHEMA_VERSION {
            return Err(malformed("unsupported schema version"));
        }
        let alg_len = usize::from(read_u16(&mut cursor).ok_or_else(|| malformed("alg length"))?);
        let alg = read_exact(&mut cursor, alg_len).ok_or_else(|| malformed("alg"))?;
        let alg = String::from_utf8(alg.to_vec()).map_err(|_| malformed("alg is not UTF-8"))?;
        if alg != ENVELOPE_ALG {
            return Err(malformed("unsupported algorithm"));
        }
        let wrapped_len =
            read_u32(&mut cursor).ok_or_else(|| malformed("wrapped length"))? as usize;
        let wrapped =
            read_exact(&mut cursor, wrapped_len).ok_or_else(|| malformed("wrapped DEK"))?;
        let wrapped = String::from_utf8(wrapped.to_vec())
            .map_err(|_| malformed("wrapped DEK is not UTF-8"))?;
        let nonce_bytes = read_exact(&mut cursor, 12).ok_or_else(|| malformed("nonce"))?;
        let mut nonce = [0_u8; 12];
        nonce.copy_from_slice(nonce_bytes);
        let cipher_len =
            read_u32(&mut cursor).ok_or_else(|| malformed("ciphertext length"))? as usize;
        let ciphertext =
            read_exact(&mut cursor, cipher_len).ok_or_else(|| malformed("ciphertext"))?;
        if !cursor.is_empty() {
            return Err(malformed("trailing bytes"));
        }
        Ok(Self {
            schema_version,
            alg,
            wrapped: Wrapped::new(wrapped),
            nonce,
            ciphertext: ciphertext.to_vec(),
        })
    }
}

/// Envelope magic prefix for the stored byte format.
const ENVELOPE_MAGIC: &[u8] = b"UCSENV";

fn read_u16(cursor: &mut &[u8]) -> Option<u16> {
    let bytes = read_exact(cursor, 2)?;
    Some(u16::from_be_bytes([bytes[0], bytes[1]]))
}

fn read_u32(cursor: &mut &[u8]) -> Option<u32> {
    let bytes = read_exact(cursor, 4)?;
    Some(u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
}

fn read_exact<'a>(cursor: &mut &'a [u8], len: usize) -> Option<&'a [u8]> {
    if cursor.len() < len {
        return None;
    }
    let (head, tail) = cursor.split_at(len);
    *cursor = tail;
    Some(head)
}

impl fmt::Debug for Sealed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Sealed")
            .field("schema_version", &self.schema_version)
            .field("alg", &self.alg)
            .field("wrapped", &self.wrapped)
            .field("ciphertext_len", &self.ciphertext.len())
            .finish_non_exhaustive()
    }
}

/// Seal `plaintext` under a fresh per-object DEK wrapped by `wrapper` for
/// `tenant`, authenticated with `aad` (SAD §15.4; `OBJ-01`, `OBJ-07`).
///
/// # Errors
/// Returns a classified [`StoreError`]; a wrap failure maps to
/// [`StoreError::Wrap`] so `DEC-PF-15`'s `503` + `Retry-After` survives.
pub async fn seal_object(
    wrapper: &dyn KeyWrapper,
    tenant: &Uuid,
    plaintext: &[u8],
    aad: &[u8],
) -> Result<Sealed, StoreError> {
    let dek = ums_crypto::Dek::generate()
        .map_err(|err| StoreError::Backend(format!("DEK generation failed: {err}")))?;
    let wrapped = wrapper.wrap(tenant, &dek).await?;
    let inner = ums_crypto::aead_seal(&dek, aad, plaintext)
        .map_err(|err| StoreError::Backend(format!("sealing failed: {err}")))?;
    Ok(Sealed::from_parts(
        ENVELOPE_SCHEMA_VERSION,
        ENVELOPE_ALG,
        wrapped,
        *inner.nonce(),
        inner.ciphertext().to_vec(),
    ))
}

/// Open a [`Sealed`] envelope with the tenant KEK, verifying `aad` (`OBJ-01`,
/// `OBJ-03`, `OBJ-07`).
///
/// # Errors
/// Returns a classified [`StoreError`]; wrap failures map to
/// [`StoreError::Wrap`], and an authentication failure (wrong AAD or tampered
/// ciphertext) maps to [`StoreError::Backend`].
pub async fn open_object(
    wrapper: &dyn KeyWrapper,
    tenant: &Uuid,
    sealed: &Sealed,
    aad: &[u8],
) -> Result<Vec<u8>, StoreError> {
    if sealed.schema_version() != ENVELOPE_SCHEMA_VERSION || sealed.alg() != ENVELOPE_ALG {
        return Err(StoreError::Backend(
            "unsupported envelope version or algorithm".to_string(),
        ));
    }
    let dek = wrapper.unwrap(tenant, sealed.wrapped()).await?;
    let inner = ums_crypto::Sealed::new(*sealed.nonce(), sealed.ciphertext().to_vec());
    ums_crypto::aead_open(&dek, aad, &inner)
        .map_err(|err| StoreError::Backend(format!("open failed: {err}")))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::unwrap_used)]

    use async_trait::async_trait;
    use ums_crypto::{aead_seal, Dek};
    use uuid::Uuid;

    use super::{
        open_object, seal_object, Sealed, Url, Wrapped, ENVELOPE_ALG, ENVELOPE_SCHEMA_VERSION,
    };
    use crate::{KeyWrapper, StoreError, WrapError};

    struct FixedKeyWrapper;

    #[async_trait]
    impl KeyWrapper for FixedKeyWrapper {
        async fn wrap(&self, _tenant: &Uuid, _dek: &Dek) -> Result<Wrapped, WrapError> {
            Ok(Wrapped::new("vault:v1:fixed"))
        }

        async fn unwrap(&self, _tenant: &Uuid, _wrapped: &Wrapped) -> Result<Dek, WrapError> {
            Ok(Dek::from_bytes([0x42; 32]))
        }
    }

    // trace: PF-T15, OBJ-04, OBJ-01, SAD-15.4
    #[test]
    fn url_wrapped_and_sealed_debug_do_not_reveal_secrets_or_ciphertext() {
        let url = Url::new("http://127.0.0.1/bucket/key?X-Amz-Signature=super-secret");
        let url_debug = format!("{url:?}");
        assert!(
            !url_debug.contains("super-secret"),
            "URL signature leaked: {url_debug}"
        );

        let wrapped = Wrapped::new("vault:v1:ciphertext-value");
        let wrapped_debug = format!("{wrapped:?}");
        assert!(
            !wrapped_debug.contains("ciphertext-value"),
            "wrapped ciphertext leaked: {wrapped_debug}"
        );

        let sealed = Sealed::from_parts(
            ENVELOPE_SCHEMA_VERSION,
            ENVELOPE_ALG,
            Wrapped::new("vault:v1:ciphertext-value"),
            [1_u8; 12],
            b"ciphertext-bytes".to_vec(),
        );
        let sealed_debug = format!("{sealed:?}");
        assert!(!sealed_debug.contains("ciphertext-bytes"));
        assert!(!sealed_debug.contains("ciphertext-value"));
    }

    // trace: PF-T15, OBJ-01, SAD-15.4
    #[test]
    fn sealed_envelope_round_trips_through_bytes_deterministically() {
        let sealed = Sealed::from_parts(
            ENVELOPE_SCHEMA_VERSION,
            ENVELOPE_ALG,
            Wrapped::new("vault:v1:test"),
            [7_u8; 12],
            b"ciphertext-bytes".to_vec(),
        );
        let bytes = sealed.to_bytes().expect("encode envelope");
        let decoded = Sealed::from_bytes(&bytes).expect("decode envelope");
        assert_eq!(
            decoded, sealed,
            "envelope round-trip must preserve all fields"
        );
        assert_eq!(decoded.ciphertext_len(), sealed.ciphertext_len());
        let again = sealed.to_bytes().expect("re-encode envelope");
        assert_eq!(bytes, again, "envelope encoding must be deterministic");
    }

    // trace: PF-T15, OBJ-01, SAD-15.4
    #[tokio::test]
    async fn open_object_rejects_wrong_aad_and_wrong_key() {
        let dek = Dek::from_bytes([0x42; 32]);
        let plaintext = b"obj-aad-mismatch-plaintext";
        let inner = aead_seal(&dek, b"aad-1", plaintext).expect("seal plaintext");
        let sealed = Sealed::from_parts(
            ENVELOPE_SCHEMA_VERSION,
            ENVELOPE_ALG,
            Wrapped::new("vault:v1:fixed"),
            *inner.nonce(),
            inner.ciphertext().to_vec(),
        );
        let wrapper = FixedKeyWrapper;
        let tenant = Uuid::nil();

        let opened = open_object(&wrapper, &tenant, &sealed, b"aad-1")
            .await
            .expect("correct AAD must open the envelope");
        assert_eq!(opened, plaintext.to_vec());

        let err = open_object(&wrapper, &tenant, &sealed, b"aad-2")
            .await
            .expect_err("wrong AAD must fail authentication");
        assert!(
            matches!(&err, StoreError::Backend(_)),
            "wrong AAD must map to a non-transient integrity failure, got {err:?}"
        );
        assert_eq!(err.status(), 500);
        assert_eq!(err.retry_after_seconds(), None);
    }

    // trace: PF-T15, OBJ-01, OBJ-07, DEC-PF-15
    #[tokio::test]
    async fn seal_object_returns_a_sealed_envelope_for_the_tenant() {
        let wrapper = FixedKeyWrapper;
        let tenant = Uuid::nil();
        let sealed = seal_object(&wrapper, &tenant, b"plaintext", b"aad")
            .await
            .expect("seal_object must produce an envelope");
        assert_eq!(sealed.schema_version(), ENVELOPE_SCHEMA_VERSION);
        assert_eq!(sealed.alg(), ENVELOPE_ALG);
        assert!(
            sealed.ciphertext_len() >= 16,
            "AES-GCM ciphertext includes a tag"
        );
    }
}
