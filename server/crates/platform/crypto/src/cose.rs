//! `COSE_Sign1` verification with ES256 (RFC 9052, RFC 7638 `kid`).

use coset::{iana, Algorithm, CoseSign1, TaggedCborSerializable};
use p256::ecdsa::signature::Verifier;
use p256::ecdsa::{Signature, VerifyingKey};

use crate::CryptoError;

/// A P-256 public key used to verify ES256 COSE signatures.
#[derive(Debug, Clone)]
pub struct P256PublicKey {
    key: VerifyingKey,
}

impl P256PublicKey {
    /// Build a key from its affine `x` and `y` coordinates (32 bytes each).
    pub fn from_xy(x: &[u8], y: &[u8]) -> Result<Self, CryptoError> {
        if x.len() != 32 || y.len() != 32 {
            return Err(CryptoError::InvalidKey);
        }
        let mut sec1 = Vec::with_capacity(65);
        sec1.push(0x04);
        sec1.extend_from_slice(x);
        sec1.extend_from_slice(y);
        Self::from_sec1_bytes(&sec1)
    }

    /// Build a key from SEC1 encoded bytes.
    pub fn from_sec1_bytes(bytes: &[u8]) -> Result<Self, CryptoError> {
        let key = VerifyingKey::from_sec1_bytes(bytes).map_err(|_| CryptoError::InvalidKey)?;
        Ok(Self { key })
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

/// The protected header must contain exactly `alg` and `kid` (SAD §6.5,
/// `contracts/sync/sync-item.cddl`); no `crit`, content type, IV,
/// countersignature or private/unknown parameter is accepted.
fn protected_header_is_exact(header: &coset::Header) -> bool {
    header.crit.is_empty()
        && header.content_type.is_none()
        && header.iv.is_empty()
        && header.partial_iv.is_empty()
        && header.counter_signatures.is_empty()
        && header.rest.is_empty()
}

/// `contracts/sync/sync-item.cddl` declares the unprotected header empty.
/// Rejecting a non-empty unprotected header prevents unsigned `alg`/`kid`
/// duplicates that are not covered by `Sig_structure`.
fn unprotected_header_is_empty(header: &coset::Header) -> bool {
    header.alg.is_none()
        && header.crit.is_empty()
        && header.content_type.is_none()
        && header.key_id.is_empty()
        && header.iv.is_empty()
        && header.partial_iv.is_empty()
        && header.counter_signatures.is_empty()
        && header.rest.is_empty()
}

/// Verify a tagged `COSE_Sign1` (tag 18) with ES256.
///
/// Check order: structural CBOR/tag (`malformed`), protected `alg` must be
/// ES256 -7 (`unsupported_alg`), protected `kid` must equal `expected_kid`
/// (`wrong_kid`), header placement/shape (`malformed`: protected contains only
/// `alg` and `kid`, unprotected is empty), then the 64-byte `r || s` ECDSA
/// P-256 SHA-256 signature over the COSE `Sig_structure` (`bad_signature`).
pub fn cose_sign1_verify(
    msg: &[u8],
    public_key: &P256PublicKey,
    expected_kid: &[u8],
) -> Result<VerifiedPayload, CryptoError> {
    // `from_tagged_slice` rejects untagged, wrong-tag, truncated and trailing
    // data as well as malformed headers.
    let sign1 = CoseSign1::from_tagged_slice(msg).map_err(|_| CryptoError::Malformed)?;

    match sign1.protected.header.alg {
        Some(Algorithm::Assigned(iana::Algorithm::ES256)) => {}
        _ => return Err(CryptoError::UnsupportedAlg),
    }

    let kid = &sign1.protected.header.key_id;
    if kid.is_empty() || kid.as_slice() != expected_kid {
        return Err(CryptoError::WrongKid);
    }

    if !protected_header_is_exact(&sign1.protected.header)
        || !unprotected_header_is_empty(&sign1.unprotected)
    {
        return Err(CryptoError::Malformed);
    }

    if sign1.payload.is_none() {
        return Err(CryptoError::Malformed);
    }
    let tbs = sign1.tbs_data(&[]);
    let signature =
        Signature::from_slice(&sign1.signature).map_err(|_| CryptoError::BadSignature)?;
    public_key
        .key
        .verify(&tbs, &signature)
        .map_err(|_| CryptoError::BadSignature)?;
    let Some(payload) = sign1.payload else {
        return Err(CryptoError::Malformed);
    };
    Ok(VerifiedPayload { payload })
}
