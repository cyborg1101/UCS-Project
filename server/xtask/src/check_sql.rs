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

        // DB-T15 (PF-T08): session-level SET and LISTEN in Rust SQL literals.
        for file in rust_files(root) {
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
            for (line, literal) in rust_string_literals(&text) {
                violations.extend(check_rust_sql_literal(&rel, line, &literal));
            }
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

/// All `.rs` files under `server/crates` and `server/bin`, sorted.
fn rust_files(root: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    for dir in ["server/crates", "server/bin"] {
        let base = root.join(dir);
        if !base.exists() {
            continue;
        }
        for entry in walkdir::WalkDir::new(&base).follow_links(false) {
            let Ok(entry) = entry else { continue };
            let path = entry.path();
            if path.is_file() && path.extension().and_then(|e| e.to_str()) == Some("rs") {
                files.push(path.to_path_buf());
            }
        }
    }
    files.sort();
    files
}

/// Extract `(line, content)` for every string literal in a Rust source file.
///
/// Line comments, block comments (nested) and char literals are skipped so
/// prose and `'"'` cannot confuse the scan. Raw strings (`r#"..."#`) are
/// decoded without escape processing; regular strings honour the common
/// escapes and `\` line continuations.
#[must_use]
pub fn rust_string_literals(source: &str) -> Vec<(usize, String)> {
    let bytes = source.as_bytes();
    let len = bytes.len();
    let mut out = Vec::new();
    let mut i = 0usize;
    let mut line = 1usize;

    while i < len {
        let c = bytes[i];

        // Line comment.
        if c == b'/' && i + 1 < len && bytes[i + 1] == b'/' {
            while i < len && bytes[i] != b'\n' {
                i += 1;
            }
            continue;
        }

        // Block comment (Rust nests them).
        if c == b'/' && i + 1 < len && bytes[i + 1] == b'*' {
            let mut depth = 1usize;
            i += 2;
            while i < len && depth > 0 {
                if bytes[i] == b'/' && i + 1 < len && bytes[i + 1] == b'*' {
                    depth += 1;
                    i += 2;
                } else if bytes[i] == b'*' && i + 1 < len && bytes[i + 1] == b'/' {
                    depth -= 1;
                    i += 2;
                } else {
                    if bytes[i] == b'\n' {
                        line += 1;
                    }
                    i += 1;
                }
            }
            continue;
        }

        // Raw string: `r"..."`, `r#"..."#`, `br#"..."#`, `cr#"..."#`.
        if matches!(c, b'r' | b'b' | b'c')
            && (i == 0 || !(bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == b'_'))
        {
            let mut j = i;
            if matches!(bytes[j], b'b' | b'c') && j + 1 < len && bytes[j + 1] == b'r' {
                j += 1;
            }
            if bytes[j] == b'r' {
                let mut k = j + 1;
                let mut hashes = 0usize;
                while k < len && bytes[k] == b'#' {
                    hashes += 1;
                    k += 1;
                }
                if k < len && bytes[k] == b'"' {
                    let start_line = line;
                    let content_start = k + 1;
                    let mut m = content_start;
                    let mut found = None;
                    while m < len {
                        if bytes[m] == b'"' {
                            let mut n = m + 1;
                            let mut h = 0usize;
                            while h < hashes && n < len && bytes[n] == b'#' {
                                h += 1;
                                n += 1;
                            }
                            if h == hashes {
                                found = Some((m, n));
                                break;
                            }
                        }
                        m += 1;
                    }
                    if let Some((end_content, end_total)) = found {
                        let content = String::from_utf8_lossy(&bytes[content_start..end_content])
                            .into_owned();
                        line = start_line + content.bytes().filter(|b| *b == b'\n').count();
                        out.push((start_line, content));
                        i = end_total;
                        continue;
                    }
                }
            }
        }

        // Char literal (`'x'`, `'\n'`, `'\u{1F600}'`, `'"'`) vs lifetime.
        if c == b'\'' {
            let mut j = i + 1;
            if j < len && bytes[j] == b'\\' {
                j += 1;
                let mut steps = 0usize;
                while j < len && bytes[j] != b'\'' && steps < 12 {
                    j += 1;
                    steps += 1;
                }
                if j < len && bytes[j] == b'\'' {
                    i = j + 1;
                    continue;
                }
            } else if j + 1 < len && bytes[j + 1] == b'\'' && bytes[j] != b'\n' {
                i = j + 2;
                continue;
            }
            i += 1;
            continue;
        }

        // Regular string (including `b"..."`).
        if c == b'"' {
            let start_line = line;
            let mut j = i + 1;
            let mut content = Vec::new();
            while j < len {
                let bj = bytes[j];
                if bj == b'\\' && j + 1 < len {
                    let esc = bytes[j + 1];
                    match esc {
                        b'n' => content.push(b'\n'),
                        b't' => content.push(b'\t'),
                        b'r' => content.push(b'\r'),
                        b'"' => content.push(b'"'),
                        b'\\' => content.push(b'\\'),
                        b'\'' => content.push(b'\''),
                        b'0' => content.push(0),
                        b'\n' => {
                            // Line continuation: no newline in the value.
                            line += 1;
                        }
                        other => {
                            content.push(b'\\');
                            content.push(other);
                        }
                    }
                    j += 2;
                    continue;
                }
                if bj == b'"' {
                    break;
                }
                if bj == b'\n' {
                    line += 1;
                }
                content.push(bj);
                j += 1;
            }
            out.push((start_line, String::from_utf8_lossy(&content).into_owned()));
            i = if j < len { j + 1 } else { j };
            continue;
        }

        if c == b'\n' {
            line += 1;
        }
        i += 1;
    }
    out
}

/// Check one Rust string literal: any session-level `SET` statement and any
/// `LISTEN`/`UNLISTEN` statement are refused (SAD §13.2).
///
/// Every statement segment (split on `;`) is token-scanned, not only its first
/// line, so a session `SET` on a later line or inside a `BEGIN ... END` body is
/// caught. `SET LOCAL` is allowed, and a `SET` that belongs to an `UPDATE`/
/// `INSERT`/`DELETE` clause (an `update` token precedes it in the segment) is
/// the DML clause, not a session setting.
fn check_rust_sql_literal(rel: &str, line: usize, literal: &str) -> Vec<Violation> {
    let mut out = Vec::new();
    let sql = strip_comments(literal);
    let lower = sql.to_ascii_lowercase();
    for statement in lower.split(';') {
        let tokens: Vec<&str> = statement.split_whitespace().collect();
        let Some(first) = tokens.first() else {
            continue;
        };
        if *first == "listen" || *first == "unlisten" {
            out.push(Violation::new(
                "SQL-LISTEN",
                format!("{rel}:{line}: Rust SQL contains LISTEN/UNLISTEN (prohibited by §13.2)"),
            ));
            continue;
        }
        let mut seen_dml = false;
        let mut flagged = false;
        for (index, token) in tokens.iter().enumerate() {
            match *token {
                "update" | "insert" | "delete" => {
                    seen_dml = true;
                    continue;
                }
                "set" => {}
                _ => continue,
            }
            let rest = tokens[index + 1..].join(" ");
            let candidate = format!("set {rest}");
            if !is_session_set_statement(&candidate) {
                continue;
            }
            if seen_dml {
                continue;
            }
            if !flagged {
                out.push(Violation::new(
                    "SQL-SET-SESSION",
                    format!(
                        "{rel}:{line}: session-level SET in Rust SQL (only SET LOCAL is allowed, §13.2)"
                    ),
                ));
                flagged = true;
            }
        }
    }
    out
}

fn is_session_set_statement(first: &str) -> bool {
    let rest = first
        .strip_prefix("set ")
        .or_else(|| first.strip_prefix("set\t"));
    let Some(rest) = rest else {
        return false;
    };
    let rest = rest.trim_start();
    if rest == "local" || rest.starts_with("local ") || rest.starts_with("local\t") {
        return false;
    }
    // Only treat it as SQL `SET` when the remainder looks like one, not prose
    // such as "set empty tenant locally".
    rest.contains('=')
        || rest.contains(" to ")
        || rest.ends_with(" to")
        || [
            "session ",
            "session authorization",
            "time zone",
            "names",
            "role",
            "constraints",
            "transaction",
            "schema ",
        ]
        .iter()
        .any(|keyword| rest.starts_with(keyword))
}

/// Drop `--` line comments and `/* */` blocks so that prose cannot trip a rule.
///
/// The implementation lives in `ums-migrate` so the migration gate and this gate
/// read the same text (plan PF-T02).
#[must_use]
pub fn strip_comments(sql: &str) -> String {
    ums_migrate::strip_comments(sql)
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
    use super::{
        check_rust_sql_literal, created_tables, rust_string_literals, strip_comments, SqlPolicy,
    };

    // trace: PF-T08, DB-T15, SAD-13.2
    #[test]
    fn rust_literals_skip_comments_and_char_literals() {
        let src = "// SET search_path = x\n\
                   const Q: &str = \"SELECT 1\";\n\
                   const C: char = '\"';\n\
                   /* LISTEN x */\n\
                   fn f() { let _q = \"LISTEN chan\"; }\n";
        let lits = rust_string_literals(src);
        let values: Vec<&str> = lits.iter().map(|(_, value)| value.as_str()).collect();
        assert_eq!(values, vec!["SELECT 1", "LISTEN chan"]);
    }

    // trace: PF-T08, DB-T15, SAD-13.2
    #[test]
    fn rust_raw_strings_are_decoded_and_scanned() {
        let src = "let q = r#\"SET TIME ZONE 'UTC'\"#;";
        let lits = rust_string_literals(src);
        assert_eq!(lits.len(), 1);
        assert_eq!(lits[0].1, "SET TIME ZONE 'UTC'");
        let violations = check_rust_sql_literal("x.rs", 1, &lits[0].1);
        assert_eq!(violations.len(), 1);
        assert_eq!(violations[0].rule, "SQL-SET-SESSION");
    }

    // trace: PF-T08, DB-T15, SAD-13.2
    #[test]
    fn rust_scan_flags_session_set_and_listen_but_allows_local_and_update() {
        for sql in [
            "SET search_path = exam",
            "BEGIN; SET SESSION search_path = exam",
            "SET TIME ZONE 'UTC'",
        ] {
            let violations = check_rust_sql_literal("x.rs", 1, sql);
            assert!(
                violations.iter().any(|v| v.rule == "SQL-SET-SESSION"),
                "{sql:?} must be refused"
            );
        }
        let listen = check_rust_sql_literal("x.rs", 1, "LISTEN exam_events");
        assert_eq!(listen[0].rule, "SQL-LISTEN");

        for allowed in [
            "SET LOCAL lock_timeout = '2s'",
            "SELECT set_config('app.tenant_id', $1, true)",
            "UPDATE exam.exam_paper\nSET title = $1",
            "set empty tenant locally",
            "SELECT current_setting('app.tenant_id', true)",
        ] {
            assert!(
                check_rust_sql_literal("x.rs", 1, allowed).is_empty(),
                "{allowed:?} must be allowed"
            );
        }
    }

    // trace: PF-T08, DB-T15, SAD-13.2 (review M2)
    #[test]
    fn rust_scan_flags_set_schema_and_later_lines_in_a_literal() {
        for sql in [
            "SET SCHEMA exam",
            "BEGIN\nSET search_path = exam",
            "CREATE FUNCTION f() RETURNS int AS $$ BEGIN SET search_path = x; END $$;",
            "SELECT 1; SET TIME ZONE 'UTC'",
        ] {
            let violations = check_rust_sql_literal("x.rs", 1, sql);
            assert!(
                violations.iter().any(|v| v.rule == "SQL-SET-SESSION"),
                "{sql:?} must be refused"
            );
        }
        assert!(
            check_rust_sql_literal("x.rs", 1, "UPDATE exam.exam_paper\nSET title = $1").is_empty(),
            "the SET clause of an UPDATE stays allowed"
        );
    }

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
