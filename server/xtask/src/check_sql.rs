//! `cargo xtask check-sql` — SET/LISTEN, SECURITY DEFINER, and FORCE RLS
//! (SAD v3.2 §12.2, §12.3, §13.2).
//!
//! Rules enforced:
//! * `SQL-SET-SESSION` — session-level `SET` in migrations (only `set_config(..., true)`
//!   and `SET LOCAL` are allowed under transaction pooling, §13.2).
//! * `SQL-LISTEN` — `LISTEN`/`UNLISTEN` anywhere (§13.2 prohibits them).
//! * `SQL-FORCE-RLS` — every business table (in the sixteen module schemas) must have
//!   both `ENABLE` and `FORCE ROW LEVEL SECURITY` (§12.2, §12.3).
//! * `SQL-SECDEF-*` — every `SECURITY DEFINER` function must revoke `EXECUTE` from
//!   `PUBLIC` and pin `search_path`. The accepted `search_path` spelling is read from
//!   `xtask/sql-policy.toml`; while DEC-13 is open that file records `UNDECIDED` and
//!   the gate refuses with `SQL-SECDEF-POLICY-UNDECIDED` instead of choosing a policy.

use std::path::{Path, PathBuf};

use crate::gate::{Gate, Verdict, Violation};

/// The sixteen module schemas whose tables must have FORCE RLS (§6.1).
pub const BUSINESS_SCHEMAS: [&str; 16] = [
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

/// Schemas with a documented RLS exception (SAD §12.2: append-only triggers and the
/// messaging relay's own access model).
pub const RLS_EXEMPT_SCHEMAS: [&str; 2] = ["audit", "messaging"];

/// The gate.
#[derive(Debug, Default, Clone, Copy)]
pub struct CheckSql;

impl Gate for CheckSql {
    fn name(&self) -> &'static str {
        "check-sql"
    }

    fn exit_code(&self) -> u8 {
        43
    }

    fn run(&self, root: &Path) -> Verdict {
        let migrations = root.join("db/migrations");
        // The gate files live next to this crate (`server/xtask/`); the repository
        // root is two levels up. Fall back to `<root>/xtask/` for fixtures.
        let policy_path = [
            root.join("server/xtask/sql-policy.toml"),
            root.join("xtask/sql-policy.toml"),
        ]
        .into_iter()
        .find(|p| p.exists())
        .unwrap_or_else(|| root.join("server/xtask/sql-policy.toml"));
        let policy = match SqlPolicy::load(&policy_path) {
            Ok(policy) => policy,
            Err(v) => return Verdict::with(self.name(), vec![v]),
        };

        let files = match sql_files(&migrations) {
            Ok(files) => files,
            Err(v) => return Verdict::with(self.name(), vec![v]),
        };

        let mut violations = Vec::new();
        // table key ("schema.table") -> has ENABLE / has FORCE
        let mut tables: std::collections::BTreeMap<String, (bool, bool)> = Default::default();

        for file in files {
            let text = match std::fs::read_to_string(&file) {
                Ok(text) => text,
                Err(err) => {
                    violations.push(Violation::new(
                        "SQL-READ",
                        format!("cannot read {}: {err}", file.display()),
                    ));
                    continue;
                }
            };
            let rel = file
                .strip_prefix(root)
                .unwrap_or(&file)
                .display()
                .to_string();
            let sql = strip_comments(&text);
            let lower = sql.to_ascii_lowercase();

            // SQL-LISTEN
            for keyword in ["listen ", "unlisten "] {
                if lower.contains(keyword) {
                    violations.push(Violation::new(
                        "SQL-LISTEN",
                        format!("{rel}: contains `{}` (prohibited by §13.2)", keyword.trim()),
                    ));
                }
            }

            // SQL-SET-SESSION: §13.2 allows `SET LOCAL` (or set_config(..., true)) only.
            // A bare `SET x = y` and an explicit `SET SESSION` both outlive the
            // transaction and are prohibited under transaction pooling.
            for (idx, line) in lower.lines().enumerate() {
                let trimmed = line.trim_start();
                let is_set = trimmed.starts_with("set ") || trimmed.starts_with("set\t");
                if !is_set {
                    continue;
                }
                let is_local = trimmed.starts_with("set local ") || trimmed == "set local";
                if !is_local {
                    violations.push(Violation::new(
                        "SQL-SET-SESSION",
                        format!(
                            "{rel}:{}: session-level SET under transaction pooling (only SET LOCAL is allowed, §13.2)",
                            idx + 1
                        ),
                    ));
                }
            }

            // Tables created here and their RLS statements.
            for table in created_tables(&lower, &sql) {
                tables.entry(table).or_insert((false, false));
            }
            for (key, flags) in &mut tables {
                // One check, not two: `key.replace('.', ".")` substituted `.` with `.`, so the
                // former second branch was the same string as the first (clippy::no_effect_replace).
                // Every RLS statement in db/migrations/ is unquoted `ALTER TABLE schema.table`,
                // which is exactly what `created_tables` yields, so no quoted variant is needed.
                if lower.contains(&format!("alter table {key} enable row level security")) {
                    flags.0 = true;
                }
                if lower.contains(&format!("alter table {key} force row level security")) {
                    flags.1 = true;
                }
            }

            // SECURITY DEFINER functions.
            violations.extend(policy.evaluate_security_definer(&rel, &lower));
        }

        // SQL-FORCE-RLS: business schema tables need ENABLE + FORCE.
        for (table, (enable, force)) in &tables {
            let schema = table.split('.').next().unwrap_or_default();
            if RLS_EXEMPT_SCHEMAS.contains(&schema) {
                continue;
            }
            if !BUSINESS_SCHEMAS.contains(&schema) {
                continue;
            }
            if !*enable || !*force {
                violations.push(Violation::new(
                    "SQL-FORCE-RLS",
                    format!(
                        "table {table}: ENABLE={enable}, FORCE={force} (both required by §12.2/§12.3)"
                    ),
                ));
            }
        }

        Verdict::with(self.name(), violations)
    }
}

/// The `search_path` policy for `SECURITY DEFINER` (DEC-13, SAD §12.2 / SD-01).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SqlPolicy {
    /// DEC-13 has no owner decision yet: refuse rather than pick a policy.
    Undecided,
    /// Require this exact `search_path` value (lower-case, normalised spacing).
    /// `{schema}` is replaced by the schema of the function being checked, unless
    /// the qualified function name has a recorded exception.
    RequireSearchPath {
        required: String,
        exceptions: std::collections::BTreeMap<String, String>,
    },
}

impl SqlPolicy {
    fn load(path: &Path) -> Result<Self, Violation> {
        let text = std::fs::read_to_string(path).map_err(|err| {
            Violation::new(
                "SQL-POLICY",
                format!("cannot read {}: {err}", path.display()),
            )
        })?;
        let value: toml::Value = toml::from_str(&text)
            .map_err(|err| Violation::new("SQL-POLICY", format!("{}: {err}", path.display())))?;
        let mode = value
            .get("security_definer")
            .and_then(|v| v.get("search_path_mode"))
            .and_then(toml::Value::as_str)
            .ok_or_else(|| {
                Violation::new(
                    "SQL-POLICY",
                    format!(
                        "{}: missing security_definer.search_path_mode",
                        path.display()
                    ),
                )
            })?;
        match mode {
            "UNDECIDED" => Ok(Self::Undecided),
            "REQUIRE" => {
                let required = value
                    .get("security_definer")
                    .and_then(|v| v.get("search_path"))
                    .and_then(toml::Value::as_str)
                    .ok_or_else(|| {
                        Violation::new(
                            "SQL-POLICY",
                            "search_path_mode=REQUIRE needs security_definer.search_path",
                        )
                    })?;
                let mut exceptions = std::collections::BTreeMap::new();
                if let Some(list) = value
                    .get("security_definer")
                    .and_then(|v| v.get("search_path_exceptions"))
                    .and_then(toml::Value::as_array)
                {
                    for item in list {
                        let raw = item.as_str().ok_or_else(|| {
                            Violation::new(
                                "SQL-POLICY",
                                "search_path_exceptions entries must be strings",
                            )
                        })?;
                        let (name, value) = raw.split_once('=').ok_or_else(|| {
                            Violation::new(
                                "SQL-POLICY",
                                "search_path_exceptions entry must be 'schema.function = value'",
                            )
                        })?;
                        exceptions.insert(
                            name.trim().to_ascii_lowercase(),
                            normalise(&value.trim().to_ascii_lowercase()),
                        );
                    }
                }
                Ok(Self::RequireSearchPath {
                    required: normalise(&required.to_ascii_lowercase()),
                    exceptions,
                })
            }
            other => Err(Violation::new(
                "SQL-POLICY",
                format!("unknown search_path_mode '{other}'"),
            )),
        }
    }

    fn evaluate_security_definer(&self, rel: &str, lower: &str) -> Vec<Violation> {
        let mut out = Vec::new();
        let mut cursor = 0usize;
        while let Some(found) = lower[cursor..].find("security definer") {
            let pos = cursor + found;
            let after = &lower[pos + "security definer".len()..];
            // Statement end heuristic: the next `;` or `$$` body start.
            let end = after.find(';').unwrap_or(after.len());
            let statement = &after[..end];

            // EXECUTE must be revoked from PUBLIC somewhere after the function.
            let tail = &lower[pos..];
            if !tail.contains("revoke") || !tail.contains("from public") {
                out.push(Violation::new(
                    "SQL-SECDEF-PUBLIC",
                    format!(
                        "{rel}: a SECURITY DEFINER function does not REVOKE EXECUTE FROM PUBLIC (§12.2)"
                    ),
                ));
            }

            match self {
                Self::Undecided => out.push(Violation::new(
                    "SQL-SECDEF-POLICY-UNDECIDED",
                    format!(
                        "{rel}: SECURITY DEFINER search_path cannot be checked: DEC-13 is open (SAD §12.2 vs SD-01)"
                    ),
                )),
                Self::RequireSearchPath {
                    required,
                    exceptions,
                } => {
                    if let Some(actual) = pinned_search_path(statement) {
                        let (schema, name) = function_parts(&lower[..pos]);
                        let qualified = format!(
                            "{}.{}",
                            schema.clone().unwrap_or_default(),
                            name.unwrap_or_default()
                        );
                        let expected = if let Some(exception) = exceptions.get(&qualified) {
                            exception.clone()
                        } else {
                            match schema {
                                Some(schema) => required.replace("{schema}", &schema),
                                None => required.clone(),
                            }
                        };
                        if actual != expected {
                            out.push(Violation::new(
                                "SQL-SECDEF-SEARCHPATH",
                                format!(
                                    "{rel}: search_path '{actual}' does not equal the policy '{expected}'"
                                ),
                            ));
                        }
                    } else {
                        out.push(Violation::new(
                            "SQL-SECDEF-SEARCHPATH",
                            format!("{rel}: SECURITY DEFINER without SET search_path (§12.2)"),
                        ));
                    }
                }
            }

            cursor = pos + "security definer".len();
        }
        out
    }
}

/// Extract the `search_path` value pinned in a function header.
fn pinned_search_path(statement: &str) -> Option<String> {
    let idx = statement.find("search_path")?;
    let after = &statement[idx + "search_path".len()..];
    let (_, value) = after.split_once('=')?;
    let end = [" as ", ";", "\n", " language "]
        .iter()
        .filter_map(|terminator| value.find(*terminator))
        .min()
        .unwrap_or(value.len());
    let value = value[..end].trim();
    if value.is_empty() {
        None
    } else {
        Some(normalise(&value.to_ascii_lowercase()))
    }
}

/// Extract `(schema, name)` from the nearest `FUNCTION` declaration before pos.
fn function_parts(prefix: &str) -> (Option<String>, Option<String>) {
    let Some(idx) = prefix.rfind("function ") else {
        return (None, None);
    };
    let head = prefix[idx + "function ".len()..].trim_start();
    let raw: String = head
        .chars()
        .take_while(|c| !c.is_whitespace() && *c != '(')
        .collect();
    let raw = raw.trim_matches('"');
    if let Some((schema, name)) = raw.split_once('.') {
        (
            Some(schema.trim_matches('"').to_string()),
            Some(name.trim_matches('"').to_string()),
        )
    } else if raw.is_empty() {
        (None, None)
    } else {
        (None, Some(raw.to_string()))
    }
}

fn normalise(value: &str) -> String {
    value
        .split(',')
        .map(str::trim)
        .collect::<Vec<_>>()
        .join(", ")
}

/// All `.sql` files under `db/migrations`, sorted.
fn sql_files(root: &Path) -> Result<Vec<PathBuf>, Violation> {
    let mut files = Vec::new();
    for entry in walkdir::WalkDir::new(root).follow_links(false) {
        let entry = entry.map_err(|err| {
            Violation::new("SQL-WALK", format!("cannot walk {}: {err}", root.display()))
        })?;
        let path = entry.path();
        if path.is_file() && path.extension().and_then(|e| e.to_str()) == Some("sql") {
            files.push(path.to_path_buf());
        }
    }
    if files.is_empty() {
        return Err(Violation::new(
            "SQL-EMPTY",
            format!("no .sql files under {}", root.display()),
        ));
    }
    files.sort();
    Ok(files)
}

/// Drop `--` line comments and `/* */` blocks so that prose cannot trip a rule.
#[must_use]
pub fn strip_comments(sql: &str) -> String {
    let mut out = String::with_capacity(sql.len());
    let mut chars = sql.chars().peekable();
    let mut in_line = false;
    let mut in_block = false;
    while let Some(c) = chars.next() {
        if in_line {
            if c == '\n' {
                in_line = false;
                out.push(c);
            }
            continue;
        }
        if in_block {
            if c == '*' && chars.peek() == Some(&'/') {
                chars.next();
                in_block = false;
            }
            continue;
        }
        if c == '-' && chars.peek() == Some(&'-') {
            chars.next();
            in_line = true;
            continue;
        }
        if c == '/' && chars.peek() == Some(&'*') {
            chars.next();
            in_block = true;
            continue;
        }
        out.push(c);
    }
    out
}

/// Extract `schema.table` for each `CREATE TABLE` in a migration.
#[must_use]
pub fn created_tables(lower: &str, original: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = lower;
    let mut consumed = 0usize;
    while let Some(pos) = rest.find("create table") {
        let start = consumed + pos + "create table".len();
        let tail = &lower[start..];
        let tail = tail.trim_start();
        let skip = tail.len() - tail.trim_start().len();
        let name_end = tail
            .find(|c: char| c.is_whitespace() || c == '(' || c == ';')
            .unwrap_or(tail.len());
        let mut name = tail[..name_end].trim().to_string();
        // Keep original casing of the identifier for readability.
        let orig_start = original.len().saturating_sub(lower.len());
        let _ = orig_start;
        name = name.trim_matches('"').to_string();
        if name.contains('.') && !name.starts_with('(') {
            out.push(name);
        }
        consumed += pos + "create table".len() + skip + name_end;
        rest = &lower[consumed..];
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{created_tables, strip_comments, SqlPolicy};

    #[test]
    fn strips_both_comment_styles() {
        let sql = "-- LISTEN nope\nCREATE TABLE exam.t (id int); /* SET x */";
        let clean = strip_comments(sql);
        assert!(!clean.contains("LISTEN"));
        assert!(!clean.contains("/*"));
        assert!(clean.contains("CREATE TABLE exam.t"));
    }

    #[test]
    fn finds_create_table_names() {
        let sql = "create table exam.exam_paper (id uuid);\nCREATE TABLE IF NOT EXISTS coh.cohort(id uuid);";
        let lower = sql.to_ascii_lowercase();
        assert_eq!(created_tables(&lower, sql), vec!["exam.exam_paper"]);
    }

    #[test]
    fn undecided_policy_refuses_instead_of_guessing() {
        let violations = SqlPolicy::Undecided.evaluate_security_definer(
            "x.sql",
            "create function f() returns int security definer set search_path = a, b as $$ select 1 $$; revoke all on function f() from public;",
        );
        assert_eq!(violations.len(), 1);
        assert_eq!(violations[0].rule, "SQL-SECDEF-POLICY-UNDECIDED");
    }

    #[test]
    fn require_policy_accepts_and_rejects() {
        let policy = SqlPolicy::RequireSearchPath {
            required: "pg_catalog, exam".into(),
            exceptions: Default::default(),
        };
        let good = "create function f() returns int security definer set search_path = pg_catalog, exam as $$ select 1 $$; revoke all on function f() from public;";
        assert!(policy.evaluate_security_definer("x.sql", good).is_empty());
        let bad = "create function f() returns int security definer as $$ select 1 $$; revoke all on function f() from public;";
        assert_eq!(
            policy.evaluate_security_definer("x.sql", bad)[0].rule,
            "SQL-SECDEF-SEARCHPATH"
        );
    }

    #[test]
    fn missing_public_revoke_is_a_violation() {
        let policy = SqlPolicy::RequireSearchPath {
            required: "pg_catalog, exam".into(),
            exceptions: Default::default(),
        };
        let sql = "create function f() returns int security definer set search_path = pg_catalog, exam as $$ select 1 $$;";
        assert_eq!(
            policy.evaluate_security_definer("x.sql", sql)[0].rule,
            "SQL-SECDEF-PUBLIC"
        );
    }

    #[test]
    fn require_policy_substitutes_schema_and_honours_exceptions() {
        let mut exceptions = std::collections::BTreeMap::new();
        exceptions.insert(
            "messaging.legacy_age".to_string(),
            "public, pg_temp".to_string(),
        );
        let policy = SqlPolicy::RequireSearchPath {
            required: "{schema}, public, pg_temp".into(),
            exceptions,
        };
        let good = "create or replace function audit.f() returns int language sql security definer set search_path = audit, public, pg_temp as $$ select 1 $$; revoke all on function audit.f() from public;";
        assert!(policy.evaluate_security_definer("x.sql", good).is_empty());
        let wrong_schema = "create or replace function kernel.f() returns int language sql security definer set search_path = audit, public, pg_temp as $$ select 1 $$; revoke all on function kernel.f() from public;";
        assert_eq!(
            policy.evaluate_security_definer("x.sql", wrong_schema)[0].rule,
            "SQL-SECDEF-SEARCHPATH"
        );
        let exception = "create or replace function messaging.legacy_age() returns interval language sql security definer set search_path = public, pg_temp as $$ select 1 $$; revoke all on function messaging.legacy_age() from public;";
        assert!(policy
            .evaluate_security_definer("x.sql", exception)
            .is_empty());
    }
}
