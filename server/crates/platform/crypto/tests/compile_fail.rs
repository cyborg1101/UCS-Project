//! `CRY-07`: `CFG-07` applies to `Dek` (and key types): no `Debug`,
//! `Display`, `Serialize` or `Clone`.

// trace: PF-T04, CRY-07, CFG-07
#[test]
fn cry_07_dek_has_no_debug_display_serialize_or_clone() {
    let t = trybuild::TestCases::new();
    t.compile_fail("tests/ui/fail/*.rs");
}
