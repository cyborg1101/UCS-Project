//! Role modules for `ums-server` (SAD v3.2 §7 / ADR-20).
//!
//! One file per role. Each returns `Err(RoleError::NotImplemented(..))` in Phase 0
//! so that no role can be mistaken for a working server.

/// The single error type of a role invocation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoleError {
    /// The role exists and is wired, but has no implementation in Phase 0.
    NotImplemented(&'static str),
}

pub mod api {
    use super::RoleError;

    /// HTTP API role (`/api/v1`, `/bff/v1`). Requires the api Pool file.
    pub fn run() -> Result<(), RoleError> {
        Err(RoleError::NotImplemented(
            "HTTP API composition (SAD §7) is Phase 1; no endpoint exists in Phase 0 (NI-02)",
        ))
    }
}

pub mod jobs {
    use super::RoleError;

    /// Background jobs role, driven by `kernel.job_due` per tenant.
    pub fn run() -> Result<(), RoleError> {
        Err(RoleError::NotImplemented(
            "background jobs (SAD §10.9) are Phase 1; Phase 0 ships no job runner (NI-05)",
        ))
    }
}

pub mod scheduler {
    use super::RoleError;

    /// Timer/scheduler role that publishes due jobs.
    pub fn run() -> Result<(), RoleError> {
        Err(RoleError::NotImplemented(
            "the scheduler timer loop (SAD §10.9) is Phase 1; Phase 0 ships no timers (NI-05)",
        ))
    }
}

pub mod relay {
    use super::RoleError;

    /// Outbox relay leader (single writer with a fenced lease).
    pub fn run() -> Result<(), RoleError> {
        Err(RoleError::NotImplemented(
            "the outbox relay leader (SAD §17.2) is Phase 1; Phase 0 ships no relay (NI-05)",
        ))
    }
}

pub mod realtime {
    use super::RoleError;

    /// Realtime WS gateway role. Opens no database connection (SAD §13.4).
    pub fn run() -> Result<(), RoleError> {
        Err(RoleError::NotImplemented(
            "the realtime gateway (SAD §6.2) is Phase 1; Phase 0 opens no WS server",
        ))
    }
}

pub mod migrate {
    use super::RoleError;

    /// Migration role. In Phase 0 migrations run through `cargo xtask migrate` (RST-08),
    /// not through this role, so the role refuses rather than pretending to migrate.
    pub fn run() -> Result<(), RoleError> {
        Err(RoleError::NotImplemented(
            "the migrate role (SAD §12.9) is driven by `cargo xtask migrate` in Phase 0 (RST-08)",
        ))
    }
}
