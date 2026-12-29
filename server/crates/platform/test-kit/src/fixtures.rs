//! `fx_m01..fx_m16` fixture schemas (`PF-T13`, plan §6.1.2, `MSG-E06`).
//!
//! Sixteen throwaway module schemas for the concurrent-commit event test
//! (`MSG-E06`, 16 modules at 500 events/s, nightly Compose). They are created
//! inside `ums-test-kit` only — never in `db/migrations` — by rendering the
//! `ums-messaging` outbox and consumer SQL templates for each schema. The
//! generator keeps the names here so every test and load generator agrees on
//! the same sixteen identifiers.

/// The sixteen fixture schema names `fx_m01`..`fx_m16` (plan §6.1.2).
pub const FIXTURE_SCHEMAS: [&str; 16] = [
    "fx_m01", "fx_m02", "fx_m03", "fx_m04", "fx_m05", "fx_m06", "fx_m07", "fx_m08", "fx_m09",
    "fx_m10", "fx_m11", "fx_m12", "fx_m13", "fx_m14", "fx_m15", "fx_m16",
];

/// The `fx_m01..fx_m16` fixture schema names.
#[must_use]
pub fn fixture_schemas() -> &'static [&'static str] {
    &FIXTURE_SCHEMAS
}

/// Event type used by the fixture modules in `MSG-E06`.
#[must_use]
pub fn fixture_event_type(schema: &str) -> String {
    format!("{schema}.fixture_written")
}

#[cfg(test)]
mod tests {
    use super::{fixture_event_type, fixture_schemas, FIXTURE_SCHEMAS};

    // trace: PF-T13, MSG-E06, SAD-17.5
    #[test]
    fn sixteen_fixture_schemas_are_named_fx_m01_to_fx_m16() {
        assert_eq!(fixture_schemas().len(), 16);
        let unique: std::collections::BTreeSet<&str> = fixture_schemas().iter().copied().collect();
        assert_eq!(unique.len(), 16, "fixture schema names are unique");
        for (index, schema) in FIXTURE_SCHEMAS.iter().enumerate() {
            assert_eq!(*schema, format!("fx_m{:02}", index + 1));
            assert_eq!(
                fixture_event_type(schema),
                format!("{schema}.fixture_written")
            );
        }
    }
}
