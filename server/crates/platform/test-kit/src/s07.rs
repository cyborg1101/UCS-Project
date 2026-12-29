//! S-07 outage-continuity fixtures (`ATH-12.3`, `ATH-12.4`; plan §5.16, §7.2;
//! `DEC-PF-03` (b)).
//!
//! Everything here is a test fixture installed by tests on top of the Phase 0
//! baseline schema; none of it lives in `db/migrations`. The refresh session
//! store stands in for `identity.refresh_token` until P1 creates the real
//! Identity tables. The idempotency grant bridge lets the test write route
//! (`ums-system-tests::s07`) commit idempotency and outbox in one transaction
//! with a single module role until the per-schema `{schema}.idempotency_key`
//! copies of `DEC-PF-05` (a) exist in P1.

use crate::db::TestDb;
use crate::TestKitResult;

/// Install `identity.fixture_refresh_session` (FORCE RLS, `owner_identity`,
/// `app_identity` DML). Idempotent: safe to call once per fresh test database.
pub fn install_refresh_store(db: &TestDb) -> TestKitResult<()> {
    let mut client = db.client_as("postgres")?;
    client.batch_execute(REFRESH_STORE_SQL)?;
    Ok(())
}

/// Insert one fixture refresh session row (as superuser, bypassing RLS).
pub fn seed_refresh_session(
    client: &mut postgres::Client,
    tenant_id: &str,
    session_id: &str,
    user_id: &str,
    refresh_jti: &str,
    updated_at_rfc3339: &str,
) -> TestKitResult<()> {
    client.execute(
        "INSERT INTO identity.fixture_refresh_session
           (tenant_id, session_id, user_id, refresh_jti, updated_at)
         VALUES ($1::text::uuid, $2, $3::text::uuid, $4, $5::text::timestamptz)",
        &[
            &tenant_id,
            &session_id,
            &user_id,
            &refresh_jti,
            &updated_at_rfc3339,
        ],
    )?;
    Ok(())
}

/// Mark one fixture refresh session revoked (as superuser, bypassing RLS).
pub fn revoke_refresh_session(
    client: &mut postgres::Client,
    tenant_id: &str,
    session_id: &str,
) -> TestKitResult<()> {
    client.execute(
        "UPDATE identity.fixture_refresh_session SET revoked = true
          WHERE tenant_id = $1::text::uuid AND session_id = $2",
        &[&tenant_id, &session_id],
    )?;
    Ok(())
}

/// Read `(refresh_jti, generation, revoked)` of one fixture session
/// (as superuser, bypassing RLS).
pub fn read_refresh_session(
    client: &mut postgres::Client,
    tenant_id: &str,
    session_id: &str,
) -> TestKitResult<Option<(String, i32, bool)>> {
    let row = client.query_opt(
        "SELECT refresh_jti, generation, revoked
           FROM identity.fixture_refresh_session
          WHERE tenant_id = $1::text::uuid AND session_id = $2",
        &[&tenant_id, &session_id],
    )?;
    Ok(row.map(|row| (row.get(0), row.get(1), row.get(2))))
}

/// Install the module outbox template (SQL rendered by `ums-messaging`
/// `outbox_sql`) and the test-only idempotency grant bridge for `app_tenancy`.
///
/// The bridge is a test fixture, not a migration: `kernel.idempotency_key` is
/// granted to `app_tenancy` so the S-07 test write route can commit the
/// idempotency claim and the outbox row in one `tenant_tx` with one module
/// role. `DEC-PF-05` (a) per-schema idempotency copies replace this in P1.
pub fn install_write_route_fixture(db: &TestDb, outbox_sql: &str) -> TestKitResult<()> {
    let mut client = db.client_as("postgres")?;
    client.batch_execute(outbox_sql)?;
    client.batch_execute(WRITE_ROUTE_BRIDGE_SQL)?;
    Ok(())
}

const REFRESH_STORE_SQL: &str = r#"
CREATE TABLE IF NOT EXISTS identity.fixture_refresh_session (
  tenant_id   uuid NOT NULL,
  session_id  text NOT NULL,
  user_id     uuid NOT NULL,
  refresh_jti text NOT NULL,
  generation  integer NOT NULL DEFAULT 1,
  revoked     boolean NOT NULL DEFAULT false,
  updated_at  timestamptz NOT NULL,
  PRIMARY KEY (tenant_id, session_id)
);

ALTER TABLE identity.fixture_refresh_session ENABLE ROW LEVEL SECURITY;
ALTER TABLE identity.fixture_refresh_session FORCE ROW LEVEL SECURITY;

DROP POLICY IF EXISTS tenant_isolation ON identity.fixture_refresh_session;
CREATE POLICY tenant_isolation ON identity.fixture_refresh_session
  USING (tenant_id = (SELECT NULLIF(current_setting('app.tenant_id', true), '')::uuid))
  WITH CHECK (tenant_id = (SELECT NULLIF(current_setting('app.tenant_id', true), '')::uuid));

DROP POLICY IF EXISTS owner_all ON identity.fixture_refresh_session;
CREATE POLICY owner_all ON identity.fixture_refresh_session
  TO owner_identity
  USING (true)
  WITH CHECK (true);

CREATE INDEX IF NOT EXISTS fixture_refresh_session_user_idx
  ON identity.fixture_refresh_session (tenant_id, user_id);

ALTER TABLE identity.fixture_refresh_session OWNER TO owner_identity;
REVOKE ALL ON identity.fixture_refresh_session FROM PUBLIC;
GRANT SELECT, INSERT, UPDATE, DELETE ON identity.fixture_refresh_session TO app_identity;
"#;

const WRITE_ROUTE_BRIDGE_SQL: &str = r#"
GRANT USAGE ON SCHEMA kernel TO app_tenancy;
GRANT SELECT, INSERT, UPDATE ON kernel.idempotency_key TO app_tenancy;
"#;
