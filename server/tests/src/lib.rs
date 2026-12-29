//! `ums-system-tests` — cross-module tests only (SAD v3.2 §22.1, §10.2).
//!
//! Phase 0 scope: the crate exists so the workspace has its test target, and the
//! five required subfolders are declared in `tests/README.md`. Every subfolder
//! either holds a real test (Compile targets) or is declared "not implemented"
//! (plan RST-09). Cross-system test bodies arrive in later phases (NI-09).
#![forbid(unsafe_code)]

pub mod s07;

/// Subfolders required by SAD §10.2, each mapped to whether Phase 0 ships a test.
pub const TEST_GROUPS: [(&str, bool); 5] = [
    ("integration", false),
    ("contract", false),
    ("security", false),
    ("events", false),
    ("vectors", false),
];

#[cfg(test)]
mod tests {
    use super::TEST_GROUPS;

    #[test]
    fn five_test_groups_are_declared() {
        assert_eq!(TEST_GROUPS.len(), 5);
    }

    #[test]
    fn group_names_are_unique() {
        let mut seen = std::collections::BTreeSet::new();
        for (name, _) in TEST_GROUPS {
            assert!(seen.insert(name), "duplicate group {name}");
        }
    }
}
