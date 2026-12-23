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
//!
//! **RED STUB (PF-T05):** this commit adds only the public API shape and the
//! failing acceptance tests (`PID-01..PID-05`). `TenantRef::new`,
//! `PublicIdCodec::encode` and `PublicIdCodec::decode` are deliberate
//! placeholders; the real behaviour arrives in the green commit.
#![forbid(unsafe_code)]
#![allow(unused_crate_dependencies)]

use std::fmt;

use ums_config::Secret;
use uuid::Uuid;

/// A tenant identity used to mint and verify public identifiers.
#[derive(Debug, Clone)]
pub struct TenantRef {
    code: String,
    id: Uuid,
}

impl TenantRef {
    /// Build a tenant reference from its two-letter registry code and id.
    ///
    /// RED stub: accepts any code. The green commit rejects anything other
    /// than two uppercase ASCII letters with [`PublicIdError::BadTenantCode`].
    pub fn new(code: &str, id: Uuid) -> Result<Self, PublicIdError> {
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
    /// RED stub: returns an empty placeholder. The green commit returns the
    /// canonical 41-character identifier.
    #[must_use]
    pub fn encode(&self, tenant: &TenantRef, id: Uuid) -> PublicId {
        let _ = (&self.key, tenant, id);
        PublicId(String::new())
    }

    /// Decode `s` for `tenant`, returning the entity UUID.
    ///
    /// RED stub: always fails with [`PublicIdError::CrossTenant`]. The green
    /// commit validates length, tenant code, base32 characters and canonical
    /// tail bits, then verifies `hmac8` in constant time.
    pub fn decode(&self, tenant: &TenantRef, s: &str) -> Result<Uuid, PublicIdError> {
        let _ = (&self.key, tenant, s);
        Err(PublicIdError::CrossTenant)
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
