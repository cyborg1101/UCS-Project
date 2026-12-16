//! `cargo xtask check-trace` — traceability from tags (SAD v3.2 §29).
//!
//! Phase 0 scope: the SAD §0.8 implementation-status matrix (DOC-05) must exist
//! and every one of its eight component rows must carry a §0.8 status word, an
//! existing repository path, and a non-empty evidence cell. The full
//! requirement-to-test matrix is owned by later phases; this gate reports only
//! what it can prove and never assumes absent rows are complete.

use std::path::Path;

use crate::gate::{Gate, Verdict, Violation};

/// The eight components of SAD v3.2 §0.8 and the path each row must name.
const COMPONENTS: [(&str, &str); 8] = [
    ("Rust workspace and the sixteen modules", "server/"),
    ("Platform crates", "server/crates/platform/"),
    ("The two web apps", "web/apps/"),
    ("Flutter app and ums_native", "mobile/"),
    ("Migrations", "db/migrations/"),
    ("Contracts and vectors", "contracts/"),
    ("Deployment", "deploy/"),
    ("CI", ".github/workflows/"),
];

/// The status vocabulary of SAD v3.2 §0.8.
const STATUSES: [&str; 4] = [
    "nonexistent",
    "initial skeleton",
    "partially implemented",
    "implemented and tested",
];

/// The gate.
#[derive(Debug, Default, Clone, Copy)]
pub struct CheckTrace;

impl Gate for CheckTrace {
    fn name(&self) -> &'static str {
        "check-trace"
    }

    fn exit_code(&self) -> u8 {
        46
    }

    fn run(&self, root: &Path) -> Verdict {
        let mut violations = Vec::new();
        let matrix = root.join("docs/what_to_build/SAD/sad-0.8-status.md");
        match std::fs::read_to_string(&matrix) {
            Ok(text) => violations.extend(evaluate_matrix(root, &text)),
            Err(_) => violations.push(Violation::new(
                "TRACE-MATRIX",
                format!(
                    "{} is missing (DOC-05); the §0.8 status matrix is not provable",
                    matrix.display()
                ),
            )),
        }
        Verdict::with(self.name(), violations)
    }
}

/// Validate the filled §0.8 table rows.
#[must_use]
pub fn evaluate_matrix(root: &Path, text: &str) -> Vec<Violation> {
    let mut violations = Vec::new();
    for (component, path) in COMPONENTS {
        let Some(row) = text
            .lines()
            .map(str::trim)
            .find(|line| line.starts_with(&format!("| {component} |")))
        else {
            violations.push(Violation::new(
                "TRACE-ROW",
                format!("SAD §0.8 row missing for component '{component}'"),
            ));
            continue;
        };
        let cells: Vec<&str> = row.trim_matches('|').split('|').map(str::trim).collect();
        let status = cells.get(1).copied().unwrap_or_default();
        let listed_path = cells
            .get(2)
            .copied()
            .unwrap_or_default()
            .trim_matches('`')
            .trim_end_matches('/');
        let evidence = cells.get(3).copied().unwrap_or_default();
        if !STATUSES.contains(&status) {
            violations.push(Violation::new(
                "TRACE-ROW",
                format!(
                    "SAD §0.8 row '{component}' has status '{status}' (expected one of {STATUSES:?})"
                ),
            ));
        }
        if !listed_path.eq_ignore_ascii_case(path.trim_end_matches('/')) {
            violations.push(Violation::new(
                "TRACE-PATH",
                format!("SAD §0.8 row '{component}' names '{listed_path}', expected '{path}'"),
            ));
        }
        if listed_path.is_empty() || !root.join(listed_path).exists() {
            violations.push(Violation::new(
                "TRACE-PATH",
                format!("SAD §0.8 row '{component}' path '{listed_path}' does not exist"),
            ));
        }
        if evidence.is_empty() || evidence.contains("[To be completed]") {
            violations.push(Violation::new(
                "TRACE-EVIDENCE",
                format!("SAD §0.8 row '{component}' has no evidence"),
            ));
        }
    }
    violations
}
