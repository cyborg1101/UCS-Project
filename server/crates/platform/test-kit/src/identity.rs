//! Identity security-table fixtures for `ums-authn` (`DEC-PF-03` option (b);
//! plan §5.12; `ATH-08`, `ATH-13`).
//!
//! PF creates no `identity/` migration: the real security tables belong to the
//! Identity module in P1. These fixtures live only in `ums-test-kit`, are
//! installed by tests on top of the Phase 0 baseline schema, and carry the same
//! isolation rules as production tables (FORCE RLS, least-privilege grants,
//! owner-rights purge function).

use crate::db::TestDb;
use crate::TestKitResult;

/// Install the fixture tables `identity.token_revocation`,
/// `identity.dpop_jti_used`, `identity.signing_key_ref` and the owner-rights
/// `identity.purge_security_tables(timestamptz)` function.
///
/// Idempotent: safe to call once per fresh test database.
pub fn install(db: &TestDb) -> TestKitResult<()> {
    let mut client = db.client_as("postgres")?;
    client.batch_execute(SECURITY_TABLES_SQL)?;
    Ok(())
}

/// Insert one `identity.token_revocation` row (as superuser, bypassing RLS).
pub fn seed_revocation(
    client: &mut postgres::Client,
    tenant_id: &str,
    jti: &str,
    revoked_at_rfc3339: &str,
) -> TestKitResult<()> {
    client.execute(
        "INSERT INTO identity.token_revocation (tenant_id, jti, revoked_at)
         VALUES ($1::text::uuid, $2, $3::text::timestamptz)",
        &[&tenant_id, &jti, &revoked_at_rfc3339],
    )?;
    Ok(())
}

/// Insert one `identity.dpop_jti_used` row (as superuser, bypassing RLS).
pub fn seed_used_jti(
    client: &mut postgres::Client,
    tenant_id: &str,
    jti: &str,
    used_at_rfc3339: &str,
) -> TestKitResult<()> {
    client.execute(
        "INSERT INTO identity.dpop_jti_used (tenant_id, jti, used_at)
         VALUES ($1::text::uuid, $2, $3::text::timestamptz)",
        &[&tenant_id, &jti, &used_at_rfc3339],
    )?;
    Ok(())
}

/// Count rows in `identity.token_revocation` for one tenant (superuser).
pub fn count_revocations(client: &mut postgres::Client, tenant_id: &str) -> TestKitResult<i64> {
    let row = client.query_one(
        "SELECT count(*)::bigint FROM identity.token_revocation WHERE tenant_id = $1::text::uuid",
        &[&tenant_id],
    )?;
    Ok(row.get(0))
}

/// Count rows in `identity.dpop_jti_used` for one tenant (superuser).
pub fn count_used_jtis(client: &mut postgres::Client, tenant_id: &str) -> TestKitResult<i64> {
    let row = client.query_one(
        "SELECT count(*)::bigint FROM identity.dpop_jti_used WHERE tenant_id = $1::text::uuid",
        &[&tenant_id],
    )?;
    Ok(row.get(0))
}

const SECURITY_TABLES_SQL: &str = r#"
CREATE TABLE identity.token_revocation (
  tenant_id  uuid NOT NULL,
  jti        text NOT NULL,
  revoked_at timestamptz NOT NULL,
  PRIMARY KEY (tenant_id, jti)
);

ALTER TABLE identity.token_revocation ENABLE ROW LEVEL SECURITY;
ALTER TABLE identity.token_revocation FORCE ROW LEVEL SECURITY;

CREATE POLICY tenant_isolation ON identity.token_revocation
  USING (tenant_id = (SELECT NULLIF(current_setting('app.tenant_id', true), '')::uuid))
  WITH CHECK (tenant_id = (SELECT NULLIF(current_setting('app.tenant_id', true), '')::uuid));

CREATE POLICY owner_all ON identity.token_revocation
  TO owner_identity
  USING (true)
  WITH CHECK (true);

CREATE INDEX token_revocation_revoked_at_idx
  ON identity.token_revocation (revoked_at);

ALTER TABLE identity.token_revocation OWNER TO owner_identity;
REVOKE ALL ON identity.token_revocation FROM PUBLIC;
GRANT SELECT, INSERT, DELETE ON identity.token_revocation TO app_identity;

CREATE TABLE identity.dpop_jti_used (
  tenant_id uuid NOT NULL,
  jti       text NOT NULL,
  used_at   timestamptz NOT NULL,
  PRIMARY KEY (tenant_id, jti)
);

ALTER TABLE identity.dpop_jti_used ENABLE ROW LEVEL SECURITY;
ALTER TABLE identity.dpop_jti_used FORCE ROW LEVEL SECURITY;

CREATE POLICY tenant_isolation ON identity.dpop_jti_used
  USING (tenant_id = (SELECT NULLIF(current_setting('app.tenant_id', true), '')::uuid))
  WITH CHECK (tenant_id = (SELECT NULLIF(current_setting('app.tenant_id', true), '')::uuid));

CREATE POLICY owner_all ON identity.dpop_jti_used
  TO owner_identity
  USING (true)
  WITH CHECK (true);

CREATE INDEX dpop_jti_used_used_at_idx
  ON identity.dpop_jti_used (used_at);

ALTER TABLE identity.dpop_jti_used OWNER TO owner_identity;
REVOKE ALL ON identity.dpop_jti_used FROM PUBLIC;
GRANT SELECT, INSERT, DELETE ON identity.dpop_jti_used TO app_identity;

CREATE TABLE identity.signing_key_ref (
  kid         text PRIMARY KEY,
  wrapped_key text NOT NULL,
  created_at  timestamptz NOT NULL DEFAULT now(),
  active      boolean NOT NULL DEFAULT true
);

ALTER TABLE identity.signing_key_ref OWNER TO owner_identity;
REVOKE ALL ON identity.signing_key_ref FROM PUBLIC;
GRANT SELECT ON identity.signing_key_ref TO app_identity;

CREATE FUNCTION identity.purge_security_tables(p_now timestamptz)
RETURNS text
LANGUAGE sql
SECURITY DEFINER
SET search_path = identity, public, pg_temp
AS $$
  WITH r AS (
    DELETE FROM identity.token_revocation
     WHERE revoked_at <= p_now - interval '24 hours'
    RETURNING 1
  ), j AS (
    DELETE FROM identity.dpop_jti_used
     WHERE used_at <= p_now - interval '10 minutes'
    RETURNING 1
  )
  SELECT json_build_object(
    'revocations_deleted', (SELECT count(*) FROM r),
    'jtis_deleted', (SELECT count(*) FROM j)
  )::text
$$;

ALTER FUNCTION identity.purge_security_tables(timestamptz) OWNER TO owner_identity;
REVOKE ALL ON FUNCTION identity.purge_security_tables(timestamptz) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION identity.purge_security_tables(timestamptz) TO app_identity;
"#;
