//! Shared helpers for the `ums-db` acceptance tests.
#![allow(dead_code)]
#![allow(clippy::expect_used, clippy::unwrap_used)]

use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, PoisonError};

use ums_config::{DbSettings, Secret};
use ums_test_kit::db::TestDb;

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
