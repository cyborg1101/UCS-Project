//! `cargo xtask check-legacy` — legacy isolation (plan ENF-02; SAD v3.2 §10.2, R-10, DEC-04).
//!
//! DEC-04 quarantines the TS kernel in `legacy/ts-kernel/`: it is read and compared
//! against, never extended, and never built as part of the new system. ENF-02 turns
//! that rule into a check: **nothing in the new trees may depend on `legacy/`, and
//! `legacy/` may not enter a new build path.**
//!
//! ## What "depends on" means here
//!
//! The gate inspects *dependency-declaring configuration*, not prose:
//!
//! | File | Tables inspected |
//! |---|---|
//! | `Cargo.toml` | `[dependencies]`, `[dev-dependencies]`, `[build-dependencies]`, `[target.*.*]`, `[workspace]` members/dependencies/patch/replace |
//! | `package.json` | `dependencies`, `devDependencies`, `peerDependencies`, `optionalDependencies`, `resolutions`, `overrides`, `pnpm.overrides`, `workspaces` |
//! | `pnpm-workspace.yaml` | `packages` globs |
//! | `pubspec.yaml` | `path:`/`git:`/`url:` style dependency edges |
//!
//! A comment that cites `legacy/...` as the *provenance* of a migrated rule is not a
//! dependency, and several such comments are required by the migration records (for
//! example the `x-migrated-from` markers in `contracts/`). Flagging them would punish
//! the provenance the plan asks for, so source files are deliberately out of scope.
//!
//! ## Why YAML is read line-by-line
//!
//! `pnpm-workspace.yaml` and `pubspec.yaml` are YAML, and this crate has no YAML
//! parser. Adding one would edit `server/Cargo.toml`, which ENF-02 is not authorised
//! to do, so those two files are scanned line-by-line for a dependency edge that
//! resolves into `legacy/`. The limit is stated rather than hidden: a YAML *comment*
//! naming `legacy/` inside one of those two files would be reported, and the fix is to
//! reword the comment. Every other format is parsed structurally.
//!
//! ## Directories that are not build configuration
//!
//! `legacy/` itself is skipped (it is allowed to reference itself), as are
//! `node_modules/`, `target/`, `dist/`, `.dart_tool/`, `build/`, `.wrangler/` and
//! `.git/`. `fixtures/` is skipped because this repository keeps *intentionally
//! violating* trees there for the ENF-01 proof suites (`tests/fixtures/gates/**`,
//! `web/fixtures/**`, `mobile/fixtures/**`); grading them as real build config would
//! make the gate fail on its own negative proofs.
//!
//! Exit code 52. A gate never treats "I could not look" as clean: an unreadable or
//! malformed manifest is a violation with its own rule id.

use std::path::Path;

use walkdir::{DirEntry, WalkDir};

use crate::gate::{Gate, Verdict, Violation};

/// Directories that hold no build configuration for the new trees.
const SKIP_DIRS: [&str; 9] = [
    "legacy",
    "node_modules",
    "target",
    ".git",
    "dist",
    ".dart_tool",
    "build",
    ".wrangler",
    "fixtures",
];

/// The gate.
#[derive(Debug, Default, Clone, Copy)]
pub struct CheckLegacy;

impl Gate for CheckLegacy {
    fn name(&self) -> &'static str {
        "check-legacy"
    }

    fn exit_code(&self) -> u8 {
        52
    }

    fn run(&self, root: &Path) -> Verdict {
        let mut violations = Vec::new();

        let walker = WalkDir::new(root)
            .into_iter()
            .filter_entry(|entry| !is_skipped(entry));

        for entry in walker {
            let entry = match entry {
                Ok(entry) => entry,
                // A tree we cannot walk is not a clean tree.
                Err(err) => {
                    violations.push(Violation::new(
                        "LEGACY-UNREADABLE",
                        format!("cannot walk {}: {err}", root.display()),
                    ));
                    break;
                }
            };
            if !entry.file_type().is_file() {
                continue;
            }
            let path = entry.path();
            let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            match name {
                "Cargo.toml" => inspect_cargo(path, &mut violations),
                "package.json" => inspect_package_json(path, &mut violations),
                "pnpm-workspace.yaml" | "pnpm-workspace.yml" => {
                    inspect_workspace_yaml(path, &mut violations)
                }
                "pubspec.yaml" | "pubspec.yml" => inspect_pubspec(path, &mut violations),
                _ => {}
            }
        }

        Verdict::with(self.name(), violations)
    }
}

/// `true` when the entry is a directory this gate must not descend into.
fn is_skipped(entry: &DirEntry) -> bool {
    if entry.depth() == 0 {
        return false;
    }
    entry.file_type().is_dir()
        && entry
            .file_name()
            .to_str()
            .is_some_and(|name| SKIP_DIRS.contains(&name))
}

/// `true` when a dependency spec or path resolves into the quarantined `legacy/` tree.
///
/// Exact path-segment match, so `legacy-something` or `@ums/legacy-api` are not
/// mistaken for the legacy directory.
#[must_use]
pub fn is_legacy_reference(value: &str) -> bool {
    let normalised = value.replace('\\', "/");
    let trimmed = normalised.trim();
    if trimmed.is_empty() {
        return false;
    }
    trimmed.split('/').any(|segment| segment == "legacy")
}

fn violation(rule: &'static str, path: &Path, detail: impl Into<String>) -> Violation {
    Violation::new(rule, format!("{}: {}", path.display(), detail.into()))
}

fn read_or_violate(path: &Path, violations: &mut Vec<Violation>) -> Option<String> {
    match std::fs::read_to_string(path) {
        Ok(text) => Some(text),
        Err(err) => {
            violations.push(violation(
                "LEGACY-UNREADABLE",
                path,
                format!("cannot read manifest: {err}"),
            ));
            None
        }
    }
}

// ---------------------------------------------------------------------------
// Cargo
// ---------------------------------------------------------------------------

fn inspect_cargo(path: &Path, violations: &mut Vec<Violation>) {
    let Some(text) = read_or_violate(path, violations) else {
        return;
    };
    let table: toml::Value = match toml::from_str(&text) {
        Ok(value) => value,
        Err(err) => {
            violations.push(violation(
                "LEGACY-MALFORMED",
                path,
                format!("not valid TOML: {err}"),
            ));
            return;
        }
    };

    // [workspace] — membership and shared dependency declarations.
    if let Some(workspace) = table.get("workspace") {
        if let Some(members) = workspace.get("members").and_then(toml::Value::as_array) {
            for member in members.iter().filter_map(toml::Value::as_str) {
                if is_legacy_reference(member) {
                    violations.push(violation(
                        "LEGACY-CARGO-WORKSPACE",
                        path,
                        format!("workspace member '{member}' points into legacy/"),
                    ));
                }
            }
        }
        if let Some(deps) = workspace
            .get("dependencies")
            .and_then(toml::Value::as_table)
        {
            inspect_cargo_dep_table(path, "workspace.dependencies", deps, violations);
        }
        for key in ["patch", "replace"] {
            if let Some(table_of_tables) = workspace.get(key).and_then(toml::Value::as_table) {
                for (source, specs) in table_of_tables {
                    inspect_cargo_spec(
                        path,
                        &format!("workspace.{key}.{source}"),
                        specs,
                        "LEGACY-CARGO-WORKSPACE",
                        violations,
                    );
                }
            }
        }
    }

    // Dependency tables, including per-target ones.
    for key in ["dependencies", "dev-dependencies", "build-dependencies"] {
        if let Some(deps) = table.get(key).and_then(toml::Value::as_table) {
            inspect_cargo_dep_table(path, key, deps, violations);
        }
    }
    if let Some(targets) = table.get("target").and_then(toml::Value::as_table) {
        for (cfg, value) in targets {
            let Some(section) = value.as_table() else {
                continue;
            };
            for key in ["dependencies", "dev-dependencies", "build-dependencies"] {
                if let Some(deps) = section.get(key).and_then(toml::Value::as_table) {
                    inspect_cargo_dep_table(path, &format!("target.{cfg}.{key}"), deps, violations);
                }
            }
        }
    }
}

fn inspect_cargo_dep_table(
    path: &Path,
    table_name: &str,
    deps: &toml::map::Map<String, toml::Value>,
    violations: &mut Vec<Violation>,
) {
    for (name, spec) in deps {
        inspect_cargo_spec(
            path,
            &format!("{table_name}.{name}"),
            spec,
            "LEGACY-CARGO-DEP",
            violations,
        );
    }
}

fn inspect_cargo_spec(
    path: &Path,
    location: &str,
    spec: &toml::Value,
    rule: &'static str,
    violations: &mut Vec<Violation>,
) {
    if let Some(dependency) = spec.as_table() {
        for key in ["path", "git", "package"] {
            if let Some(value) = dependency.get(key).and_then(toml::Value::as_str) {
                if is_legacy_reference(value) {
                    violations.push(violation(
                        rule,
                        path,
                        format!("{location}.{key} = \"{value}\" points into legacy/"),
                    ));
                }
            }
        }
        return;
    }
    if let Some(value) = spec.as_str() {
        if is_legacy_reference(value) {
            violations.push(violation(
                rule,
                path,
                format!("{location} = \"{value}\" points into legacy/"),
            ));
        }
    }
}

// ---------------------------------------------------------------------------
// npm / pnpm
// ---------------------------------------------------------------------------

const NPM_DEP_TABLES: [&str; 6] = [
    "dependencies",
    "devDependencies",
    "peerDependencies",
    "optionalDependencies",
    "resolutions",
    "overrides",
];

fn inspect_package_json(path: &Path, violations: &mut Vec<Violation>) {
    let Some(text) = read_or_violate(path, violations) else {
        return;
    };
    let document: serde_json::Value = match serde_json::from_str(&text) {
        Ok(value) => value,
        Err(err) => {
            violations.push(violation(
                "LEGACY-MALFORMED",
                path,
                format!("not valid JSON: {err}"),
            ));
            return;
        }
    };

    for table_name in NPM_DEP_TABLES {
        if let Some(deps) = document
            .get(table_name)
            .and_then(serde_json::Value::as_object)
        {
            inspect_npm_dep_table(path, table_name, deps, violations);
        }
    }

    if let Some(overrides) = document
        .get("pnpm")
        .and_then(|pnpm| pnpm.get("overrides"))
        .and_then(serde_json::Value::as_object)
    {
        inspect_npm_dep_table(path, "pnpm.overrides", overrides, violations);
    }

    match document.get("workspaces") {
        Some(serde_json::Value::Array(items)) => {
            inspect_npm_workspace_list(path, "workspaces", items, violations);
        }
        Some(serde_json::Value::Object(fields)) => {
            if let Some(items) = fields.get("packages").and_then(serde_json::Value::as_array) {
                inspect_npm_workspace_list(path, "workspaces.packages", items, violations);
            }
        }
        _ => {}
    }
}

fn inspect_npm_dep_table(
    path: &Path,
    table_name: &str,
    deps: &serde_json::Map<String, serde_json::Value>,
    violations: &mut Vec<Violation>,
) {
    for (name, spec) in deps {
        if let Some(value) = spec.as_str() {
            if is_legacy_reference(value) {
                violations.push(violation(
                    "LEGACY-NPM-DEP",
                    path,
                    format!("{table_name}.{name} = \"{value}\" points into legacy/"),
                ));
            }
        }
    }
}

fn inspect_npm_workspace_list(
    path: &Path,
    location: &str,
    items: &[serde_json::Value],
    violations: &mut Vec<Violation>,
) {
    for item in items.iter().filter_map(serde_json::Value::as_str) {
        if is_legacy_reference(item) {
            violations.push(violation(
                "LEGACY-NPM-WORKSPACE",
                path,
                format!("{location} glob '{item}' points into legacy/"),
            ));
        }
    }
}

fn inspect_workspace_yaml(path: &Path, violations: &mut Vec<Violation>) {
    let Some(text) = read_or_violate(path, violations) else {
        return;
    };
    for (index, line) in text.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        // A workspace entry is a glob under `packages:`; a comment has been skipped above.
        if is_legacy_reference(trimmed) {
            violations.push(violation(
                "LEGACY-NPM-WORKSPACE",
                path,
                format!(
                    "line {} adds legacy/ to the workspace: {trimmed}",
                    index + 1
                ),
            ));
        }
    }
}

// ---------------------------------------------------------------------------
// Dart / Flutter
// ---------------------------------------------------------------------------

fn inspect_pubspec(path: &Path, violations: &mut Vec<Violation>) {
    let Some(text) = read_or_violate(path, violations) else {
        return;
    };
    for (index, line) in text.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        // Dependency edges only: `path:`, `git:`, `url:`, or a bare glob/spec line.
        let is_edge = trimmed.starts_with("path:")
            || trimmed.starts_with("git:")
            || trimmed.starts_with("url:")
            || trimmed.starts_with("ref:")
            || trimmed.starts_with("- ");
        if is_edge && is_legacy_reference(trimmed) {
            violations.push(violation(
                "LEGACY-PUB-DEP",
                path,
                format!(
                    "line {} makes a dependency edge into legacy/: {trimmed}",
                    index + 1
                ),
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::{is_legacy_reference, CheckLegacy};
    use crate::gate::Gate;

    fn fixture(name: &str) -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/fixtures/gates/legacy")
            .join(name)
    }

    fn rules_for(name: &str) -> Vec<&'static str> {
        let verdict = CheckLegacy.run(&fixture(name));
        assert!(
            !verdict.is_pass(),
            "fixture '{name}' was expected to fail but passed"
        );
        verdict.rules()
    }

    #[test]
    fn declares_the_documented_identity() {
        assert_eq!(CheckLegacy.name(), "check-legacy");
        assert_eq!(CheckLegacy.exit_code(), 52);
    }

    #[test]
    fn recognises_only_the_legacy_directory() {
        assert!(is_legacy_reference("../../legacy/ts-kernel/libs/shared"));
        assert!(is_legacy_reference("legacy/ts-kernel"));
        assert!(is_legacy_reference("file:../legacy/ts-kernel/libs/shared"));
        assert!(is_legacy_reference("/srv/repo/legacy/ts-kernel"));
        assert!(!is_legacy_reference("workspace:*"));
        assert!(!is_legacy_reference("../packages/ums_core"));
        assert!(!is_legacy_reference("@ums/legacy-api"));
        assert!(!is_legacy_reference("legacy-shared"));
        assert!(!is_legacy_reference(""));
    }

    /// Positive control: a tree with no legacy edge must pass.
    #[test]
    fn clean_tree_passes() {
        let verdict = CheckLegacy.run(&fixture("clean"));
        assert!(
            verdict.is_pass(),
            "clean control must pass:\n{}",
            verdict.render(&fixture("clean"))
        );
    }

    /// Negative proofs: each planted violation must fail for its own rule.
    #[test]
    fn planted_cargo_path_dependency_fails() {
        assert!(rules_for("cargo-dep").contains(&"LEGACY-CARGO-DEP"));
    }

    #[test]
    fn planted_cargo_workspace_member_fails() {
        assert!(rules_for("cargo-workspace").contains(&"LEGACY-CARGO-WORKSPACE"));
    }

    #[test]
    fn planted_npm_dependency_fails() {
        assert!(rules_for("npm-dep").contains(&"LEGACY-NPM-DEP"));
    }

    #[test]
    fn planted_pnpm_workspace_glob_fails() {
        assert!(rules_for("pnpm-workspace").contains(&"LEGACY-NPM-WORKSPACE"));
    }

    #[test]
    fn planted_pubspec_path_dependency_fails() {
        assert!(rules_for("pubspec").contains(&"LEGACY-PUB-DEP"));
    }
}
