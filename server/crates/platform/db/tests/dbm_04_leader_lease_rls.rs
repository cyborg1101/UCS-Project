//! `DBM-04` for `kernel.leader_lease`: the table exists with ENABLE + FORCE RLS
//! and an owner-only policy, the lease functions are SECURITY DEFINER with a
//! pinned `search_path`, PUBLIC cannot execute them, `app_kernel` can execute
//! them but cannot touch the table directly (PF-T08, SAD v3.2 §12.2, §13.2).
//!
//! Container test (PostgreSQL 17 via `ums-test-kit`); verified on Linux CI
//! (`DEC-17`) and BLOCKED on a host without Docker.
#![allow(clippy::expect_used, clippy::unwrap_used)]

mod common;

use common::container_guard;
use ums_test_kit::db::TestDb;

// trace: PF-T08, DBM-04, DB-T14, SAD-12.2, SAD-13.2
#[test]
fn dbm_04_kernel_leader_lease_has_force_rls_and_owner_only_functions() {
    let _guard = container_guard();
    let db = TestDb::fresh().expect("test database");
    let mut app = db.client_as("app_kernel").expect("app_kernel connection");

    // Positive: the table exists with ENABLE + FORCE RLS and an owner-gated policy.
    let rls = app
        .query_one(
            "SELECT c.relrowsecurity, c.relforcerowsecurity, c.relkind::text
               FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace
              WHERE n.nspname = 'kernel' AND c.relname = 'leader_lease'",
            &[],
        )
        .expect("kernel.leader_lease must exist");
    let enabled: bool = rls.get(0);
    let forced: bool = rls.get(1);
    let kind: String = rls.get(2);
    assert!(
        enabled,
        "kernel.leader_lease must ENABLE ROW LEVEL SECURITY"
    );
    assert!(forced, "kernel.leader_lease must FORCE ROW LEVEL SECURITY");
    assert_eq!(kind, "r", "kernel.leader_lease must be an ordinary table");

    let policies: i64 = app
        .query_one(
            "SELECT count(*)::bigint FROM pg_policy p
               JOIN pg_class c ON c.oid = p.polrelid
               JOIN pg_namespace n ON n.oid = c.relnamespace
              WHERE n.nspname = 'kernel' AND c.relname = 'leader_lease'
                AND pg_get_expr(p.polqual, p.polrelid) LIKE '%owner_kernel%'
                AND pg_get_expr(p.polwithcheck, p.polrelid) LIKE '%owner_kernel%'",
            &[],
        )
        .expect("policy catalog query")
        .get(0);
    assert!(
        policies >= 1,
        "kernel.leader_lease needs an owner_kernel policy for USING and WITH CHECK"
    );

    // The three lease functions are SECURITY DEFINER with a pinned pg_temp search_path.
    let functions: i64 = app
        .query_one(
            "SELECT count(*)::bigint
               FROM pg_proc p JOIN pg_namespace n ON n.oid = p.pronamespace
              WHERE n.nspname = 'kernel'
                AND p.proname IN ('acquire_lease', 'renew_lease', 'release_lease')
                AND p.prosecdef
                AND EXISTS (
                  SELECT 1 FROM unnest(coalesce(p.proconfig, ARRAY[]::text[])) c
                   WHERE c LIKE 'search_path=%pg_temp'
                )",
            &[],
        )
        .expect("function catalog query")
        .get(0);
    assert_eq!(
        functions, 3,
        "three pinned SECURITY DEFINER lease functions"
    );

    // No kernel function is executable by PUBLIC.
    let public_exec: bool = app
        .query_one(
            "SELECT coalesce(bool_or(has_function_privilege('public', p.oid, 'EXECUTE')), false)
               FROM pg_proc p JOIN pg_namespace n ON n.oid = p.pronamespace
              WHERE n.nspname = 'kernel'",
            &[],
        )
        .expect("PUBLIC EXECUTE query")
        .get(0);
    assert!(!public_exec, "no kernel function may be PUBLIC-executable");

    // app_kernel has EXECUTE on the lease functions.
    for (name, args) in [
        ("acquire_lease", "text, text, int"),
        ("renew_lease", "text, bigint, int"),
        ("release_lease", "text, bigint"),
    ] {
        let signature = format!("kernel.{name}({args})");
        let allowed: bool = app
            .query_one(
                &format!(
                    "SELECT has_function_privilege('app_kernel', '{signature}'::regprocedure, 'EXECUTE')"
                ),
                &[],
            )
            .expect("app_kernel EXECUTE query")
            .get(0);
        assert!(allowed, "app_kernel must hold EXECUTE on {signature}");
    }

    // Negative: app_kernel holds no direct privilege on the table.
    for privilege in ["SELECT", "INSERT", "UPDATE", "DELETE"] {
        let allowed: bool = app
            .query_one(
                "SELECT has_table_privilege('app_kernel', 'kernel.leader_lease', $1)",
                &[&privilege],
            )
            .expect("table privilege query")
            .get(0);
        assert!(
            !allowed,
            "app_kernel must not hold {privilege} on kernel.leader_lease"
        );
    }
    let err = app
        .query_one("SELECT count(*)::bigint FROM kernel.leader_lease", &[])
        .expect_err("app_kernel direct SELECT must be denied");
    assert_eq!(err.code().map(|c| c.code()), Some("42501"));
}
