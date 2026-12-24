//! Shared helpers for the `ums-db` acceptance tests.
#![allow(dead_code)]
#![allow(clippy::expect_used, clippy::unwrap_used)]

use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, PoisonError};

use ums_config::{DbSettings, Secret};
use ums_db::{TxContext, TxProfile};
use ums_problem::CorrelationId;
use ums_test_kit::db::TestDb;
use uuid::Uuid;

/// Tenant AA used by the K-04 / PF-T08 acceptance tests.
pub const TENANT_AA: &str = "11111111-1111-4111-8111-111111111111";
/// Tenant BB used by the K-04 / PF-T08 acceptance tests.
pub const TENANT_BB: &str = "22222222-2222-4222-8222-222222222222";
/// Acting user used by the `DB-T01` acceptance test.
pub const USER_A: &str = "00000000-0000-7000-8000-0000000000a1";
/// Valid ULID-shaped correlation id used by the `DB-T01` acceptance test.
pub const CORRELATION_A: &str = "01JGZ0000000000000000000AB";

/// Resolve `server/bin/ums-server/pools` from the crate manifest directory.
pub fn pools_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../bin/ums-server/pools")
}

/// Serialize container-backed tests in one test binary.
pub fn container_guard() -> MutexGuard<'static, ()> {
    static LOCK: Mutex<()> = Mutex::new(());
    LOCK.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Database settings pointing at the `TestDb` PgBouncer front for `role`.
pub fn pgbouncer_settings(db: &TestDb, role: &str) -> DbSettings {
    DbSettings {
        host: "127.0.0.1".to_string(),
        port: db.pgbouncer_port().expect("PgBouncer is running"),
        database: db.database().to_string(),
        user: role.to_string(),
        password: Secret::new(Vec::new()),
    }
}

/// A parsed correlation id for the acceptance tests.
pub fn correlation() -> CorrelationId {
    CorrelationId::parse(CORRELATION_A).expect("valid correlation id")
}

/// Build a tenant transaction context for `tenant_id` with no acting user.
pub fn ctx(tenant_id: &str, profile: TxProfile) -> TxContext {
    TxContext {
        tenant_id: Uuid::parse_str(tenant_id).expect("valid tenant uuid"),
        user_id: None,
        correlation_id: correlation(),
        profile,
    }
}

/// Test-only tenant-scoped table with FORCE RLS and app_kernel DML grants.
///
/// `DB-T03`/`DB-T04`/`DB-T05`/`DB-T06`/`DB-T07` use this fixture instead of
/// adding production grants to an existing table. The policy is the SAD §12.3
/// `NULLIF(current_setting('app.tenant_id', true), '')::uuid` shape.
pub fn install_rls_fixture(db: &TestDb) {
    let mut client = db.client_as("migrator").expect("migrator connection");
    client
        .batch_execute(
            "DROP TABLE IF EXISTS kernel.test_rls_item;
             CREATE TABLE kernel.test_rls_item (
               id uuid PRIMARY KEY,
               tenant_id uuid NOT NULL
             );
             ALTER TABLE kernel.test_rls_item ENABLE ROW LEVEL SECURITY;
             ALTER TABLE kernel.test_rls_item FORCE ROW LEVEL SECURITY;
             CREATE POLICY tenant_isolation ON kernel.test_rls_item
               USING (tenant_id = NULLIF(current_setting('app.tenant_id', true), '')::uuid)
               WITH CHECK (tenant_id = NULLIF(current_setting('app.tenant_id', true), '')::uuid);
             GRANT SELECT, INSERT, UPDATE, DELETE ON kernel.test_rls_item TO app_kernel;",
        )
        .expect("install test-only RLS fixture table");
}
