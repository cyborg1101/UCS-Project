//! Real migration application against PostgreSQL (SAD v3.2 §12.9, plan RST-08).
//!
//! Contract:
//! * every pending migration runs in its own transaction with `SET LOCAL lock_timeout`
//!   (default `2s`, §13.3) so DDL cannot park behind a long lock;
//! * the tracking table `platform.schema_migration` records `key`, `stamp`, `phase`,
//!   `checksum`, and `applied_at`;
//! * a changed file, a duplicate stamp, or an insertion before an applied migration is
//!   refused *before* anything runs (the same rules `validate` proves in tests).
//!
//! Phase 0 calls this from `cargo xtask migrate --apply`, which M4 uses to rebuild the
//! migration chain on an empty database and to produce the parity catalogue.

use std::path::Path;

use postgres::{Client, NoTls};

use crate::gate::Violation;
use crate::migrate::{self, Applied, Migration};

/// The tracking table (§12.9: "each migration is recorded in a tracking table with a
/// checksum"). It lives in `platform` because roles and the tracking table are the
/// platform's own concern.
pub const TRACKING_SCHEMA: &str = "platform";
pub const TRACKING_TABLE: &str = "schema_migration";

/// Outcome of an apply run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApplyReport {
    pub applied: Vec<String>,
    pub skipped: Vec<String>,
}

/// Connect, validate, and apply.
///
/// # Errors
/// Returns the gate violations when validation refuses; a transport error is wrapped
/// as a `MIGRATE-APPLY` violation so the caller never confuses "refused" with "broke".
pub fn apply(root: &Path, database_url: &str) -> Result<ApplyReport, Vec<Violation>> {
    let dir = root.join("db/migrations");
    let migrations = migrate::discover(&dir, root)?;

    let mut client = Client::connect(database_url, NoTls).map_err(|err| {
        vec![Violation::new(
            "MIGRATE-APPLY",
            format!("cannot connect to the database: {err}"),
        )]
    })?;

    ensure_tracking(&mut client)?;
    let applied = load_applied(&mut client)?;

    let violations = migrate::validate(&migrations, &applied);
    if !violations.is_empty() {
        return Err(violations);
    }

    let lock_timeout = migrate::lock_timeout();
    let mut report = ApplyReport {
        applied: Vec::new(),
        skipped: Vec::new(),
    };

    for migration in migrate::ordered(&migrations) {
        if applied.iter().any(|row| row.key == migration.key) {
            report.skipped.push(migration.key.clone());
            continue;
        }
        apply_one(&mut client, migration, &lock_timeout)?;
        report.applied.push(migration.key.clone());
    }

    Ok(report)
}

fn ensure_tracking(client: &mut Client) -> Result<(), Vec<Violation>> {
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
        vec![Violation::new(
            "MIGRATE-TRACKING",
            format!("cannot create the tracking table: {err}"),
        )]
    })
}

fn load_applied(client: &mut Client) -> Result<Vec<Applied>, Vec<Violation>> {
    let sql = format!("SELECT key, checksum FROM {TRACKING_SCHEMA}.{TRACKING_TABLE}");
    let rows = client.query(&sql, &[]).map_err(|err| {
        vec![Violation::new(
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

fn apply_one(
    client: &mut Client,
    migration: &Migration,
    lock_timeout: &str,
) -> Result<(), Vec<Violation>> {
    let sql = std::fs::read_to_string(&migration.path).map_err(|err| {
        vec![Violation::new(
            "MIGRATE-READ",
            format!("cannot read {}: {err}", migration.key),
        )]
    })?;

    let mut tx = client.transaction().map_err(|err| {
        vec![Violation::new(
            "MIGRATE-APPLY",
            format!("begin failed: {err}"),
        )]
    })?;

    // §12.9 "A short lock_timeout for DDL" — set as a local setting so it cannot leak
    // into the pooled connection.
    let timeout_stmt = format!("SET LOCAL lock_timeout = '{}'", sanitise(lock_timeout));
    tx.batch_execute(&timeout_stmt).map_err(|err| {
        vec![Violation::new(
            "MIGRATE-LOCK-TIMEOUT",
            format!("cannot set lock_timeout on {}: {err}", migration.key),
        )]
    })?;

    tx.batch_execute(&sql).map_err(|err| {
        vec![Violation::new(
            "MIGRATE-SQL",
            format!("{} failed: {}", migration.key, describe(&err)),
        )]
    })?;

    let phase = match migration.phase {
        migrate::Phase::Expand => "expand",
        migrate::Phase::Contract => "contract",
    };
    let insert = format!(
        "INSERT INTO {TRACKING_SCHEMA}.{TRACKING_TABLE} (key, stamp, phase, checksum) VALUES ($1,$2,$3,$4)"
    );
    tx.execute(
        &insert,
        &[
            &migration.key,
            &migration.stamp,
            &phase,
            &migration.checksum,
        ],
    )
    .map_err(|err| {
        vec![Violation::new(
            "MIGRATE-TRACKING",
            format!("cannot record {}: {err}", migration.key),
        )]
    })?;

    tx.commit().map_err(|err| {
        vec![Violation::new(
            "MIGRATE-APPLY",
            format!("commit failed for {}: {err}", migration.key),
        )]
    })
}

/// Render a PostgreSQL error so the operator sees *why* a migration failed.
///
/// `postgres::Error`'s `Display` prints only the generic "db error"; the
/// server-supplied message (`relation "audit_entry" already exists`) and the
/// SQLSTATE live in the `DbError` source. Losing them turns every migration
/// failure into an unactionable line, which DB-07 (stage 6) surfaced: the
/// recorded incompatibility was reported as `db error` and could not be told
/// apart from a connection drop.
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
pub fn reset_schemas(client: &mut Client) -> Result<Vec<String>, Violation> {
    let rows = client
        .query(
            "SELECT nspname FROM pg_namespace WHERE nspname NOT LIKE 'pg_%' AND nspname <> 'information_schema' ORDER BY 1",
            &[],
        )
        .map_err(|err| Violation::new("DB-RESET", format!("cannot list schemas: {err}")))?;
    let mut dropped = Vec::new();
    for row in rows {
        let schema: String = row.get(0);
        if schema == "public" {
            continue;
        }
        client
            .batch_execute(&format!("DROP SCHEMA IF EXISTS \"{schema}\" CASCADE"))
            .map_err(|err| Violation::new("DB-RESET", format!("cannot drop {schema}: {err}")))?;
        dropped.push(schema);
    }
    Ok(dropped)
}
