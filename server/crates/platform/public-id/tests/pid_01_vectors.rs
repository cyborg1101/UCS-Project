//! `PID-01`: `public-id/` vectors match when evaluated by this crate.
#![allow(clippy::expect_used, clippy::unwrap_used)]

mod common;

use common::{hex_decode, load_cases, parse_uuid};
use serde_json::Value;
use ums_config::Secret;
use ums_public_id::{PublicIdCodec, TenantRef};

// trace: PF-T05, PID-01, SAD-12.3-AC-039
#[test]
fn pid_01_public_id_vectors_match() {
    let cases = load_cases("public-id");
    assert_eq!(cases.len(), 13, "public-id must carry 13 cases");

    let mut failures: Vec<String> = Vec::new();
    for case in &cases {
        let id = case.get("id").and_then(Value::as_str).expect("case id");
        let key = Secret::new(hex_decode(
            case.get("key_hex")
                .and_then(Value::as_str)
                .expect("key_hex"),
        ));
        let codec = PublicIdCodec::new(key);
        let code = case
            .pointer("/tenant/code")
            .and_then(Value::as_str)
            .expect("tenant.code");
        let tenant_id = parse_uuid(
            case.pointer("/tenant/id")
                .and_then(Value::as_str)
                .expect("tenant.id"),
        );
        let tenant = match TenantRef::new(code, tenant_id) {
            Ok(tenant) => tenant,
            Err(err) => {
                failures.push(format!(
                    "{id}: TenantRef::new rejected fixture tenant: {}",
                    err.code()
                ));
                continue;
            }
        };

        if let Some(uuid_text) = case.get("uuid").and_then(Value::as_str) {
            let entity = parse_uuid(uuid_text);
            let expected = case
                .pointer("/expect/public_id")
                .and_then(Value::as_str)
                .expect("expect.public_id");
            let expected_base32 = case
                .pointer("/expect/base32")
                .and_then(Value::as_str)
                .expect("expect.base32");
            let actual = codec.encode(&tenant, entity);
            if actual.as_str() != expected {
                failures.push(format!(
                    "{id}: expected public_id {expected:?}, got {:?}",
                    actual.as_str()
                ));
            }
            let segment = actual.as_str().get(2..28).unwrap_or("");
            if segment != expected_base32 {
                failures.push(format!(
                    "{id}: expected base32 segment {expected_base32:?}, got {segment:?}"
                ));
            }
        } else if let Some(text) = case.get("decode").and_then(Value::as_str) {
            let expected_uuid = case.pointer("/expect/uuid").and_then(Value::as_str);
            let expected_error = case.pointer("/expect/error").and_then(Value::as_str);
            match codec.decode(&tenant, text) {
                Ok(actual) => {
                    if let Some(want) = expected_uuid {
                        let want = parse_uuid(want);
                        if actual != want {
                            failures.push(format!("{id}: expected uuid {want}, got {actual}"));
                        }
                    } else if let Some(want_error) = expected_error {
                        failures.push(format!(
                            "{id}: expected error {want_error}, decoded to {actual}"
                        ));
                    } else {
                        failures.push(format!("{id}: fixture lacks uuid/error expectation"));
                    }
                }
                Err(err) => {
                    if let Some(want_error) = expected_error {
                        if err.code() != want_error {
                            failures.push(format!(
                                "{id}: expected error {want_error}, got {}",
                                err.code()
                            ));
                        }
                    } else if let Some(want) = expected_uuid {
                        failures.push(format!(
                            "{id}: expected uuid {want}, got error {}",
                            err.code()
                        ));
                    } else {
                        failures.push(format!("{id}: fixture lacks uuid/error expectation"));
                    }
                }
            }
        } else {
            failures.push(format!("{id}: neither encode nor decode case"));
        }
    }

    assert!(
        failures.is_empty(),
        "PID-01 vector failures:\n{}",
        failures.join("\n")
    );
}
