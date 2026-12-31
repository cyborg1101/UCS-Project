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

/// SQL template fragment for `{schema}.idempotency_key` (plan §5.9, §6.1;
/// `DEC-PF-05` (a); SAD v3.2 §10.9, §11.1, §12.2–12.3).
///
/// `{schema}` and `{app_role}` are replaced by the generator (`PF-T19`). The
/// Kernel copy uses `schema = kernel` and `app_role = app_kernel`.
pub const IDEMPOTENCY_SQL_TEMPLATE: &str = r#"-- {schema}.idempotency_key (in-transaction idempotency, SAD §11.1; DEC-11 24 h TTL)
SET LOCAL lock_timeout = '2s';

CREATE TABLE {schema}.idempotency_key (
  tenant_id       uuid NOT NULL,
  key             text NOT NULL,
  request_hash    bytea NOT NULL CHECK (octet_length(request_hash) = 32),
  status          text NOT NULL CHECK (status IN ('pending', 'completed')),
  response_status integer,
  response_body   bytea,
  created_at      timestamptz NOT NULL DEFAULT now(),
  expires_at      timestamptz NOT NULL,
  PRIMARY KEY (tenant_id, key),
  CONSTRAINT idempotency_key_length CHECK (length(key) BETWEEN 1 AND 255),
  CONSTRAINT idempotency_key_completed CHECK (
    status = 'pending' OR (response_status IS NOT NULL AND response_body IS NOT NULL)
  )
);

ALTER TABLE {schema}.idempotency_key ENABLE ROW LEVEL SECURITY;
ALTER TABLE {schema}.idempotency_key FORCE ROW LEVEL SECURITY;

CREATE POLICY tenant_isolation ON {schema}.idempotency_key
  USING (tenant_id = (SELECT NULLIF(current_setting('app.tenant_id', true), '')::uuid))
  WITH CHECK (tenant_id = (SELECT NULLIF(current_setting('app.tenant_id', true), '')::uuid));

CREATE POLICY owner_all ON {schema}.idempotency_key
  TO owner_{schema}
  USING (true)
  WITH CHECK (true);

CREATE INDEX idempotency_key_expires_at_idx
  ON {schema}.idempotency_key (tenant_id, expires_at);

ALTER TABLE {schema}.idempotency_key OWNER TO owner_{schema};

REVOKE ALL ON {schema}.idempotency_key FROM PUBLIC;
GRANT SELECT, INSERT, UPDATE, DELETE ON {schema}.idempotency_key TO {app_role};

-- purge_expired uses an injected clock and deletes across tenants (an
-- owner-rights function owned by owner_{schema}; owner_all sees every row).
CREATE FUNCTION {schema}.purge_expired_idempotency(p_now timestamptz, p_batch integer)
RETURNS integer LANGUAGE sql SECURITY DEFINER SET search_path = {schema}, public, pg_temp AS $$
  WITH doomed AS (
    SELECT tenant_id, key FROM {schema}.idempotency_key
     WHERE expires_at <= p_now
     ORDER BY expires_at
     LIMIT greatest(p_batch, 0)
     FOR UPDATE SKIP LOCKED
  ), deleted AS (
    DELETE FROM {schema}.idempotency_key k
     USING doomed d
     WHERE k.tenant_id = d.tenant_id AND k.key = d.key
    RETURNING 1
  )
  SELECT count(*)::integer FROM deleted
$$;
ALTER FUNCTION {schema}.purge_expired_idempotency(timestamptz, integer) OWNER TO owner_{schema};
REVOKE ALL ON FUNCTION {schema}.purge_expired_idempotency(timestamptz, integer) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION {schema}.purge_expired_idempotency(timestamptz, integer) TO {app_role};
"#;

/// Render the idempotency template for a concrete schema and app role.
#[must_use]
pub fn idempotency_sql(schema: &str, app_role: &str) -> String {
    let owner_role = format!("owner_{schema}");
    IDEMPOTENCY_SQL_TEMPLATE
        .replace("{schema}", schema)
        .replace("{app_role}", app_role)
        .replace("{owner_schema}", &owner_role)
}

/// SQL template fragment for `{schema}.outbox` (PF-T12, plan §5.11.1/§5.11.2).
/// Single source shared with `ums-messaging::OUTBOX_SQL_TEMPLATE`; the Kernel
/// copy already exists as `kernel.outbox` (V202612061040) and is not recreated.
pub const OUTBOX_SQL_TEMPLATE: &str =
    include_str!("../../crates/platform/messaging/sql/outbox.sql");

/// Render the outbox template for a concrete schema and app role.
#[must_use]
pub fn outbox_sql(schema: &str, app_role: &str) -> String {
    let owner_role = format!("owner_{schema}");
    OUTBOX_SQL_TEMPLATE
        .replace("{schema}", schema)
        .replace("{app_role}", app_role)
        .replace("{owner_schema}", &owner_role)
}

/// SQL template fragment for consumer state (PF-T13, plan §5.11.3): inbox,
/// consumer_offset, dead_letter, parked_event, consumer_* and dlq_*()
/// functions. Single source shared with `ums-messaging::CONSUMER_SQL_TEMPLATE`.
pub const CONSUMER_SQL_TEMPLATE: &str =
    include_str!("../../crates/platform/messaging/sql/consumer.sql");

/// Render the consumer template for a concrete schema and app role.
///
/// Both values become SQL identifiers, so the renderer validates them: the
/// schema must be one of the sixteen modules and the role a plain lower-case
/// identifier (`[a-z_][a-z0-9_]*`, at most 63 bytes). Mirrors
/// `ums_messaging::consumer_sql`.
///
/// # Errors
/// Returns a human-readable reason for an unsafe or unknown argument.
pub fn consumer_sql(schema: &str, app_role: &str) -> Result<String, String> {
    if !BUSINESS_SCHEMAS.contains(&schema) {
        return Err(format!(
            "schema {schema:?} is not an approved module schema"
        ));
    }
    let mut chars = app_role.chars();
    let role_ok = app_role.len() <= 63
        && chars
            .next()
            .is_some_and(|c| c.is_ascii_lowercase() || c == '_')
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
    if !role_ok {
        return Err(format!("role {app_role:?} is not a plain identifier"));
    }
    let owner_role = format!("owner_{schema}");
    Ok(CONSUMER_SQL_TEMPLATE
        .replace("{schema}", schema)
        .replace("{app_role}", app_role)
        .replace("{owner_schema}", &owner_role))
}

#[cfg(test)]
mod tests {
    // See vectors.rs: test-only `expect`/`unwrap` allowance, scoped to this module.
    // `clippy::panic` is allowed here for the same reason: the failure branch of this
    // test asserts that nothing was written, and a panic is how that assertion fails.
    #![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)]

    use super::{consumer_sql, idempotency_sql, new_module, outbox_sql, Generation};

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

    // trace: PF-T10, IDM-01, DBM-04, SAD-11.1, DEC-PF-05
    #[test]
    fn idempotency_template_renders_force_rls_tenant_policy_and_purge() {
        let sql = idempotency_sql("kernel", "app_kernel");
        assert!(sql.contains("CREATE TABLE kernel.idempotency_key"));
        assert!(!sql.contains("FOREIGN"));
        assert!(sql.contains("PRIMARY KEY (tenant_id, key)"));
        assert!(sql.contains("ENABLE ROW LEVEL SECURITY"));
        assert!(sql.contains("FORCE ROW LEVEL SECURITY"));
        assert!(sql.contains("NULLIF(current_setting('app.tenant_id', true), '')::uuid"));
        assert!(sql.contains("ALTER TABLE kernel.idempotency_key OWNER TO owner_kernel"));
        assert!(sql.contains(
            "GRANT SELECT, INSERT, UPDATE, DELETE ON kernel.idempotency_key TO app_kernel"
        ));
        assert!(sql.contains("GRANT EXECUTE ON FUNCTION kernel.purge_expired_idempotency(timestamptz, integer) TO app_kernel"));
        assert!(sql.contains("SET search_path = kernel, public, pg_temp"));
        assert!(!sql.contains("{schema}"));
        assert!(!sql.contains("{app_role}"));
        assert!(!sql.contains("{owner_schema}"));
    }

    // trace: PF-T12, MSG-T01, MSG-T03, MSG-T08, SAD-17.2, SAD-12.2
    #[test]
    fn outbox_template_renders_force_rls_tenant_policy_and_relay_functions() {
        let sql = outbox_sql("tenancy", "app_tenancy");
        assert!(sql.contains("CREATE TABLE tenancy.outbox"));
        assert!(sql.contains("ENABLE ROW LEVEL SECURITY"));
        assert!(sql.contains("FORCE ROW LEVEL SECURITY"));
        assert!(sql.contains("NULLIF(current_setting('app.tenant_id', true), '')::uuid"));
        assert!(sql.contains("ALTER TABLE tenancy.outbox OWNER TO owner_tenancy"));
        assert!(sql.contains("GRANT SELECT, INSERT ON tenancy.outbox TO app_tenancy"));
        assert!(!sql.contains("GRANT SELECT, INSERT, UPDATE, DELETE ON tenancy.outbox"));
        assert!(sql.contains("search_path = tenancy, public, pg_temp"));
        assert!(sql.contains("GRANT EXECUTE ON FUNCTION tenancy.outbox_fetch(int) TO app_relay"));
        assert!(sql.contains("GRANT EXECUTE ON FUNCTION tenancy.outbox_ack(uuid[]) TO app_relay"));
        assert!(!sql.contains("{schema}"));
        assert!(!sql.contains("{app_role}"));
        assert!(!sql.contains("{owner_schema}"));
    }

    // trace: PF-T13, MSG-T04, MSG-E11, K09-T09, SAD-17.4, SAD-12.2
    #[test]
    fn consumer_template_renders_force_rls_consumer_state_and_dlq_grants() {
        let sql = consumer_sql("tenancy", "app_tenancy").expect("render consumer template");
        for table in ["inbox", "consumer_offset", "dead_letter", "parked_event"] {
            assert!(sql.contains(&format!("CREATE TABLE tenancy.{table}")));
            assert!(sql.contains(&format!(
                "ALTER TABLE tenancy.{table} FORCE ROW LEVEL SECURITY"
            )));
            assert!(sql.contains(&format!(
                "ALTER TABLE tenancy.{table} OWNER TO owner_tenancy"
            )));
        }
        assert!(sql.contains("NULLIF(current_setting('app.tenant_id', true), '')::uuid"));
        assert!(sql.contains("GRANT SELECT ON tenancy.dead_letter TO app_tenancy"));
        assert!(
            sql.contains("GRANT EXECUTE ON FUNCTION tenancy.dlq_skip(uuid, text) TO ops_operator")
        );
        assert!(sql.contains(
            "GRANT EXECUTE ON FUNCTION tenancy.dlq_replay_aggregate(text, uuid) TO ops_operator"
        ));
        assert!(sql.contains(
            "GRANT EXECUTE ON FUNCTION tenancy.purge_dead_letter(timestamptz, int) TO app_relay"
        ));
        assert!(sql.contains("search_path = tenancy, public, pg_temp"));
        assert!(!sql.contains("{schema}"));
        assert!(!sql.contains("{app_role}"));
        assert!(!sql.contains("{owner_schema}"));
    }

    // trace: PF-T13, K09-T10, SAD-12.2
    #[test]
    fn consumer_template_rejects_unsafe_identifiers() {
        assert!(consumer_sql("tenancy; DROP TABLE x", "app_tenancy").is_err());
        assert!(consumer_sql("analytics", "app_analytics").is_err());
        assert!(consumer_sql("tenancy", "app_tenancy; DROP TABLE x").is_err());
        assert!(consumer_sql("tenancy", "App_Tenancy").is_err());
        assert!(consumer_sql("kernel", "app_kernel").is_ok());
    }
}
