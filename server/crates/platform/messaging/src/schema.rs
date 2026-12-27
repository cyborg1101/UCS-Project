//! Schema identifier validation (legacy ISSUE-011 parity; plan §5.11.1).
//!
//! A schema name is interpolated into SQL text (PostgreSQL cannot bind an
//! identifier), so it must be syntactically safe AND an explicitly approved
//! module schema. Relay and `outbox_write` reject an invalid schema before any
//! SQL runs.

use crate::MsgError;

/// The sixteen module schemas of SAD v3.2 §6.1 (the approved set).
pub const APPROVED_SCHEMAS: [&str; 16] = [
    "identity",
    "tenancy",
    "academic",
    "cohort",
    "facilities",
    "attendance",
    "qbank",
    "exam",
    "aigrading",
    "integrity",
    "payment",
    "conversation",
    "files",
    "notification",
    "reporting",
    "kernel",
];

/// PostgreSQL identifier limit is NAMEDATALEN - 1 = 63 bytes.
const MAX_IDENTIFIER_BYTES: usize = 63;

/// A validated, approved module schema name.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SchemaName(String);

impl SchemaName {
    /// Validate `value`: safe lowercase identifier and in [`APPROVED_SCHEMAS`].
    ///
    /// # Errors
    /// Returns [`MsgError::InvalidSchema`] for any other value.
    pub fn new(value: &str) -> Result<Self, MsgError> {
        if value.is_empty() {
            return Err(MsgError::InvalidSchema(
                "schema must not be empty".to_string(),
            ));
        }
        if value.len() > MAX_IDENTIFIER_BYTES {
            return Err(MsgError::InvalidSchema(format!(
                "schema must be at most {MAX_IDENTIFIER_BYTES} bytes"
            )));
        }
        let mut chars = value.chars();
        let first_ok = chars
            .next()
            .is_some_and(|c| c.is_ascii_lowercase() || c == '_');
        let rest_ok = chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
        if !(first_ok && rest_ok) {
            return Err(MsgError::InvalidSchema(format!(
                "{value:?} is not a safe PostgreSQL identifier"
            )));
        }
        if !APPROVED_SCHEMAS.contains(&value) {
            return Err(MsgError::InvalidSchema(format!(
                "{value:?} is not an approved module schema"
            )));
        }
        Ok(Self(value.to_string()))
    }

    /// The validated schema name.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used)]

    use super::{SchemaName, APPROVED_SCHEMAS};

    // trace: PF-T12, K08-ISSUE-011, SAD-10.7
    #[test]
    fn accepts_all_sixteen_approved_schemas() {
        for schema in APPROVED_SCHEMAS {
            let parsed = SchemaName::new(schema).expect("approved schema");
            assert_eq!(parsed.as_str(), schema);
        }
    }

    // trace: PF-T12, K08-ISSUE-011, SAD-10.7
    #[test]
    fn rejects_unsafe_and_unknown_identifiers_before_any_sql() {
        let bad = [
            "",
            "tenancy ",
            "ten ancy",
            "ten\"ancy",
            "ten'ancy",
            "ten;ancy",
            "ten--ancy",
            "ten/*x*/ancy",
            "Tenancy",
            "1tenancy",
            "ten-ancy",
            "not_a_module",
        ];
        for value in bad {
            assert!(
                SchemaName::new(value).is_err(),
                "{value:?} must be rejected"
            );
        }
        assert!(SchemaName::new(&"a".repeat(64)).is_err());
    }
}
