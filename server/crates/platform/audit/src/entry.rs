//! `AuditEntry` and `audit.append()` (plan §5.10; SAD v3.2 §15.5, §12.5;
//! `X-29`).
//!
//! The entry mirrors the arguments of the migrated `audit.append(...)`
//! SECURITY DEFINER function: tenant, actor and correlation come from the
//! caller's `tenant_tx` context (`app.tenant_id`, `app.user_id`,
//! `app.correlation_id`) and are never passed by hand. The type carries no
//! content fields (`AUD-06`): identifiers and operation metadata only.

use serde::{Deserialize, Serialize};
use ums_db::TenantTx;
use uuid::Uuid;

use crate::AuditError;

/// The complete field set of [`AuditEntry`] (`AUD-06`).
pub const AUDIT_ENTRY_FIELDS: &[&str] = &[
    "action",
    "resource_type",
    "resource_id",
    "purpose",
    "details",
    "actor_role",
];

/// Field names that would carry content or personal data and must never
/// appear on [`AuditEntry`] (`X-29`, `SAD §12.5`).
pub const FORBIDDEN_CONTENT_FIELDS: &[&str] = &[
    "content",
    "body",
    "text",
    "document",
    "description",
    "answer",
    "payload",
    "details_text",
    "file",
    "student_name",
    "email",
];

/// One audit entry written inside the caller's business transaction.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AuditEntry {
    /// Action code (required, non-blank), e.g. `EXAM.PAPER_FINALIZED`.
    pub action: String,
    /// Resource type the action applies to.
    #[serde(default)]
    pub resource_type: Option<String>,
    /// Resource identifier the action applies to.
    #[serde(default)]
    pub resource_id: Option<Uuid>,
    /// Declared purpose of the operation.
    #[serde(default)]
    pub purpose: Option<String>,
    /// Operation metadata only; never document content or sensitive values.
    #[serde(default)]
    pub details: Option<serde_json::Value>,
    /// Acting role label.
    #[serde(default)]
    pub actor_role: Option<String>,
}

impl AuditEntry {
    /// Build an entry with the required `action`.
    #[must_use]
    pub fn new(action: impl Into<String>) -> Self {
        Self {
            action: action.into(),
            resource_type: None,
            resource_id: None,
            purpose: None,
            details: None,
            actor_role: None,
        }
    }

    /// Validate the entry before it reaches the database.
    ///
    /// # Errors
    /// Returns [`AuditError::InvalidEntry`] when `action` is blank.
    pub fn validate(&self) -> Result<(), AuditError> {
        if self.action.trim().is_empty() {
            return Err(AuditError::InvalidEntry(
                "audit action must not be empty".to_string(),
            ));
        }
        Ok(())
    }
}

/// Append `entry` inside the caller's `tenant_tx` and return the assigned
/// `seq`.
///
/// Executes only the existing `audit.append(...)` SECURITY DEFINER function;
/// no application role holds a table privilege on `audit.audit_entry`
/// (`SAD §12.2`).
///
/// # Errors
/// Returns [`AuditError::InvalidEntry`] for a blank action and
/// [`AuditError::Db`] when the database call fails.
pub async fn append(tx: &mut TenantTx, entry: &AuditEntry) -> Result<i64, AuditError> {
    entry.validate()?;
    let resource_id = entry
        .resource_id
        .map(|id| id.to_string())
        .unwrap_or_default();
    let details = entry
        .details
        .as_ref()
        .map(serde_json::Value::to_string)
        .unwrap_or_default();
    let seq = tx
        .query_scalar_i64_with(
            "SELECT audit.append($1, NULLIF($2::text, ''), NULLIF($3::text, '')::uuid, \
             NULLIF($4::text, ''), NULLIF($5::text, '')::jsonb, NULLIF($6::text, ''))",
            &[
                entry.action.as_str(),
                entry.resource_type.as_deref().unwrap_or(""),
                resource_id.as_str(),
                entry.purpose.as_deref().unwrap_or(""),
                details.as_str(),
                entry.actor_role.as_deref().unwrap_or(""),
            ],
        )
        .await
        .map_err(|err| AuditError::Db(err.to_string()))?;
    Ok(seq)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::unwrap_used)]

    use super::{AuditEntry, AUDIT_ENTRY_FIELDS, FORBIDDEN_CONTENT_FIELDS};

    fn declared_fields(source: &str) -> Vec<String> {
        let mut fields = Vec::new();
        let mut in_struct = false;
        for line in source.lines() {
            let trimmed = line.trim();
            if trimmed.starts_with("pub struct AuditEntry {") {
                in_struct = true;
                continue;
            }
            if in_struct {
                if trimmed == "}" {
                    break;
                }
                if let Some(rest) = trimmed.strip_prefix("pub ") {
                    if let Some((name, _)) = rest.split_once(':') {
                        fields.push(name.trim().to_string());
                    }
                }
            }
        }
        fields
    }

    // trace: PF-T11, AUD-06, X-29, SAD-15.5
    #[test]
    fn audit_entry_rejects_undefined_fields() {
        let error = serde_json::from_str::<AuditEntry>(
            r#"{"action":"EXAM.PAPER_FINALIZED","student_answer":"secret"}"#,
        )
        .expect_err("undefined fields must be rejected");
        assert!(
            error.to_string().contains("unknown field"),
            "unexpected serde error: {error}"
        );
    }

    // trace: PF-T11, AUD-06, X-29, SAD-15.5
    #[test]
    fn audit_entry_type_has_no_content_fields_static_check() {
        let source = include_str!("entry.rs");
        let declared = declared_fields(source);
        assert_eq!(
            declared, AUDIT_ENTRY_FIELDS,
            "the declared AuditEntry fields must match the allowlist exactly"
        );

        let serialized = serde_json::to_value(AuditEntry {
            action: "EXAM.PAPER_FINALIZED".to_string(),
            resource_type: Some("exam.paper".to_string()),
            resource_id: Some(uuid::Uuid::nil()),
            purpose: Some("finalize".to_string()),
            details: Some(serde_json::json!({"paper": 1})),
            actor_role: Some("admin".to_string()),
        })
        .expect("serialize entry");
        let keys: Vec<&str> = serialized
            .as_object()
            .expect("entry serializes to an object")
            .keys()
            .map(String::as_str)
            .collect();
        for key in &keys {
            assert!(
                AUDIT_ENTRY_FIELDS.contains(key),
                "serialized key {key} is not allowlisted"
            );
            assert!(
                !FORBIDDEN_CONTENT_FIELDS.contains(key),
                "serialized key {key} is a forbidden content field"
            );
        }
        for field in &declared {
            assert!(
                !FORBIDDEN_CONTENT_FIELDS.contains(&field.as_str()),
                "AuditEntry field {field} carries content or personal data"
            );
        }
    }

    // trace: PF-T11, AUD-06, SAD-12.5, SAD-15.5
    #[test]
    fn audit_entry_rejects_blank_action() {
        let entry = AuditEntry::new("   ");
        let err = entry.validate().expect_err("blank action must be rejected");
        assert!(matches!(err, crate::AuditError::InvalidEntry(_)));
    }
}
