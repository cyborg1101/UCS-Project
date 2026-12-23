//! HMAC-SHA256 and HKDF-SHA256 (RFC 2104, RFC 4231, RFC 5869).

use hkdf::Hkdf;
use hmac::{Hmac, Mac};
use sha2::Sha256;
use subtle::ConstantTimeEq;
use ums_config::Secret;
use zeroize::Zeroize;

use crate::CryptoError;

type HmacSha256 = Hmac<Sha256>;

/// Compute HMAC-SHA256.
///
/// HMAC accepts a key of any length; the `Err` arm of `new_from_slice` is
/// unreachable for `HmacSha256`, and returning zeros avoids a panic in
/// production if the implementation ever changes.
#[must_use]
pub fn hmac_sha256(key: &Secret<Vec<u8>>, data: &[u8]) -> [u8; 32] {
    let Ok(mut mac) = <HmacSha256 as Mac>::new_from_slice(key.expose()) else {
        return [0_u8; 32];
    };
    mac.update(data);
    let bytes = mac.finalize().into_bytes();
    let mut out = [0_u8; 32];
    out.copy_from_slice(&bytes);
    out
}

/// Verify a full or truncated-left HMAC-SHA256 tag in constant time.
///
/// `tag` must be 1..=32 bytes; an empty or longer tag is rejected. A shorter
/// tag (for example `hmac8`) is compared against the same-length prefix of
/// the computed MAC.
#[must_use]
pub fn hmac_sha256_verify(key: &Secret<Vec<u8>>, data: &[u8], tag: &[u8]) -> bool {
    if tag.is_empty() || tag.len() > 32 {
        return false;
    }
    let expected = hmac_sha256(key, data);
    bool::from(expected[..tag.len()].ct_eq(tag))
}

/// HKDF-SHA256 extract step (RFC 5869 §2.2).
///
/// An empty `salt` is treated as the RFC's default of HashLen zero bytes.
#[must_use]
pub fn hkdf_sha256_extract(salt: &[u8], ikm: &Secret<Vec<u8>>) -> Secret<[u8; 32]> {
    let salt_option = (!salt.is_empty()).then_some(salt);
    let (mut prk, _) = Hkdf::<Sha256>::extract(salt_option, ikm.expose());
    let mut out = [0_u8; 32];
    out.copy_from_slice(prk.as_slice());
    prk[..].zeroize();
    Secret::new(out)
}

/// HKDF-SHA256 expand step (RFC 5869 §2.3).
///
/// `out` may be at most `255 * 32` bytes; longer outputs are rejected with
/// [`CryptoError::InvalidKey`].
pub fn hkdf_sha256_expand(
    prk: &Secret<[u8; 32]>,
    info: &[u8],
    out: &mut [u8],
) -> Result<(), CryptoError> {
    let hkdf = Hkdf::<Sha256>::from_prk(prk.expose()).map_err(|_| CryptoError::InvalidKey)?;
    hkdf.expand(info, out).map_err(|_| CryptoError::InvalidKey)
}

/// Derive a 32-byte key with HKDF-SHA256 (extract then expand).
pub fn hkdf_sha256(
    ikm: &Secret<Vec<u8>>,
    salt: &[u8],
    info: &[u8],
) -> Result<Secret<[u8; 32]>, CryptoError> {
    let prk = hkdf_sha256_extract(salt, ikm);
    let mut out = [0_u8; 32];
    if let Err(err) = hkdf_sha256_expand(&prk, info, &mut out) {
        out.zeroize();
        return Err(err);
    }
    Ok(Secret::new(out))
}
