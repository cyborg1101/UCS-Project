//! `ums-audit` — audit append, hash chainer, verification and WORM anchor
//! (PF-T11, plan §5.10; SAD v3.2 §15.5, §12.2, §12.5, §13.2; legacy K-07).
//!
//! The table, functions and guards are already migrated
//! (`db/migrations/_platform/V202612061020`, `V202612061050`,
//! `V202612061100`; `db/hardening/0001`, `0002`). This crate adds only the
//! Rust library, the chainer and the anchorer.
//!
//! RED phase: public contracts and compiling stubs only; green implements the
//! behaviour against the migrated SQL.
#![forbid(unsafe_code)]
// Phase 0 crates encode SAD §10.3/§10.5 dependency edges; declared-but-unused
// dependencies remain intentional for the platform edges.
#![allow(unused_crate_dependencies)]

pub mod anchor;
pub mod chainer;
pub mod entry;
pub mod error;
pub mod partition;
pub mod verify;

pub use anchor::{
    AnchorPayload, AnchorReport, Anchorer, ANCHOR_INTERVAL, ANCHOR_SCHEMA, DEFAULT_ANCHOR_BUCKET,
};
pub use chainer::{
    chain_pending, Chainer, ChainerOutcome, CHAIN_INTERVAL, DEFAULT_CHAIN_BATCH,
    DEFAULT_CHAIN_LEASE, DEFAULT_LEASE_TTL,
};
pub use entry::{append, AuditEntry, AUDIT_ENTRY_FIELDS, FORBIDDEN_CONTENT_FIELDS};
pub use error::{AuditError, RETRY_AFTER_SECONDS};
pub use partition::{
    ensure_partition, partition_failure_metrics, PartitionReport, PARTITION_FAILURES_METRIC,
};
pub use verify::{verify_chain, ChainReport, ChainStatus};

/// Structural marker for a capability owned by `ums-audit`.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AuditCapability;

/// Capability marker used by `xtask check-arch` to prove the crate is a real unit.
pub const CAPABILITY: &str = "audit";
