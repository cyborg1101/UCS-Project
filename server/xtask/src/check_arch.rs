//! `cargo xtask check-arch` — dependency rules DR-A1..A5 (SAD v3.2 §10.5).
//!
//! The gate reads `cargo metadata` for the workspace and evaluates the five rules.
//! DR-A4 carries an explicit allowlist file so an ADR decision can permit an
//! interface crate to depend on an interface crate.

use std::collections::BTreeMap;
use std::path::Path;

use cargo_metadata::DependencyKind;

use crate::gate::{Gate, Verdict, Violation};

/// Interface crates may not depend on these (DR-A4).
const FORBIDDEN_FOR_INTERFACE: [&str; 3] = ["sqlx", "axum", "tokio"];

/// Packages allowed to depend on implementation crates (DR-A2).
const IMPL_CONSUMERS: [&str; 2] = ["ums-server", "ums-system-tests"];

/// The test kit is a dev-dependency only (plan §7.2, SAD §10.3).
const TEST_KIT: &str = "ums-test-kit";

/// The gate.
#[derive(Debug, Default, Clone, Copy)]
pub struct CheckArch;

impl Gate for CheckArch {
    fn name(&self) -> &'static str {
        "check-arch"
    }

    fn exit_code(&self) -> u8 {
        41
    }

    fn run(&self, root: &Path) -> Verdict {
        match cargo_metadata::MetadataCommand::new()
            .manifest_path(root.join("server/Cargo.toml"))
            .no_deps()
            .exec()
        {
            Ok(meta) => evaluate(&meta),
            Err(err) => Verdict::with(
                self.name(),
                vec![Violation::new(
                    "ARCH-METADATA",
                    format!("cargo metadata failed: {err}"),
                )],
            ),
        }
    }
}

fn kind_of(pkg: &cargo_metadata::Package) -> CrateKind {
    if is_internal(pkg) {
        CrateKind::Internal
    } else {
        kind_of_name(&pkg.name)
    }
}

/// A package under `crates/internal/` is shared build tooling, not a domain layer.
fn is_internal(pkg: &cargo_metadata::Package) -> bool {
    pkg.manifest_path
        .as_std_path()
        .parent()
        .and_then(Path::parent)
        .and_then(Path::file_name)
        .is_some_and(|name| name == "internal")
}

fn kind_of_name(name: &str) -> CrateKind {
    if name == "ums-server" || name == "ums-system-tests" || name == "xtask" {
        CrateKind::Root
    } else if let Some(rest) = name.strip_prefix("ums-") {
        if rest.ends_with("-api") {
            CrateKind::Interface
        } else if is_platform(rest) {
            CrateKind::Platform
        } else {
            CrateKind::Implementation
        }
    } else {
        CrateKind::Root
    }
}

fn is_platform(rest: &str) -> bool {
    matches!(
        rest,
        "config"
            | "problem"
            | "db"
            | "idempotency"
            | "messaging"
            | "audit"
            | "cache"
            | "authn"
            | "crypto"
            | "public-id"
            | "object-store"
            | "observability"
            | "realtime"
            | "test-kit"
    )
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CrateKind {
    Platform,
    Interface,
    Implementation,
    Internal,
    Root,
}

/// Evaluate DR-A1..A5 plus the PF internal-crate and test-kit rules over resolved metadata.
#[must_use]
pub fn evaluate(meta: &cargo_metadata::Metadata) -> Verdict {
    let mut violations = Vec::new();
    let kinds: BTreeMap<&str, CrateKind> = meta
        .packages
        .iter()
        .map(|pkg| (pkg.name.as_str(), kind_of(pkg)))
        .collect();

    for pkg in &meta.packages {
        let from_kind = kind_of(pkg);
        for dep in &pkg.dependencies {
            let to_kind = kinds
                .get(dep.name.as_str())
                .copied()
                .unwrap_or_else(|| kind_of_name(&dep.name));

            // DR-A1: an implementation crate does not depend on another module's
            // implementation crate.
            if from_kind == CrateKind::Implementation
                && to_kind == CrateKind::Implementation
                && dep.name != pkg.name
            {
                violations.push(Violation::new(
                    "DR-A1",
                    format!(
                        "{} (implementation) depends on {} (another implementation)",
                        pkg.name, dep.name
                    ),
                ));
            }

            // DR-A2: only ums-server / ums-system-tests may depend on implementation crates.
            if to_kind == CrateKind::Implementation && !IMPL_CONSUMERS.contains(&pkg.name.as_str())
            {
                violations.push(Violation::new(
                    "DR-A2",
                    format!(
                        "{} depends on implementation crate {}; only {:?} may",
                        pkg.name, dep.name, IMPL_CONSUMERS
                    ),
                ));
            }

            // ARCH-INTERNAL-CONSUMER: `crates/internal/` is shared build tooling.
            // Only a composition root (xtask, ums-server, ums-system-tests) or the
            // dev-only test kit (TestDb applies the shared migrate library) may use
            // it; a platform, interface or module crate may not.
            if to_kind == CrateKind::Internal
                && from_kind != CrateKind::Root
                && pkg.name != TEST_KIT
            {
                violations.push(Violation::new(
                    "ARCH-INTERNAL-CONSUMER",
                    format!(
                        "{} depends on internal crate {}; only a composition root or {TEST_KIT} may",
                        pkg.name, dep.name
                    ),
                ));
            }

            // ARCH-TEST-KIT-DEV: `ums-test-kit` is a dev-dependency only (plan §7.2).
            // A normal or build dependency would ship test containers and fixtures
            // into production code.
            if dep.name == TEST_KIT && dep.kind != DependencyKind::Development {
                violations.push(Violation::new(
                    "ARCH-TEST-KIT-DEV",
                    format!(
                        "{} depends on {} as {:?}; only a dev-dependency is allowed",
                        pkg.name, dep.name, dep.kind
                    ),
                ));
            }

            // DR-A3: platform crates never depend on a module crate.
            if from_kind == CrateKind::Platform
                && matches!(to_kind, CrateKind::Implementation | CrateKind::Interface)
            {
                violations.push(Violation::new(
                    "DR-A3",
                    format!(
                        "platform crate {} depends on module crate {}",
                        pkg.name, dep.name
                    ),
                ));
            }

            // DR-A4: interface crates do not depend on sqlx/axum/Tokio IO, nor on
            // another interface crate unless allowlisted.
            if from_kind == CrateKind::Interface {
                if FORBIDDEN_FOR_INTERFACE.contains(&dep.name.as_str()) {
                    violations.push(Violation::new(
                        "DR-A4",
                        format!(
                            "interface crate {} depends on forbidden {}",
                            pkg.name, dep.name
                        ),
                    ));
                }
                if to_kind == CrateKind::Interface {
                    let allowed = allowlisted_interface_edge(meta, &pkg.name, &dep.name);
                    if !allowed {
                        violations.push(Violation::new(
                            "DR-A4",
                            format!(
                                "interface crate {} depends on interface crate {} without an ADR allowlist entry",
                                pkg.name, dep.name
                            ),
                        ));
                    }
                }
            }
        }
    }

    // DR-A5: no reverse dependency between interface crates through events. Cargo
    // forbids hard cycles, so the check proves the event-side edge is absent: an
    // interface crate must not depend on a crate that depends back on it.
    let graph = build_interface_graph(meta);
    for (from, tos) in &graph {
        for to in tos {
            if let Some(back) = graph.get(to) {
                if back.contains(from) && from < to {
                    violations.push(Violation::new(
                        "DR-A5",
                        format!("reverse dependency between interface crates {from} and {to}"),
                    ));
                }
            }
        }
    }

    Verdict::with("check-arch", violations)
}

fn build_interface_graph(meta: &cargo_metadata::Metadata) -> BTreeMap<String, Vec<String>> {
    let mut graph: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let kinds: BTreeMap<&str, CrateKind> = meta
        .packages
        .iter()
        .map(|pkg| (pkg.name.as_str(), kind_of(pkg)))
        .collect();
    for pkg in &meta.packages {
        if kind_of(pkg) != CrateKind::Interface {
            continue;
        }
        let entry = graph.entry(pkg.name.clone()).or_default();
        for dep in &pkg.dependencies {
            let to_kind = kinds
                .get(dep.name.as_str())
                .copied()
                .unwrap_or_else(|| kind_of_name(&dep.name));
            if to_kind == CrateKind::Interface {
                entry.push(dep.name.clone());
            }
        }
    }
    graph
}

/// DR-A4 allowlist: one `from -> to # reason` line per permitted interface edge.
fn allowlisted_interface_edge(meta: &cargo_metadata::Metadata, from: &str, to: &str) -> bool {
    let workspace_root = meta.workspace_root.as_std_path();
    let path = workspace_root.join("xtask/arch-allowlist.txt");
    let Ok(text) = std::fs::read_to_string(path) else {
        return false;
    };
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .filter_map(|line| line.split('#').next())
        .any(|entry| {
            let mut parts = entry.split("->").map(str::trim);
            parts.next() == Some(from) && parts.next() == Some(to)
        })
}

#[cfg(test)]
mod tests {
    use super::{is_platform, kind_of_name, CrateKind};

    #[test]
    fn classifies_crates() {
        assert_eq!(kind_of_name("ums-problem"), CrateKind::Platform);
        assert_eq!(kind_of_name("ums-exam-api"), CrateKind::Interface);
        assert_eq!(kind_of_name("ums-exam"), CrateKind::Implementation);
        assert_eq!(kind_of_name("ums-server"), CrateKind::Root);
        assert!(is_platform("test-kit"));
    }
}
