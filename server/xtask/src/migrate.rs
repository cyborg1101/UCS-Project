//! `cargo xtask migrate` — the thin `xtask` adapter over `ums-migrate`.
//!
//! The chain discovery, ordering, checksum and refusal rules live in the internal
//! `ums-migrate` crate so `ums-server`'s `migrate` role runs the same code (SAD
//! v3.2 §12.9, plan PF-T02). This module only converts `ums_migrate::Issue` into
//! the gate's `Violation` so the exit codes and the ENF-01 proofs are unchanged.

use std::path::Path;

use crate::gate::{Gate, Verdict, Violation};
use ums_migrate::Issue;

pub use ums_migrate::{parse_name, Applied, Migration, Phase};

/// The gate.
#[derive(Debug, Default, Clone, Copy)]
pub struct MigrateCheck;

impl Gate for MigrateCheck {
    fn name(&self) -> &'static str {
        "migrate"
    }

    fn exit_code(&self) -> u8 {
        44
    }

    fn run(&self, root: &Path) -> Verdict {
        let dir = root.join("db/migrations");
        let migrations = match discover(&dir, root) {
            Ok(list) => list,
            Err(violations) => return Verdict::with(self.name(), violations),
        };
        Verdict::with(self.name(), validate(&migrations, &[]))
    }
}

/// Discover and parse migration files, reporting name/shape problems.
///
/// # Errors
/// Returns the `ums-migrate` issues converted to gate violations.
pub fn discover(dir: &Path, root: &Path) -> Result<Vec<Migration>, Vec<Violation>> {
    ums_migrate::discover(dir, root).map_err(convert)
}

/// Validate a discovered set against the applied rows (empty for a clean tree).
#[must_use]
pub fn validate(migrations: &[Migration], applied: &[Applied]) -> Vec<Violation> {
    convert(ums_migrate::validate(migrations, applied))
}

/// Order migrations globally by stamp, then by key for determinism.
#[must_use]
pub fn ordered(migrations: &[Migration]) -> Vec<&Migration> {
    ums_migrate::ordered(migrations)
}

/// Read `MIGRATE_LOCK_TIMEOUT` (default `2s`, §13.3).
#[must_use]
pub fn lock_timeout() -> String {
    ums_migrate::lock_timeout()
}

fn convert(issues: Vec<Issue>) -> Vec<Violation> {
    issues
        .into_iter()
        .map(|issue| Violation::new(issue.rule, issue.message))
        .collect()
}
