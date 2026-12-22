//! `cargo xtask migrate --apply` — the thin `xtask` adapter over `ums-migrate`.
//!
//! The real application (transaction per migration, `SET LOCAL lock_timeout`, the
//! `platform.schema_migration` tracking table) lives in the internal `ums-migrate`
//! crate so `ums-server`'s `migrate` role runs the same code (SAD v3.2 §12.9,
//! plan PF-T02).

use std::path::Path;

use crate::gate::Violation;
use ums_migrate::Issue;

pub use ums_migrate::ApplyReport;

/// Connect, validate, and apply.
///
/// # Errors
/// Returns the `ums-migrate` issues converted to gate violations.
pub fn apply(root: &Path, database_url: &str) -> Result<ApplyReport, Vec<Violation>> {
    ums_migrate::apply(root, database_url).map_err(convert)
}

/// Drop every non-system schema, so a rebuild starts from an empty database.
///
/// # Errors
/// Returns a `DB-RESET` violation naming the schema that could not be dropped.
pub fn reset_schemas(client: &mut postgres::Client) -> Result<Vec<String>, Violation> {
    ums_migrate::reset_schemas(client).map_err(|issue| Violation::new(issue.rule, issue.message))
}

fn convert(issues: Vec<Issue>) -> Vec<Violation> {
    issues
        .into_iter()
        .map(|issue| Violation::new(issue.rule, issue.message))
        .collect()
}
