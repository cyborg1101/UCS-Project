//! `ums-messaging` — Outbox, Envelope, Relay, and retention (part A).
//!
//! PF-T12 scope (plan §5.11; SAD v3.2 §17, §11.6, §12.2, §12.5, §13.2;
//! legacy K-08): Envelope types generated from `contracts/events/envelope.schema.json`
//! (`CON-04`, including the CF-PF-11 nullable `aggregate_id`/`aggregate_seq`),
//! `outbox_write` inside the producing module's `tenant_tx`, the outbox SQL
//! template fragment for module schemas, the `Relay` with a single writer and an
//! epoch-fenced lease (ADR-05), `purge_retention`, and event-log partition
//! pre-creation. Consumers and DLQ are `PF-T13`.
//!
//! The log, lease functions and per-schema outbox functions are already migrated
//! (`db/migrations/_platform/V202612061030`, `V202612061040`). This crate adds
//! the Rust library and the retention SQL migration.
//!
//! RED phase: public contracts and compiling stubs only; green implements the
//! behaviour against the migrated SQL.
#![forbid(unsafe_code)]
// Phase 0 crates encode SAD §10.3/§10.5 dependency edges; declared-but-unused
// dependencies remain intentional for the platform edges.
#![allow(unused_crate_dependencies)]

pub mod envelope;
mod error;
mod outbox;
mod purge;
mod relay;
mod schema;
mod wake;

#[cfg(feature = "failpoints")]
pub mod failpoints;

pub use envelope::{Envelope, Producer, ENVELOPE_FIELDS, ENVELOPE_OPTIONAL_FIELDS};
pub use error::{MsgError, RETRY_AFTER_SECONDS};
pub use outbox::{
    outbox_lag, outbox_sql, outbox_write, OUTBOX_RETENTION_DAYS, OUTBOX_SQL_TEMPLATE,
};
pub use purge::{
    ensure_event_log_partitions, partition_failure_metrics, purge_retention, PartitionReport,
    PurgeReport, EVENT_DEDUP_RETENTION_DAYS, EVENT_LOG_RETENTION_DAYS, PARTITION_FAILURES_METRIC,
};
pub use relay::{
    Relay, RelayConfig, RelayOutcome, DEFAULT_LEASE_TTL, DEFAULT_RELAY_BATCH, WRITER_LEASE_NAME,
};
pub use schema::{SchemaName, APPROVED_SCHEMAS};
pub use wake::{NoopWake, WakeNotifier, RELAY_WAKE_CHANNEL};

/// Structural marker for a capability owned by `ums-messaging`.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub struct MessagingCapability;

/// Capability marker used by `xtask check-arch` to prove the crate is a real unit.
pub const CAPABILITY: &str = "messaging";
