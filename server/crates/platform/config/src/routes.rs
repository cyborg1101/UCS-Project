//! Route-group classification read by the `ums-server` middleware (`PF-T17`).
//!
//! The exam group decides the reserved part of the concurrency quota
//! (`DEC-PF-16`, `DEC-PF-18`, SAD v3.2 §5.2, §7.1) and the upload group decides the
//! 25 MB body limit (`DEC-PF-20`, SAD v3.2 §5.2, §11.2). Both are configuration,
//! never a hard-coded path inside the middleware.
//!
//! trace: PF-T17, KRN-04, KRN-08, DEC-PF-16, DEC-PF-18, DEC-PF-20, SAD-5.2, SAD-7.1

use crate::settings::ConfigError;

/// SAD v3.2 §7.1 exam group (`DEC-PF-18`): `/sync/v1` and `/bff/v1/exam/*` (the
/// unlock key is `/bff/v1/exam/{id}/key`; the SAD's unnamed "delivery" route is
/// assumed under `/sync/v1`).
pub const DEFAULT_EXAM_PREFIXES: [&str; 2] = ["/sync/v1", "/bff/v1/exam/"];

/// Upload prefixes of the 25 MB limit (`DEC-PF-20`). The SAD names no upload
/// route: this is the approved working value to confirm against the real files
/// endpoints (`ISSUE-PF17-02`).
pub const DEFAULT_UPLOAD_PREFIXES: [&str; 2] = ["/api/v1/files/", "/bff/v1/files/"];

/// Environment key overriding [`DEFAULT_EXAM_PREFIXES`] (comma-separated prefixes).
pub const EXAM_PREFIXES_KEY: &str = "UMS_EXAM_ROUTE_PREFIXES";
/// Environment key overriding [`DEFAULT_UPLOAD_PREFIXES`] (comma-separated prefixes).
pub const UPLOAD_PREFIXES_KEY: &str = "UMS_UPLOAD_ROUTE_PREFIXES";

/// The configured route prefixes of the two middleware route groups.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RouteGroups {
    exam_prefixes: Vec<String>,
    upload_prefixes: Vec<String>,
}

impl Default for RouteGroups {
    fn default() -> Self {
        Self {
            exam_prefixes: DEFAULT_EXAM_PREFIXES
                .iter()
                .map(|prefix| (*prefix).to_string())
                .collect(),
            upload_prefixes: DEFAULT_UPLOAD_PREFIXES
                .iter()
                .map(|prefix| (*prefix).to_string())
                .collect(),
        }
    }
}

impl RouteGroups {
    /// Build the groups from explicit prefix lists; every prefix must start with `/`.
    ///
    /// # Errors
    /// Returns [`ConfigError::InvalidValue`] naming `key` when a list is empty or
    /// carries a prefix that does not start with `/`.
    pub fn new(
        key: &str,
        exam_prefixes: impl IntoIterator<Item = String>,
        upload_prefixes: impl IntoIterator<Item = String>,
    ) -> Result<Self, ConfigError> {
        Ok(Self {
            exam_prefixes: validate(key, exam_prefixes)?,
            upload_prefixes: validate(key, upload_prefixes)?,
        })
    }

    /// Read the groups from environment values (`UMS_EXAM_ROUTE_PREFIXES`,
    /// `UMS_UPLOAD_ROUTE_PREFIXES`); an absent key keeps the decision default.
    ///
    /// # Errors
    /// Returns [`ConfigError::InvalidValue`] when a list is present but empty or
    /// carries a prefix that does not start with `/`; the value is never echoed.
    pub fn from_env<F>(get: &F) -> Result<Self, ConfigError>
    where
        F: Fn(&str) -> Option<String>,
    {
        let exam = list_or_default(
            get(EXAM_PREFIXES_KEY),
            EXAM_PREFIXES_KEY,
            &DEFAULT_EXAM_PREFIXES,
        )?;
        let upload = list_or_default(
            get(UPLOAD_PREFIXES_KEY),
            UPLOAD_PREFIXES_KEY,
            &DEFAULT_UPLOAD_PREFIXES,
        )?;
        Ok(Self {
            exam_prefixes: exam,
            upload_prefixes: upload,
        })
    }

    /// The configured exam-group prefixes.
    #[must_use]
    pub fn exam_prefixes(&self) -> &[String] {
        &self.exam_prefixes
    }

    /// The configured upload-group prefixes.
    #[must_use]
    pub fn upload_prefixes(&self) -> &[String] {
        &self.upload_prefixes
    }

    /// Whether `path` belongs to the exam group (`DEC-PF-16` reserved quota).
    #[must_use]
    pub fn is_exam(&self, path: &str) -> bool {
        self.exam_prefixes
            .iter()
            .any(|prefix| path_matches(path, prefix))
    }

    /// Whether `path` belongs to the upload group (25 MB body limit).
    #[must_use]
    pub fn is_upload(&self, path: &str) -> bool {
        self.upload_prefixes
            .iter()
            .any(|prefix| path_matches(path, prefix))
    }
}

fn validate(
    key: &str,
    prefixes: impl IntoIterator<Item = String>,
) -> Result<Vec<String>, ConfigError> {
    let mut out = Vec::new();
    for prefix in prefixes {
        if !prefix.starts_with('/') {
            return Err(ConfigError::InvalidValue {
                key: key.to_string(),
                reason: "a route prefix must start with '/'".to_string(),
            });
        }
        out.push(prefix);
    }
    if out.is_empty() {
        return Err(ConfigError::InvalidValue {
            key: key.to_string(),
            reason: "at least one route prefix is required".to_string(),
        });
    }
    Ok(out)
}

fn list_or_default(
    value: Option<String>,
    key: &str,
    default: &[&str],
) -> Result<Vec<String>, ConfigError> {
    match value {
        None => Ok(default.iter().map(|prefix| (*prefix).to_string()).collect()),
        Some(raw) => {
            let prefixes: Vec<String> = raw
                .split(',')
                .map(|part| part.trim().to_string())
                .filter(|part| !part.is_empty())
                .collect();
            validate(key, prefixes)
        }
    }
}

/// A path belongs to a prefix when it equals it, or continues it at a `/`
/// boundary (a prefix that already ends in `/` continues directly).
fn path_matches(path: &str, prefix: &str) -> bool {
    if path == prefix {
        return true;
    }
    if prefix.ends_with('/') {
        return path.starts_with(prefix);
    }
    path.len() > prefix.len()
        && path.starts_with(prefix)
        && path.as_bytes().get(prefix.len()) == Some(&b'/')
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::unwrap_used)]

    use super::{
        RouteGroups, DEFAULT_EXAM_PREFIXES, DEFAULT_UPLOAD_PREFIXES, EXAM_PREFIXES_KEY,
        UPLOAD_PREFIXES_KEY,
    };
    use crate::settings::ConfigError;

    // trace: PF-T17, KRN-04, DEC-PF-16, DEC-PF-18, SAD-7.1
    #[test]
    fn default_exam_group_matches_sad_7_1_prefixes() {
        let groups = RouteGroups::default();
        assert_eq!(groups.exam_prefixes(), DEFAULT_EXAM_PREFIXES);
        assert!(groups.is_exam("/sync/v1"));
        assert!(groups.is_exam("/sync/v1/batch"));
        assert!(groups.is_exam("/bff/v1/exam/01J9/key"));
        assert!(!groups.is_exam("/bff/v1/exam"));
        assert!(!groups.is_exam("/sync/v10"));
        assert!(!groups.is_exam("/bff/v1/student/home"));
        assert!(!groups.is_exam("/api/v1/probe"));
    }

    // trace: PF-T17, KRN-08, DEC-PF-20, SAD-5.2
    #[test]
    fn default_upload_group_is_the_approved_working_value() {
        let groups = RouteGroups::default();
        assert_eq!(groups.upload_prefixes(), DEFAULT_UPLOAD_PREFIXES);
        assert!(groups.is_upload("/api/v1/files/upload"));
        assert!(groups.is_upload("/bff/v1/files/receipt"));
        assert!(!groups.is_upload("/api/v1/files"));
        assert!(!groups.is_upload("/api/v1/filesx/upload"));
        assert!(!groups.is_upload("/api/v1/probe"));
    }

    // trace: PF-T17, KRN-04, KRN-08, DEC-PF-18, DEC-PF-20
    #[test]
    fn environment_overrides_replace_the_defaults() {
        let groups = RouteGroups::from_env(&|key| match key {
            EXAM_PREFIXES_KEY => Some("/exam-probe, /bff/v1/exam/".to_string()),
            UPLOAD_PREFIXES_KEY => Some("/api/v1/uploads".to_string()),
            _ => None,
        })
        .expect("valid environment values");
        assert_eq!(
            groups.exam_prefixes(),
            &vec!["/exam-probe".to_string(), "/bff/v1/exam/".to_string()]
        );
        assert!(groups.is_exam("/exam-probe/session"));
        assert!(groups.is_upload("/api/v1/uploads/1"));
        assert!(!groups.is_exam("/sync/v1"));

        let defaulted = RouteGroups::from_env(&|_| None).expect("defaults apply");
        assert_eq!(defaulted, RouteGroups::default());
    }

    // trace: PF-T17, CFG-05, SAD-11.1
    #[test]
    fn invalid_prefix_lists_are_rejected_without_echoing_the_value() {
        let err = RouteGroups::from_env(&|key| match key {
            EXAM_PREFIXES_KEY => Some("sync/v1".to_string()),
            _ => None,
        })
        .expect_err("a prefix without a leading slash is rejected");
        assert!(
            matches!(err, ConfigError::InvalidValue { ref key, .. } if key == EXAM_PREFIXES_KEY)
        );
        assert!(!err.to_string().contains("sync/v1"));

        let empty = RouteGroups::from_env(&|key| match key {
            UPLOAD_PREFIXES_KEY => Some("  ,  ".to_string()),
            _ => None,
        })
        .expect_err("an empty list is rejected");
        assert!(matches!(empty, ConfigError::InvalidValue { .. }));
    }
}
