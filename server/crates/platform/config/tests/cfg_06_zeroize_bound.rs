//! `CFG-06`: compile-time assertion that `Secret<T>` (and future key types that
//! call the same helper) satisfy `ZeroizeOnDrop`. Uses trybuild `pass` so a
//! missing bound fails this test without breaking the rest of the test suite.

// trace: PF-T03, CFG-06, SAD-15.9
#[test]
fn cfg_06_secret_and_key_types_implement_zeroize_on_drop() {
    let t = trybuild::TestCases::new();
    t.pass("tests/ui/pass/zeroize_bound.rs");
}
