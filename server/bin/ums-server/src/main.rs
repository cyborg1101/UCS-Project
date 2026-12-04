//! `ums-server` — the single composition root (SAD v3.2 §7, §10.2, ADR-20).
//!
//! Phase 0 scope (plan RST-04): read `UMS_ROLE`, accept exactly the six roles and
//! reject anything else with a non-zero exit code. Every accepted role reports
//! "NOT IMPLEMENTED" with a non-zero exit code: no role starts a server, opens a
//! database connection, or executes domain logic (plan NI-01, NI-05).
#![forbid(unsafe_code)]

mod compose;
mod roles;

use std::process::ExitCode;

/// The six roles of the single binary (SAD v3.2 §7 / ADR-20).
pub const ROLES: [&str; 6] = ["api", "jobs", "scheduler", "relay", "realtime", "migrate"];

/// Exit code used when a role is accepted but has no Phase 0 implementation.
const EXIT_NOT_IMPLEMENTED: u8 = 78;
/// Exit code used for an unusable invocation (unknown or missing role).
const EXIT_USAGE: u8 = 64;

fn main() -> ExitCode {
    let role = match std::env::var("UMS_ROLE") {
        Ok(value) => value,
        Err(_) => {
            eprintln!(
                "ums-server: UMS_ROLE is required. Accepted values: {}",
                ROLES.join(", ")
            );
            return ExitCode::from(EXIT_USAGE);
        }
    };

    if !ROLES.contains(&role.as_str()) {
        eprintln!(
            "ums-server: unknown UMS_ROLE '{role}'. Accepted values: {}",
            ROLES.join(", ")
        );
        return ExitCode::from(EXIT_USAGE);
    }

    // Role dispatch. Each arm returns the same "not implemented" status in Phase 0,
    // but the composition root is written per role so that Phase 1 adds behaviour
    // without changing the contract of this binary.
    let outcome = match role.as_str() {
        "api" => roles::api::run(),
        "jobs" => roles::jobs::run(),
        "scheduler" => roles::scheduler::run(),
        "relay" => roles::relay::run(),
        "realtime" => roles::realtime::run(),
        "migrate" => roles::migrate::run(),
        _ => unreachable!("role membership is validated above"),
    };

    match outcome {
        Ok(()) => ExitCode::SUCCESS,
        Err(roles::RoleError::NotImplemented(what)) => {
            eprintln!("ums-server: role '{role}' accepted, NOT IMPLEMENTED in Phase 0: {what}");
            eprintln!("{}", compose::describe_composition());
            ExitCode::from(EXIT_NOT_IMPLEMENTED)
        }
    }
}
