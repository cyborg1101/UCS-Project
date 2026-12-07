//! `cargo xtask new-module` — module generator (plan RST-10, replaces the TS
//! generator K-14).
//!
//! It preserves K-14's constants (schema, FORCE RLS, outbox, guard P-05) by
//! *refusing* any name outside the fixed set of sixteen modules (SAD §10.7 requires a
//! signed change request before a seventeenth module). Generation writes the crate
//! pair plus the migration skeleton; it never adds a table to `db/migrations` without
//! the expand/contract naming and `lock_timeout` the checks require.

use crate::check_sql::BUSINESS_SCHEMAS;

/// Result of a generation attempt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Generation {
    /// The module name is valid; these files were written (repo-relative).
    Written(Vec<String>),
    /// The module is outside the sixteen: refused with the §10.7 reference.
    Refused(Vec<String>),
}

/// Generate the crate pair and migration directory for `module`.
///
/// `root` is the repository root. Existing files are never overwritten: an existing
/// module is refused so the tool cannot silently rewrite a signed module.
pub fn new_module(root: &std::path::Path, module: &str, stamp: &str) -> Generation {
    let mut refused = Vec::new();

    if !BUSINESS_SCHEMAS.contains(&module) {
        refused.push(format!(
            "module '{module}' is not one of the sixteen modules of SAD §6.1; adding a seventeenth requires a signed change request (SAD §10.7)"
        ));
    }
    if crate::migrate::parse_name(&format!("V{stamp}__expand_init")).is_none() {
        refused.push(format!("stamp '{stamp}' is not yyyymmddHHMM"));
    }
    if !refused.is_empty() {
        return Generation::Refused(refused);
    }

    let server = root.join("server");
    let api_dir = server.join("crates/modules").join(format!("{module}-api"));
    let impl_dir = server.join("crates/modules").join(module);
    if api_dir.exists() || impl_dir.exists() {
        return Generation::Refused(vec![format!(
            "crates for '{module}' already exist; refusing to overwrite a signed module"
        )]);
    }

    let mut written = Vec::new();
    if let Err(err) = write_crate_pair(&api_dir, &impl_dir, module) {
        return Generation::Refused(vec![format!("write failed: {err}")]);
    }
    written.push(format!("server/crates/modules/{module}-api"));
    written.push(format!("server/crates/modules/{module}"));

    let migrations = root.join("db/migrations").join(module);
    if let Err(err) = std::fs::create_dir_all(&migrations) {
        return Generation::Refused(vec![format!("write failed: {err}")]);
    }
    written.push(format!("db/migrations/{module}"));

    written.push(format!(
        "MIGRATION SKELETON — must be written by hand with the K-14 constants:\n  V{stamp}__expand_init_{module}.sql\n  BEGIN; SET LOCAL lock_timeout = '2s';\n  CREATE SCHEMA IF NOT EXISTS {module};\n  CREATE ROLE owner_{module} NOLOGIN; CREATE ROLE app_{module} LOGIN;\n  -- FORCE RLS on every business table; outbox table; tenant_tx() only (P-05)\n  COMMIT;"
    ));
    Generation::Written(written)
}

fn write_crate_pair(
    api_dir: &std::path::Path,
    impl_dir: &std::path::Path,
    module: &str,
) -> std::io::Result<()> {
    let pascal = module
        .split('-')
        .map(|part| {
            let mut chars = part.chars();
            chars.next().map_or_else(String::new, |first| {
                first.to_uppercase().collect::<String>() + chars.as_str()
            })
        })
        .collect::<String>();

    std::fs::create_dir_all(api_dir.join("src"))?;
    std::fs::create_dir_all(impl_dir.join("src"))?;

    std::fs::write(
        api_dir.join("Cargo.toml"),
        format!(
            "[package]\nname = \"ums-{module}-api\"\nversion.workspace = true\nedition.workspace = true\npublish.workspace = true\n\n[lints]\nworkspace = true\n\n[dependencies]\nums-problem = {{ path = \"../../platform/problem\" }}\nums-public-id = {{ path = \"../../platform/public-id\" }}\nums-messaging = {{ path = \"../../platform/messaging\" }}\n"
        ),
    )?;
    std::fs::write(
        api_dir.join("src/lib.rs"),
        format!(
            "//! `ums-{module}-api` — public interface.\n#![forbid(unsafe_code)]\n\n/// Interface implemented by `ums-{module}`.\npub trait {pascal}Api: Send + Sync + 'static {{}}\n"
        ),
    )?;
    std::fs::write(
        impl_dir.join("Cargo.toml"),
        format!(
            "[package]\nname = \"ums-{module}\"\nversion.workspace = true\nedition.workspace = true\npublish.workspace = true\n\n[lints]\nworkspace = true\n\n[dependencies]\nums-problem = {{ path = \"../../platform/problem\" }}\nums-db = {{ path = \"../../platform/db\" }}\nums-messaging = {{ path = \"../../platform/messaging\" }}\nums-audit = {{ path = \"../../platform/audit\" }}\nums-idempotency = {{ path = \"../../platform/idempotency\" }}\nums-{module}-api = {{ path = \"../{module}-api\" }}\n"
        ),
    )?;
    std::fs::write(
        impl_dir.join("src/lib.rs"),
        format!(
            "//! `ums-{module}` — implementation crate.\n#![forbid(unsafe_code)]\n\nuse ums_{api}_api::{pascal}Api;\n\n/// Composition placeholder.\n#[derive(Debug, Default, Clone, Copy)]\npub struct {pascal}Module;\n\nimpl {pascal}Api for {pascal}Module {{}}\n",
            api = module.replace('-', "_"),
        ),
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    // See vectors.rs: test-only `expect`/`unwrap` allowance, scoped to this module.
    // `clippy::panic` is allowed here for the same reason: the failure branch of this
    // test asserts that nothing was written, and a panic is how that assertion fails.
    #![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)]

    use super::{new_module, Generation};

    #[test]
    fn refuses_a_seventeenth_module() {
        let dir = std::env::temp_dir().join("xtask-new-module-test-refuse");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("tmp");
        match new_module(&dir, "analytics", "202601010000") {
            Generation::Refused(why) => assert!(why[0].contains("§10.7")),
            Generation::Written(files) => panic!("unexpectedly wrote {files:?}"),
        }
    }
}
