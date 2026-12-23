//! `CRY-07`: `CFG-06` applies to `Dek` and all key types (`ZeroizeOnDrop`).
//! Uses trybuild `pass` so a missing bound fails this test cleanly.

// trace: PF-T04, CRY-07, CFG-06, SAD-15.9
#[test]
fn cry_07_dek_and_key_types_implement_zeroize_on_drop() {
    let t = trybuild::TestCases::new();
    t.pass("tests/ui/pass/zeroize_bound.rs");
}
