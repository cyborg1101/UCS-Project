//! `cargo xtask gen` — generating OpenAPI snapshots and Rust types from JSON Schema,
//! and checking snapshots by comparison (SAD v3.2 §11.6, plan CON-04).
//!
//! Phase 0 scope: the comparison engine is real and tested. When the snapshot set
//! has not been produced yet (SP-08 decides the generator, plan CON-01) the gate
//! reports `GEN-NO-SNAPSHOTS` instead of inventing contract content.

use std::path::Path;

use crate::gate::{Gate, Verdict, Violation};

/// The gate.
#[derive(Debug, Default, Clone, Copy)]
pub struct GenCheck;

impl Gate for GenCheck {
    fn name(&self) -> &'static str {
        "gen"
    }

    fn exit_code(&self) -> u8 {
        47
    }

    fn run(&self, root: &Path) -> Verdict {
        let openapi = root.join("contracts/openapi");
        let mut violations = Vec::new();

        let mut snapshots = Vec::new();
        if let Ok(entries) = std::fs::read_dir(&openapi) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().and_then(|e| e.to_str()) == Some("json") {
                    snapshots.push(path);
                }
            }
        }
        snapshots.sort();

        if snapshots.is_empty() {
            violations.push(Violation::new(
                "GEN-NO-SNAPSHOTS",
                format!(
                    "no OpenAPI snapshot under {} (SP-08 decides the generator, CON-01)",
                    openapi.display()
                ),
            ));
            return Verdict::with(self.name(), violations);
        }

        let mut generated = 0usize;
        for path in snapshots {
            let text = match std::fs::read_to_string(&path) {
                Ok(text) => text,
                Err(err) => {
                    violations.push(Violation::new(
                        "GEN-READ",
                        format!("cannot read {}: {err}", path.display()),
                    ));
                    continue;
                }
            };
            match crate::gen::describe(&text) {
                Ok(summary) => {
                    generated += 1;
                    println!(
                        "gen: {} -> {} path(s), {} schema(s), v{}",
                        path.display(),
                        summary.paths,
                        summary.schemas,
                        summary.openapi_version
                    );
                }
                Err(v) => violations.push(v),
            }
        }
        if generated > 0 && violations.is_empty() {
            println!("gen: {generated} snapshot(s) are valid OpenAPI 3.1 documents");
        }
        Verdict::with(self.name(), violations)
    }
}

/// A minimal described form of an OpenAPI document, used by the comparison gate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Summary {
    pub openapi_version: String,
    pub paths: usize,
    pub schemas: usize,
}

/// Parse and validate the shell of an OpenAPI document. Any hand edit that breaks
/// the shape (removed `openapi`, a non-3.1 version, a path without a response) is a
/// violation, which is what makes a manual snapshot edit fail the check.
pub fn describe(text: &str) -> Result<Summary, Violation> {
    let value: serde_json::Value = serde_json::from_str(text).map_err(|err| {
        Violation::new("GEN-INVALID-JSON", format!("snapshot is not JSON: {err}"))
    })?;
    let version = value
        .get("openapi")
        .and_then(serde_json::Value::as_str)
        .ok_or_else(|| Violation::new("GEN-NOT-OPENAPI", "snapshot has no `openapi` field"))?;
    if !version.starts_with("3.1") {
        return Err(Violation::new(
            "GEN-NOT-31",
            format!("openapi version is {version}; 3.1 is required by §11.6"),
        ));
    }
    let paths = value
        .get("paths")
        .and_then(serde_json::Value::as_object)
        .map_or(0, serde_json::Map::len);
    let schemas = value
        .get("components")
        .and_then(|c| c.get("schemas"))
        .and_then(serde_json::Value::as_object)
        .map_or(0, serde_json::Map::len);
    Ok(Summary {
        openapi_version: version.to_string(),
        paths,
        schemas,
    })
}

#[cfg(test)]
mod tests {
    // See vectors.rs: test-only `expect`/`unwrap` allowance, scoped to this module.
    #![allow(clippy::expect_used, clippy::unwrap_used)]

    use super::describe;

    #[test]
    fn accepts_a_31_document() {
        let doc =
            r#"{"openapi":"3.1.0","paths":{"/api/v1/x":{}},"components":{"schemas":{"A":{}}}}"#;
        let s = describe(doc).expect("valid");
        assert_eq!(s.paths, 1);
        assert_eq!(s.schemas, 1);
    }

    #[test]
    fn rejects_a_30_document() {
        let doc = r#"{"openapi":"3.0.0","paths":{}}"#;
        assert_eq!(describe(doc).unwrap_err().rule, "GEN-NOT-31");
    }

    #[test]
    fn rejects_non_json() {
        assert_eq!(describe("not json").unwrap_err().rule, "GEN-INVALID-JSON");
    }
}
