//! Consumer: inbox, cursor, per-aggregate sequencing and DLQ (`PF-T13`, plan
//! §5.11.3; SAD v3.2 §17.4, §17.5, §12.2, §12.3; legacy K-09 oracle).
//!
//! One `poll_once` runs a single transaction on the consumer schema pool:
//! `pg_try_advisory_xact_lock(hash(sub))` (transaction lock, `D-01`), the
//! cursor, `messaging.read_subscribed`, and per event a `SAVEPOINT` holding
//! the handler effect, the inbox row and the cursor advance (`G4`/`E-07`).
//! A forward gap in `aggregate_seq` parks the event and halts that aggregate
//! only (`E-09`); a poisoned event moves to `{schema}.dead_letter` after
//! `BackoffPolicy::max_attempts` and halts that aggregate alone (`E-11`).

use std::fmt;
use std::sync::Arc;
use std::time::Duration;

use chrono::{DateTime, Utc};
use ums_db::{DbError, ModulePool, TenantTx, TxProfile};
use ums_problem::CorrelationId;
use uuid::Uuid;

use crate::backoff::BackoffPolicy;
use crate::{MsgError, SchemaName, WakeNotifier};

/// The module consumer SQL template fragment (single source shared with
/// `cargo xtask new-module`).
pub const CONSUMER_SQL_TEMPLATE: &str = include_str!("../sql/consumer.sql");

/// Render [`CONSUMER_SQL_TEMPLATE`] for a concrete schema and app role.
///
/// Both values are interpolated into SQL identifiers, so they are validated
/// before rendering: `schema` must be an approved module schema and `app_role`
/// a plain lower-case identifier (`[a-z_][a-z0-9_]*`).
///
/// # Errors
/// Returns [`MsgError::InvalidSchema`] for an unknown or unsafe schema and
/// [`MsgError::InvalidEnvelope`] for an unsafe role name.
pub fn consumer_sql(schema: &str, app_role: &str) -> Result<String, MsgError> {
    let schema = SchemaName::new(schema)?;
    let mut role_chars = app_role.chars();
    let role_ok = app_role.len() <= 63
        && role_chars
            .next()
            .is_some_and(|c| c.is_ascii_lowercase() || c == '_')
        && role_chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
    if !role_ok {
        return Err(MsgError::InvalidEnvelope(format!(
            "invalid SQL role {app_role:?}"
        )));
    }
    let schema = schema.as_str();
    let owner_role = format!("owner_{schema}");
    Ok(CONSUMER_SQL_TEMPLATE
        .replace("{schema}", schema)
        .replace("{app_role}", app_role)
        .replace("{owner_schema}", &owner_role))
}

/// Default `messaging.read_subscribed(limit)` batch size (legacy default 50).
pub const DEFAULT_CONSUMER_BATCH: usize = 50;
/// Default poll interval while healthy.
pub const DEFAULT_POLL_INTERVAL: Duration = Duration::from_millis(500);
/// Default age after which a parked aggregate is reported as stale (5 min,
/// legacy K09-T07 / `parkedAlertSeconds`).
pub const DEFAULT_PARKED_ALERT_SECONDS: i64 = 300;

/// A consumer name (unique across the cluster; inbox/offset/DLQ key).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SubscriptionId(String);

impl SubscriptionId {
    /// Validate and build a consumer name (`[a-z0-9][a-z0-9_-]{0,63}`).
    ///
    /// # Errors
    /// Returns [`MsgError::InvalidEnvelope`] when the name is empty, too long
    /// or contains characters outside the allowlist.
    pub fn new(name: &str) -> Result<Self, MsgError> {
        let mut chars = name.chars();
        let Some(first) = chars.next() else {
            return Err(MsgError::InvalidEnvelope(
                "consumer name must not be empty".to_string(),
            ));
        };
        let valid = name.len() <= 64
            && (first.is_ascii_lowercase() || first.is_ascii_digit())
            && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-');
        if !valid {
            return Err(MsgError::InvalidEnvelope(format!(
                "invalid consumer name {name:?}"
            )));
        }
        Ok(Self(name.to_string()))
    }

    /// The validated name.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for SubscriptionId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// How a handler failure is classified (legacy `FailureClass`, K09-T08b).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FailureClass {
    /// Unknown/transient failures: retried with backoff until the DLQ.
    Temporary,
    /// A contract violation (bad payload/schema): dead-lettered at once.
    Contract,
    /// Undefined object/syntax/authorization: dead-lettered at once.
    Permanent,
    /// The connection died; the event itself is not at fault.
    Connection,
}

/// A handler failure with its classification.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HandlerError {
    /// Retry with backoff until `max_attempts`, then dead-letter.
    Temporary(String),
    /// A contract violation: dead-letter on the first attempt.
    Contract(String),
    /// A non-retryable handler/database error: dead-letter on the first attempt.
    Permanent(String),
    /// Connection lost: the poll aborts without counting an attempt.
    Connection(String),
}

impl HandlerError {
    /// The failure classification.
    #[must_use]
    pub fn class(&self) -> FailureClass {
        match self {
            Self::Temporary(_) => FailureClass::Temporary,
            Self::Contract(_) => FailureClass::Contract,
            Self::Permanent(_) => FailureClass::Permanent,
            Self::Connection(_) => FailureClass::Connection,
        }
    }

    /// The error detail stored on the dead-letter row.
    #[must_use]
    pub fn message(&self) -> &str {
        match self {
            Self::Temporary(message)
            | Self::Contract(message)
            | Self::Permanent(message)
            | Self::Connection(message) => message,
        }
    }

    /// Whether the event may be retried later (`DEC-PF-04`).
    #[must_use]
    pub fn retryable(&self) -> bool {
        self.class() == FailureClass::Temporary
    }
}

impl From<DbError> for HandlerError {
    fn from(error: DbError) -> Self {
        match error {
            DbError::PoolTimeout | DbError::ConnectFailed => Self::Connection(error.to_string()),
            other => Self::Temporary(other.to_string()),
        }
    }
}

impl fmt::Display for HandlerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.message())
    }
}

impl std::error::Error for HandlerError {}

/// One event as read from `messaging.read_subscribed` (the Envelope plus the
/// log position and aggregate ordering fields).
#[derive(Debug, Clone, PartialEq)]
pub struct RawEnvelope {
    /// `messaging.event_log.log_seq` position.
    pub log_seq: i64,
    /// Event identifier (also the inbox key).
    pub event_id: Uuid,
    /// Tenant carried by the Envelope (SAD §12.3: the consumer sets the context from it).
    pub tenant_id: Uuid,
    /// Producing module schema.
    pub producer: String,
    /// Event type (`{module}.{entity}_{past_verb}`).
    pub event_type: String,
    /// Payload schema version.
    pub event_version: i32,
    /// Aggregate type (NULL for `outbox_write` rows, `D-04`).
    pub aggregate_type: Option<String>,
    /// Aggregate identifier (CF-PF-11).
    pub aggregate_id: Option<Uuid>,
    /// Per-aggregate sequence (CF-PF-11).
    pub aggregate_seq: Option<i64>,
    /// Event payload.
    pub payload: serde_json::Value,
    /// Correlation id.
    pub correlation_id: Option<String>,
    /// Causation id.
    pub causation_id: Option<Uuid>,
    /// Event occurrence time.
    pub occurred_at: DateTime<Utc>,
}

/// Outcome of one [`Consumer::poll_once`] call (legacy `BatchOutcome`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PollOutcome {
    /// No subscribed event after the cursor.
    Idle,
    /// Another instance holds the batch lock; nothing was done (`E-08`).
    LostLock,
    /// A batch was attempted; counts of the events in this cycle.
    Processed {
        /// Events handled (applied or already in the inbox).
        handled: u64,
        /// Events parked on a forward `aggregate_seq` gap (`E-09`).
        parked: u64,
        /// Events moved to `{schema}.dead_letter` (`E-11`).
        dead_lettered: u64,
        /// Events whose handler failed and that will be retried.
        retried: u64,
    },
}

/// A parked aggregate awaiting a missing sequence (legacy K09-T07).
#[derive(Debug, Clone, PartialEq)]
pub struct ParkedAggregate {
    /// Consumer name.
    pub consumer: String,
    /// Aggregate identifier.
    pub aggregate_id: Uuid,
    /// Sequence seen ahead of the expected one.
    pub aggregate_seq: i64,
    /// Next sequence the aggregate expects.
    pub expected_seq: i64,
    /// When the event was parked.
    pub parked_at: DateTime<Utc>,
    /// Age of the park in seconds.
    pub age_seconds: f64,
}

/// Event handler called inside the per-event savepoint with the tenant
/// context already set from the Envelope (SAD §12.3).
#[async_trait::async_trait]
pub trait Handler: Send + Sync {
    /// Apply the event's effect through `tx` (same transaction as the inbox
    /// row and the cursor advance).
    ///
    /// # Errors
    /// Returns [`HandlerError`] classified as temporary, contract, permanent
    /// or connection.
    async fn handle(&self, tx: &mut TenantTx, ev: &RawEnvelope) -> Result<(), HandlerError>;
}

/// Configuration of one [`Consumer`].
#[derive(Debug, Clone)]
pub struct ConsumerConfig {
    /// Consumer name (unique across the cluster).
    pub name: SubscriptionId,
    /// Module schema holding `inbox`, `consumer_offset`, `dead_letter` and
    /// `parked_event`.
    pub schema: SchemaName,
    /// Event types this consumer subscribes to (registered by [`Consumer::subscribe`]).
    pub event_types: Vec<String>,
    /// Rows fetched per poll.
    pub batch: usize,
    /// Attempts before an event is dead-lettered.
    pub max_attempts: u32,
    /// Backoff policy (`DEC-PF-04`).
    pub backoff: BackoffPolicy,
    /// Parked aggregates older than this are reported as stale.
    pub parked_alert_seconds: i64,
    /// Normal poll interval while healthy.
    pub poll_interval: Duration,
}

impl ConsumerConfig {
    /// Build a configuration with the plan defaults (`batch = 50`,
    /// `DEC-PF-04` backoff and max attempts, 300 s parked alert, 500 ms poll).
    #[must_use]
    pub fn new(name: SubscriptionId, schema: SchemaName, event_types: Vec<String>) -> Self {
        let backoff = BackoffPolicy::default();
        let max_attempts = backoff.max_attempts;
        Self {
            name,
            schema,
            event_types,
            batch: DEFAULT_CONSUMER_BATCH,
            max_attempts,
            backoff,
            parked_alert_seconds: DEFAULT_PARKED_ALERT_SECONDS,
            poll_interval: DEFAULT_POLL_INTERVAL,
        }
    }
}

/// Savepoint name used around each event (fixed internal identifier).
const EVENT_SAVEPOINT: &str = "consumer_event";

/// Per-event outcome inside `poll_once`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EventStep {
    Handled,
    Duplicate,
    Parked,
    Gap,
    Retried,
    DeadLettered,
    Skipped,
}

/// Event consumer over `messaging.event_log` (plan §5.11.3).
pub struct Consumer<H> {
    pool: ModulePool,
    config: ConsumerConfig,
    handler: H,
    wake: Option<Arc<dyn WakeNotifier>>,
    fallback_correlation: CorrelationId,
}

impl<H> fmt::Debug for Consumer<H> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Consumer")
            .field("name", &self.config.name)
            .field("schema", &self.config.schema)
            .field("batch", &self.config.batch)
            .finish_non_exhaustive()
    }
}

impl<H: Handler> Consumer<H> {
    /// Build a consumer over the consumer schema pool (`app_{schema}`).
    ///
    /// # Errors
    /// Returns [`MsgError::InvalidEnvelope`] when `batch` is zero or the
    /// consumer name is not configured.
    pub fn new(pool: ModulePool, config: ConsumerConfig, handler: H) -> Result<Self, MsgError> {
        if config.batch == 0 {
            return Err(MsgError::InvalidEnvelope(
                "consumer batch must be positive".to_string(),
            ));
        }
        if config.event_types.is_empty() {
            return Err(MsgError::InvalidEnvelope(
                "consumer must subscribe to at least one event type".to_string(),
            ));
        }
        Ok(Self {
            pool,
            config,
            handler,
            wake: None,
            fallback_correlation: CorrelationId::generate(),
        })
    }

    /// Attach a `relay:wake` notifier (optional; failures are ignored).
    #[must_use]
    pub fn with_wake(mut self, wake: Arc<dyn WakeNotifier>) -> Self {
        self.wake = Some(wake);
        self
    }

    /// The configuration.
    #[must_use]
    pub fn config(&self) -> &ConsumerConfig {
        &self.config
    }

    /// Register this consumer's subscriptions and seed the cursor at the head
    /// of the log on first use (idempotent; legacy `#registerSubscriptions`).
    ///
    /// # Errors
    /// Returns [`MsgError::Db`] when the database call fails.
    pub async fn subscribe(&self) -> Result<(), MsgError> {
        let schema = self.config.schema.as_str();
        let name = self.config.name.as_str();
        ums_db::in_tx_scope(|_scope| async {
            let mut tx = self
                .pool
                .begin(TxProfile::Background)
                .await
                .map_err(MsgError::from)?;
            let step: Result<(), MsgError> = async {
                for event_type in &self.config.event_types {
                    tx.execute_with(
                        "SELECT messaging.subscribe($1::text, $2::text)",
                        &[name, event_type.as_str()],
                    )
                    .await
                    .map_err(MsgError::from)?;
                }
                let head = tx
                    .query_scalar_i64_with("SELECT messaging.max_log_seq()::bigint", &[])
                    .await
                    .map_err(MsgError::from)?;
                let head_text = head.to_string();
                tx.execute_with(
                    &format!("SELECT {schema}.consumer_ensure($1::text, $2::text::bigint)"),
                    &[name, head_text.as_str()],
                )
                .await
                .map_err(MsgError::from)?;
                Ok(())
            }
            .await;
            match step {
                Ok(()) => {
                    tx.commit().await.map_err(MsgError::from)?;
                    Ok(())
                }
                Err(error) => {
                    let _ = tx.rollback().await;
                    Err(error)
                }
            }
        })
        .await
    }

    /// Run one batch (plan §5.11.3; legacy `pollOnce`).
    ///
    /// # Errors
    /// Returns [`MsgError::Db`] when the database call fails (including a
    /// `HandlerError::Connection` abort).
    pub async fn poll_once(&self) -> Result<PollOutcome, MsgError> {
        ums_db::in_tx_scope(|scope| async move {
            let raw = self
                .pool
                .begin(TxProfile::Background)
                .await
                .map_err(MsgError::from)?;
            let mut tx =
                TenantTx::from_tx(raw, Uuid::nil(), self.fallback_correlation.clone(), &scope);
            match self.poll_in_tx(&mut tx).await {
                Ok(outcome) => {
                    tx.into_tx().commit().await.map_err(MsgError::from)?;
                    Ok(outcome)
                }
                Err(error) => {
                    let _ = tx.into_tx().rollback().await;
                    Err(error)
                }
            }
        })
        .await
    }

    async fn poll_in_tx(&self, tx: &mut TenantTx) -> Result<PollOutcome, MsgError> {
        let name = self.config.name.to_string();
        let schema = self.config.schema.as_str().to_string();
        let lock_key = format!("{schema}.consumer.{name}");
        let locked = tx
            .query_scalar_i64_with(
                "SELECT CASE WHEN pg_try_advisory_xact_lock(hashtextextended($1::text, 0)) \
                 THEN 1 ELSE 0 END::bigint",
                &[lock_key.as_str()],
            )
            .await
            .map_err(MsgError::from)?;
        if locked != 1 {
            return Ok(PollOutcome::LostLock);
        }

        // First use seeds the cursor at the head (idempotent, legacy
        // consumer_ensure in #registerSubscriptions/#pollBatch).
        let head = tx
            .query_scalar_i64_with("SELECT messaging.max_log_seq()::bigint", &[])
            .await
            .map_err(MsgError::from)?;
        let head_text = head.to_string();
        tx.execute_with(
            &format!("SELECT {schema}.consumer_ensure($1::text, $2::text::bigint)"),
            &[name.as_str(), head_text.as_str()],
        )
        .await
        .map_err(MsgError::from)?;

        let offset = tx
            .query_scalar_i64_with(
                &format!("SELECT {schema}.consumer_cursor($1::text)::bigint"),
                &[name.as_str()],
            )
            .await
            .map_err(MsgError::from)?;
        let offset_text = offset.to_string();
        let batch_text = self.config.batch.to_string();
        let raw = tx
            .query_scalar_text_with(
                "SELECT coalesce(jsonb_agg(row_to_json(r)), '[]'::jsonb)::text \
                   FROM (SELECT * FROM messaging.read_subscribed($1::text, $2::text::bigint, $3::text::int)) r",
                &[name.as_str(), offset_text.as_str(), batch_text.as_str()],
            )
            .await
            .map_err(MsgError::from)?
            .unwrap_or_else(|| "[]".to_string());
        let events = parse_events(&raw)?;
        if events.is_empty() {
            return Ok(PollOutcome::Idle);
        }

        let mut handled = 0u64;
        let mut parked = 0u64;
        let mut dead_lettered = 0u64;
        let mut retried = 0u64;
        // Earliest log_seq that must be retried (K09-T02): later events may
        // legitimately be handled, but the cursor never moves past a failure.
        let mut blocked_at: Option<i64> = None;

        for event in events {
            tx.savepoint(EVENT_SAVEPOINT)
                .await
                .map_err(MsgError::from)?;
            match self.process_event(tx, &event, &name, &schema).await {
                Ok(EventStep::Gap) => {
                    tx.release_savepoint(EVENT_SAVEPOINT)
                        .await
                        .map_err(MsgError::from)?;
                    parked += 1;
                    // Everything after a gap of this aggregate waits; other
                    // aggregates continue on the next poll once the cursor
                    // passes the parked event.
                    break;
                }
                Ok(step) => {
                    tx.release_savepoint(EVENT_SAVEPOINT)
                        .await
                        .map_err(MsgError::from)?;
                    match step {
                        EventStep::Handled | EventStep::Duplicate => handled += 1,
                        EventStep::Parked => parked += 1,
                        EventStep::DeadLettered => dead_lettered += 1,
                        EventStep::Skipped | EventStep::Gap => {}
                        EventStep::Retried => {
                            retried += 1;
                            if blocked_at.is_none_or(|blocked| event.log_seq < blocked) {
                                blocked_at = Some(event.log_seq);
                            }
                        }
                    }
                }
                Err(error) => return Err(error),
            }
        }

        if let Some(blocked) = blocked_at {
            let rewind = (blocked - 1).to_string();
            tx.execute_with(
                &format!("SELECT {schema}.consumer_rewind($1::text, $2::text::bigint)"),
                &[name.as_str(), rewind.as_str()],
            )
            .await
            .map_err(MsgError::from)?;
        }

        Ok(PollOutcome::Processed {
            handled,
            parked,
            dead_lettered,
            retried,
        })
    }

    async fn advance(
        &self,
        tx: &mut TenantTx,
        schema: &str,
        name: &str,
        log_seq: i64,
    ) -> Result<(), MsgError> {
        let log_text = log_seq.to_string();
        tx.execute_with(
            &format!("SELECT {schema}.consumer_advance($1::text, $2::text::bigint)"),
            &[name, log_text.as_str()],
        )
        .await
        .map_err(MsgError::from)?;
        Ok(())
    }

    async fn process_event(
        &self,
        tx: &mut TenantTx,
        event: &RawEnvelope,
        name: &str,
        schema: &str,
    ) -> Result<EventStep, MsgError> {
        let event_id = event.event_id.to_string();

        let is_parked = tx
            .query_scalar_i64_with(
                &format!(
                    "SELECT CASE WHEN {schema}.consumer_is_parked($1::text, $2::text::uuid) \
                     THEN 1 ELSE 0 END::bigint"
                ),
                &[name, event_id.as_str()],
            )
            .await
            .map_err(MsgError::from)?;
        if is_parked == 1 {
            return Ok(EventStep::Parked);
        }

        let max_attempts = self.config.max_attempts.to_string();
        let is_dead = tx
            .query_scalar_i64_with(
                &format!(
                    "SELECT CASE WHEN {schema}.consumer_is_dead($1::text, $2::text::uuid, \
                     $3::text::int) THEN 1 ELSE 0 END::bigint"
                ),
                &[name, event_id.as_str(), max_attempts.as_str()],
            )
            .await
            .map_err(MsgError::from)?;
        if is_dead == 1 {
            // Finished until an operator acts (dlq_replay_aggregate/dlq_skip).
            self.advance(tx, schema, name, event.log_seq).await?;
            return Ok(EventStep::Skipped);
        }

        let seen = tx
            .query_scalar_i64_with(
                &format!(
                    "SELECT CASE WHEN {schema}.consumer_seen($1::text, $2::text::uuid) \
                     THEN 1 ELSE 0 END::bigint"
                ),
                &[name, event_id.as_str()],
            )
            .await
            .map_err(MsgError::from)?;
        if seen == 1 {
            // Idempotent replay (G2): advance the cursor, never re-run the handler.
            self.advance(tx, schema, name, event.log_seq).await?;
            return Ok(EventStep::Duplicate);
        }

        // The consumer sets the tenant context from the Envelope (SAD §12.3).
        let correlation = event
            .correlation_id
            .as_deref()
            .and_then(CorrelationId::parse)
            .unwrap_or_else(|| self.fallback_correlation.clone());
        tx.rescope(event.tenant_id, &correlation)
            .await
            .map_err(MsgError::from)?;

        if let (Some(aggregate_id), Some(aggregate_seq)) = (event.aggregate_id, event.aggregate_seq)
        {
            let aggregate_text = aggregate_id.to_string();
            let applied = tx
                .query_scalar_opt_i64_with(
                    &format!(
                        "SELECT {schema}.consumer_applied_seq($1::text, $2::text::uuid)::bigint"
                    ),
                    &[name, aggregate_text.as_str()],
                )
                .await
                .map_err(MsgError::from)?;
            let expected = applied.map_or(1, |seq| seq.saturating_add(1));
            if aggregate_seq < expected {
                // K09-T06: a repeated or older sequence is already applied.
                self.advance(tx, schema, name, event.log_seq).await?;
                return Ok(EventStep::Duplicate);
            }
            if aggregate_seq > expected {
                // E-09: forward gap, park and halt this aggregate (E-09).
                let tenant_text = event.tenant_id.to_string();
                let seq_text = aggregate_seq.to_string();
                let expected_text = expected.to_string();
                let log_text = event.log_seq.to_string();
                tx.execute_with(
                    &format!(
                        "SELECT {schema}.consumer_park($1::text, $2::text::uuid, $3::text::uuid, \
                         $4::text::uuid, $5::text::bigint, $6::text::bigint, $7::text::bigint)"
                    ),
                    &[
                        name,
                        event_id.as_str(),
                        tenant_text.as_str(),
                        aggregate_text.as_str(),
                        seq_text.as_str(),
                        expected_text.as_str(),
                        log_text.as_str(),
                    ],
                )
                .await
                .map_err(MsgError::from)?;
                return Ok(EventStep::Gap);
            }
        }

        match self.handler.handle(tx, event).await {
            Ok(()) => {
                let tenant_text = event.tenant_id.to_string();
                let aggregate_text = event
                    .aggregate_id
                    .map(|id| id.to_string())
                    .unwrap_or_default();
                let seq_text = event
                    .aggregate_seq
                    .map(|seq| seq.to_string())
                    .unwrap_or_default();
                let log_text = event.log_seq.to_string();
                tx.execute_with(
                    &format!(
                        "SELECT {schema}.consumer_record($1::text, $2::text::uuid, \
                         $3::text::uuid, NULLIF($4::text, '')::uuid, \
                         NULLIF($5::text, '')::bigint, $6::text::bigint)"
                    ),
                    &[
                        name,
                        event_id.as_str(),
                        tenant_text.as_str(),
                        aggregate_text.as_str(),
                        seq_text.as_str(),
                        log_text.as_str(),
                    ],
                )
                .await
                .map_err(MsgError::from)?;
                if let (Some(aggregate_id), Some(aggregate_seq)) =
                    (event.aggregate_id, event.aggregate_seq)
                {
                    // A gap filled by this event unblocks its followers: rewind
                    // once to the earliest released log_seq.
                    let aggregate_text = aggregate_id.to_string();
                    let seq_text = aggregate_seq.to_string();
                    let earliest = tx
                        .query_scalar_opt_i64_with(
                            &format!(
                                "SELECT {schema}.consumer_release_followers($1::text, \
                                 $2::text::uuid, $3::text::bigint)::bigint"
                            ),
                            &[name, aggregate_text.as_str(), seq_text.as_str()],
                        )
                        .await
                        .map_err(MsgError::from)?;
                    if let Some(earliest) = earliest {
                        let rewind = (earliest - 1).to_string();
                        tx.execute_with(
                            &format!("SELECT {schema}.consumer_rewind($1::text, $2::text::bigint)"),
                            &[name, rewind.as_str()],
                        )
                        .await
                        .map_err(MsgError::from)?;
                    }
                }
                #[cfg(feature = "failpoints")]
                if crate::failpoints::take(crate::failpoints::Failpoint::ConsumerAfterHandler) {
                    return Err(MsgError::Db(
                        "failpoint ConsumerAfterHandler (MSG-E07)".to_string(),
                    ));
                }
                Ok(EventStep::Handled)
            }
            Err(error) => {
                // Roll back the event's effect, inbox row and cursor advance
                // (G4/E-07); the batch transaction stays usable.
                tx.rollback_to_savepoint(EVENT_SAVEPOINT)
                    .await
                    .map_err(MsgError::from)?;
                if error.class() == FailureClass::Connection {
                    return Err(MsgError::Db(format!(
                        "consumer handler connection lost: {}",
                        error.message()
                    )));
                }
                let payload_text = event.payload.to_string();
                let tenant_text = event.tenant_id.to_string();
                let aggregate_text = event
                    .aggregate_id
                    .map(|id| id.to_string())
                    .unwrap_or_default();
                let seq_text = event
                    .aggregate_seq
                    .map(|seq| seq.to_string())
                    .unwrap_or_default();
                let log_text = event.log_seq.to_string();
                // A non-retryable (contract/permanent) failure is dead on the
                // first attempt; mark the row exhausted so a later cursor
                // rewind skips it instead of re-running the handler.
                let exhausted_flag = if error.retryable() { "false" } else { "true" };
                let attempts = tx
                    .query_scalar_i64_with(
                        &format!(
                            "SELECT {schema}.consumer_dead_letter($1::text, $2::text::uuid, \
                             $3::text::uuid, NULLIF($4::text, '')::uuid, \
                             NULLIF($5::text, '')::bigint, $6::text::jsonb, $7, \
                             $8::text::bigint, $9::text::boolean)::bigint"
                        ),
                        &[
                            name,
                            event_id.as_str(),
                            tenant_text.as_str(),
                            aggregate_text.as_str(),
                            seq_text.as_str(),
                            payload_text.as_str(),
                            error.message(),
                            log_text.as_str(),
                            exhausted_flag,
                        ],
                    )
                    .await
                    .map_err(MsgError::from)?;
                let exhausted =
                    !error.retryable() || attempts >= i64::from(self.config.max_attempts);
                if exhausted {
                    // E-11: the event moves to dead_letter and only its
                    // aggregate is held back; the rest of the log keeps flowing.
                    self.advance(tx, schema, name, event.log_seq).await?;
                    Ok(EventStep::DeadLettered)
                } else {
                    Ok(EventStep::Retried)
                }
            }
        }
    }

    /// Parked aggregates for this consumer (legacy `parkedAggregates`, K09-T07).
    ///
    /// # Errors
    /// Returns [`MsgError::Db`] when the database call fails.
    pub async fn parked_aggregates(&self) -> Result<Vec<ParkedAggregate>, MsgError> {
        let name = self.config.name.to_string();
        let schema = self.config.schema.as_str().to_string();
        ums_db::in_tx_scope(|_scope| async {
            let mut tx = self
                .pool
                .begin(TxProfile::Background)
                .await
                .map_err(MsgError::from)?;
            let raw = tx
                .query_scalar_text_with(
                    &format!(
                        "SELECT coalesce(jsonb_agg(jsonb_build_object(
                           'consumer', consumer, 'aggregate_id', aggregate_id::text,
                           'aggregate_seq', aggregate_seq, 'expected_seq', expected_seq,
                           'parked_at', parked_at, 'age_seconds', age_seconds)), '[]'::jsonb)::text
                           FROM {schema}.parked_for_consumer($1::text)"
                    ),
                    &[name.as_str()],
                )
                .await
                .map_err(MsgError::from)?
                .unwrap_or_else(|| "[]".to_string());
            tx.commit().await.map_err(MsgError::from)?;
            parse_parked(&raw)
        })
        .await
    }

    /// Parked aggregates older than `parked_alert_seconds` (legacy
    /// `staleAggregates`, K09-T07).
    ///
    /// # Errors
    /// Returns [`MsgError::Db`] when the database call fails.
    pub async fn stale_aggregates(&self) -> Result<Vec<ParkedAggregate>, MsgError> {
        let mut parked = self.parked_aggregates().await?;
        parked.retain(|p| p.age_seconds >= self.config.parked_alert_seconds as f64);
        Ok(parked)
    }
}

fn parse_events(raw: &str) -> Result<Vec<RawEnvelope>, MsgError> {
    let value: serde_json::Value = serde_json::from_str(raw)
        .map_err(|err| MsgError::Db(format!("read_subscribed json: {err}")))?;
    let rows = value.as_array().cloned().unwrap_or_default();
    let mut events = Vec::with_capacity(rows.len());
    for row in rows {
        let text = |key: &str| -> Result<String, MsgError> {
            row.get(key)
                .and_then(serde_json::Value::as_str)
                .map(str::to_string)
                .ok_or_else(|| MsgError::Db(format!("read_subscribed row missing {key}")))
        };
        let opt_text = |key: &str| -> Option<String> {
            row.get(key)
                .and_then(serde_json::Value::as_str)
                .map(str::to_string)
        };
        let uuid_of = |key: &str| -> Result<Uuid, MsgError> {
            Uuid::parse_str(&text(key)?)
                .map_err(|err| MsgError::Db(format!("read_subscribed {key}: {err}")))
        };
        let opt_uuid_of = |key: &str| -> Result<Option<Uuid>, MsgError> {
            opt_text(key)
                .map(|value| {
                    Uuid::parse_str(&value)
                        .map_err(|err| MsgError::Db(format!("read_subscribed {key}: {err}")))
                })
                .transpose()
        };
        let log_seq = row
            .get("log_seq")
            .and_then(serde_json::Value::as_i64)
            .ok_or_else(|| MsgError::Db("read_subscribed row missing log_seq".to_string()))?;
        let occurred_at_text = text("occurred_at")?;
        let occurred_at = DateTime::parse_from_rfc3339(&occurred_at_text)
            .map(|at| at.with_timezone(&Utc))
            .map_err(|err| MsgError::Db(format!("read_subscribed occurred_at: {err}")))?;
        events.push(RawEnvelope {
            log_seq,
            event_id: uuid_of("event_id")?,
            tenant_id: uuid_of("tenant_id")?,
            producer: text("producer")?,
            event_type: text("event_type")?,
            event_version: row
                .get("event_version")
                .and_then(serde_json::Value::as_i64)
                .and_then(|v| i32::try_from(v).ok())
                .unwrap_or(1),
            aggregate_type: opt_text("aggregate_type"),
            aggregate_id: opt_uuid_of("aggregate_id")?,
            aggregate_seq: row.get("aggregate_seq").and_then(serde_json::Value::as_i64),
            payload: row
                .get("payload")
                .cloned()
                .unwrap_or_else(|| serde_json::json!({})),
            correlation_id: opt_text("correlation_id"),
            causation_id: opt_uuid_of("causation_id")?,
            occurred_at,
        });
    }
    Ok(events)
}

fn parse_parked(raw: &str) -> Result<Vec<ParkedAggregate>, MsgError> {
    let value: serde_json::Value = serde_json::from_str(raw)
        .map_err(|err| MsgError::Db(format!("parked_for_consumer json: {err}")))?;
    let mut parked = Vec::new();
    for row in value.as_array().cloned().unwrap_or_default() {
        let aggregate_id = row
            .get("aggregate_id")
            .and_then(serde_json::Value::as_str)
            .and_then(|text| Uuid::parse_str(text).ok())
            .ok_or_else(|| MsgError::Db("parked row missing aggregate_id".to_string()))?;
        let parked_at = row
            .get("parked_at")
            .and_then(serde_json::Value::as_str)
            .and_then(|text| DateTime::parse_from_rfc3339(text).ok())
            .map(|at| at.with_timezone(&Utc))
            .ok_or_else(|| MsgError::Db("parked row missing parked_at".to_string()))?;
        let age_seconds = row
            .get("age_seconds")
            .and_then(|value| {
                value
                    .as_f64()
                    .or_else(|| value.as_str().and_then(|text| text.parse().ok()))
            })
            .unwrap_or(0.0);
        parked.push(ParkedAggregate {
            consumer: row
                .get("consumer")
                .and_then(serde_json::Value::as_str)
                .unwrap_or_default()
                .to_string(),
            aggregate_id,
            aggregate_seq: row
                .get("aggregate_seq")
                .and_then(serde_json::Value::as_i64)
                .unwrap_or(0),
            expected_seq: row
                .get("expected_seq")
                .and_then(serde_json::Value::as_i64)
                .unwrap_or(0),
            parked_at,
            age_seconds,
        });
    }
    Ok(parked)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used)]

    use super::{
        consumer_sql, ConsumerConfig, FailureClass, HandlerError, RawEnvelope, SubscriptionId,
        CONSUMER_SQL_TEMPLATE, DEFAULT_CONSUMER_BATCH, DEFAULT_PARKED_ALERT_SECONDS,
        DEFAULT_POLL_INTERVAL,
    };
    use crate::backoff::BackoffPolicy;
    use crate::SchemaName;
    use chrono::Utc;
    use ums_db::DbError;
    use uuid::Uuid;

    // trace: PF-T13, MSG-T04, SAD-17.3
    fn sample_event() -> RawEnvelope {
        RawEnvelope {
            log_seq: 1,
            event_id: Uuid::parse_str("0193e4f0-0000-7000-8000-000000000001").expect("event"),
            tenant_id: Uuid::parse_str("11111111-1111-4111-8111-111111111111").expect("tenant"),
            producer: "tenancy".to_string(),
            event_type: "tenancy.tenant_created".to_string(),
            event_version: 1,
            aggregate_type: None,
            aggregate_id: Some(
                Uuid::parse_str("0193e4f0-0000-7000-8000-0000000000aa").expect("agg"),
            ),
            aggregate_seq: Some(1),
            payload: serde_json::json!({}),
            correlation_id: Some("01JGZ0000000000000000000AB".to_string()),
            causation_id: None,
            occurred_at: Utc::now(),
        }
    }

    // trace: PF-T13, MSG-T04, SAD-17.3, DEC-PF-11
    #[test]
    fn envelope_view_carries_the_tenant_and_aggregate_fields() {
        let ev = sample_event();
        assert_eq!(
            ev.tenant_id.to_string(),
            "11111111-1111-4111-8111-111111111111"
        );
        assert_eq!(ev.aggregate_seq, Some(1));
        assert!(ev.aggregate_id.is_some());
        assert_eq!(ev.log_seq, 1);
    }

    // trace: PF-T13, K09-T08b, SAD-17.5
    #[test]
    fn handler_failures_are_classified_for_retry_or_dlq() {
        assert_eq!(
            HandlerError::Temporary("x".to_string()).class(),
            FailureClass::Temporary
        );
        assert_eq!(
            HandlerError::Contract("x".to_string()).class(),
            FailureClass::Contract
        );
        assert_eq!(
            HandlerError::Permanent("x".to_string()).class(),
            FailureClass::Permanent
        );
        assert_eq!(
            HandlerError::Connection("x".to_string()).class(),
            FailureClass::Connection
        );

        assert!(HandlerError::Temporary("x".to_string()).retryable());
        assert!(!HandlerError::Contract("x".to_string()).retryable());
        assert!(!HandlerError::Permanent("x".to_string()).retryable());

        // Connection failures abort the poll without counting an attempt.
        let from_db = HandlerError::from(DbError::ConnectFailed);
        assert_eq!(from_db.class(), FailureClass::Connection);
        assert_eq!(
            HandlerError::from(DbError::QueryFailed).class(),
            FailureClass::Temporary
        );
    }

    // trace: PF-T13, MSG-E08, K09-T04, SAD-17.4
    #[test]
    fn consumer_names_are_validated_and_defaults_match_the_plan() {
        let name = SubscriptionId::new("msg-e08").expect("valid name");
        assert_eq!(name.as_str(), "msg-e08");
        assert!(SubscriptionId::new("").is_err());
        assert!(SubscriptionId::new("Upper").is_err());
        assert!(SubscriptionId::new("bad name").is_err());

        let schema = SchemaName::new("tenancy").expect("schema");
        let config = ConsumerConfig::new(
            SubscriptionId::new("msg-e08").expect("name"),
            schema,
            vec!["tenancy.tenant_created".to_string()],
        );
        assert_eq!(config.batch, DEFAULT_CONSUMER_BATCH);
        assert_eq!(config.batch, 50);
        assert_eq!(config.max_attempts, 10);
        assert_eq!(config.backoff, BackoffPolicy::default());
        assert_eq!(config.parked_alert_seconds, DEFAULT_PARKED_ALERT_SECONDS);
        assert_eq!(config.parked_alert_seconds, 300);
        assert_eq!(config.poll_interval, DEFAULT_POLL_INTERVAL);
        assert_eq!(config.poll_interval.as_millis(), 500);
    }

    // trace: PF-T13, K09-T09, K09-T10, SAD-12.2, SAD-12.3
    #[test]
    fn consumer_template_renders_rls_functions_and_operator_grants() {
        let sql = consumer_sql("tenancy", "app_tenancy").expect("render consumer template");
        // Four consumer tables, all FORCE RLS with tenant + owner policies.
        for table in ["inbox", "consumer_offset", "dead_letter", "parked_event"] {
            assert!(sql.contains(&format!("CREATE TABLE tenancy.{table}")));
            assert!(sql.contains(&format!(
                "ALTER TABLE tenancy.{table} FORCE ROW LEVEL SECURITY"
            )));
            assert!(sql.contains(&format!(
                "ALTER TABLE tenancy.{table} OWNER TO owner_tenancy"
            )));
        }
        assert_eq!(
            sql.matches("CREATE POLICY owner_all ON tenancy.").count(),
            4
        );
        assert_eq!(
            sql.matches("CREATE POLICY tenant_isolation ON tenancy.")
                .count(),
            4
        );

        // Consumer path: EXECUTE to the module role, no table DML except
        // tenant-scoped SELECT on dead_letter.
        for function in [
            "tenancy.consumer_cursor(text)",
            "tenancy.consumer_record(text, uuid, uuid, uuid, bigint, bigint)",
            "tenancy.consumer_dead_letter(text, uuid, uuid, uuid, bigint, jsonb, text, bigint, boolean)",
            "tenancy.parked_for_consumer(text)",
        ] {
            assert!(sql.contains(&format!(
                "GRANT EXECUTE ON FUNCTION {function} TO app_tenancy"
            )));
        }
        assert!(sql.contains("GRANT SELECT ON tenancy.dead_letter TO app_tenancy"));
        assert!(!sql.contains("ON tenancy.inbox TO app_tenancy"));
        assert!(!sql.contains("ON tenancy.consumer_offset TO app_tenancy"));
        assert!(!sql.contains("ON tenancy.parked_event TO app_tenancy"));

        // Operator surface: ops_operator only (SAD ┬º12.2).
        for function in [
            "tenancy.dlq_list(text)",
            "tenancy.dlq_skip(uuid, text)",
            "tenancy.dlq_replay_aggregate(text, uuid)",
        ] {
            assert!(sql.contains(&format!(
                "GRANT EXECUTE ON FUNCTION {function} TO ops_operator"
            )));
        }
        // dlq_skip requires a reason and audits; replay rewinds the cursor and audits.
        assert!(sql.contains("dlq_skip requires a reason"));
        assert!(sql.contains("'MESSAGING.DLQ_SKIP'"));
        assert!(sql.contains("'MESSAGING.DLQ_REPLAY'"));
        assert!(sql.contains("consumer_offset"));
        // Operator mutations serialise on the same transaction lock as the
        // consumer batch (D-01); dlq_list is owned by the schema owner.
        assert_eq!(
            sql.matches("pg_advisory_xact_lock(hashtextextended('tenancy.consumer.' ||")
                .count(),
            2
        );
        assert!(sql.contains("ALTER FUNCTION tenancy.dlq_list(text) OWNER TO owner_tenancy"));
        // A non-retryable failure marks the row exhausted so a rewind skips it.
        assert!(sql.contains("OR exhausted"));
        assert!(sql.contains("p_exhausted     boolean DEFAULT false"));
        // Retention function for the relay role only; resolved rows only.
        assert!(sql.contains(
            "GRANT EXECUTE ON FUNCTION tenancy.purge_dead_letter(timestamptz, int) TO app_relay"
        ));
        assert!(!sql.contains(
            "GRANT EXECUTE ON FUNCTION tenancy.purge_dead_letter(timestamptz, int) TO app_tenancy"
        ));
        assert!(sql.contains("resolved_at IS NOT NULL"));

        // Single source: the raw template keeps the tokens and pins search_path.
        assert!(CONSUMER_SQL_TEMPLATE.contains("{schema}"));
        assert!(sql.contains("search_path = tenancy, public, pg_temp"));
        assert!(!sql.contains("{schema}"));
        assert!(!sql.contains("{app_role}"));
        assert!(!sql.contains("{owner_schema}"));
        assert!(sql.contains(
            "ALTER FUNCTION tenancy.purge_dead_letter(timestamptz, int) OWNER TO owner_tenancy"
        ));
    }

    // trace: PF-T13, K09-T10, K09-T08c, SAD-12.2
    #[test]
    fn consumer_sql_rejects_an_unapproved_schema_or_unsafe_role() {
        assert!(consumer_sql("tenancy; DROP TABLE x", "app_tenancy").is_err());
        assert!(consumer_sql("not_a_module", "app_tenancy").is_err());
        assert!(consumer_sql("tenancy", "app_tenancy; DROP TABLE x").is_err());
        assert!(consumer_sql("tenancy", "App_Tenancy").is_err());
        assert!(consumer_sql("tenancy", "").is_err());
        assert!(consumer_sql("tenancy", "app_tenancy").is_ok());
    }
}
