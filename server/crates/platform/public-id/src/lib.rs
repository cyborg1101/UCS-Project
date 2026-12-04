//! `ums-public-id` — the public identifier {tenantCode}{base32(UUIDv7)}{hmac8}.
//!
//! Phase 0 scope (SAD v3.2 §10.3, plan NI-05): types, traits, and dependency
//! edges only. No behaviour, no I/O, no domain rules.
#![forbid(unsafe_code)]
// Phase 0 crates encode SAD §10.3/§10.5 dependency edges with no logic (plan
// RST-02/RST-03, NI-05); the edges are real and are enforced by `xtask
// check-arch`, so declared-but-unreferenced dependencies are intentional.
#![allow(unused_crate_dependencies)]

/// Structural marker for a capability owned by `ums-public-id` (no logic in Phase 0).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PublicIdCapability;

/// Capability marker used by `xtask check-arch` to prove the crate is a real unit.
pub const CAPABILITY: &str = "public-id";
