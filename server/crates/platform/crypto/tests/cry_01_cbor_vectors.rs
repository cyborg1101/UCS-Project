//! `CRY-01`: `cbor-deterministic/` vectors match byte for byte.
#![allow(clippy::expect_used, clippy::unwrap_used)]

mod common;

use common::{hex_decode, hex_encode, load_cases};
use ums_crypto::{cbor_deterministic_reencode, CryptoError};

// trace: PF-T04, CRY-01, SAD-6.5
#[test]
fn cry_01_cbor_deterministic_vectors_match_byte_for_byte() {
    let cases = load_cases("cbor-deterministic");
    assert_eq!(cases.len(), 11, "cbor-deterministic must carry 11 cases");
    let mut failures: Vec<String> = Vec::new();
    for case in &cases {
        let id = case
            .get("id")
            .and_then(serde_json::Value::as_str)
            .expect("case id");
        let input = hex_decode(
            case.get("input_cbor_hex")
                .and_then(serde_json::Value::as_str)
                .expect("input_cbor_hex"),
        );
        let want = case
            .pointer("/expect/cbor_hex")
            .and_then(serde_json::Value::as_str)
            .expect("expect.cbor_hex");
        match cbor_deterministic_reencode(&input) {
            Ok(actual) => {
                let got = hex_encode(&actual);
                if got != want {
                    failures.push(format!("{id}: expected {want}, got {got}"));
                }
            }
            Err(err) => failures.push(format!("{id}: expected {want}, got error {}", err.code())),
        }
    }
    assert!(
        failures.is_empty(),
        "CRY-01 vector failures:\n{}",
        failures.join("\n")
    );
}

// trace: PF-T04, CRY-01, RFC-8949-4.2.1
#[test]
fn cbor_rejects_undefined_and_canonicalises_non_minimal_null() {
    // `ciborium` conflates undefined and null; the pre-scan must keep them
    // distinct by refusing undefined instead of silently re-encoding it as
    // `f6`.
    assert_eq!(cbor_deterministic_reencode(&[0xf6]), Ok(vec![0xf6]));
    assert_eq!(
        cbor_deterministic_reencode(&[0xf7]),
        Err(CryptoError::Malformed)
    );
    assert_eq!(
        cbor_deterministic_reencode(&[0xf8, 0x17]),
        Err(CryptoError::Malformed)
    );
    assert_eq!(
        cbor_deterministic_reencode(&[0x82, 0xf6, 0xf7]),
        Err(CryptoError::Malformed)
    );
    // A byte string that happens to contain 0xf7 must pass through unchanged.
    assert_eq!(
        cbor_deterministic_reencode(&[0x41, 0xf7]),
        Ok(vec![0x41, 0xf7])
    );
    // Non-minimal simple encoding of null canonicalises to `f6`.
    assert_eq!(cbor_deterministic_reencode(&[0xf8, 0x16]), Ok(vec![0xf6]));
}
