//! `CRY-03`: `cose-sign1/` vectors: valid signature accepted; one modified
//! byte, a wrong `kid`, or a non-ES256 `alg` rejected.
#![allow(clippy::expect_used, clippy::unwrap_used)]

mod common;

use common::{hex_decode, hex_encode, load_cases};
use serde_json::Value;
use ums_crypto::{cose_sign1_verify, CryptoError, P256PublicKey};

// trace: PF-T04, CRY-03, SAD-6.5
#[test]
fn cry_03_cose_sign1_vectors_match_expected_payload_or_error() {
    let cases = load_cases("cose-sign1");
    assert_eq!(cases.len(), 11, "cose-sign1 must carry 11 cases");
    let mut failures: Vec<String> = Vec::new();

    for case in &cases {
        let id = case.get("id").and_then(Value::as_str).expect("case id");
        let message = hex_decode(
            case.get("message_hex")
                .and_then(Value::as_str)
                .expect("message_hex"),
        );
        let x = hex_decode(
            case.pointer("/public_key/x_hex")
                .and_then(Value::as_str)
                .expect("public_key.x_hex"),
        );
        let y = hex_decode(
            case.pointer("/public_key/y_hex")
                .and_then(Value::as_str)
                .expect("public_key.y_hex"),
        );
        let expected_kid = case
            .get("expected_kid")
            .and_then(Value::as_str)
            .expect("expected_kid")
            .as_bytes();

        let key = match P256PublicKey::from_xy(&x, &y) {
            Ok(key) => key,
            Err(err) => {
                failures.push(format!("{id}: public key rejected: {}", err.code()));
                continue;
            }
        };
        let result = cose_sign1_verify(&message, &key, expected_kid);

        if let Some(expected_error) = case.pointer("/expect/error").and_then(Value::as_str) {
            match result {
                Err(err) if err.code() == expected_error => {}
                Err(err) => failures.push(format!(
                    "{id}: expected error `{expected_error}`, got `{}`",
                    err.code()
                )),
                Ok(_) => failures.push(format!(
                    "{id}: expected error `{expected_error}`, got a payload"
                )),
            }
        } else {
            let want = case
                .pointer("/expect/payload_hex")
                .and_then(Value::as_str)
                .expect("expect.payload_hex");
            match result {
                Ok(payload) => {
                    let got = hex_encode(payload.as_bytes());
                    if got != want {
                        failures.push(format!("{id}: payload expected {want}, got {got}"));
                    }
                }
                Err(err) => failures.push(format!(
                    "{id}: expected payload {want}, got error `{}`",
                    err.code()
                )),
            }
        }
    }

    assert!(
        failures.is_empty(),
        "CRY-03 vector failures:\n{}",
        failures.join("\n")
    );
}

// trace: PF-T04, CRY-03, RFC-9052
#[test]
fn cose_sign1_rejects_unprotected_header_and_trailing_bytes() {
    let cases = load_cases("cose-sign1");
    let valid = cases
        .iter()
        .find(|case| case["id"] == "cose-sign1-valid-paper")
        .expect("valid-paper vector");
    let message = hex_decode(valid["message_hex"].as_str().expect("message_hex"));
    let x = hex_decode(
        valid
            .pointer("/public_key/x_hex")
            .and_then(Value::as_str)
            .expect("x_hex"),
    );
    let y = hex_decode(
        valid
            .pointer("/public_key/y_hex")
            .and_then(Value::as_str)
            .expect("y_hex"),
    );
    let expected_kid = valid["expected_kid"].as_str().expect("expected_kid");
    let key = P256PublicKey::from_xy(&x, &y).expect("public key");
    assert!(cose_sign1_verify(&message, &key, expected_kid.as_bytes()).is_ok());

    // The valid message has protected bstr (head at 2..4, length 0x31) then an
    // empty unprotected map `a0` at offset 4 + 0x31 = 53.
    let unprotected_at = 4 + 0x31;
    assert_eq!(message[unprotected_at], 0xa0);
    let mut with_unprotected_alg = Vec::with_capacity(message.len() + 2);
    with_unprotected_alg.extend_from_slice(&message[..unprotected_at]);
    // `{1: -7}` in the unsigned unprotected header: signature bytes still
    // verify over protected + payload, so only an explicit placement check
    // rejects it.
    with_unprotected_alg.extend_from_slice(&[0xa1, 0x01, 0x26]);
    with_unprotected_alg.extend_from_slice(&message[unprotected_at + 1..]);
    assert_eq!(
        cose_sign1_verify(&with_unprotected_alg, &key, expected_kid.as_bytes()),
        Err(CryptoError::Malformed)
    );

    let mut with_trailing = message.clone();
    with_trailing.push(0x00);
    assert_eq!(
        cose_sign1_verify(&with_trailing, &key, expected_kid.as_bytes()),
        Err(CryptoError::Malformed)
    );
}
