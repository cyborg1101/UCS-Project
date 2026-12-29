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

const SECURITY_TABLES_SQL: &str = include_str!("../sql/identity_fixtures.sql");
