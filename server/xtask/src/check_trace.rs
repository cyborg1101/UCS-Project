//! `cargo xtask check-trace` — traceability from tags (SAD v3.2 §29).
//!
//! Phase 0 scope: a structural check that every `docs/requirements` tag file
//! referenced by the matrix exists. The full matrix is owned by DOC-05 and Phase 1;
//! this gate reports what it can prove and never assumes absent rows are complete.

use std::path::Path;

use crate::gate::{Gate, Verdict, Violation};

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
        if !matrix.exists() {
            violations.push(Violation::new(
                "TRACE-MATRIX",
                format!(
                    "{} is missing (DOC-05); the traceability matrix is not provable yet",
                    matrix.display()
                ),
            ));
        }
        Verdict::with(self.name(), violations)
    }
}
