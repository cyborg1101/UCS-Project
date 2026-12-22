//! `CFG-07`: `Secret<T>` must not implement `Debug`, `Display`, `Serialize` or
//! `Clone` (compile-fail).

// trace: PF-T03, CFG-07, SAD-15.9
#[test]
fn cfg_07_secret_has_no_debug_display_serialize_or_clone() {
    let t = trybuild::TestCases::new();
    t.compile_fail("tests/ui/fail/*.rs");
}
