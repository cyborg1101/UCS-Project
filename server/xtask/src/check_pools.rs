//! `cargo xtask check-pools` — the ceiling and the sum of pool_size (SAD v3.2 §13.4).
//!
//! Data source: `server/xtask/limits-13.4.toml`, a transcription of §13.4. The gate
//! does not trust that transcription: it re-derives the arithmetic.
//!
//! Rules:
//! * `POOLS-SUM-POOL` — Σpool_size over the core roles must equal `sad.pool_total` (69).
//! * `POOLS-SUM-CLIENTS` — ΣClients over the role Pools files must equal
//!   `sad.clients_total` (101).
//! * `POOLS-BUDGET` — the `max_connections = 100` breakdown must add up.
//! * `POOLS-CEILING` — ΣClients ÷ pool_size must stay within the role's ceiling
//!   (1.25 for exam/integrity/identity, 2.0 for the rest).
//! * `POOLS-CLIENTS-DRIFT` — a role Pools file disagrees with the documented ΣClients.
//! * `POOLS-UNKNOWN-ROLE` / `POOLS-SHAPE` — a Pools file names a role §13.4 does not
//!   define, or is malformed.

use std::collections::BTreeMap;
use std::path::Path;

use crate::gate::{Gate, Verdict, Violation};

/// One row of the §13.4 table.
#[derive(Debug, Clone, PartialEq)]
pub struct RoleLimit {
    pub pool_size: u32,
    pub clients: u32,
    pub ceiling: f64,
}

/// The transcribed §13.4 tables.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Limits {
    pub max_connections: u32,
    pub pool_total: u32,
    pub clients_total: u32,
    pub budget_parts: Vec<(&'static str, u32)>,
    pub roles: BTreeMap<String, RoleLimit>,
}

/// The gate.
#[derive(Debug, Default, Clone, Copy)]
pub struct CheckPools;

impl Gate for CheckPools {
    fn name(&self) -> &'static str {
        "check-pools"
    }

    fn exit_code(&self) -> u8 {
        42
    }

    fn run(&self, root: &Path) -> Verdict {
        let limits = match load_limits(&root.join("server/xtask/limits-13.4.toml")) {
            Ok(limits) => limits,
            Err(v) => return Verdict::with(self.name(), vec![v]),
        };

        let mut violations = evaluate_table(&limits);

        let pools_dir = root.join("server/bin/ums-server/pools");
        let file_clients = match read_role_clients(&pools_dir) {
            Ok(map) => map,
            Err(v) => return Verdict::with(self.name(), vec![v]),
        };

        for (role, clients) in &file_clients {
            match limits.roles.get(role) {
                Some(limit) => {
                    if limit.clients != *clients {
                        violations.push(Violation::new(
                            "POOLS-CLIENTS-DRIFT",
                            format!(
                                "role Pools files give ΣClients={clients} for {role}; §13.4 says {}",
                                limit.clients
                            ),
                        ));
                    }
                    let ratio = f64::from(*clients) / f64::from(limit.pool_size);
                    if ratio > limit.ceiling + f64::EPSILON {
                        violations.push(Violation::new(
                            "POOLS-CEILING",
                            format!(
                                "{role}: ΣClients {clients} ÷ pool_size {} = {ratio:.2} exceeds the {:.2} ceiling",
                                limit.pool_size, limit.ceiling
                            ),
                        ));
                    }
                }
                None => violations.push(Violation::new(
                    "POOLS-UNKNOWN-ROLE",
                    format!("role Pools file declares {role}, which §13.4 does not define"),
                )),
            }
        }

        // Every core role must actually be served by some role file (no orphans).
        for role in limits.roles.keys() {
            if role.starts_with("app_") && !file_clients.contains_key(role) {
                violations.push(Violation::new(
                    "POOLS-MISSING-ROLE",
                    format!("{role} is in §13.4 but no role Pools file opens a Pool for it"),
                ));
            }
        }

        Verdict::with(self.name(), violations)
    }
}

/// Re-derive the §13.4 arithmetic from the transcribed rows.
#[must_use]
pub fn evaluate_table(limits: &Limits) -> Vec<Violation> {
    let mut violations = Vec::new();

    let sum_pool: u32 = limits
        .roles
        .iter()
        .filter(|(role, _)| role.starts_with("app_"))
        .map(|(_, limit)| limit.pool_size)
        .sum();
    if sum_pool != limits.pool_total {
        violations.push(Violation::new(
            "POOLS-SUM-POOL",
            format!(
                "Σpool_size={sum_pool} over app_* roles; the document says {}",
                limits.pool_total
            ),
        ));
    }

    let sum_clients: u32 = limits
        .roles
        .iter()
        .filter(|(role, _)| role.starts_with("app_"))
        .map(|(_, limit)| limit.clients)
        .sum();
    if sum_clients != limits.clients_total {
        violations.push(Violation::new(
            "POOLS-SUM-CLIENTS",
            format!(
                "ΣClients={sum_clients}; the document says {}",
                limits.clients_total
            ),
        ));
    }

    let budget: u32 = limits.budget_parts.iter().map(|(_, n)| *n).sum();
    if budget != limits.max_connections {
        violations.push(Violation::new(
            "POOLS-BUDGET",
            format!(
                "budget parts sum to {budget}, not max_connections={}",
                limits.max_connections
            ),
        ));
    }

    for (role, limit) in &limits.roles {
        if limit.pool_size == 0 {
            violations.push(Violation::new(
                "POOLS-SHAPE",
                format!("{role}: pool_size must be positive"),
            ));
            continue;
        }
        let ratio = f64::from(limit.clients) / f64::from(limit.pool_size);
        if ratio > limit.ceiling + f64::EPSILON {
            violations.push(Violation::new(
                "POOLS-CEILING",
                format!(
                    "{role}: documented {}/{} = {ratio:.2} exceeds the {:.2} ceiling",
                    limit.clients, limit.pool_size, limit.ceiling
                ),
            ));
        }
    }

    violations
}

fn load_limits(path: &Path) -> Result<Limits, Violation> {
    let text = std::fs::read_to_string(path).map_err(|err| {
        Violation::new(
            "POOLS-LIMITS",
            format!("cannot read {}: {err}", path.display()),
        )
    })?;
    let value: toml::Value = toml::from_str(&text)
        .map_err(|err| Violation::new("POOLS-LIMITS", format!("{}: {err}", path.display())))?;

    let budget = value.get("budget").ok_or_else(|| {
        Violation::new(
            "POOLS-LIMITS",
            format!("{}: missing [budget]", path.display()),
        )
    })?;
    let sad = value.get("sad").ok_or_else(|| {
        Violation::new("POOLS-LIMITS", format!("{}: missing [sad]", path.display()))
    })?;
    let table = value
        .get("roles")
        .and_then(toml::Value::as_table)
        .ok_or_else(|| {
            Violation::new(
                "POOLS-LIMITS",
                format!("{}: missing [roles.*]", path.display()),
            )
        })?;

    let int = |v: &toml::Value, key: &str| -> Result<u32, Violation> {
        v.get(key)
            .and_then(toml::Value::as_integer)
            .and_then(|n| u32::try_from(n).ok())
            .ok_or_else(|| {
                Violation::new(
                    "POOLS-LIMITS",
                    format!("{}: missing/invalid integer `{key}`", path.display()),
                )
            })
    };

    let mut budget_parts = Vec::new();
    for (key, label) in [
        ("superuser_reserved", "superuser_reserved_connections"),
        ("patroni_and_monitoing", "patroni_and_monitoring"),
        ("backup_and_maintenance", "pgbackrest_and_maintenance"),
        ("ops_operator_and_emergency", "ops_operator_and_emergency"),
        ("unallocated", "unallocated"),
    ] {
        budget_parts.push((label, int(budget, key)?));
    }
    budget_parts.push(("core_application_roles", int(sad, "pool_total")?));

    let mut roles = BTreeMap::new();
    for (role, row) in table {
        let pool_size = int_row(row, "pool_size", path)?;
        let clients = int_row(row, "clients", path)?;
        let ceiling = row
            .get("ceiling")
            .and_then(toml::Value::as_float)
            .ok_or_else(|| {
                Violation::new(
                    "POOLS-LIMITS",
                    format!("{}: roles.{role}.ceiling is not a number", path.display()),
                )
            })?;
        roles.insert(
            role.clone(),
            RoleLimit {
                pool_size,
                clients,
                ceiling,
            },
        );
    }

    Ok(Limits {
        max_connections: int(budget, "max_connections")?,
        pool_total: int(sad, "pool_total")?,
        clients_total: int(sad, "clients_total")?,
        budget_parts,
        roles,
    })
}

fn int_row(row: &toml::Value, key: &str, path: &Path) -> Result<u32, Violation> {
    row.get(key)
        .and_then(toml::Value::as_integer)
        .and_then(|n| u32::try_from(n).ok())
        .ok_or_else(|| {
            Violation::new(
                "POOLS-LIMITS",
                format!(
                    "{}: roles.*.{key} is missing or not a positive integer",
                    path.display()
                ),
            )
        })
}

/// Map a module key used in a Pools file to the database role of §13.4.
///
/// Pools files name modules by SAD schema (`exam`, `cohort`, `notification`, …).
/// Two capability keys do not follow `app_{key}`: `audit` is served by
/// `app_audit_chainer`, and `relay` by `app_relay`.
#[must_use]
pub fn db_role_for_module(module: &str) -> String {
    match module {
        "audit" => "app_audit_chainer".to_string(),
        other => format!("app_{other}"),
    }
}

/// Read `server/bin/ums-server/pools/*.toml` and accumulate ΣClients per database
/// role: Σ over every role file of (module size × role instances).
fn read_role_clients(dir: &Path) -> Result<BTreeMap<String, u32>, Violation> {
    let mut out: BTreeMap<String, u32> = BTreeMap::new();
    let entries = std::fs::read_dir(dir).map_err(|err| {
        Violation::new("POOLS-DIR", format!("cannot read {}: {err}", dir.display()))
    })?;

    let mut files = Vec::new();
    for entry in entries {
        let path = entry
            .map_err(|err| Violation::new("POOLS-DIR", format!("directory entry: {err}")))?
            .path();
        if path.extension().and_then(|e| e.to_str()) == Some("toml") {
            files.push(path);
        }
    }
    files.sort();

    if files.is_empty() {
        return Err(Violation::new(
            "POOLS-EMPTY",
            format!("no role Pools file under {}", dir.display()),
        ));
    }

    for path in files {
        let text = std::fs::read_to_string(&path).map_err(|err| {
            Violation::new(
                "POOLS-READ",
                format!("cannot read {}: {err}", path.display()),
            )
        })?;
        let value: toml::Value = toml::from_str(&text)
            .map_err(|err| Violation::new("POOLS-PARSE", format!("{}: {err}", path.display())))?;

        let role = value.get("role").ok_or_else(|| {
            Violation::new("POOLS-SHAPE", format!("{}: missing [role]", path.display()))
        })?;
        let role_name = role
            .get("name")
            .and_then(toml::Value::as_str)
            .ok_or_else(|| {
                Violation::new(
                    "POOLS-SHAPE",
                    format!("{}: missing role.name", path.display()),
                )
            })?;
        let instances = role
            .get("instances")
            .and_then(toml::Value::as_integer)
            .filter(|v| *v > 0)
            .ok_or_else(|| {
                Violation::new(
                    "POOLS-SHAPE",
                    format!(
                        "{}: role.instances must be a positive integer",
                        path.display()
                    ),
                )
            })?;
        let modules = value
            .get("modules")
            .and_then(toml::Value::as_table)
            .ok_or_else(|| {
                Violation::new(
                    "POOLS-SHAPE",
                    format!("{}: missing [modules]", path.display()),
                )
            })?;

        for (module, size) in modules {
            let size = size.as_integer().ok_or_else(|| {
                Violation::new(
                    "POOLS-SHAPE",
                    format!("{}: modules.{module} is not an integer", path.display()),
                )
            })?;
            if size < 0 {
                return Err(Violation::new(
                    "POOLS-NEGATIVE",
                    format!("{}: modules.{module} is negative", path.display()),
                ));
            }
            let clients = u32::try_from(size * instances).map_err(|_| {
                Violation::new("POOLS-OVERFLOW", format!("{role_name}: ΣClients overflow"))
            })?;
            *out.entry(db_role_for_module(module)).or_default() += clients;
        }
    }

    Ok(out)
}

#[cfg(test)]
mod tests {
    // See vectors.rs: test-only `expect`/`unwrap` allowance, scoped to this module.
    #![allow(clippy::expect_used, clippy::unwrap_used)]

    use super::{db_role_for_module, evaluate_table, load_limits, Limits, RoleLimit};
    use std::collections::BTreeMap;

    fn limits_with(roles: BTreeMap<String, RoleLimit>) -> Limits {
        Limits {
            max_connections: 100,
            pool_total: 69,
            clients_total: 101,
            budget_parts: vec![
                ("core_application_roles", 69),
                ("superuser_reserved_connections", 3),
                ("patroni_and_monitoring", 4),
                ("pgbackrest_and_maintenance", 4),
                ("ops_operator_and_emergency", 3),
                ("unallocated", 17),
            ],
            roles,
        }
    }

    #[test]
    fn the_transcribed_tables_are_self_consistent() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("limits-13.4.toml");
        let limits = load_limits(&path).expect("limits file");
        assert_eq!(limits.pool_total, 69);
        assert_eq!(limits.clients_total, 101);
        assert!(
            evaluate_table(&limits).is_empty(),
            "{:?}",
            evaluate_table(&limits)
        );
    }

    #[test]
    fn a_wrong_total_is_a_violation() {
        let mut roles = BTreeMap::new();
        roles.insert(
            "app_exam".to_string(),
            RoleLimit {
                pool_size: 14,
                clients: 16,
                ceiling: 1.25,
            },
        );
        let mut limits = limits_with(roles);
        limits.clients_total = 101;
        let rules: Vec<_> = evaluate_table(&limits).iter().map(|v| v.rule).collect();
        assert!(rules.contains(&"POOLS-SUM-POOL"));
        assert!(rules.contains(&"POOLS-SUM-CLIENTS"));
    }

    #[test]
    fn a_breached_ceiling_is_a_violation() {
        let mut roles = BTreeMap::new();
        roles.insert(
            "app_reporting".to_string(),
            RoleLimit {
                pool_size: 1,
                clients: 6,
                ceiling: 2.0,
            },
        );
        let limits = limits_with(roles);
        let rules: Vec<_> = evaluate_table(&limits).iter().map(|v| v.rule).collect();
        assert!(rules.contains(&"POOLS-CEILING"));
    }

    #[test]
    fn audit_maps_to_the_chainer_role() {
        assert_eq!(db_role_for_module("audit"), "app_audit_chainer");
        assert_eq!(db_role_for_module("exam"), "app_exam");
    }
}
