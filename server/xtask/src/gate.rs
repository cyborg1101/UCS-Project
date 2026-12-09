//! Shared verdict machinery for every `xtask` gate.
//!
//! A gate never panics on a violation and never treats "I could not look" as
//! "clean": an unreadable input is itself a violation with its own rule id.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// A single rule breach.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Violation {
    /// Stable rule identifier, e.g. `DR-A1`, `SQL-FORCE-RLS`, `POOLS-SUM`.
    pub rule: &'static str,
    /// Human-readable explanation naming the offending artefact.
    pub message: String,
}

impl Violation {
    #[must_use]
    pub fn new(rule: &'static str, message: impl Into<String>) -> Self {
        Self {
            rule,
            message: message.into(),
        }
    }
}

/// The result of running one gate against one tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Verdict {
    /// Gate name, e.g. `check-arch`.
    pub gate: &'static str,
    /// Zero or more breaches; emptiness means pass.
    pub violations: Vec<Violation>,
    /// Findings that were *recorded as exceptions* (DEC-15) and therefore do not
    /// fail the gate. They are kept — and printed — on purpose: an exception that
    /// vanishes from the report is indistinguishable from a defect that was fixed.
    pub waived: Vec<Violation>,
}

impl Verdict {
    #[must_use]
    pub fn pass(gate: &'static str) -> Self {
        Self {
            gate,
            violations: Vec::new(),
            waived: Vec::new(),
        }
    }

    #[must_use]
    pub fn with(gate: &'static str, violations: Vec<Violation>) -> Self {
        Self {
            gate,
            violations,
            waived: Vec::new(),
        }
    }

    #[must_use]
    pub fn with_waived(
        gate: &'static str,
        violations: Vec<Violation>,
        waived: Vec<Violation>,
    ) -> Self {
        Self {
            gate,
            violations,
            waived,
        }
    }

    #[must_use]
    pub fn is_pass(&self) -> bool {
        self.violations.is_empty()
    }

    /// Rule ids that fired, de-duplicated and sorted, for machine assertions.
    #[must_use]
    pub fn rules(&self) -> Vec<&'static str> {
        let mut set: Vec<&'static str> = self.violations.iter().map(|v| v.rule).collect();
        set.sort_unstable();
        set.dedup();
        set
    }

    /// Render a stable, greppable report.
    #[must_use]
    pub fn render(&self, subject: &Path) -> String {
        let mut out = String::new();
        let _ = writeln!(out, "{}: subject={}", self.gate, subject.display());
        if self.is_pass() {
            if self.waived.is_empty() {
                let _ = writeln!(out, "{}: PASS (0 violations)", self.gate);
            } else {
                let _ = writeln!(
                    out,
                    "{}: PASS (0 unrecorded violations, {} recorded exception(s))",
                    self.gate,
                    self.waived.len()
                );
            }
            for v in &self.waived {
                let _ = writeln!(out, "  [WAIVED {}] {}", v.rule, v.message);
            }
            return out;
        }
        let _ = writeln!(
            out,
            "{}: FAIL ({} violation(s): {})",
            self.gate,
            self.violations.len(),
            self.rules().join(", ")
        );
        for v in &self.violations {
            let _ = writeln!(out, "  [{}] {}", v.rule, v.message);
        }
        for v in &self.waived {
            let _ = writeln!(out, "  [WAIVED {}] {}", v.rule, v.message);
        }
        out
    }
}

/// A gate: a named, reproducible check over a tree.
pub trait Gate {
    /// Stable gate name used in reports and CI step names.
    fn name(&self) -> &'static str;

    /// Process exit code used when this gate refuses. Each gate has a distinct
    /// non-zero code so a proof run can assert *why* it failed.
    fn exit_code(&self) -> u8;

    /// Run the gate against `root`.
    fn run(&self, root: &Path) -> Verdict;
}

/// Resolve the workspace root the gates operate on.
///
/// Order: explicit argument, then `UCS_REPO_ROOT`, then the CARGO_MANIFEST_DIR
/// parents, then the current directory. Never guesses silently: the caller can
/// print the resolved path via `--print-root`.
#[must_use]
pub fn resolve_root(explicit: Option<&Path>) -> PathBuf {
    if let Some(path) = explicit {
        return path.to_path_buf();
    }
    if let Ok(env_root) = std::env::var("UCS_REPO_ROOT") {
        if !env_root.is_empty() {
            return PathBuf::from(env_root);
        }
    }
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .map_or_else(|| PathBuf::from("."), Path::to_path_buf)
}

/// Read a file as UTF-8, mapping the error onto a violation instead of a panic.
pub fn read_text(rule: &'static str, path: &Path) -> Result<String, Violation> {
    std::fs::read_to_string(path)
        .map_err(|err| Violation::new(rule, format!("cannot read {}: {err}", path.display())))
}
