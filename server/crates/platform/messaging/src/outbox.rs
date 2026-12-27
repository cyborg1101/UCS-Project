//! Outbox write path and lag probe (`PF-T12`, plan §5.11.1/§5.11.2;
//! SAD v3.2 §17.2, §12.5; legacy K-08).

use std::time::Duration;

use ums_db::{ModulePool, TenantTx};

use crate::{Envelope, MsgError, SchemaName};

/// Sent-outbox retention window in days (SAD §12.5; plan §5.11.2 step 4).
pub const OUTBOX_RETENTION_DAYS: i64 = 7;

/// The module outbox SQL template fragment (single source shared with
/// `cargo xtask new-module`).
pub const OUTBOX_SQL_TEMPLATE: &str = include_str!("../sql/outbox.sql");

/// Render [`OUTBOX_SQL_TEMPLATE`] for a concrete schema and app role.
#[must_use]
pub fn outbox_sql(schema: &str, app_role: &str) -> String {
    let owner_role = format!("owner_{schema}");
    OUTBOX_SQL_TEMPLATE
        .replace("{schema}", schema)
        .replace("{app_role}", app_role)
        .replace("{owner_schema}", &owner_role)
}

/// Append `ev` to `{schema}.outbox` inside the caller's `tenant_tx`.
///
/// The transaction is the caller's business transaction: a rolled-back
/// transaction leaves no outbox row (`MSG-T01`), and the written envelope
/// validates against `envelope.schema.json` (`MSG-T02`).
///
/// # Errors
/// Returns [`MsgError::InvalidEnvelope`] for a malformed envelope and
/// [`MsgError::Db`] when the insert fails.
pub async fn outbox_write(
    tx: &mut TenantTx,
    schema: &SchemaName,
    ev: &Envelope,
) -> Result<(), MsgError> {
    let _ = (tx, schema, ev);
    // RED STUB (PF-T12): contract only; green validates the envelope and
    // inserts into {schema}.outbox inside the caller's tenant_tx.
    Err(MsgError::Db(
        "outbox_write is not implemented yet (PF-T12 red)".to_string(),
    ))
}

/// Age of the oldest unsent outbox row for `schema` (`MSG-T07`).
///
/// Calls the migrated `messaging.outbox_unpublished_age(p_schema)` through
/// `app_relay` (EXECUTE only, SAD §12.2).
///
/// # Errors
/// Returns [`MsgError::Db`] when the database call fails.
pub async fn outbox_lag(pool: &ModulePool, schema: &SchemaName) -> Result<Duration, MsgError> {
    let _ = (pool, schema);
    // RED STUB (PF-T12): contract only; green reads
    // EXTRACT(EPOCH FROM messaging.outbox_unpublished_age($1)).
    Err(MsgError::Db(
        "outbox_lag is not implemented yet (PF-T12 red)".to_string(),
    ))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used)]

    use super::{outbox_sql, OUTBOX_SQL_TEMPLATE};

    // trace: PF-T12, MSG-T03, MSG-T08, SAD-12.2
    #[test]
    fn outbox_template_renders_force_rls_tenant_policy_and_relay_functions() {
        let sql = outbox_sql("tenancy", "app_tenancy");
        assert!(sql.contains("CREATE TABLE tenancy.outbox"));
        assert!(sql.contains("ENABLE ROW LEVEL SECURITY"));
        assert!(sql.contains("FORCE ROW LEVEL SECURITY"));
        assert!(sql.contains("NULLIF(current_setting('app.tenant_id', true), '')::uuid"));
        assert!(sql.contains("ALTER TABLE tenancy.outbox OWNER TO owner_tenancy"));
        assert!(
            sql.contains("GRANT SELECT, INSERT, UPDATE, DELETE ON tenancy.outbox TO app_tenancy")
        );
        assert!(sql.contains("search_path = tenancy, public, pg_temp"));
        assert!(sql.contains("GRANT EXECUTE ON FUNCTION tenancy.outbox_fetch(int) TO app_relay"));
        assert!(sql.contains("GRANT EXECUTE ON FUNCTION tenancy.outbox_ack(uuid[]) TO app_relay"));
        assert!(sql.contains(
            "GRANT EXECUTE ON FUNCTION tenancy.purge_outbox(timestamptz, int) TO app_relay"
        ));
        assert!(sql.contains("interval '7 days'"));
        assert!(!sql.contains("{schema}"));
        assert!(!sql.contains("{app_role}"));
        assert!(!sql.contains("{owner_schema}"));
        assert!(OUTBOX_SQL_TEMPLATE.contains("{schema}.outbox"));
        assert!(OUTBOX_SQL_TEMPLATE.contains("{app_role}"));
    }
}
