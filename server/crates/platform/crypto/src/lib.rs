//! `ums-crypto` — deterministic CBOR, COSE, DEK/KEK, and HMAC.
//!
//! Responsibilities (SAD v3.2 §6.5, §15.4; PF plan §5.4):
//! deterministic CBOR (RFC 8949 §4.2.1), `COSE_Sign1` verification with ES256,
//! HKDF-SHA256, HMAC-SHA256 (including constant-time verification), and
//! AES-256-GCM in DEK/KEK form with zeroizing key material.
//!
//! Libraries follow `DEC-PF-01` / ADR-39: `ciborium` + `coset` for CBOR/COSE,
//! `p256` for ES256, `aes-gcm`, `hkdf`, `hmac` and `zeroize`.
//!
//! `CRY-06` (Dart parity matching these vectors) is tracked under `SP-03` /
//! `PF-T24` and is not part of this crate.
#![forbid(unsafe_code)]
#![allow(unused_crate_dependencies)]

mod aead;
mod cbor;
mod cose;
mod error;
mod kdf;

pub use aead::{aead_open, aead_seal, Dek, Sealed};
pub use cbor::{cbor_deterministic_encode, cbor_deterministic_reencode};
pub use cose::{cose_sign1_verify, P256PublicKey, VerifiedPayload};
pub use error::CryptoError;
pub use kdf::{
    hkdf_sha256, hkdf_sha256_expand, hkdf_sha256_extract, hmac_sha256, hmac_sha256_verify,
};
