//! `PID-05`: the 8-byte MAC path uses `ums_crypto::hmac_sha256_verify`
//! semantics (constant time by review + reviewed library; timing is not
//! measured here).
#![allow(clippy::expect_used, clippy::unwrap_used)]

mod common;

use common::{hex_decode, parse_uuid};
use ums_config::Secret;
use ums_crypto::{hmac_sha256, hmac_sha256_verify};
use ums_public_id::{PublicIdCodec, PublicIdError, TenantRef};

const TEST_ONLY_KEY_HEX: &str = "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f";
const TENANT_CODE: &str = "SD";
const TENANT_ID: &str = "019a6f0b-7c31-7d2e-9b41-3f2c8a5d6104";
const CANONICAL_ID: &str = "SDAGNG6C34GF6S5G2BH4WIUXLBAQ2MYH5KWB3VVWO";
const ALPHABET: &[u8; 32] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";

fn alphabet_char(index: u8) -> char {
    char::from(ALPHABET[usize::from(index % 32)])
}

fn alphabet_index(byte: u8) -> u8 {
    u8::try_from(
        ALPHABET
            .iter()
            .position(|candidate| *candidate == byte)
            .expect("alphabet char"),
    )
    .expect("index fits u8")
}

// trace: PF-T05, PID-05, SAD-12.3-AC-039
#[test]
fn pid_05_mac_verification_is_constant_time_path() {
    // Timing is NOT measured here. The constant-time guarantee is by review
    // (code inspection + use of `ums_crypto::hmac_sha256_verify`, which uses
    // `subtle`'s constant-time equality) and the MAC mutation checks below.
    let key = Secret::new(hex_decode(TEST_ONLY_KEY_HEX));
    let codec = PublicIdCodec::new(Secret::new(hex_decode(TEST_ONLY_KEY_HEX)));
    let tenant = TenantRef::new(TENANT_CODE, parse_uuid(TENANT_ID)).expect("valid fixture tenant");
    let entity = parse_uuid(TENANT_ID);

    // Positive control: the canonical fixture decodes for its tenant.
    assert_eq!(
        codec.decode(&tenant, CANONICAL_ID),
        Ok(entity),
        "canonical fixture id must decode for its tenant"
    );
    assert_eq!(CANONICAL_ID.chars().count(), 41);

    // Every single MAC character changed to another valid base32 character
    // that produces different bytes must fail as CrossTenant. The final MAC
    // character carries 1 unused tail bit; keep its tail bit zero so the
    // failure is the MAC mismatch, not non_canonical_padding.
    for offset in 0..13_usize {
        let index = 28 + offset;
        let original = CANONICAL_ID.as_bytes()[index];
        let value = alphabet_index(original);
        let replacement = if offset == 12 {
            alphabet_char(value ^ 0b10)
        } else {
            alphabet_char(value ^ 0b01)
        };
        assert_ne!(char::from(original), replacement);
        let mut chars: Vec<char> = CANONICAL_ID.chars().collect();
        chars[index] = replacement;
        let mutated: String = chars.into_iter().collect();
        assert_eq!(mutated.chars().count(), 41);
        assert_eq!(
            codec.decode(&tenant, &mutated),
            Err(PublicIdError::CrossTenant),
            "flipping MAC character at index {index} must return cross_tenant"
        );
    }

    // `ums_crypto::hmac_sha256_verify` accepts the correct 8-byte prefix of
    // HMAC-SHA256(key, tenant_id || id) and rejects a 1-bit-flipped prefix.
    let mut input = Vec::with_capacity(32);
    input.extend_from_slice(entity.as_bytes());
    input.extend_from_slice(entity.as_bytes());
    let full_mac = hmac_sha256(&key, &input);
    let prefix = &full_mac[..8];
    assert!(
        hmac_sha256_verify(&key, &input, prefix),
        "correct 8-byte hmac8 prefix must verify"
    );
    let mut flipped = [0_u8; 8];
    flipped.copy_from_slice(prefix);
    flipped[0] ^= 0x01;
    assert!(
        !hmac_sha256_verify(&key, &input, &flipped),
        "1-bit-flipped hmac8 prefix must be rejected"
    );
}
