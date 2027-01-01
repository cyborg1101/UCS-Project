//! Shared container-test helpers for the `ums-kernel` acceptance and K-12
//! parity tests (`PF-T16`).
#![allow(dead_code, clippy::expect_used, clippy::unwrap_used)]

use std::sync::{Mutex, MutexGuard, PoisonError};

use postgres::Client;
use ums_config::{DbSettings, Secret};
use ums_db::{ModuleName, ModulePool, PoolSpec, TxProfile};
use ums_problem::CorrelationId;
use ums_test_kit::db::TestDb;

/// Development tenant `AA` (`db/seeds/dev/V202612061000__dev_tenants.sql`).
pub const TENANT_AA: &str = "00000000-0000-7000-8000-0000000000aa";
/// Development tenant `BB`.
pub const TENANT_BB: &str = "00000000-0000-7000-8000-0000000000bb";
/// Valid ULID-shaped correlation id for test transactions.
pub const CORRELATION: &str = "01JGZ0000000000000000000AB";

/// One container per test process: the container tests are serialised.
pub fn container_guard() -> MutexGuard<'static, ()> {
    static LOCK: Mutex<()> = Mutex::new(());
    LOCK.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Multi-thread Tokio runtime for the async client code.
pub fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(4)
        .enable_all()
        .build()
        .expect("tokio runtime")
}

/// A valid correlation id.
pub fn correlation() -> CorrelationId {
    CorrelationId::parse(CORRELATION).expect("valid correlation id")
}

/// Parse a tenant id literal.
pub fn tenant(value: &str) -> uuid::Uuid {
    uuid::Uuid::parse_str(value).expect("valid tenant uuid")
}

fn settings_for(db: &TestDb, user: &str) -> DbSettings {
    DbSettings {
        host: "127.0.0.1".to_string(),
        port: db.host_port(),
        database: db.database().to_string(),
        user: user.to_string(),
        password: Secret::new(Vec::new()),
    }
}

/// Connect one module pool as `user`.
pub async fn pool_for(
    db: &TestDb,
    user: &str,
    module: ModuleName,
    size: u32,
    profile: TxProfile,
) -> ModulePool {
    ModulePool::connect(
        &settings_for(db, user),
        &PoolSpec::new(module, size, profile),
    )
    .await
    .expect("connect pool")
}

/// Fresh database with the migration chain, the two development tenants and the
/// identity security-table fixtures (`DEC-PF-03` (b)).
pub fn setup() -> (TestDb, Client) {
    let db = TestDb::fresh().expect("test database");
    db.seed_dev().expect("development tenants");
    ums_test_kit::identity::install(&db).expect("identity fixtures");
    let admin = db.client_as("postgres").expect("postgres client");
    (db, admin)
}

/// Publish due jobs in one committed transaction on an `app_kernel` pool.
///
/// `publish_due_jobs` returns `integer`; the `::bigint` cast matches the
/// bigint scalar reader (`ums_db::Tx::query_scalar_i64_with`).
pub async fn publish(pool: &ModulePool, limit: i32, worker: &str) -> i64 {
    let limit_text = limit.to_string();
    ums_db::background_tx(pool, async |tx: &mut ums_db::Tx<'static>| {
        tx.query_scalar_i64_with(
            "SELECT kernel.publish_due_jobs($1::text::int, $2::text)::bigint",
            &[limit_text.as_str(), worker],
        )
        .await
    })
    .await
    .expect("publish_due_jobs")
}

/// One `kernel.outbox` row for a job, read as the superuser.
#[derive(Debug, Clone)]
pub struct OutboxRow {
    /// `event_type`.
    pub event_type: String,
    /// `tenant_id` as text.
    pub tenant_id: String,
    /// `aggregate_seq` as text.
    pub aggregate_seq: String,
    /// JSON payload.
    pub payload: serde_json::Value,
}

/// All `kernel.outbox` rows of one job aggregate ordered by sequence.
pub fn outbox_for(admin: &mut Client, job: uuid::Uuid) -> Vec<OutboxRow> {
    admin
        .query(
            "SELECT event_type, tenant_id::text, aggregate_seq::text, payload::text
               FROM kernel.outbox WHERE aggregate_id = $1::text::uuid
              ORDER BY aggregate_seq",
            &[&job.to_string()],
        )
        .expect("read kernel.outbox")
        .iter()
        .map(|row| OutboxRow {
            event_type: row.get(0),
            tenant_id: row.get(1),
            aggregate_seq: row.get(2),
            payload: serde_json::from_str(row.get::<_, String>(3).as_str())
                .expect("valid outbox payload json"),
        })
        .collect()
}

/// Number of `kernel.job_schedule` rows with this id.
pub fn schedule_rows(admin: &mut Client, job: uuid::Uuid) -> i64 {
    admin
        .query_one(
            "SELECT count(*)::bigint FROM kernel.job_schedule WHERE id = $1::text::uuid",
            &[&job.to_string()],
        )
        .expect("count job_schedule rows")
        .get(0)
}

/// `(due_at is still overdue, due_at)` of a surviving schedule row.
pub fn schedule_overdue(admin: &mut Client, job: uuid::Uuid) -> bool {
    admin
        .query_one(
            "SELECT (due_at <= now()) FROM kernel.job_schedule WHERE id = $1::text::uuid",
            &[&job.to_string()],
        )
        .expect("read due_at")
        .get(0)
}

/// Whether a table exists in a schema.
pub fn relation_exists(admin: &mut Client, schema: &str, name: &str) -> bool {
    let count: i64 = admin
        .query_one(
            "SELECT count(*)::bigint FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace
              WHERE n.nspname = $1 AND c.relname = $2",
            &[&schema, &name],
        )
        .expect("count relation")
        .get(0);
    count > 0
}
