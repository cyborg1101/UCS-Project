//! `DBM-04` for `kernel.idempotency_key`: ENABLE + FORCE RLS, tenant policy,
//! owner policy for the SECURITY DEFINER purge function, explicit grants and
//! tenant isolation (PF-T10, SAD v3.2 §11.1, §12.2–12.3).
//!
//! Container test (PostgreSQL 17 via `ums-test-kit`); verified on Linux CI
//! (`DEC-17`) and BLOCKED on a host without Docker.
#![allow(clippy::expect_used, clippy::unwrap_used)]

use std::sync::{Mutex, MutexGuard, PoisonError};

use ums_test_kit::db::TestDb;

const TENANT_AA: &str = "11111111-1111-4111-8111-111111111111";
const TENANT_BB: &str = "22222222-2222-4222-8222-222222222222";

fn container_guard() -> MutexGuard<'static, ()> {
    static LOCK: Mutex<()> = Mutex::new(());
    LOCK.lock().unwrap_or_else(PoisonError::into_inner)
}

// trace: PF-T10, DBM-04, IDM-05, SAD-11.1, SAD-12.2
#[test]
fn dbm_04_kernel_idempotency_key_has_force_rls_tenant_policy_and_purge_function() {
    let _guard = container_guard();
    let db = TestDb::fresh().expect("test database");
    let mut app = db.client_as("app_kernel").expect("app_kernel connection");

    let rls = app
        .query_one(
            "SELECT c.relrowsecurity, c.relforcerowsecurity, c.relkind::text
               FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace
              WHERE n.nspname = 'kernel' AND c.relname = 'idempotency_key'",
            &[],
        )
        .expect("kernel.idempotency_key must exist");
    let enabled: bool = rls.get(0);
    let forced: bool = rls.get(1);
    let kind: String = rls.get(2);
    assert!(
        enabled,
        "kernel.idempotency_key must ENABLE ROW LEVEL SECURITY"
    );
    assert!(
        forced,
        "kernel.idempotency_key must FORCE ROW LEVEL SECURITY"
    );
    assert_eq!(
        kind, "r",
        "kernel.idempotency_key must be an ordinary table"
    );

    let tenant_policies: i64 = app
        .query_one(
            "SELECT count(*)::bigint FROM pg_policy p
               JOIN pg_class c ON c.oid = p.polrelid
               JOIN pg_namespace n ON n.oid = c.relnamespace
              WHERE n.nspname = 'kernel' AND c.relname = 'idempotency_key'
                AND p.polname = 'tenant_isolation'
                AND pg_get_expr(p.polqual, p.polrelid) LIKE '%app.tenant_id%'
                AND pg_get_expr(p.polwithcheck, p.polrelid) LIKE '%app.tenant_id%'",
            &[],
        )
        .expect("tenant policy query")
        .get(0);
    assert_eq!(
        tenant_policies, 1,
        "one tenant_isolation policy is required"
    );

    let owner_policies: i64 = app
        .query_one(
            "SELECT count(*)::bigint FROM pg_policy p
               JOIN pg_class c ON c.oid = p.polrelid
               JOIN pg_namespace n ON n.oid = c.relnamespace
              WHERE n.nspname = 'kernel' AND c.relname = 'idempotency_key'
                AND p.polname = 'owner_all'",
            &[],
        )
        .expect("owner policy query")
        .get(0);
    assert_eq!(
        owner_policies, 1,
        "one owner_all policy is required for purge"
    );

    // Primary key starts with tenant_id (SAD §12.3).
    let pk_leading_tenant: bool = app
        .query_one(
            "SELECT EXISTS (
               SELECT 1 FROM pg_index i
                 JOIN pg_class c ON c.oid = i.indrelid
                 JOIN pg_namespace n ON n.oid = c.relnamespace
                 JOIN pg_attribute a ON a.attrelid = c.oid AND a.attnum = ANY(i.indkey)
                WHERE n.nspname = 'kernel' AND c.relname = 'idempotency_key'
                  AND i.indisprimary AND a.attname = 'tenant_id'
                  AND a.attnum = i.indkey[0]
             )",
            &[],
        )
        .expect("primary key query")
        .get(0);
    assert!(
        pk_leading_tenant,
        "PRIMARY KEY (tenant_id, key) is required"
    );

    // Purge function: SECURITY DEFINER with pinned search_path, no PUBLIC execute.
    let purge: bool = app
        .query_one(
            "SELECT EXISTS (
               SELECT 1 FROM pg_proc p JOIN pg_namespace n ON n.oid = p.pronamespace
                WHERE n.nspname = 'kernel' AND p.proname = 'purge_expired_idempotency'
                  AND p.prosecdef
                  AND EXISTS (
                    SELECT 1 FROM unnest(coalesce(p.proconfig, ARRAY[]::text[])) c
                     WHERE c LIKE 'search_path=%pg_temp'
                  )
             )",
            &[],
        )
        .expect("purge function query")
        .get(0);
    assert!(
        purge,
        "kernel.purge_expired_idempotency must be pinned SECURITY DEFINER"
    );

    let public_exec: bool = app
        .query_one(
            "SELECT has_function_privilege('public', 'kernel.purge_expired_idempotency(timestamptz, integer)'::regprocedure, 'EXECUTE')",
            &[],
        )
        .expect("PUBLIC execute query")
        .get(0);
    assert!(!public_exec, "PUBLIC must not execute the purge function");

    for privilege in ["SELECT", "INSERT", "UPDATE", "DELETE"] {
        let allowed: bool = app
            .query_one(
                "SELECT has_table_privilege('app_kernel', 'kernel.idempotency_key', $1)",
                &[&privilege],
            )
            .expect("table privilege query")
            .get(0);
        assert!(
            allowed,
            "app_kernel must hold {privilege} on kernel.idempotency_key"
        );
    }

    // Tenant isolation through RLS: insert under AA, BB does not see AA's row;
    // the same key is independent in BB; no tenant context hides every row.
    app.batch_execute("BEGIN").expect("begin");
    app.execute(
        "SELECT set_config('app.tenant_id', $1, true)",
        &[&TENANT_AA],
    )
    .expect("set tenant AA");
    app.execute(
        "INSERT INTO kernel.idempotency_key (tenant_id, key, request_hash, status, created_at, expires_at) \
         VALUES ($1::text::uuid, 'dbm04-key', decode(repeat('ab', 32), 'hex'), 'pending', now(), now() + interval '1 hour')",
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
    let visible_bb: i64 = app
        .query_one(
            "SELECT count(*)::bigint FROM kernel.idempotency_key WHERE key = 'dbm04-key'",
            &[],
        )
        .expect("select under BB")
        .get(0);
    assert_eq!(visible_bb, 0, "tenant BB must not see tenant AA's key");
    app.execute(
        "INSERT INTO kernel.idempotency_key (tenant_id, key, request_hash, status, created_at, expires_at) \
         VALUES ($1::text::uuid, 'dbm04-key', decode(repeat('cd', 32), 'hex'), 'pending', now(), now() + interval '1 hour')",
        &[&TENANT_BB],
    )
    .expect("same key is independent under BB");
    app.batch_execute("COMMIT").expect("commit");

    app.batch_execute("BEGIN").expect("begin");
    let without_tenant: i64 = app
        .query_one("SELECT count(*)::bigint FROM kernel.idempotency_key", &[])
        .expect("select without tenant context")
        .get(0);
    assert_eq!(without_tenant, 0, "no tenant setting must hide every row");
    let err = app
        .execute(
            "INSERT INTO kernel.idempotency_key (tenant_id, key, request_hash, status, created_at, expires_at) \
             VALUES ($1::text::uuid, 'dbm04-no-tenant', decode(repeat('ef', 32), 'hex'), 'pending', now(), now() + interval '1 hour')",
            &[&TENANT_AA],
        )
        .expect_err("insert without tenant must be rejected by RLS");
    assert_eq!(err.code().map(|c| c.code()), Some("42501"));
    app.batch_execute("ROLLBACK").expect("rollback");
}
