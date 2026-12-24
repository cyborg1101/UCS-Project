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
