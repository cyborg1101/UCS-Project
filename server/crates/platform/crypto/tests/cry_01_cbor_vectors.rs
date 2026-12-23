//! `CRY-01`: `cbor-deterministic/` vectors match byte for byte.
#![allow(clippy::expect_used, clippy::unwrap_used)]

mod common;

use common::{hex_decode, hex_encode, load_cases};
use ums_crypto::cbor_deterministic_reencode;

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
