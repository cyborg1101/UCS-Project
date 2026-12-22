//! `TestDb` — a fresh database per test with roles and the chain applied
//! (PF-T02, `TK-01`).
//!
//! RED STUB: the container-backed implementation lands in the green commit.

use std::path::Path;

use crate::TestKitResult;

/// A fresh test database with roles bootstrapped and the migration chain applied.
#[derive(Debug)]
pub struct TestDb;

impl TestDb {
    /// Start PostgreSQL 17 in a container, bootstrap roles and apply the chain.
    pub fn fresh() -> TestKitResult<Self> {
        Err("TestDb::fresh is not implemented yet".into())
    }

    /// `fresh()` plus a PgBouncer container configured per SP-01.
    pub fn fresh_with_pgbouncer() -> TestKitResult<Self> {
        Err("TestDb::fresh_with_pgbouncer is not implemented yet".into())
    }

    /// The host port of the PostgreSQL container.
    #[must_use]
    pub fn host_port(&self) -> u16 {
        0
    }

    /// The unique database name created for this test.
    #[must_use]
    pub fn database(&self) -> &str {
        ""
    }

    /// A connection URL for `role` on the test database.
    #[must_use]
    pub fn url_for(&self, _role: &str) -> String {
        String::new()
    }

    /// The host port of the PgBouncer container, when present.
    #[must_use]
    pub fn pgbouncer_port(&self) -> Option<u16> {
        None
    }

    /// A connection URL for `role` through PgBouncer, when present.
    #[must_use]
    pub fn pgbouncer_url(&self, _role: &str) -> Option<String> {
        None
    }

    /// Connect to the test database as `role`.
    pub fn client_as(&self, _role: &str) -> TestKitResult<postgres::Client> {
        Err("TestDb::client_as is not implemented yet".into())
    }

    /// Apply `db/seeds/dev` to the test database (as superuser).
    pub fn seed_dev(&self) -> TestKitResult<()> {
        Err("TestDb::seed_dev is not implemented yet".into())
    }

    /// The repository root the test database was built from.
    #[must_use]
    pub fn root(&self) -> &Path {
        Path::new("")
    }
}
