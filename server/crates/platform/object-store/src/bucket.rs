//! Bucket names and the encrypted/unencrypted marker (SAD §18.7, §15.4;
//! `DEC-PF-17`).
//!
//! SAD §18.7 names the buckets `quarantine`, `t-{tenant}`, `exam-pkg`,
//! `archive` and `audit-anchor`. `DEC-PF-17` allows `presign_get` and
//! `presign_put` only for buckets explicitly marked as not DEK-encrypted; the
//! marker is carried by the constructor used to build the [`Bucket`].

use std::fmt;

use uuid::Uuid;

use crate::StoreError;

/// A validated SAD §18.7 bucket name plus its encryption marker.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bucket {
    name: String,
    encrypted: bool,
}

impl Bucket {
    /// A bucket whose objects are DEK-encrypted (`SAD §15.4`); presigned URLs
    /// are rejected for this bucket (`DEC-PF-17`).
    pub fn encrypted(name: &str) -> Result<Self, StoreError> {
        Self::new(name, true)
    }

    /// A bucket explicitly marked as not DEK-encrypted; presigned URLs are
    /// allowed for this bucket (`DEC-PF-17`).
    pub fn unencrypted(name: &str) -> Result<Self, StoreError> {
        Self::new(name, false)
    }

    fn new(name: &str, encrypted: bool) -> Result<Self, StoreError> {
        validate_bucket_name(name).map_err(StoreError::Rejected)?;
        Ok(Self {
            name: name.to_string(),
            encrypted,
        })
    }

    /// The bucket name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Whether objects in this bucket are DEK-encrypted.
    #[must_use]
    pub fn is_encrypted(&self) -> bool {
        self.encrypted
    }
}

impl fmt::Display for Bucket {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.name)
    }
}

/// Validate a SAD §18.7 bucket name: `quarantine`, `t-{tenant}`, `exam-pkg`,
/// `archive`, or `audit-anchor`, within S3 bucket naming rules.
fn validate_bucket_name(name: &str) -> Result<(), String> {
    if name.is_empty() || name.len() > 63 {
        return Err("bucket name must be 1..=63 bytes".to_string());
    }
    if !name
        .bytes()
        .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
    {
        return Err(format!(
            "bucket name '{name}' must use lowercase ASCII letters, digits or '-'"
        ));
    }
    let first = name.as_bytes().first().copied().unwrap_or_default();
    let last = name.as_bytes().last().copied().unwrap_or_default();
    if !first.is_ascii_alphanumeric() || !last.is_ascii_alphanumeric() {
        return Err(format!(
            "bucket name '{name}' must start and end with a letter or digit"
        ));
    }

    let fixed = matches!(name, "quarantine" | "exam-pkg" | "archive" | "audit-anchor");
    let tenant_bucket = name
        .strip_prefix("t-")
        .is_some_and(|suffix| Uuid::parse_str(suffix).is_ok());
    if fixed || tenant_bucket {
        Ok(())
    } else {
        Err(format!(
            "bucket name '{name}' is not a SAD §18.7 bucket (quarantine, t-{{tenant}}, exam-pkg, archive, audit-anchor)"
        ))
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::unwrap_used)]

    use super::Bucket;
    use crate::StoreError;

    const TENANT: &str = "11111111-1111-4111-8111-111111111111";

    // trace: PF-T15, OBJ-04, DEC-PF-17, SAD-18.7
    #[test]
    fn bucket_constructors_accept_sad_18_7_names_and_carry_the_encryption_marker() {
        let tenant_bucket = Bucket::encrypted(&format!("t-{TENANT}")).expect("tenant bucket");
        assert_eq!(tenant_bucket.name(), format!("t-{TENANT}"));
        assert!(tenant_bucket.is_encrypted());

        for name in ["quarantine", "exam-pkg", "archive", "audit-anchor"] {
            let encrypted = Bucket::encrypted(name).expect("valid encrypted bucket");
            assert!(encrypted.is_encrypted());
            let unencrypted = Bucket::unencrypted(name).expect("valid unencrypted bucket");
            assert!(!unencrypted.is_encrypted());
            assert_eq!(unencrypted.name(), name);
        }
    }

    // trace: PF-T15, OBJ-04, DEC-PF-17, SAD-18.7
    #[test]
    fn bucket_constructors_reject_names_outside_sad_18_7_with_rejected() {
        let invalid_names = [
            String::new(),
            "Other".to_string(),
            "bucket with space".to_string(),
            "../escape".to_string(),
            "t-".to_string(),
            "t-not-a-uuid".to_string(),
            format!("t-{TENANT}-extra"),
            "not-a-bucket".to_string(),
            "-quarantine".to_string(),
            "quarantine-".to_string(),
        ];
        for invalid in &invalid_names {
            let err = Bucket::encrypted(invalid).expect_err("invalid bucket name must fail");
            assert!(
                matches!(&err, StoreError::Rejected(_)),
                "expected StoreError::Rejected for '{invalid}', got {err:?}"
            );
            assert_eq!(err.status(), 400);
        }
    }
}
