//! `ums-public-id` — the public identifier `{tenantCode}{base32(UUIDv7)}{hmac8}`.
//!
//! Wire format (SAD v3.2 §12.3 rule 3 / AC-039, §15.10 / TD-07; `DEC-08`
//! approved 2026-12-16; product-owner wire-format decision of 2026-12-23,
//! `docs/where_we_are/others/decisions/public-id-wire-format-2026-12-23.md`):
//!
//! * `tenantCode` — two uppercase ASCII letters (`A`–`Z`).
//! * UUID segment — 26 uppercase RFC 4648 base32 characters for the raw 16
//!   entity UUID bytes, no padding; the 2 unused tail bits must be zero.
//! * `hmac8` — the first 8 bytes of
//!   `HMAC-SHA256(platform_key, tenant_id || entity_id)`, where the HMAC input
//!   is the raw 16 tenant UUID bytes followed by the raw 16 entity UUID bytes
//!   (no separators, no version prefix), rendered as 13 uppercase RFC 4648
//!   base32 characters, no padding; the 1 unused tail bit must be zero.
//!
//! The full identifier is therefore 41 characters. The platform key is not
//! rotatable (`TD-07`). `decode` recomputes `hmac8` with the caller's tenant
//! and compares it in constant time (`ums_crypto::hmac_sha256_verify`); any
//! mismatch is `CrossTenant`, mapped by the caller to HTTP 403 and a
//! `SECURITY.CROSS_TENANT_ACCESS` audit record.
#![forbid(unsafe_code)]
#![allow(unused_crate_dependencies)]

use std::fmt;

use ums_config::Secret;
use ums_crypto::{hmac_sha256, hmac_sha256_verify};
use uuid::Uuid;

const ID_LEN: usize = 41;
const TENANT_CODE_LEN: usize = 2;
const UUID_SEGMENT_START: usize = 2;
const UUID_SEGMENT_END: usize = 28;
const MAC_SEGMENT_START: usize = 28;
const MAC_SEGMENT_END: usize = 41;
const ALPHABET: &[u8; 32] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";

fn is_uppercase_ascii_letter(byte: u8) -> bool {
    byte.is_ascii_uppercase()
}

fn base32_value(byte: u8) -> Option<u8> {
    match byte {
        b'A'..=b'Z' => Some(byte - b'A'),
        b'2'..=b'7' => Some(byte - b'2' + 26),
        _ => None,
    }
}

/// Encode `bytes` as uppercase RFC 4648 base32 without padding.
///
/// 16 bytes render as 26 characters (2 zero tail bits) and 8 bytes as 13
/// characters (1 zero tail bit), matching the wire format.
fn encode_base32(bytes: &[u8], out: &mut String) {
    let mut buffer: u32 = 0;
    let mut bits: u32 = 0;
    for &byte in bytes {
        buffer = (buffer << 8) | u32::from(byte);
        bits += 8;
        while bits >= 5 {
            bits -= 5;
            let index = usize::from(((buffer >> bits) & 0x1f) as u8);
            out.push(char::from(ALPHABET[index]));
        }
    }
    if bits > 0 {
        let index = usize::from(((buffer << (5 - bits)) & 0x1f) as u8);
        out.push(char::from(ALPHABET[index]));
    }
}

/// Decode a fixed-length segment strictly (RFC 4648, uppercase, no padding).
///
/// Rejects any character outside `A`–`Z` `2`–`7` (`BadBase32Char`) and any
/// non-zero unused tail bits (`NonCanonicalPadding`), so each byte string has
/// exactly one canonical spelling (`ISSUE-014`).
fn decode_base32(segment: &[u8], out: &mut [u8]) -> Result<(), PublicIdError> {
    let total_bits = segment.len() * 5;
    let out_bits = out.len() * 8;
    if total_bits < out_bits {
        return Err(PublicIdError::BadLength);
    }
    let unused = u32::try_from(total_bits - out_bits).map_err(|_| PublicIdError::BadLength)?;
    let mut buffer: u32 = 0;
    let mut bits: u32 = 0;
    let mut index = 0;
    for &byte in segment {
        let value = base32_value(byte).ok_or(PublicIdError::BadBase32Char)?;
        buffer = (buffer << 5) | u32::from(value);
        bits += 5;
        while bits >= 8 {
            bits -= 8;
            if index < out.len() {
                out[index] = ((buffer >> bits) & 0xff) as u8;
                index += 1;
            }
        }
    }
    if index != out.len() {
        return Err(PublicIdError::BadLength);
    }
    if bits != unused {
        return Err(PublicIdError::BadLength);
    }
    if unused > 0 && (buffer & ((1_u32 << unused) - 1)) != 0 {
        return Err(PublicIdError::NonCanonicalPadding);
    }
    Ok(())
}

fn hmac_input(tenant_id: &[u8; 16], entity_id: &[u8; 16]) -> [u8; 32] {
    let mut input = [0_u8; 32];
    input[..16].copy_from_slice(tenant_id);
    input[16..].copy_from_slice(entity_id);
    input
}

/// A tenant identity used to mint and verify public identifiers.
#[derive(Debug, Clone)]
pub struct TenantRef {
    code: String,
    id: Uuid,
}

impl TenantRef {
    /// Build a tenant reference from its two-letter registry code and id.
    ///
    /// The code must be exactly two uppercase ASCII letters (`A`–`Z`); any
    /// other value is rejected with [`PublicIdError::BadTenantCode`].
    pub fn new(code: &str, id: Uuid) -> Result<Self, PublicIdError> {
        let bytes = code.as_bytes();
        if bytes.len() != TENANT_CODE_LEN || !bytes.iter().copied().all(is_uppercase_ascii_letter) {
            return Err(PublicIdError::BadTenantCode);
        }
        Ok(Self {
            code: code.to_owned(),
            id,
        })
    }

    /// The two-letter uppercase tenant code.
    #[must_use]
    pub fn code(&self) -> &str {
        &self.code
    }

    /// The tenant UUID.
    #[must_use]
    pub fn id(&self) -> Uuid {
        self.id
    }
}

/// A canonical 41-character public identifier.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PublicId(String);

impl PublicId {
    /// The identifier as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for PublicId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Encode and decode public identifiers with the platform HMAC key.
///
/// Deliberately no `Debug`, `Clone`, `Display` or `Serialize` (`CFG-07`: the
/// wrapped key is secret material).
#[allow(missing_debug_implementations)]
pub struct PublicIdCodec {
    key: Secret<Vec<u8>>,
}

impl PublicIdCodec {
    /// Wrap the non-rotatable platform key (`TD-07`).
    #[must_use]
    pub fn new(key: Secret<Vec<u8>>) -> Self {
        Self { key }
    }

    /// Encode `id` for `tenant`.
    ///
    /// Returns `{tenantCode}{base32(UUID)}{base32(hmac8)}`, always 41
    /// characters, with zero tail bits in both base32 segments.
    #[must_use]
    pub fn encode(&self, tenant: &TenantRef, id: Uuid) -> PublicId {
        let entity = *id.as_bytes();
        let mac = hmac_sha256(&self.key, &hmac_input(tenant.id().as_bytes(), &entity));
        let mut out = String::with_capacity(ID_LEN);
        out.push_str(tenant.code());
        encode_base32(&entity, &mut out);
        encode_base32(&mac[..8], &mut out);
        PublicId(out)
    }

    /// Decode `s` for `tenant`, returning the entity UUID.
    ///
    /// Validation order matches the reference decoder: length, tenant code
    /// characters, UUID segment, MAC segment character/canonicality checks,
    /// tenant code match, then constant-time `hmac8` verification. A valid
    /// identifier minted for another tenant (or a MAC mismatch) returns
    /// [`PublicIdError::CrossTenant`].
    pub fn decode(&self, tenant: &TenantRef, s: &str) -> Result<Uuid, PublicIdError> {
        let bytes = s.as_bytes();
        if bytes.len() != ID_LEN {
            return Err(PublicIdError::BadLength);
        }
        let code = &bytes[..TENANT_CODE_LEN];
        if !code.iter().copied().all(is_uppercase_ascii_letter) {
            return Err(PublicIdError::BadTenantCode);
        }
        let mut uuid_bytes = [0_u8; 16];
        decode_base32(
            &bytes[UUID_SEGMENT_START..UUID_SEGMENT_END],
            &mut uuid_bytes,
        )?;
        let mut mac_bytes = [0_u8; 8];
        decode_base32(&bytes[MAC_SEGMENT_START..MAC_SEGMENT_END], &mut mac_bytes)?;
        if code != tenant.code().as_bytes() {
            return Err(PublicIdError::CrossTenant);
        }
        if !hmac_sha256_verify(
            &self.key,
            &hmac_input(tenant.id().as_bytes(), &uuid_bytes),
            &mac_bytes,
        ) {
            return Err(PublicIdError::CrossTenant);
        }
        Ok(Uuid::from_bytes(uuid_bytes))
    }
}

/// Public identifier failure modes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PublicIdError {
    /// The identifier is not exactly 41 characters.
    BadLength,
    /// The two-letter tenant code is not two uppercase ASCII letters.
    BadTenantCode,
    /// A base32 segment contains a character outside `A`–`Z` `2`–`7`.
    BadBase32Char,
    /// Unused tail bits in a base32 segment are non-zero (non-canonical).
    NonCanonicalPadding,
    /// The identifier's tenant code or MAC does not match the caller's tenant.
    CrossTenant,
}

impl PublicIdError {
    /// The stable contract error code (`contracts/test-vectors/public-id`).
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::BadLength => "bad_length",
            Self::BadTenantCode => "bad_tenant_code",
            Self::BadBase32Char => "bad_base32_char",
            Self::NonCanonicalPadding => "non_canonical_padding",
            Self::CrossTenant => "cross_tenant",
        }
    }
}

impl fmt::Display for PublicIdError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::BadLength => "public identifier has the wrong length",
            Self::BadTenantCode => "tenant code must be two uppercase ASCII letters",
            Self::BadBase32Char => "public identifier contains a non-base32 character",
            Self::NonCanonicalPadding => "public identifier has non-zero unused tail bits",
            Self::CrossTenant => "public identifier does not belong to this tenant",
        })
    }
}

impl std::error::Error for PublicIdError {}

/// HTTP status the upper layer returns for [`PublicIdError::CrossTenant`].
pub const HTTP_STATUS: u16 = 403;

/// Audit code recorded for [`PublicIdError::CrossTenant`].
pub const AUDIT_CODE: &str = "SECURITY.CROSS_TENANT_ACCESS";

/// HTTP status for a cross-tenant identifier failure (AC-039).
#[must_use]
pub const fn http_status() -> u16 {
    HTTP_STATUS
}

/// Audit code for a cross-tenant identifier failure (AC-039).
#[must_use]
pub const fn audit_code() -> &'static str {
    AUDIT_CODE
}
