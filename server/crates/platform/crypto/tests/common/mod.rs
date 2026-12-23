//! Shared helpers for the `ums-crypto` acceptance tests.
#![allow(dead_code)]
#![allow(clippy::expect_used, clippy::unwrap_used)]

use std::fmt::Write as _;
use std::path::PathBuf;

use serde_json::Value;

/// Resolve a repository-root-relative path from the crate manifest directory.
pub fn repo_path(relative: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../../")
        .join(relative)
}

/// Load the `cases` array of a contract vector family.
pub fn load_cases(family: &str) -> Vec<Value> {
    let path = repo_path(&format!("contracts/test-vectors/{family}/cases.json"));
    let text = std::fs::read_to_string(&path).expect("read cases.json");
    let doc: Value = serde_json::from_str(&text).expect("parse cases.json");
    doc.get("cases")
        .and_then(Value::as_array)
        .cloned()
        .expect("cases array")
}

/// Decode a lowercase hex string.
pub fn hex_decode(text: &str) -> Vec<u8> {
    assert!(
        text.len().is_multiple_of(2),
        "hex string must have an even length"
    );
    (0..text.len() / 2)
        .map(|index| u8::from_str_radix(&text[index * 2..index * 2 + 2], 16).expect("hex byte"))
        .collect()
}

/// Encode bytes as lowercase hex.
pub fn hex_encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        write!(&mut out, "{byte:02x}").expect("write to string");
    }
    out
}
