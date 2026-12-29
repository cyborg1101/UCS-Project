//! `ums-messaging` — Outbox, Envelope, Relay, Consumers and DLQ (parts A and B).
//!
//! PF-T12 scope (plan §5.11; SAD v3.2 §17, §11.6, §12.2, §12.5, §13.2;
//! legacy K-08): Envelope types generated from `contracts/events/envelope.schema.json`
//! (`CON-04`, including the CF-PF-11 nullable `aggregate_id`/`aggregate_seq`),
//! `outbox_write` inside the producing module's `tenant_tx`, the outbox SQL
//! template fragment for module schemas, the `Relay` with a single writer and an
//! epoch-fenced lease (ADR-05), `purge_retention`, and event-log partition
//! pre-creation.
//!
//! PF-T13 scope (plan §5.11.3; SAD §17.4/§17.5; legacy K-09): the `Consumer`
//! (advisory transaction lock, inbox, cursor, per-aggregate sequencing gaps,
//! dead-letter after `DEC-PF-04` backoff), the consumer SQL template fragment
//! (inbox, `consumer_offset`, `dead_letter`, `parked_event`, `dlq_*()`), the
//! consumer runner library and the DLQ retention window.
//!
//! The log, lease functions and per-schema outbox functions are already migrated
//! (`db/migrations/_platform/V202612061030`, `V202612061040`). This crate adds
//! the Rust library and the retention/consumer SQL migrations.
#![forbid(unsafe_code)]
// Phase 0 crates encode SAD §10.3/§10.5 dependency edges; declared-but-unused
// dependencies remain intentional for the platform edges.
#![allow(unused_crate_dependencies)]

pub mod backoff;
pub mod consumer;
pub mod envelope;
mod error;
mod outbox;
mod purge;
mod relay;
mod runner;
mod schema;
mod wake;

#[cfg(feature = "failpoints")]
pub mod failpoints;

pub use backoff::{BackoffPolicy, BASE_DELAY, JITTER_PERCENT, MAX_ATTEMPTS, MAX_DELAY};
pub use consumer::{
    consumer_sql, Consumer, ConsumerConfig, FailureClass, Handler, HandlerError, ParkedAggregate,
    PollOutcome, RawEnvelope, SubscriptionId, CONSUMER_SQL_TEMPLATE, DEFAULT_CONSUMER_BATCH,
    DEFAULT_PARKED_ALERT_SECONDS, DEFAULT_POLL_INTERVAL,
};
pub use envelope::{Envelope, Producer, ENVELOPE_FIELDS, ENVELOPE_OPTIONAL_FIELDS};
pub use error::{MsgError, RETRY_AFTER_SECONDS};
pub use outbox::{
    outbox_lag, outbox_sql, outbox_write, OUTBOX_RETENTION_DAYS, OUTBOX_SQL_TEMPLATE,
};
pub use purge::{
    ensure_event_log_partitions, partition_failure_metrics, purge_retention, PartitionReport,
    PurgeReport, DEAD_LETTER_RETENTION_DAYS, EVENT_DEDUP_RETENTION_DAYS, EVENT_LOG_RETENTION_DAYS,
    PARTITION_FAILURES_METRIC,
};
pub use relay::{
    Relay, RelayConfig, RelayOutcome, DEFAULT_LEASE_TTL, DEFAULT_RELAY_BATCH, WRITER_LEASE_NAME,
};
pub use runner::{Runner, StopFlag};
pub use schema::{SchemaName, APPROVED_SCHEMAS};
pub use wake::{NoopWake, WakeNotifier, RELAY_WAKE_CHANNEL};

/// Structural marker for a capability owned by `ums-messaging`.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub struct MessagingCapability;

/// Capability marker used by `xtask check-arch` to prove the crate is a real unit.
pub const CAPABILITY: &str = "messaging";
