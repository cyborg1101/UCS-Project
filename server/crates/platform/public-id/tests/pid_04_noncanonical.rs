//! `PID-04`: non-canonical encodings (case, padding, length) are rejected.
#![allow(clippy::expect_used, clippy::unwrap_used)]

mod common;

use common::{hex_decode, parse_uuid};
use proptest::prelude::*;
use ums_config::Secret;
use ums_public_id::{PublicIdCodec, PublicIdError, TenantRef};
use uuid::Uuid;

// TEST-ONLY fixture key/values from contracts/test-vectors/public-id/cases.json.
const TEST_ONLY_KEY_HEX: &str = "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f";
const TENANT_CODE: &str = "SD";
const TENANT_ID: &str = "019a6f0b-7c31-7d2e-9b41-3f2c8a5d6104";
const CANONICAL_ID: &str = "SDAGNG6C34GF6S5G2BH4WIUXLBAQ2MYH5KWB3VVWO";
const ZERO_UUID_ID: &str = "SDAAAAAAAAABYABAAAAAAAAAAAAAKG6RWVCLBP4KC";
const ZERO_UUID: &str = "00000000-0000-7000-8000-000000000000";

const ALPHABET: &[u8; 32] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";

fn codec() -> PublicIdCodec {
    PublicIdCodec::new(Secret::new(hex_decode(TEST_ONLY_KEY_HEX)))
}

fn tenant() -> TenantRef {
    TenantRef::new(TENANT_CODE, parse_uuid(TENANT_ID)).expect("valid fixture tenant")
}

fn decode_result(
    codec: &PublicIdCodec,
    tenant: &TenantRef,
    text: &str,
) -> Result<Uuid, &'static str> {
    codec.decode(tenant, text).map_err(|err| err.code())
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

fn alphabet_char(index: u8) -> char {
    char::from(ALPHABET[usize::from(index)])
}

/// Set both unused tail bits of the final UUID-segment character (26 chars =
/// 130 bits for 128 bits of UUID).
fn set_uuid_tail_bits(segment: &str) -> String {
    let mut chars: Vec<char> = segment.chars().collect();
    assert_eq!(chars.len(), 26, "UUID segment is 26 base32 chars");
    let last = alphabet_index(u8::try_from(chars[25]).expect("ascii"));
    chars[25] = alphabet_char((last & !0b11) | 0b11);
    chars.into_iter().collect()
}

/// Set the single unused tail bit of the final MAC-segment character (13
/// chars = 65 bits for 64 bits of `hmac8`).
fn set_mac_tail_bit(segment: &str) -> String {
    let mut chars: Vec<char> = segment.chars().collect();
    assert_eq!(chars.len(), 13, "MAC segment is 13 base32 chars");
    let last = alphabet_index(u8::try_from(chars[12]).expect("ascii"));
    chars[12] = alphabet_char((last & !0b1) | 0b1);
    chars.into_iter().collect()
}

fn replace_at(id: &str, index: usize, replacement: char) -> String {
    let mut chars: Vec<char> = id.chars().collect();
    chars[index] = replacement;
    chars.into_iter().collect()
}

// trace: PF-T05, PID-04, SAD-12.3-AC-039
#[test]
fn pid_04_rejects_bad_length_and_tenant_code() {
    let codec = codec();
    let tenant = tenant();

    // Positive control: the canonical fixture decodes.
    assert_eq!(
        decode_result(&codec, &tenant, CANONICAL_ID),
        Ok(parse_uuid(TENANT_ID)),
        "canonical fixture id must decode for its tenant"
    );

    let short: String = CANONICAL_ID.chars().take(40).collect();
    assert_eq!(short.chars().count(), 40);
    assert_eq!(
        decode_result(&codec, &tenant, &short),
        Err("bad_length"),
        "a 40-character id must be rejected as bad_length"
    );

    let long = format!("{CANONICAL_ID}Q");
    assert_eq!(long.chars().count(), 42);
    assert_eq!(
        decode_result(&codec, &tenant, &long),
        Err("bad_length"),
        "a 42-character id must be rejected as bad_length"
    );

    let lowercase_code = format!("sd{}", &CANONICAL_ID[2..]);
    assert_eq!(lowercase_code.chars().count(), 41);
    assert_eq!(
        decode_result(&codec, &tenant, &lowercase_code),
        Err("bad_tenant_code"),
        "a lowercase tenant code must be rejected as bad_tenant_code"
    );

    // TenantRef::new applies the same two-uppercase-ASCII-letter rule.
    let id = parse_uuid(TENANT_ID);
    assert!(
        TenantRef::new("SD", id).is_ok(),
        "SD is a valid tenant code"
    );
    for invalid in ["", "S", "SDX", "sd", "S1", "1D", "S ", "SÉ", "ÄD"] {
        let result = TenantRef::new(invalid, id);
        let code = result.err().map(|err| err.code());
        assert_eq!(
            code,
            Some("bad_tenant_code"),
            "TenantRef::new({invalid:?}) must reject with bad_tenant_code"
        );
    }
}

// trace: PF-T05, PID-04, SAD-12.3-AC-039
#[test]
fn pid_04_rejects_bad_base32_characters() {
    let codec = codec();
    let tenant = tenant();

    // Positive control: the canonical fixture decodes.
    assert_eq!(
        decode_result(&codec, &tenant, CANONICAL_ID),
        Ok(parse_uuid(TENANT_ID)),
        "canonical fixture id must decode for its tenant"
    );

    let lowercase_uuid_segment = format!(
        "{}{}{}",
        &CANONICAL_ID[..2],
        CANONICAL_ID[2..28].to_lowercase(),
        &CANONICAL_ID[28..]
    );
    assert_eq!(lowercase_uuid_segment.chars().count(), 41);
    assert_eq!(
        decode_result(&codec, &tenant, &lowercase_uuid_segment),
        Err("bad_base32_char"),
        "lowercase base32 characters in the UUID segment must be rejected"
    );

    let lowercase_mac_segment = format!(
        "{}{}",
        &CANONICAL_ID[..28],
        CANONICAL_ID[28..].to_lowercase()
    );
    assert_eq!(lowercase_mac_segment.chars().count(), 41);
    assert_eq!(
        decode_result(&codec, &tenant, &lowercase_mac_segment),
        Err("bad_base32_char"),
        "lowercase base32 characters in the MAC segment must be rejected"
    );

    for bad in ['0', '1', '8', '=', ' ', '-', '_', '/', 'a', 'z'] {
        for index in [2_usize, 27, 28, 40] {
            let mutated = replace_at(CANONICAL_ID, index, bad);
            assert_eq!(mutated.chars().count(), 41);
            assert_eq!(
                decode_result(&codec, &tenant, &mutated),
                Err("bad_base32_char"),
                "character {bad:?} at index {index} must be rejected as bad_base32_char"
            );
        }
    }
}

// trace: PF-T05, PID-04, SAD-12.3-AC-039
#[test]
fn pid_04_rejects_noncanonical_tail_bits() {
    let codec = codec();
    let tenant = tenant();

    // Positive control: the canonical zero-UUID fixture decodes.
    assert_eq!(
        decode_result(&codec, &tenant, ZERO_UUID_ID),
        Ok(parse_uuid(ZERO_UUID)),
        "canonical zero-uuid id must decode for its tenant"
    );
    assert_eq!(CANONICAL_ID.chars().count(), 41);
    assert_eq!(ZERO_UUID_ID.chars().count(), 41);

    // UUID segment: 2 unused tail bits in the last of 26 base32 chars.
    let uuid_segment = &CANONICAL_ID[2..28];
    let bad_uuid_segment = set_uuid_tail_bits(uuid_segment);
    assert_eq!(bad_uuid_segment.chars().count(), 26);
    assert_ne!(bad_uuid_segment, uuid_segment);
    assert_eq!(
        bad_uuid_segment[..25],
        uuid_segment[..25],
        "only the last character of the UUID segment may change"
    );
    assert!(
        bad_uuid_segment
            .chars()
            .all(|c| ALPHABET.contains(&u8::try_from(c).expect("ascii"))),
        "mutated UUID segment must stay in the base32 alphabet"
    );
    let bad_uuid_tail = format!(
        "{}{}{}",
        &CANONICAL_ID[..2],
        bad_uuid_segment,
        &CANONICAL_ID[28..]
    );
    assert_eq!(bad_uuid_tail.chars().count(), 41);
    assert_eq!(
        decode_result(&codec, &tenant, &bad_uuid_tail),
        Err("non_canonical_padding"),
        "non-zero unused tail bits in the UUID segment must be rejected"
    );

    // MAC segment: 1 unused tail bit in the last of 13 base32 chars.
    let mac_segment = &CANONICAL_ID[28..41];
    let bad_mac_segment = set_mac_tail_bit(mac_segment);
    assert_eq!(bad_mac_segment.chars().count(), 13);
    assert_ne!(bad_mac_segment, mac_segment);
    assert_eq!(
        bad_mac_segment[..12],
        mac_segment[..12],
        "only the last character of the MAC segment may change"
    );
    assert!(
        bad_mac_segment
            .chars()
            .all(|c| ALPHABET.contains(&u8::try_from(c).expect("ascii"))),
        "mutated MAC segment must stay in the base32 alphabet"
    );
    let bad_mac_tail = format!("{}{}", &CANONICAL_ID[..28], bad_mac_segment);
    assert_eq!(bad_mac_tail.chars().count(), 41);
    assert_eq!(
        decode_result(&codec, &tenant, &bad_mac_tail),
        Err("non_canonical_padding"),
        "a non-zero unused tail bit in the MAC segment must be rejected"
    );
}

proptest! {
    // trace: PF-T05, PID-04, SAD-12.3-AC-039
    #[test]
    fn pid_04_mutated_valid_id_is_rejected(
        code in "[A-Z]{2}",
        tenant_bytes in proptest::array::uniform16(any::<u8>()),
        entity_bytes in proptest::array::uniform16(any::<u8>()),
        index in 2_usize..41,
        replacement_index in 0_u8..32,
    ) {
        let codec = PublicIdCodec::new(Secret::new((0_u8..32).collect::<Vec<u8>>()));
        let tenant = TenantRef::new(&code, Uuid::from_bytes(tenant_bytes))
            .expect("valid two-letter tenant code");
        let entity = Uuid::from_bytes(entity_bytes);

        let encoded = codec.encode(&tenant, entity);
        prop_assert_eq!(
            encoded.as_str().len(),
            41,
            "encoded id {:?} must be 41 chars",
            encoded.as_str()
        );
        prop_assert_eq!(
            codec.decode(&tenant, encoded.as_str()),
            Ok(entity),
            "unchanged valid id must decode; encoded was {:?}",
            encoded.as_str()
        );

        let mut bytes = encoded.as_str().as_bytes().to_vec();
        let original = bytes[index];
        let candidate = ALPHABET[usize::from(replacement_index)];
        bytes[index] = if candidate == original {
            ALPHABET[(usize::from(replacement_index) + 1) % 32]
        } else {
            candidate
        };
        let mutated = String::from_utf8(bytes).expect("base32 is ASCII");
        prop_assert_ne!(mutated.as_str(), encoded.as_str());
        prop_assert_eq!(mutated.len(), 41);

        let result = codec.decode(&tenant, &mutated);
        prop_assert!(
            result.is_err(),
            "mutating valid base32 char at index {index} of {:?} to {:?} must not decode; got {result:?}",
            encoded.as_str(),
            mutated
        );
    }
}

// trace: PF-T05, PID-04, SAD-12.3-AC-039
#[test]
fn pid_04_error_codes_are_stable() {
    // Positive control so the code table cannot pass on the RED stub.
    assert_eq!(
        decode_result(&codec(), &tenant(), CANONICAL_ID),
        Ok(parse_uuid(TENANT_ID)),
        "canonical fixture id must decode for its tenant"
    );
    // The exact contract strings from contracts/test-vectors/public-id/cases.json.
    let cases = [
        (PublicIdError::BadLength, "bad_length"),
        (PublicIdError::BadTenantCode, "bad_tenant_code"),
        (PublicIdError::BadBase32Char, "bad_base32_char"),
        (PublicIdError::NonCanonicalPadding, "non_canonical_padding"),
        (PublicIdError::CrossTenant, "cross_tenant"),
    ];
    for (err, code) in cases {
        assert_eq!(err.code(), code);
    }
}
