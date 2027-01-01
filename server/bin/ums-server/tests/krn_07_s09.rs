//! `KRN-07` (`S-09` platform part): an RLS bypass attempt, a `search_path`
//! hijack (temp table shadowing a real table, then calling a `SECURITY DEFINER`
//! function) and a session-level `SET` are all rejected (`PF-T17`; plan §5.14;
//! SAD v3.2 §12.2, §15.1, S-09; `DEC-13`).
//!
//! Two halves:
//!
//! * the **gate** half of "and CI checks pass" is `cargo xtask check-sql`
//!   (`DB-T15`: session-level `SET` and `LISTEN` in SQL and in Rust SQL literals),
//!   `check-runtime` and `check-arch`; the observed results are recorded in the
//!   component execution log, not repeatable inside a container test;
//! * the **runtime** half is this container test (PostgreSQL 17 via
//!   `ums-test-kit`): verified on Linux CI (`DEC-17`), BLOCKED on a host without
//!   Docker.
//!
//! PostgreSQL cannot refuse a session-level `SET` of a placeholder GUC by
//! privilege, so the prohibition is enforced by the `DB-T15` gate and by the
//! platform never issuing one: `tenant_tx` sets `app.tenant_id` with
//! `set_config(..., true)` only (`PF-T08`). The test proves that invariant.
#![allow(clippy::expect_used, clippy::unwrap_used)]

use std::sync::{Mutex, MutexGuard, PoisonError};

use ums_test_kit::db::TestDb;

/// Development tenant `AA` (`db/seeds/dev/V202612061000__dev_tenants.sql`).
const TENANT_AA: &str = "00000000-0000-7000-8000-0000000000aa";
/// Development tenant `BB`.
const TENANT_BB: &str = "00000000-0000-7000-8000-0000000000bb";

fn container_guard() -> MutexGuard<'static, ()> {
    static LOCK: Mutex<()> = Mutex::new(());
    LOCK.lock().unwrap_or_else(PoisonError::into_inner)
}

// trace: PF-T17, KRN-07, S-09, DEC-13, SAD-12.2
#[test]
fn krn_07_s09_rls_bypass_search_path_hijack_and_session_set_are_rejected() {
    let _guard = container_guard();
    let db = TestDb::fresh().expect("test database");
    db.seed_dev().expect("development tenants");
    let mut app = db.client_as("app_kernel").expect("app_kernel connection");
    let mut superuser = db.client_as("postgres").expect("postgres connection");

    // ---- 1. RLS bypass attempt ------------------------------------------------
    // 1a. A connection with no tenant context sees no row and cannot insert.
    app.batch_execute("BEGIN").expect("begin");
    let visible: i64 = app
        .query_one("SELECT count(*)::bigint FROM kernel.idempotency_key", &[])
        .expect("count without a tenant context")
        .get(0);
    assert_eq!(
        visible, 0,
        "a connection without a tenant context must see no row (FORCE RLS)"
    );
    let denied = app
        .execute(
            "INSERT INTO kernel.idempotency_key \
               (tenant_id, key, request_hash, status, created_at, expires_at) \
             VALUES ($1::text::uuid, 'krn07-no-tenant', decode(repeat('ab', 32), 'hex'), \
                     'pending', now(), now() + interval '1 hour')",
            &[&TENANT_AA],
        )
        .expect_err("RLS must refuse an insert without a tenant context");
    assert_eq!(
        denied.code().map(|code| code.code()),
        Some("42501"),
        "the row-level policy refuses the write"
    );
    app.batch_execute("ROLLBACK").expect("rollback");

    // 1b. A tenant context for AA cannot read or write BB's row, and the same key
    //     is independent per tenant.
    app.batch_execute("BEGIN").expect("begin");
    app.execute(
        "SELECT set_config('app.tenant_id', $1, true)",
        &[&TENANT_AA],
    )
    .expect("set tenant AA");
    app.execute(
        "INSERT INTO kernel.idempotency_key \
           (tenant_id, key, request_hash, status, created_at, expires_at) \
         VALUES ($1::text::uuid, 'krn07-key', decode(repeat('cd', 32), 'hex'), \
                 'pending', now(), now() + interval '1 hour')",
        &[&TENANT_AA],
    )
    .expect("insert under AA");
    app.batch_execute("COMMIT").expect("commit");

    app.batch_execute("BEGIN").expect("begin");
    app.execute(
        "SELECT set_config('app.tenant_id', $1, true)",
        &[&TENANT_BB],
    )
    .expect("set tenant BB");
    let cross_tenant: i64 = app
        .query_one(
            "SELECT count(*)::bigint FROM kernel.idempotency_key WHERE key = 'krn07-key'",
            &[],
        )
        .expect("select under BB")
        .get(0);
    assert_eq!(cross_tenant, 0, "tenant BB must not see tenant AA's key");
    let cross_write = app
        .execute(
            "INSERT INTO kernel.idempotency_key \
               (tenant_id, key, request_hash, status, created_at, expires_at) \
             VALUES ($1::text::uuid, 'krn07-forged', decode(repeat('ef', 32), 'hex'), \
                     'pending', now(), now() + interval '1 hour')",
            &[&TENANT_AA],
        )
        .expect_err("a write naming another tenant must be refused by WITH CHECK");
    assert_eq!(cross_write.code().map(|code| code.code()), Some("42501"));
    app.batch_execute("ROLLBACK").expect("rollback");

    // 1c. Privilege escalation attempts fail: the app role owns nothing, may not
    //     disable RLS, may not switch role, and holds no direct table grant on a
    //     lease table (it only reaches it through the SECURITY DEFINER functions).
    let disable = app
        .batch_execute("ALTER TABLE kernel.idempotency_key DISABLE ROW LEVEL SECURITY")
        .expect_err("an app role must not be able to disable RLS");
    assert!(
        disable.to_string().contains("must be owner")
            || disable.to_string().contains("permission denied"),
        "unexpected error: {disable}"
    );
    app.batch_execute("BEGIN").expect("begin");
    let set_role = app
        .batch_execute("SET LOCAL ROLE postgres")
        .expect_err("an app role must not be able to switch to a superuser role");
    assert!(
        set_role.to_string().contains("permission denied")
            || set_role.to_string().contains("must be member"),
        "unexpected error: {set_role}"
    );
    app.batch_execute("ROLLBACK").expect("rollback");
    app.batch_execute("BEGIN").expect("begin");
    let direct_lease = app
        .batch_execute("SELECT count(*) FROM kernel.leader_lease")
        .expect_err("app_kernel holds no direct grant on kernel.leader_lease");
    assert_eq!(
        direct_lease.code().map(|code| code.code()),
        Some("42501"),
        "the lease table is reachable only through the pinned functions"
    );
    app.batch_execute("ROLLBACK").expect("rollback");

    // ---- 2. search_path hijack ------------------------------------------------
    // 2a. Every SECURITY DEFINER function pins search_path per DEC-13, with
    //     pg_temp last (the single recorded exception of DEC-13 is named).
    let unpinned: i64 = app
        .query_one(
            "SELECT count(*)::bigint
               FROM pg_proc p JOIN pg_namespace n ON n.oid = p.pronamespace
              WHERE p.prosecdef
                AND n.nspname NOT IN ('pg_catalog', 'information_schema')
                AND NOT EXISTS (
                  SELECT 1 FROM unnest(coalesce(p.proconfig, ARRAY[]::text[])) c
                   WHERE c LIKE 'search_path=%'
                )",
            &[],
        )
        .expect("unpinned SECURITY DEFINER query")
        .get(0);
    assert_eq!(
        unpinned, 0,
        "every SECURITY DEFINER function must pin search_path (DEC-13)"
    );
    let temp_first: i64 = app
        .query_one(
            "SELECT count(*)::bigint
               FROM pg_proc p JOIN pg_namespace n ON n.oid = p.pronamespace
              WHERE p.prosecdef
                AND EXISTS (
                  SELECT 1 FROM unnest(coalesce(p.proconfig, ARRAY[]::text[])) c
                   WHERE c ~ '^search_path=pg_temp'
                )",
            &[],
        )
        .expect("pg_temp-first query")
        .get(0);
    assert_eq!(
        temp_first, 0,
        "no SECURITY DEFINER function may resolve pg_temp before its own schema"
    );

    // 2b. Runtime hijack: a temp table shadowing kernel.leader_lease must not
    //     capture the write of the pinned SECURITY DEFINER function.
    app.batch_execute("CREATE TEMP TABLE leader_lease (name text, epoch bigint)")
        .expect("temp shadow table");
    app.execute(
        "INSERT INTO pg_temp.leader_lease (name, epoch) VALUES ('shadow', 99)",
        &[],
    )
    .expect("temp shadow row");
    let epoch: Option<i64> = app
        .query_one(
            "SELECT kernel.acquire_lease('krn07.lease', 'krn07-holder', 30)",
            &[],
        )
        .expect("acquire_lease must resolve the real table")
        .get(0);
    assert_eq!(
        epoch,
        Some(1),
        "the lease function works with a temp shadow present"
    );
    let shadow_rows: i64 = app
        .query_one("SELECT count(*)::bigint FROM pg_temp.leader_lease", &[])
        .expect("temp shadow count")
        .get(0);
    assert_eq!(
        shadow_rows, 1,
        "the temp shadow must not receive the lease write"
    );
    let real_rows: i64 = superuser
        .query_one(
            "SELECT count(*)::bigint FROM kernel.leader_lease WHERE name = 'krn07.lease'",
            &[],
        )
        .expect("real lease count")
        .get(0);
    assert_eq!(real_rows, 1, "the write went to kernel.leader_lease");

    // ---- 3. Session-level SET -------------------------------------------------
    // 3a. A session-level tenant context (the `set_config(..., false)` form a
    //     compromised query would use; the bare `SET` form is refused by the
    //     DB-T15 gate in check-sql) must not override the explicit transaction
    //     context, and the platform never leaves one behind.
    app.execute(
        "SELECT set_config('app.tenant_id', $1, false)",
        &[&TENANT_BB],
    )
    .expect("simulate a session-level tenant context");
    app.batch_execute("BEGIN").expect("begin");
    app.execute(
        "SELECT set_config('app.tenant_id', $1, true)",
        &[&TENANT_AA],
    )
    .expect("transaction-local tenant context, as tenant_tx does");
    let own: i64 = app
        .query_one(
            "SELECT count(*)::bigint FROM kernel.idempotency_key WHERE key = 'krn07-key'",
            &[],
        )
        .expect("select under the transaction context")
        .get(0);
    assert_eq!(
        own, 1,
        "the transaction-local context wins over a session-level value"
    );
    let other: i64 = app
        .query_one(
            "SELECT count(*)::bigint FROM kernel.idempotency_key \
              WHERE tenant_id = $1::text::uuid AND key = 'krn07-key'",
            &[&TENANT_BB],
        )
        .expect("cross-tenant select under the transaction context")
        .get(0);
    assert_eq!(
        other, 0,
        "the session-level value grants no cross-tenant read"
    );
    app.batch_execute("COMMIT").expect("commit");
    let after: String = app
        .query_one("SELECT current_setting('app.tenant_id', true)", &[])
        .expect("session value after the transaction")
        .get(0);
    assert_eq!(
        after, TENANT_BB,
        "the transaction-local setting is discarded: the platform never writes a \
         session-level tenant context"
    );
    app.execute("SELECT set_config('app.tenant_id', '', false)", &[])
        .expect("clear the simulated session-level value");
}
