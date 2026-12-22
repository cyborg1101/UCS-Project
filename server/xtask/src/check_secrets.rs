//! `cargo xtask check-secrets` — `CFG-10` (plan §5.2, PF-T03).
//!
//! Every production `Secret::expose()` call site under `server/crates` or
//! `server/bin` must be listed in the `CFG-10 expose allowlist` block of
//! `docs/where_we_are/others/engineering_records/phase-pf/secret-handling.md`.
//! Integration tests (`tests/` path component) and code after `#[cfg(test)]`
//! are not production call sites and are skipped.

use std::path::Path;

use walkdir::WalkDir;

use crate::gate::{Gate, Verdict, Violation};

/// The allowlist inventory path.
pub const DOC_PATH: &str =
    "docs/where_we_are/others/engineering_records/phase-pf/secret-handling.md";

/// The gate.
#[derive(Debug, Default, Clone, Copy)]
pub struct CheckSecrets;

impl Gate for CheckSecrets {
    fn name(&self) -> &'static str {
        "check-secrets"
    }

    fn exit_code(&self) -> u8 {
        49
    }

    fn run(&self, root: &Path) -> Verdict {
        let doc_path = root.join(DOC_PATH);
        let text = match std::fs::read_to_string(&doc_path) {
            Ok(text) => text,
            Err(err) => {
                return Verdict::with(
                    self.name(),
                    vec![Violation::new(
                        "SECRET-EXPOSE-DOC",
                        format!("cannot read {}: {err}", doc_path.display()),
                    )],
                );
            }
        };
        let allowlist = parse_allowlist(&text);
        let mut violations = Vec::new();
        for base in [root.join("server/crates"), root.join("server/bin")] {
            for entry in WalkDir::new(&base)
                .follow_links(false)
                .into_iter()
                .flatten()
            {
                let path = entry.path();
                if !path.is_file() || path.extension().and_then(|e| e.to_str()) != Some("rs") {
                    continue;
                }
                let relative = path
                    .strip_prefix(root)
                    .unwrap_or(path)
                    .display()
                    .to_string()
                    .replace('\\', "/");
                if relative
                    .split('/')
                    .any(|part| part == "tests" || part == "target")
                {
                    continue;
                }
                let source = match std::fs::read_to_string(path) {
                    Ok(source) => source,
                    Err(err) => {
                        violations.push(Violation::new(
                            "SECRET-EXPOSE-READ",
                            format!("cannot read {relative}: {err}"),
                        ));
                        continue;
                    }
                };
                let production = source.split("#[cfg(test)]").next().unwrap_or(&source);
                let count = production.matches(".expose()").count();
                if count > 0 && !allowlist.iter().any(|allowed| allowed == &relative) {
                    violations.push(Violation::new(
                        "SECRET-EXPOSE-ALLOWLIST",
                        format!(
                            "{relative}: {count} Secret::expose call site(s) not on the {DOC_PATH} allowlist"
                        ),
                    ));
                }
            }
        }
        Verdict::with(self.name(), violations)
    }
}

/// Parse the fenced block after the `CFG-10 expose allowlist` heading.
#[must_use]
pub fn parse_allowlist(text: &str) -> Vec<String> {
    let mut in_section = false;
    let mut in_fence = false;
    let mut out = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if !in_section {
            if trimmed
                .to_ascii_lowercase()
                .contains("cfg-10 expose allowlist")
            {
                in_section = true;
            }
            continue;
        }
        if trimmed.starts_with("```") {
            if in_fence {
                break;
            }
            in_fence = true;
            continue;
        }
        if in_fence && !trimmed.is_empty() && !trimmed.starts_with('#') {
            let path = trimmed
                .split('#')
                .next()
                .unwrap_or("")
                .trim()
                .replace('\\', "/");
            if !path.is_empty() {
                out.push(path);
            }
        }
    }
    out
}
