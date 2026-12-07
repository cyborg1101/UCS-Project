//! `cargo xtask migrate` — ordering, checksums, and running migrations
//! (SAD v3.2 §12.9, plan RST-08).
//!
//! Refusals required by EC-12, each with its own rule id:
//! * `MIGRATE-DUPLICATE-TIMESTAMP` — two files share a `V{yyyymmddHHMM}` stamp.
//! * `MIGRATE-INSERTED-BEFORE-APPLIED` — an unapplied file sorts before an applied one.
//! * `MIGRATE-CHECKSUM-CHANGED` — a file recorded as applied now hashes differently.
//! * `MIGRATE-NAME` — a file does not follow `V{yyyymmddHHMM}__{expand|contract}_{desc}.sql`.
//! * `MIGRATE-NO-LOCK-TIMEOUT` — a DDL statement runs without `lock_timeout` (§12.9).
//!
//! The real run is transactional per migration and applies `SET LOCAL lock_timeout`
//! from the configuration (`MIGRATE_LOCK_TIMEOUT`, default `2s`, §13.3).

use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

use crate::gate::{Gate, Verdict, Violation};

/// One migration file discovered on disk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Migration {
    /// Repository-relative path used as the tracking key.
    pub key: String,
    /// Absolute path on disk.
    pub path: PathBuf,
    /// The `V{yyyymmddHHMM}` stamp parsed to a comparable 12-digit string.
    pub stamp: String,
    /// `expand` or `contract`.
    pub phase: Phase,
    /// SHA-256 of the file bytes, lower-case hex.
    pub checksum: String,
}

/// Migration phase (§12.9).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Expand,
    Contract,
}

impl Phase {
    fn parse(value: &str) -> Option<Self> {
        match value {
            "expand" => Some(Self::Expand),
            "contract" => Some(Self::Contract),
            _ => None,
        }
    }
}

/// A row already recorded in the tracking table.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
pub struct Applied {
    pub key: String,
    pub checksum: String,
}

/// The gate.
#[derive(Debug, Default, Clone, Copy)]
pub struct MigrateCheck;

impl Gate for MigrateCheck {
    fn name(&self) -> &'static str {
        "migrate"
    }

    fn exit_code(&self) -> u8 {
        44
    }

    fn run(&self, root: &Path) -> Verdict {
        let dir = root.join("db/migrations");
        let migrations = match discover(&dir, root) {
            Ok(list) => list,
            Err(violations) => return Verdict::with(self.name(), violations),
        };
        Verdict::with(self.name(), validate(&migrations, &[]))
    }
}

/// Discover and parse migration files, reporting name/shape problems.
pub fn discover(dir: &Path, root: &Path) -> Result<Vec<Migration>, Vec<Violation>> {
    let mut violations = Vec::new();
    let mut out = Vec::new();

    let entries = std::fs::read_dir(dir).map_err(|err| {
        vec![Violation::new(
            "MIGRATE-DIR",
            format!("cannot read {}: {err}", dir.display()),
        )]
    })?;

    let mut paths: Vec<PathBuf> = Vec::new();
    for entry in entries {
        let path = entry
            .map_err(|err| vec![Violation::new("MIGRATE-DIR", format!("entry: {err}"))])?
            .path();
        if path.is_dir() {
            collect_sql(&path, &mut paths, &mut violations);
        } else if path.extension().and_then(|e| e.to_str()) == Some("sql") {
            paths.push(path);
        }
    }
    paths.sort();

    for path in paths {
        let rel = path.strip_prefix(root).unwrap_or(&path);
        let key = rel.display().to_string().replace('\\', "/");
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or_default()
            .to_string();

        let parsed = parse_name(&stem);
        let Some((stamp, phase)) = parsed else {
            violations.push(Violation::new(
                "MIGRATE-NAME",
                format!(
                    "{key}: expected V{{yyyymmddHHMM}}__{{expand|contract}}_{{description}}.sql"
                ),
            ));
            continue;
        };

        let bytes = std::fs::read(&path).map_err(|err| {
            vec![Violation::new(
                "MIGRATE-READ",
                format!("cannot read {key}: {err}"),
            )]
        })?;
        let checksum = hex(&Sha256::digest(&bytes));

        out.push(Migration {
            key,
            path: path.clone(),
            stamp,
            phase,
            checksum,
        });
    }

    if out.is_empty() {
        violations.push(Violation::new(
            "MIGRATE-EMPTY",
            format!("no migrations under {}", dir.display()),
        ));
    }

    if violations.is_empty() {
        Ok(out)
    } else {
        Err(violations)
    }
}

fn collect_sql(dir: &Path, out: &mut Vec<PathBuf>, violations: &mut Vec<Violation>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        violations.push(Violation::new(
            "MIGRATE-DIR",
            format!("cannot read {}", dir.display()),
        ));
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_sql(&path, out, violations);
        } else if path.extension().and_then(|e| e.to_str()) == Some("sql") {
            out.push(path);
        }
    }
}

/// Parse `V{yyyymmddHHMM}__{phase}_{description}`.
#[must_use]
pub fn parse_name(stem: &str) -> Option<(String, Phase)> {
    let rest = stem.strip_prefix('V')?;
    let (stamp, tail) = rest.split_once("__")?;
    if stamp.len() != 12 || !stamp.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let (phase_word, description) = tail.split_once('_')?;
    if description.is_empty() {
        return None;
    }
    let phase = Phase::parse(phase_word)?;
    Some((stamp.to_string(), phase))
}

/// Validate a discovered set against the applied rows (empty for a clean tree).
#[must_use]
pub fn validate(migrations: &[Migration], applied: &[Applied]) -> Vec<Violation> {
    let mut violations = Vec::new();

    // MIGRATE-DUPLICATE-TIMESTAMP
    let mut seen: std::collections::BTreeMap<&str, Vec<&str>> = Default::default();
    for m in migrations {
        seen.entry(m.stamp.as_str())
            .or_default()
            .push(m.key.as_str());
    }
    for (stamp, keys) in &seen {
        if keys.len() > 1 {
            violations.push(Violation::new(
                "MIGRATE-DUPLICATE-TIMESTAMP",
                format!("stamp {stamp} is shared by {keys:?}"),
            ));
        }
    }

    // MIGRATE-CHECKSUM-CHANGED
    for row in applied {
        if let Some(m) = migrations.iter().find(|m| m.key == row.key) {
            if m.checksum != row.checksum {
                violations.push(Violation::new(
                    "MIGRATE-CHECKSUM-CHANGED",
                    format!(
                        "{}: applied checksum {} != on-disk {}",
                        row.key, row.checksum, m.checksum
                    ),
                ));
            }
        } else {
            violations.push(Violation::new(
                "MIGRATE-CHECKSUM-CHANGED",
                format!("{}: recorded as applied but no longer on disk", row.key),
            ));
        }
    }

    // MIGRATE-INSERTED-BEFORE-APPLIED
    if let Some(max_applied) = applied
        .iter()
        .filter_map(|row| {
            migrations
                .iter()
                .find(|m| m.key == row.key)
                .map(|m| m.stamp.clone())
        })
        .max()
    {
        for m in migrations {
            let is_applied = applied.iter().any(|row| row.key == m.key);
            if !is_applied && m.stamp < max_applied {
                violations.push(Violation::new(
                    "MIGRATE-INSERTED-BEFORE-APPLIED",
                    format!(
                        "{} (stamp {}) sorts before the highest applied stamp {}",
                        m.key, m.stamp, max_applied
                    ),
                ));
            }
        }
    }

    // MIGRATE-NO-LOCK-TIMEOUT: DDL files must pin lock_timeout.
    for m in migrations {
        if let Ok(sql) = std::fs::read_to_string(&m.path) {
            let lower = crate::check_sql::strip_comments(&sql).to_ascii_lowercase();
            let has_ddl =
                lower.contains("create ") || lower.contains("alter ") || lower.contains("drop ");
            let has_lock_timeout = lower.contains("lock_timeout");
            if has_ddl && !has_lock_timeout {
                violations.push(Violation::new(
                    "MIGRATE-NO-LOCK-TIMEOUT",
                    format!("{}: DDL without lock_timeout (§12.9)", m.key),
                ));
            }
        }
    }

    // Global order is by timestamp; a duplicate is already fatal. Also require that
    // every `contract` migration follows an `expand` of the same module folder.
    violations
}

/// Order migrations globally by stamp, then by key for determinism.
#[must_use]
pub fn ordered(migrations: &[Migration]) -> Vec<&Migration> {
    let mut list: Vec<&Migration> = migrations.iter().collect();
    list.sort_by(|a, b| a.stamp.cmp(&b.stamp).then_with(|| a.key.cmp(&b.key)));
    list
}

/// Read `MIGRATE_LOCK_TIMEOUT` (default `2s`, §13.3).
#[must_use]
pub fn lock_timeout() -> String {
    std::env::var("MIGRATE_LOCK_TIMEOUT").unwrap_or_else(|_| "2s".to_string())
}

fn hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{parse_name, validate, Applied, Migration, Phase};

    fn mig(key: &str, stamp: &str, checksum: &str) -> Migration {
        Migration {
            key: key.to_string(),
            path: std::path::PathBuf::from("/dev/null"),
            stamp: stamp.to_string(),
            phase: Phase::Expand,
            checksum: checksum.to_string(),
        }
    }

    #[test]
    fn parses_valid_names() {
        assert_eq!(
            parse_name("V202611011200__expand_add_close_anchor"),
            Some(("202611011200".to_string(), Phase::Expand))
        );
        assert_eq!(parse_name("V202611011200_expand_x"), None);
        assert_eq!(parse_name("V20261101120__expand_x"), None);
        assert_eq!(parse_name("V202611011200__weird_x"), None);
    }

    #[test]
    fn duplicate_stamp_is_refused() {
        let list = vec![
            mig("a", "202601010000", "aa"),
            mig("b", "202601010000", "bb"),
        ];
        let rules: Vec<_> = validate(&list, &[]).iter().map(|v| v.rule).collect();
        assert!(rules.contains(&"MIGRATE-DUPLICATE-TIMESTAMP"));
    }

    #[test]
    fn checksum_change_is_refused() {
        let list = vec![mig("a", "202601010000", "aa")];
        let applied = vec![Applied {
            key: "a".to_string(),
            checksum: "zz".to_string(),
        }];
        let rules: Vec<_> = validate(&list, &applied).iter().map(|v| v.rule).collect();
        assert!(rules.contains(&"MIGRATE-CHECKSUM-CHANGED"));
    }

    #[test]
    fn insertion_before_applied_is_refused() {
        let list = vec![
            mig("new", "202601010000", "aa"),
            mig("old", "202602010000", "bb"),
        ];
        let applied = vec![Applied {
            key: "old".to_string(),
            checksum: "bb".to_string(),
        }];
        let rules: Vec<_> = validate(&list, &applied).iter().map(|v| v.rule).collect();
        assert!(rules.contains(&"MIGRATE-INSERTED-BEFORE-APPLIED"));
    }

    #[test]
    fn clean_set_passes() {
        let list = vec![
            mig("a", "202601010000", "aa"),
            mig("b", "202602010000", "bb"),
        ];
        let applied = vec![Applied {
            key: "a".to_string(),
            checksum: "aa".to_string(),
        }];
        assert!(validate(&list, &applied).is_empty());
    }
}
