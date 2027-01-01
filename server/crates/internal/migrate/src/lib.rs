//! `ums-migrate` — the shared migration library (SAD v3.2 §12.9, plan PF-T02).
//!
//! The library is extracted from `xtask` so that the migration chain is discovered,
//! validated and applied by exactly one implementation: `cargo xtask migrate` uses it
//! offline and with `--apply`, and `ums-server` uses it for the `migrate` role
//! (PF-T19). It is an internal crate: no module or platform crate may depend on it.
//!
//! Refusals required by EC-12, each with its own rule id:
//! * `MIGRATE-DUPLICATE-TIMESTAMP` — two files share a `V{yyyymmddHHMM}` stamp.
//! * `MIGRATE-INSERTED-BEFORE-APPLIED` — an unapplied file sorts before an applied one.
//! * `MIGRATE-CHECKSUM-CHANGED` — a file recorded as applied now hashes differently.
//! * `MIGRATE-NAME` — a file does not follow `V{yyyymmddHHMM}__{expand|contract}_{desc}.sql`.
//! * `MIGRATE-NO-LOCK-TIMEOUT` — a DDL statement runs without `lock_timeout` (§12.9).
//! * `MIGRATE-DUPLICATE-OBJECT` — two files create the same table or function (DBM-06).
//!
//! The real run is transactional per migration and applies `SET LOCAL lock_timeout`
//! from the configuration (`MIGRATE_LOCK_TIMEOUT`, default `2s`, §13.3).
#![forbid(unsafe_code)]

use std::path::{Path, PathBuf};

use postgres::{Client, NoTls};
use sha2::{Digest, Sha256};

/// One rule breach. The rule id is stable so a proof can assert *why* it refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Issue {
    /// Stable rule identifier, e.g. `MIGRATE-CHECKSUM-CHANGED`.
    pub rule: &'static str,
    /// Human-readable explanation naming the offending artefact.
    pub message: String,
}

impl Issue {
    /// Build an issue.
    #[must_use]
    pub fn new(rule: &'static str, message: impl Into<String>) -> Self {
        Self {
            rule,
            message: message.into(),
        }
    }
}

/// The result of a migration operation: either a value or one or more issues.
pub type Outcome<T> = Result<T, Vec<Issue>>;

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
    /// Additive change.
    Expand,
    /// Removal of the previous shape.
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

    /// The wire name recorded in the tracking table.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Expand => "expand",
            Self::Contract => "contract",
        }
    }
}

/// A row already recorded in the tracking table.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
pub struct Applied {
    /// Repository-relative migration key.
    pub key: String,
    /// Checksum recorded when the file was applied.
    pub checksum: String,
}

/// The tracking table (§12.9: "each migration is recorded in a tracking table with a
/// checksum"). It lives in `platform` because roles and the tracking table are the
/// platform's own concern.
pub const TRACKING_SCHEMA: &str = "platform";
/// The tracking table name.
pub const TRACKING_TABLE: &str = "schema_migration";

/// Outcome of an apply run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApplyReport {
    /// Keys applied by this run, in order.
    pub applied: Vec<String>,
    /// Keys already recorded and therefore skipped.
    pub skipped: Vec<String>,
}

/// Discover and parse migration files, reporting name/shape problems.
pub fn discover(dir: &Path, root: &Path) -> Outcome<Vec<Migration>> {
    let mut issues = Vec::new();
    let mut out = Vec::new();

    let entries = std::fs::read_dir(dir).map_err(|err| {
        vec![Issue::new(
            "MIGRATE-DIR",
            format!("cannot read {}: {err}", dir.display()),
        )]
    })?;

    let mut paths: Vec<PathBuf> = Vec::new();
    for entry in entries {
        let path = entry
            .map_err(|err| vec![Issue::new("MIGRATE-DIR", format!("entry: {err}"))])?
            .path();
        if path.is_dir() {
            collect_sql(&path, &mut paths, &mut issues);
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

        let Some((stamp, phase)) = parse_name(&stem) else {
            issues.push(Issue::new(
                "MIGRATE-NAME",
                format!(
                    "{key}: expected V{{yyyymmddHHMM}}__{{expand|contract}}_{{description}}.sql"
                ),
            ));
            continue;
        };

        let bytes = std::fs::read(&path).map_err(|err| {
            vec![Issue::new(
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
        issues.push(Issue::new(
            "MIGRATE-EMPTY",
            format!("no migrations under {}", dir.display()),
        ));
    }

    if issues.is_empty() {
        Ok(out)
    } else {
        Err(issues)
    }
}

fn collect_sql(dir: &Path, out: &mut Vec<PathBuf>, issues: &mut Vec<Issue>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        issues.push(Issue::new(
            "MIGRATE-DIR",
            format!("cannot read {}", dir.display()),
        ));
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_sql(&path, out, issues);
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
pub fn validate(migrations: &[Migration], applied: &[Applied]) -> Vec<Issue> {
    let mut issues = Vec::new();

    // MIGRATE-DUPLICATE-TIMESTAMP
    let mut seen: std::collections::BTreeMap<&str, Vec<&str>> = Default::default();
    for m in migrations {
        seen.entry(m.stamp.as_str())
            .or_default()
            .push(m.key.as_str());
    }
    for (stamp, keys) in &seen {
        if keys.len() > 1 {
            issues.push(Issue::new(
                "MIGRATE-DUPLICATE-TIMESTAMP",
                format!("stamp {stamp} is shared by {keys:?}"),
            ));
        }
    }

    // MIGRATE-CHECKSUM-CHANGED
    for row in applied {
        if let Some(m) = migrations.iter().find(|m| m.key == row.key) {
            if m.checksum != row.checksum {
                issues.push(Issue::new(
                    "MIGRATE-CHECKSUM-CHANGED",
                    format!(
                        "{}: applied checksum {} != on-disk {}",
                        row.key, row.checksum, m.checksum
                    ),
                ));
            }
        } else {
            issues.push(Issue::new(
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
                issues.push(Issue::new(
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
            let lower = strip_comments(&sql).to_ascii_lowercase();
            let has_ddl =
                lower.contains("create ") || lower.contains("alter ") || lower.contains("drop ");
            let has_lock_timeout = lower.contains("lock_timeout");
            if has_ddl && !has_lock_timeout {
                issues.push(Issue::new(
                    "MIGRATE-NO-LOCK-TIMEOUT",
                    format!("{}: DDL without lock_timeout (§12.9)", m.key),
                ));
            }
        }
    }

    // MIGRATE-DUPLICATE-OBJECT (DBM-06): each table/function identifier may be
    // created by exactly one migration file in the chain. `CREATE OR REPLACE
    // FUNCTION` in a later file is only legal as a documented expand change by
    // the owning migration (SAD §12.9 forward-only corrections).
    let mut created: std::collections::BTreeMap<String, &str> = Default::default();
    let mut ordered_list: Vec<&Migration> = migrations.iter().collect();
    ordered_list.sort_by(|a, b| a.stamp.cmp(&b.stamp).then_with(|| a.key.cmp(&b.key)));
    for m in ordered_list {
        let Ok(sql) = std::fs::read_to_string(&m.path) else {
            continue;
        };
        for object in created_objects(&sql) {
            match created.get(object.as_str()) {
                Some(first) => {
                    if !is_documented_redefinition(&object, first, &m.key) {
                        issues.push(Issue::new(
                            "MIGRATE-DUPLICATE-OBJECT",
                            format!("{object} is created by both {first} and {} (DBM-06)", m.key),
                        ));
                    }
                }
                None => {
                    created.insert(object, m.key.as_str());
                }
            }
        }
    }

    issues
}

/// Documented expand changes: the owning migration was corrected by a later
/// forward-only migration (SAD §12.9 forbids editing an applied file), so the
/// duplicate creation is allowed and recorded here instead of being silently
/// accepted. Tuple: `object`, creating file, corrective file.
const DOCUMENTED_REDEFINITIONS: &[(&str, &str, &str)] = &[
    (
        "audit.ensure_month_partition",
        "db/migrations/_platform/V202612061020__expand_platform_audit.sql",
        "db/migrations/_platform/V202612061100__expand_audit_partition_guards.sql",
    ),
    (
        "kernel.cancel_job",
        "db/migrations/_platform/V202612061040__expand_platform_kernel.sql",
        "db/migrations/kernel/V202701011010__expand_kernel_cancel_job_tenant.sql",
    ),
];

fn is_documented_redefinition(object: &str, first: &str, later: &str) -> bool {
    DOCUMENTED_REDEFINITIONS
        .iter()
        .any(|(name, owner, corrective)| *name == object && *owner == first && *corrective == later)
}

fn is_ident_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '$'
}

/// Blank out comments and string literals so that SQL text embedded in a
/// function body (`EXECUTE format('CREATE TABLE ...')`) is not mistaken for a
/// statement that creates an object. Double-quoted identifiers are kept.
fn strip_literals(sql: &str) -> String {
    let chars: Vec<char> = sql.chars().collect();
    let mut out = String::with_capacity(sql.len());
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == '-' && i + 1 < chars.len() && chars[i + 1] == '-' {
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
            out.push(' ');
            continue;
        }
        if c == '/' && i + 1 < chars.len() && chars[i + 1] == '*' {
            let mut depth = 1usize;
            i += 2;
            while i < chars.len() && depth > 0 {
                if chars[i] == '/' && i + 1 < chars.len() && chars[i + 1] == '*' {
                    depth += 1;
                    i += 2;
                } else if chars[i] == '*' && i + 1 < chars.len() && chars[i + 1] == '/' {
                    depth -= 1;
                    i += 2;
                } else {
                    i += 1;
                }
            }
            out.push(' ');
            continue;
        }
        if c == '\'' {
            i += 1;
            while i < chars.len() {
                if chars[i] == '\'' {
                    if i + 1 < chars.len() && chars[i + 1] == '\'' {
                        i += 2;
                        continue;
                    }
                    i += 1;
                    break;
                }
                i += 1;
            }
            out.push(' ');
            continue;
        }
        if c == '$' {
            if let Some(tag_len) = dollar_tag(&chars, i) {
                let tag: String = chars[i..i + tag_len].iter().collect();
                i += tag_len;
                while i < chars.len() {
                    if chars[i] == '$' {
                        let end = i + tag_len;
                        if end <= chars.len() {
                            let candidate: String = chars[i..end].iter().collect();
                            if candidate == tag {
                                i = end;
                                break;
                            }
                        }
                    }
                    i += 1;
                }
                out.push(' ');
                continue;
            }
        }
        out.push(c);
        i += 1;
    }
    out
}

/// Length of a dollar-quote opener (`$$`, `$tag$`) starting at `start`, if any.
fn dollar_tag(chars: &[char], start: usize) -> Option<usize> {
    let mut j = start + 1;
    while j < chars.len() {
        let c = chars[j];
        if c == '$' {
            return Some(j - start + 1);
        }
        let ok = if j == start + 1 {
            c.is_ascii_alphabetic() || c == '_'
        } else {
            c.is_ascii_alphanumeric() || c == '_'
        };
        if !ok {
            return None;
        }
        j += 1;
    }
    None
}

/// Object identifiers created by `CREATE TABLE` / `CREATE [OR REPLACE] FUNCTION`
/// statements in one migration file, in order of appearance.
fn created_objects(sql: &str) -> Vec<String> {
    let text = strip_literals(sql);
    let chars: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if is_ident_char(chars[i]) {
            let start = i;
            while i < chars.len() && is_ident_char(chars[i]) {
                i += 1;
            }
            let word: String = chars[start..i]
                .iter()
                .collect::<String>()
                .to_ascii_lowercase();
            if word == "create" {
                if let Some(object) = parse_create_object(&chars, i) {
                    out.push(object);
                }
            }
            continue;
        }
        i += 1;
    }
    out
}

/// After the `CREATE` keyword, read the optional modifiers and, when the
/// statement creates a table or function, return its normalized identifier.
fn parse_create_object(chars: &[char], mut pos: usize) -> Option<String> {
    loop {
        let word = next_word(chars, &mut pos)?;
        match word.as_str() {
            "or" | "replace" | "temp" | "temporary" | "unlogged" => continue,
            "table" | "function" => {
                let mut word = next_word(chars, &mut pos)?;
                if word == "if" {
                    let not = next_word(chars, &mut pos)?;
                    let exists = next_word(chars, &mut pos)?;
                    if not != "not" || exists != "exists" {
                        return None;
                    }
                    word = next_word(chars, &mut pos)?;
                }
                if is_ident_start(word.chars().next()?) {
                    return Some(read_qualified_name(chars, &mut pos, word));
                }
                return None;
            }
            _ => return None,
        }
    }
}

fn is_ident_start(c: char) -> bool {
    c.is_ascii_alphabetic() || c == '_'
}

/// Read a possibly `schema.name` identifier. The first part was already read
/// as `first`; the cursor sits just after it (inside `chars`).
fn read_qualified_name(chars: &[char], pos: &mut usize, first: String) -> String {
    let mut name = first;
    loop {
        let mut i = *pos;
        while i < chars.len() && chars[i].is_whitespace() {
            i += 1;
        }
        if i < chars.len() && chars[i] == '.' {
            i += 1;
            while i < chars.len() && chars[i].is_whitespace() {
                i += 1;
            }
            *pos = i;
            let Some(part) = read_ident(chars, pos) else {
                return name;
            };
            name.push('.');
            name.push_str(&part);
        } else {
            return name;
        }
    }
}

fn read_ident(chars: &[char], pos: &mut usize) -> Option<String> {
    let mut i = *pos;
    if i >= chars.len() {
        return None;
    }
    if chars[i] == '"' {
        i += 1;
        let mut out = String::new();
        while i < chars.len() {
            if chars[i] == '"' {
                if i + 1 < chars.len() && chars[i + 1] == '"' {
                    out.push('"');
                    i += 2;
                    continue;
                }
                i += 1;
                *pos = i;
                return Some(out);
            }
            out.push(chars[i]);
            i += 1;
        }
        *pos = i;
        return Some(out);
    }
    let start = i;
    while i < chars.len() && is_ident_char(chars[i]) {
        i += 1;
    }
    if i == start {
        return None;
    }
    *pos = i;
    Some(
        chars[start..i]
            .iter()
            .collect::<String>()
            .to_ascii_lowercase(),
    )
}

/// Read the next identifier-shaped word, skipping whitespace and punctuation.
/// Quoted identifiers are returned unquoted and case-preserved.
fn next_word(chars: &[char], pos: &mut usize) -> Option<String> {
    let mut i = *pos;
    while i < chars.len() && !is_ident_char(chars[i]) && !chars[i].is_whitespace() {
        i += 1;
    }
    while i < chars.len() && chars[i].is_whitespace() {
        i += 1;
    }
    *pos = i;
    let word = read_ident(chars, pos)?;
    Some(word)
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

/// Connect, validate, and apply.
///
/// # Errors
/// Returns the issues when validation refuses; a transport error is wrapped as a
/// `MIGRATE-APPLY` issue so the caller never confuses "refused" with "broke".
pub fn apply(root: &Path, database_url: &str) -> Outcome<ApplyReport> {
    let dir = root.join("db/migrations");
    let migrations = discover(&dir, root)?;

    let mut client = Client::connect(database_url, NoTls).map_err(|err| {
        vec![Issue::new(
            "MIGRATE-APPLY",
            format!("cannot connect to the database: {err}"),
        )]
    })?;

    ensure_tracking(&mut client)?;
    let applied = load_applied(&mut client)?;

    let issues = validate(&migrations, &applied);
    if !issues.is_empty() {
        return Err(issues);
    }

    let timeout = lock_timeout();
    let mut report = ApplyReport {
        applied: Vec::new(),
        skipped: Vec::new(),
    };

    for migration in ordered(&migrations) {
        if applied.iter().any(|row| row.key == migration.key) {
            report.skipped.push(migration.key.clone());
            continue;
        }
        apply_one(&mut client, migration, &timeout)?;
        report.applied.push(migration.key.clone());
    }

    Ok(report)
}

fn ensure_tracking(client: &mut Client) -> Outcome<()> {
    let sql = format!(
        "CREATE SCHEMA IF NOT EXISTS {TRACKING_SCHEMA};\n\
         CREATE TABLE IF NOT EXISTS {TRACKING_SCHEMA}.{TRACKING_TABLE} (\n\
           key text PRIMARY KEY,\n\
           stamp text NOT NULL,\n\
           phase text NOT NULL CHECK (phase IN ('expand','contract')),\n\
           checksum text NOT NULL,\n\
           applied_at timestamptz NOT NULL DEFAULT now()\n\
         );"
    );
    client.batch_execute(&sql).map_err(|err| {
        vec![Issue::new(
            "MIGRATE-TRACKING",
            format!("cannot create the tracking table: {err}"),
        )]
    })
}

fn load_applied(client: &mut Client) -> Outcome<Vec<Applied>> {
    let sql = format!("SELECT key, checksum FROM {TRACKING_SCHEMA}.{TRACKING_TABLE}");
    let rows = client.query(&sql, &[]).map_err(|err| {
        vec![Issue::new(
            "MIGRATE-TRACKING",
            format!("cannot read the tracking table: {err}"),
        )]
    })?;
    Ok(rows
        .iter()
        .map(|row| Applied {
            key: row.get(0),
            checksum: row.get(1),
        })
        .collect())
}

fn apply_one(client: &mut Client, migration: &Migration, timeout: &str) -> Outcome<()> {
    let sql = std::fs::read_to_string(&migration.path).map_err(|err| {
        vec![Issue::new(
            "MIGRATE-READ",
            format!("cannot read {}: {err}", migration.key),
        )]
    })?;

    let mut tx = client
        .transaction()
        .map_err(|err| vec![Issue::new("MIGRATE-APPLY", format!("begin failed: {err}"))])?;

    // §12.9 "A short lock_timeout for DDL" — set as a local setting so it cannot leak
    // into the pooled connection.
    let timeout_stmt = format!("SET LOCAL lock_timeout = '{}'", sanitise(timeout));
    tx.batch_execute(&timeout_stmt).map_err(|err| {
        vec![Issue::new(
            "MIGRATE-LOCK-TIMEOUT",
            format!("cannot set lock_timeout on {}: {err}", migration.key),
        )]
    })?;

    tx.batch_execute(&sql).map_err(|err| {
        vec![Issue::new(
            "MIGRATE-SQL",
            format!("{} failed: {}", migration.key, describe(&err)),
        )]
    })?;

    let insert = format!(
        "INSERT INTO {TRACKING_SCHEMA}.{TRACKING_TABLE} (key, stamp, phase, checksum) VALUES ($1,$2,$3,$4)"
    );
    tx.execute(
        &insert,
        &[
            &migration.key,
            &migration.stamp,
            &migration.phase.as_str(),
            &migration.checksum,
        ],
    )
    .map_err(|err| {
        vec![Issue::new(
            "MIGRATE-TRACKING",
            format!("cannot record {}: {err}", migration.key),
        )]
    })?;

    tx.commit().map_err(|err| {
        vec![Issue::new(
            "MIGRATE-APPLY",
            format!("commit failed for {}: {err}", migration.key),
        )]
    })
}

/// Render a PostgreSQL error so the operator sees *why* a migration failed.
///
/// `postgres::Error`'s `Display` prints only the generic "db error"; the
/// server-supplied message and the SQLSTATE live in the `DbError` source. Losing
/// them turns every migration failure into an unactionable line (DB-07).
fn describe(err: &postgres::Error) -> String {
    match err.as_db_error() {
        Some(db) => format!("{} (SQLSTATE {})", db.message(), db.code().code()),
        None => err.to_string(),
    }
}

/// Keep only characters that can appear in a PostgreSQL timeout literal.
fn sanitise(value: &str) -> String {
    value
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == ' ')
        .collect()
}

/// Drop every non-system schema, so a rebuild starts from an empty database.
///
/// # Errors
/// Returns a `DB-RESET` issue naming the schema that could not be dropped.
pub fn reset_schemas(client: &mut Client) -> Result<Vec<String>, Issue> {
    let rows = client
        .query(
            "SELECT nspname FROM pg_namespace WHERE nspname NOT LIKE 'pg_%' AND nspname <> 'information_schema' ORDER BY 1",
            &[],
        )
        .map_err(|err| Issue::new("DB-RESET", format!("cannot list schemas: {err}")))?;
    let mut dropped = Vec::new();
    for row in rows {
        let schema: String = row.get(0);
        if schema == "public" {
            continue;
        }
        client
            .batch_execute(&format!("DROP SCHEMA IF EXISTS \"{schema}\" CASCADE"))
            .map_err(|err| Issue::new("DB-RESET", format!("cannot drop {schema}: {err}")))?;
        dropped.push(schema);
    }
    Ok(dropped)
}

/// Drop `--` line comments and `/* */` blocks so that prose cannot trip a rule.
///
/// Shared with `check-sql` so the migration and SQL gates read the same text.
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

fn hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{parse_name, strip_comments, validate, Applied, Migration, Phase};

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

    #[test]
    fn comments_are_dropped() {
        assert_eq!(strip_comments("-- x\nSELECT 1; /* y */"), "\nSELECT 1; ");
    }

    fn temp_migration(name: &str, key: &str, stamp: &str, sql: &str) -> std::io::Result<Migration> {
        let dir =
            std::env::temp_dir().join(format!("ums-migrate-dbm06-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir)?;
        let path = dir.join(format!("{stamp}.sql"));
        std::fs::write(&path, sql)?;
        Ok(Migration {
            key: key.to_string(),
            path,
            stamp: stamp.to_string(),
            phase: Phase::Expand,
            checksum: "00".to_string(),
        })
    }

    // trace: PF-T08, DBM-06
    #[test]
    fn duplicate_created_table_is_refused() -> Result<(), Box<dyn std::error::Error>> {
        let a = temp_migration(
            "table-a",
            "db/migrations/exam/V202601010000__expand_a.sql",
            "202601010000",
            "SET LOCAL lock_timeout = '2s';\nCREATE TABLE exam.item (id uuid);\n",
        )?;
        let b = temp_migration(
            "table-b",
            "db/migrations/exam/V202602010000__expand_b.sql",
            "202602010000",
            "SET LOCAL lock_timeout = '2s';\nCREATE TABLE IF NOT EXISTS exam.item (id uuid);\n",
        )?;
        let rules: Vec<_> = validate(&[a, b], &[]).iter().map(|v| v.rule).collect();
        assert!(
            rules.contains(&"MIGRATE-DUPLICATE-OBJECT"),
            "rules: {rules:?}"
        );
        Ok(())
    }

    // trace: PF-T08, DBM-06
    #[test]
    fn duplicate_created_function_is_refused() -> Result<(), Box<dyn std::error::Error>> {
        let a = temp_migration(
            "func-a",
            "db/migrations/exam/V202601010000__expand_a.sql",
            "202601010000",
            "SET LOCAL lock_timeout = '2s';\nCREATE FUNCTION exam.f() RETURNS int LANGUAGE sql AS $$ SELECT 1 $$;\n",
        )?;
        let b = temp_migration(
            "func-b",
            "db/migrations/exam/V202602010000__expand_b.sql",
            "202602010000",
            "SET LOCAL lock_timeout = '2s';\nCREATE OR REPLACE FUNCTION exam.f() RETURNS int LANGUAGE sql AS $$ SELECT 1 $$;\n",
        )?;
        let rules: Vec<_> = validate(&[a, b], &[]).iter().map(|v| v.rule).collect();
        assert!(
            rules.contains(&"MIGRATE-DUPLICATE-OBJECT"),
            "rules: {rules:?}"
        );
        Ok(())
    }

    // trace: PF-T08, DBM-06
    #[test]
    fn literals_in_function_bodies_are_ignored() -> Result<(), Box<dyn std::error::Error>> {
        let a = temp_migration(
            "body-a",
            "db/migrations/exam/V202601010000__expand_a.sql",
            "202601010000",
            "SET LOCAL lock_timeout = '2s';\nCREATE FUNCTION exam.dyn() RETURNS void LANGUAGE plpgsql AS $$ BEGIN EXECUTE 'CREATE TABLE exam.dynamic_item (id uuid)'; END $$;\n",
        )?;
        let b = temp_migration(
            "body-b",
            "db/migrations/exam/V202602010000__expand_b.sql",
            "202602010000",
            "SET LOCAL lock_timeout = '2s';\nCREATE TABLE exam.dynamic_item (id uuid);\n",
        )?;
        let rules: Vec<_> = validate(&[a, b], &[]).iter().map(|v| v.rule).collect();
        assert!(
            !rules.contains(&"MIGRATE-DUPLICATE-OBJECT"),
            "rules: {rules:?}"
        );
        Ok(())
    }

    // trace: PF-T08, DBM-06
    #[test]
    fn documented_redefinition_pair_is_allowed() -> Result<(), Box<dyn std::error::Error>> {
        let sql = "SET LOCAL lock_timeout = '2s';\nCREATE OR REPLACE FUNCTION audit.ensure_month_partition(p_ts timestamptz) RETURNS void LANGUAGE sql AS $$ SELECT 1 $$;\n";
        let a = temp_migration(
            "doc-a",
            "db/migrations/_platform/V202612061020__expand_platform_audit.sql",
            "202612061020",
            sql,
        )?;
        let b = temp_migration(
            "doc-b",
            "db/migrations/_platform/V202612061100__expand_audit_partition_guards.sql",
            "202612061100",
            sql,
        )?;
        let rules: Vec<_> = validate(&[a, b], &[]).iter().map(|v| v.rule).collect();
        assert!(
            !rules.contains(&"MIGRATE-DUPLICATE-OBJECT"),
            "rules: {rules:?}"
        );
        Ok(())
    }

    // trace: PF-T16, DBM-06, K12-T01.2, SAD-12.9
    #[test]
    fn kernel_cancel_job_redefinition_pair_is_allowed() -> Result<(), Box<dyn std::error::Error>> {
        let sql = "SET LOCAL lock_timeout = '2s';\nCREATE OR REPLACE FUNCTION kernel.cancel_job(p_id uuid) RETURNS boolean LANGUAGE plpgsql AS $$ BEGIN RETURN false; END $$;\n";
        let a = temp_migration(
            "cancel-job-a",
            "db/migrations/_platform/V202612061040__expand_platform_kernel.sql",
            "202612061040",
            sql,
        )?;
        let b = temp_migration(
            "cancel-job-b",
            "db/migrations/kernel/V202701011010__expand_kernel_cancel_job_tenant.sql",
            "202701011010",
            sql,
        )?;
        let rules: Vec<_> = validate(&[a, b], &[]).iter().map(|v| v.rule).collect();
        assert!(
            !rules.contains(&"MIGRATE-DUPLICATE-OBJECT"),
            "rules: {rules:?}"
        );
        Ok(())
    }
}
