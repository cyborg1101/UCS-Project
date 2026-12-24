//! `DB-T10`: a module accessing a raw `PgPool` fails to compile (DR-A6), while
//! the public module-pool / P-05 API compiles.
#![allow(clippy::expect_used, clippy::unwrap_used)]

// trace: PF-T07, DB-T10, DR-A6, SAD-10.5
#[test]
fn db_t10_raw_pgpool_is_not_accessible_and_p05_api_compiles() {
    let t = trybuild::TestCases::new();
    t.pass("tests/ui/pass/module_pool_api.rs");
    t.compile_fail("tests/ui/fail/raw_pool.rs");
}

// trace: PF-T08, K04-T06.1, SAD-11.3
#[test]
fn k04_t06_1_tenant_tx_hands_out_no_raw_connection_pool_or_release() {
    let t = trybuild::TestCases::new();
    t.compile_fail("tests/ui/fail/tenant_tx_internals.rs");
}
