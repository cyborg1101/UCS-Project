//! Composition root wiring (SAD v3.2 §10.2, §10.9).
//!
//! Phase 0 scope: prove every implementation crate is reachable from this crate and
//! nowhere else (DR-A2), and that the module set is exactly sixteen (§10.7). No
//! module is instantiated with behaviour.

/// The sixteen modules of SAD §6.1, in the fixed order used by the documents and by
/// `xtask check-arch` for the sixteen-module assertion.
pub const MODULES: [&str; 16] = [
    "identity",
    "tenancy",
    "academic",
    "cohorts",
    "facilities",
    "attendance",
    "qbank",
    "exam",
    "aigrading",
    "integrity",
    "payment",
    "conversations",
    "files",
    "notifications",
    "reporting",
    "kernel",
];

/// Names of the platform crates, used to assert the layering is present (SAD §10.3).
pub const PLATFORM: [&str; 14] = [
    "problem",
    "config",
    "observability",
    "crypto",
    "public-id",
    "db",
    "cache",
    "object-store",
    "idempotency",
    "audit",
    "messaging",
    "authn",
    "realtime",
    "test-kit",
];

/// One line describing what this composition root would assemble in Phase 1.
#[must_use]
pub fn describe_composition() -> String {
    format!(
        "composition: {} modules ({}) + {} platform crates; no module is instantiated in Phase 0",
        MODULES.len(),
        MODULES.join(", "),
        PLATFORM.len()
    )
}

#[cfg(test)]
mod tests {
    use super::{describe_composition, MODULES, PLATFORM};

    #[test]
    fn sixteen_modules_are_registered() {
        assert_eq!(MODULES.len(), 16);
    }

    #[test]
    fn module_names_are_unique() {
        let mut seen = std::collections::BTreeSet::new();
        for name in MODULES {
            assert!(seen.insert(name), "duplicate module {name}");
        }
    }

    #[test]
    fn fourteen_platform_crates_are_registered() {
        assert_eq!(PLATFORM.len(), 14);
    }

    #[test]
    fn composition_line_names_the_counts() {
        let line = describe_composition();
        assert!(line.contains("16 modules"));
        assert!(line.contains("14 platform crates"));
    }
}
