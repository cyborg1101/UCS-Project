//! The full test environment: all six pinned containers started together so the
//! boot time can be recorded as a reference (plan §7.2).
//!
//! RED STUB: the container wiring lands in the green commit.

use crate::TestKitResult;

/// PostgreSQL, PgBouncer, Valkey, OpenBao, SeaweedFS and the OTLP collector.
#[derive(Debug)]
pub struct TestEnvironment;

impl TestEnvironment {
    /// Start every container and wait until each dependency answers.
    pub fn start() -> TestKitResult<Self> {
        Err("TestEnvironment::start is not implemented yet".into())
    }
}
