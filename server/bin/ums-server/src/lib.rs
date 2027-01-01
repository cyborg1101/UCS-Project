//! `ums-server` — the single composition root (SAD v3.2 §7, §10.2, ADR-20).
//!
//! The library target exists so the §5.14 middleware stack (`PF-T17`) is reachable
//! from the acceptance tests in `tests/`. The binary keeps the Phase 0 role
//! contract unchanged: an unknown or missing `UMS_ROLE` exits `64`, an accepted
//! role that is not implemented yet exits `78` (`RST-04`).
//!
//! trace: PF-T17, PF-T19, RST-04, SAD-7, SAD-10.2, ADR-20
#![forbid(unsafe_code)]

pub mod compose;
pub mod middleware;
pub mod roles;

/// The six roles of the single binary (SAD v3.2 §7 / ADR-20).
pub const ROLES: [&str; 6] = ["api", "jobs", "scheduler", "relay", "realtime", "migrate"];

/// Exit code used when a role is accepted but has no implementation yet.
pub const EXIT_NOT_IMPLEMENTED: u8 = 78;
/// Exit code used for an unusable invocation (unknown or missing role).
pub const EXIT_USAGE: u8 = 64;
