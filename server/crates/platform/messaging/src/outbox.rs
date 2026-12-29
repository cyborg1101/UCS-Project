//! Outbox write path and lag probe (`PF-T12`, plan §5.11.1/§5.11.2;
//! SAD v3.2 §17.2, §12.5; legacy K-08).

use std::time::Duration;

use chrono::SecondsFormat;
use ums_db::{ModulePool, TenantTx, TxProfile};
use ums_problem::CorrelationId;

use crate::schema::APPROVED_SCHEMAS;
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

/// Validate an envelope before it reaches the outbox (`MSG-T02`).
fn validate_envelope(tenant_id: uuid::Uuid, schema: &str, ev: &Envelope) -> Result<(), MsgError> {
    if ev.tenant_id != tenant_id {
        return Err(MsgError::InvalidEnvelope(
            "envelope tenant_id does not match the transaction tenant".to_string(),
        ));
    }
    if ev.producer != schema {
        return Err(MsgError::InvalidEnvelope(format!(
            "envelope producer {:?} does not match the outbox schema {schema:?}",
            ev.producer
        )));
    }
    if ev.event_id.is_nil() {
        return Err(MsgError::InvalidEnvelope(
            "event_id must not be nil".to_string(),
        ));
    }
    if !APPROVED_SCHEMAS.contains(&ev.producer.as_str()) {
        return Err(MsgError::InvalidEnvelope(format!(
            "producer {:?} is not an approved module schema",
            ev.producer
        )));
    }
    let Some((prefix, rest)) = ev.event_type.split_once('.') else {
        return Err(MsgError::InvalidEnvelope(format!(
            "event_type {:?} must be {{module}}.{{entity}}_{{past_verb}}",
            ev.event_type
        )));
    };
    if prefix != ev.producer {
        return Err(MsgError::InvalidEnvelope(format!(
            "event_type prefix {prefix:?} must equal producer {:?}",
            ev.producer
        )));
    }
    let valid_rest = rest.as_bytes().first().is_some_and(u8::is_ascii_lowercase)
        && rest
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
    if !valid_rest {
        return Err(MsgError::InvalidEnvelope(format!(
            "event_type suffix {rest:?} is not a lowercase identifier"
        )));
    }
    if CorrelationId::parse(&ev.correlation_id).is_none() {
        return Err(MsgError::InvalidEnvelope(
            "correlation_id must be a ULID".to_string(),
        ));
    }
    if ev.schema_version < 1 {
        return Err(MsgError::InvalidEnvelope(
            "schema_version must be at least 1".to_string(),
        ));
    }
    if let Some(seq) = ev.aggregate_seq {
        if ev.aggregate_id.is_none() {
            return Err(MsgError::InvalidEnvelope(
                "aggregate_seq requires aggregate_id".to_string(),
            ));
        }
        if seq < 1 {
            return Err(MsgError::InvalidEnvelope(
                "aggregate_seq must be at least 1".to_string(),
            ));
        }
    }
    Ok(())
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
    validate_envelope(tx.tenant_id(), schema.as_str(), ev)?;
    let event_id = ev.event_id.to_string();
    let tenant_id = ev.tenant_id.to_string();
    let aggregate_id = ev.aggregate_id.map(|id| id.to_string()).unwrap_or_default();
    let aggregate_seq = ev
        .aggregate_seq
        .map(|seq| seq.to_string())
        .unwrap_or_default();
    let schema_version = ev.schema_version.to_string();
    let payload = serde_json::to_string(&ev.payload)
        .map_err(|err| MsgError::InvalidEnvelope(format!("payload is not JSON: {err}")))?;
    // Microseconds at most: `envelope.schema.json` bounds the fraction to 6 digits.
    let occurred_at = ev.occurred_at.to_rfc3339_opts(SecondsFormat::Micros, true);
    let sql = format!(
        "INSERT INTO {schema}.outbox \
           (id, tenant_id, aggregate_type, aggregate_id, aggregate_seq, event_type, event_version, \
            payload, metadata, correlation_id, causation_id, occurred_at) \
         VALUES ($1::text::uuid, $2::text::uuid, NULL, NULLIF($3::text, '')::uuid, \
                 NULLIF($4::text, '')::bigint, $5, $6::text::int, $7::text::jsonb, '{{}}'::jsonb, \
                 $8, NULL, $9::text::timestamptz)",
        schema = schema.as_str()
    );
    tx.execute_with(
        &sql,
        &[
            event_id.as_str(),
            tenant_id.as_str(),
            aggregate_id.as_str(),
            aggregate_seq.as_str(),
            ev.event_type.as_str(),
            schema_version.as_str(),
            payload.as_str(),
            ev.correlation_id.as_str(),
            occurred_at.as_str(),
        ],
    )
    .await
    .map_err(MsgError::from)?;
    Ok(())
}

/// Age of the oldest unsent outbox row for `schema` (`MSG-T07`).
///
/// Calls the migrated `messaging.outbox_unpublished_age(p_schema)` through
/// `app_relay` (EXECUTE only, SAD §12.2).
///
/// # Errors
/// Returns [`MsgError::Db`] when the database call fails.
pub async fn outbox_lag(pool: &ModulePool, schema: &SchemaName) -> Result<Duration, MsgError> {
    let mut tx = pool
        .begin(TxProfile::Background)
        .await
        .map_err(MsgError::from)?;
    let seconds = tx
        .query_scalar_i64_with(
            "SELECT EXTRACT(EPOCH FROM messaging.outbox_unpublished_age($1::text))::bigint",
            &[schema.as_str()],
        )
        .await
        .map_err(MsgError::from)?;
    tx.commit().await.map_err(MsgError::from)?;
    Ok(Duration::from_secs(u64::try_from(seconds).unwrap_or(0)))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used)]

    use chrono::{TimeZone, Utc};
    use serde_json::json;
    use uuid::Uuid;

    use super::{outbox_sql, validate_envelope, OUTBOX_SQL_TEMPLATE};
    use crate::Envelope;

    fn valid_envelope() -> Envelope {
        Envelope {
            event_id: Uuid::parse_str("0193e4f0-0000-7000-8000-000000000001").expect("event id"),
            event_type: "tenancy.tenant_created".to_string(),
            schema_version: 1,
            tenant_id: Uuid::parse_str("11111111-1111-4111-8111-111111111111").expect("tenant id"),
            occurred_at: Utc
                .with_ymd_and_hms(2026, 12, 25, 12, 0, 0)
                .single()
                .expect("instant"),
            correlation_id: "01JGZ0000000000000000000AB".to_string(),
            producer: "tenancy".to_string(),
            payload: json!({"tenantId": "11111111-1111-4111-8111-111111111111"}),
            aggregate_id: None,
            aggregate_seq: None,
        }
    }

    // trace: PF-T12, MSG-T02, K08-T02, SAD-17.3
    #[test]
    fn accepts_a_well_formed_envelope() {
        let ev = valid_envelope();
        assert!(validate_envelope(ev.tenant_id, "tenancy", &ev).is_ok());
    }

    // trace: PF-T12, MSG-T02, K08-T02, SAD-17.3, ISSUE-011
    #[test]
    fn rejects_malformed_envelope_fields_before_any_sql() {
        let tenant = Uuid::parse_str("11111111-1111-4111-8111-111111111111").expect("tenant");
        let other_tenant = Uuid::parse_str("22222222-2222-4222-8222-222222222222").expect("tenant");
        let base = valid_envelope();

        let mut wrong_tenant = base.clone();
        wrong_tenant.tenant_id = other_tenant;
        assert!(validate_envelope(tenant, "tenancy", &wrong_tenant).is_err());

        // An approved producer must still match the outbox schema it is written to.
        assert!(validate_envelope(tenant, "payment", &base).is_err());

        let mut bad_producer = base.clone();
        bad_producer.producer = "not_a_module".to_string();
        assert!(validate_envelope(tenant, "tenancy", &bad_producer).is_err());

        let mut bad_prefix = base.clone();
        bad_prefix.event_type = "kernel.tenant_created".to_string();
        assert!(validate_envelope(tenant, "tenancy", &bad_prefix).is_err());

        let mut bad_event_type = base.clone();
        bad_event_type.event_type = "tenancy.Tenant Created".to_string();
        assert!(validate_envelope(tenant, "tenancy", &bad_event_type).is_err());

        let mut digit_suffix = base.clone();
        digit_suffix.event_type = "tenancy.1bad".to_string();
        assert!(validate_envelope(tenant, "tenancy", &digit_suffix).is_err());

        let mut bad_correlation = base.clone();
        bad_correlation.correlation_id = "not-a-ulid".to_string();
        assert!(validate_envelope(tenant, "tenancy", &bad_correlation).is_err());

        let mut seq_without_id = base.clone();
        seq_without_id.aggregate_seq = Some(3);
        assert!(validate_envelope(tenant, "tenancy", &seq_without_id).is_err());

        let mut zero_seq = base;
        zero_seq.aggregate_id =
            Some(Uuid::parse_str("0193e4f0-0000-7000-8000-0000000000aa").expect("agg"));
        zero_seq.aggregate_seq = Some(0);
        assert!(validate_envelope(tenant, "tenancy", &zero_seq).is_err());
    }

    // trace: PF-T12, MSG-T03, MSG-T08, SAD-12.2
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
