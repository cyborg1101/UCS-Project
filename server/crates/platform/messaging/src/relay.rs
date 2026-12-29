//! `Relay` — single-writer outbox relay (`PF-T12`, plan §5.11.2; ADR-05;
//! SAD v3.2 §17.2, §13.2; legacy K-08).
//!
//! One cycle: acquire/renew the writer lease (migrated `messaging.acquire_lease`
//! / `renew_lease` / `release_lease`), then in one transaction per schema
//! `{schema}.outbox_fetch(limit)` → `messaging.relay_batch(epoch, events)` →
//! `{schema}.outbox_ack(ids)`; commit; optionally publish `relay:wake` (a
//! Valkey failure does not affect correctness, E-10). A stale epoch is rejected
//! by `relay_batch` (E-03/E-04).

use std::fmt;
use std::sync::Arc;
use std::time::Duration;

use ums_db::lease::HolderId;
use ums_db::{ModulePool, TxProfile};

use crate::{MsgError, SchemaName, WakeNotifier};

/// Lease name used by the outbox relay in `messaging.writer_lease`.
pub const WRITER_LEASE_NAME: &str = "messaging.relay_writer";

/// Working lease TTL: longer than one poll interval so renewal can fail cleanly.
pub const DEFAULT_LEASE_TTL: Duration = Duration::from_secs(15);

/// Default `outbox_fetch(limit)` batch size.
pub const DEFAULT_RELAY_BATCH: usize = 100;

/// Configuration for one [`Relay`] instance.
#[derive(Debug, Clone)]
pub struct RelayConfig {
    /// Identity of this relay process (`messaging.acquire_lease(p_owner, ...)`).
    pub holder: HolderId,
    /// Module schemas whose outbox this relay drains.
    pub schemas: Vec<SchemaName>,
    /// Rows fetched per schema per cycle.
    pub batch: usize,
    /// Lease TTL.
    pub lease_ttl: Duration,
}

/// Outcome of one relay cycle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RelayOutcome {
    /// Another instance holds the writer lease; nothing was drained.
    NotLeader,
    /// The lease was lost before the batch committed; the batch rolled back.
    LeaseLost,
    /// The lease was held and one cycle completed.
    Drained {
        /// Fencing epoch of the held lease.
        epoch: i64,
        /// Outbox rows fetched across schemas.
        fetched: u64,
        /// New events appended to `messaging.event_log`.
        appended: u64,
        /// Outbox rows acknowledged.
        acked: u64,
    },
}

/// Epoch-fenced outbox relay.
pub struct Relay {
    pool: ModulePool,
    config: RelayConfig,
    wake: Option<Arc<dyn WakeNotifier>>,
    epoch: Option<i64>,
}

impl fmt::Debug for Relay {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Relay")
            .field("holder", &self.config.holder)
            .field("schemas", &self.config.schemas)
            .field("batch", &self.config.batch)
            .field("epoch", &self.epoch)
            .finish_non_exhaustive()
    }
}

impl Relay {
    /// Build a relay over the relay pool (`app_relay`).
    ///
    /// # Errors
    /// Returns [`MsgError::InvalidEnvelope`] when the batch is zero.
    pub fn new(pool: ModulePool, config: RelayConfig) -> Result<Self, MsgError> {
        if config.batch == 0 {
            return Err(MsgError::InvalidEnvelope(
                "relay batch must be positive".to_string(),
            ));
        }
        Ok(Self {
            pool,
            config,
            wake: None,
            epoch: None,
        })
    }

    /// Attach a `relay:wake` notifier (optional; failures are ignored).
    #[must_use]
    pub fn with_wake(mut self, wake: Arc<dyn WakeNotifier>) -> Self {
        self.wake = Some(wake);
        self
    }

    /// Current fencing epoch while the lease is held.
    #[must_use]
    pub fn epoch(&self) -> Option<i64> {
        self.epoch
    }

    /// Module schemas this relay drains.
    #[must_use]
    pub fn schemas(&self) -> &[SchemaName] {
        &self.config.schemas
    }

    /// Lease name this relay competes for.
    #[must_use]
    pub fn lease_name(&self) -> &str {
        WRITER_LEASE_NAME
    }

    async fn renew(&mut self) -> Result<bool, MsgError> {
        let Some(epoch) = self.epoch else {
            return Ok(false);
        };
        let epoch_text = epoch.to_string();
        let ttl = self.config.lease_ttl.as_secs().to_string();
        let mut tx = self
            .pool
            .begin(TxProfile::Background)
            .await
            .map_err(MsgError::from)?;
        let renewed = tx
            .query_scalar_i64_with(
                "SELECT CASE WHEN messaging.renew_lease($1::text::bigint, $2::text::int) \
                 THEN 1 ELSE 0 END::bigint",
                &[epoch_text.as_str(), ttl.as_str()],
            )
            .await
            .map_err(MsgError::from)?;
        tx.commit().await.map_err(MsgError::from)?;
        Ok(renewed == 1)
    }

    async fn acquire(&mut self) -> Result<Option<i64>, MsgError> {
        let holder = self.config.holder.as_str();
        let ttl = self.config.lease_ttl.as_secs().to_string();
        let mut tx = self
            .pool
            .begin(TxProfile::Background)
            .await
            .map_err(MsgError::from)?;
        let epoch = tx
            .query_scalar_i64_with(
                "SELECT coalesce(messaging.acquire_lease($1::text, $2::text::int), 0)::bigint",
                &[holder, ttl.as_str()],
            )
            .await
            .map_err(MsgError::from)?;
        tx.commit().await.map_err(MsgError::from)?;
        Ok((epoch > 0).then_some(epoch))
    }

    async fn ensure_lease(&mut self) -> Result<Option<i64>, MsgError> {
        if self.epoch.is_some() {
            if self.renew().await? {
                return Ok(self.epoch);
            }
            // Lost the lease: try to acquire again (bumps the epoch, fencing
            // out any stale in-flight write from the previous holder).
            self.epoch = None;
        }
        match self.acquire().await? {
            Some(epoch) => {
                self.epoch = Some(epoch);
                Ok(Some(epoch))
            }
            None => Ok(None),
        }
    }

    /// Run one relay cycle (§5.11.2).
    ///
    /// # Errors
    /// Returns [`MsgError::NotLeader`] / [`MsgError::LeaseLost`] for lease
    /// outcomes and [`MsgError::Db`] for storage failures.
    pub async fn run_once(&mut self) -> Result<RelayOutcome, MsgError> {
        let Some(epoch) = self.ensure_lease().await? else {
            return Ok(RelayOutcome::NotLeader);
        };
        let epoch_text = epoch.to_string();
        let mut fetched = 0u64;
        let mut appended = 0u64;
        let mut acked = 0u64;

        for schema in &self.config.schemas {
            let schema_str = schema.as_str();
            let batch = self.config.batch.to_string();
            let mut tx = self
                .pool
                .begin(TxProfile::Background)
                .await
                .map_err(MsgError::from)?;
            let step: Result<(u64, u64, u64), MsgError> = async {
                // Fetch + build the relay_batch event list in one statement so
                // the FOR UPDATE SKIP LOCKED locks belong to this transaction.
                let fetch_sql = format!(
                    "SELECT jsonb_build_object(
                       'ids', coalesce(jsonb_agg(r.id::text), '[]'::jsonb),
                       'events', coalesce(jsonb_agg(jsonb_build_object(
                         'event_id', r.id, 'tenant_id', r.tenant_id, 'producer', $2::text,
                         'event_type', r.event_type, 'event_version', r.event_version,
                         'aggregate_type', r.aggregate_type, 'aggregate_id', r.aggregate_id,
                         'aggregate_seq', r.aggregate_seq, 'payload', r.payload,
                         'metadata', r.metadata, 'correlation_id', r.correlation_id,
                         'causation_id', r.causation_id, 'occurred_at', r.occurred_at
                       )), '[]'::jsonb)
                     )::text
                     FROM {schema_str}.outbox_fetch($1::text::int) r"
                );
                let raw = tx
                    .query_scalar_text_with(&fetch_sql, &[batch.as_str(), schema_str])
                    .await
                    .map_err(MsgError::from)?
                    .unwrap_or_else(|| "{\"ids\":[],\"events\":[]}".to_string());
                let value: serde_json::Value = serde_json::from_str(&raw)
                    .map_err(|err| MsgError::Db(format!("outbox_fetch json: {err}")))?;
                let ids: Vec<String> = value
                    .get("ids")
                    .and_then(serde_json::Value::as_array)
                    .map(|rows| {
                        rows.iter()
                            .filter_map(serde_json::Value::as_str)
                            .map(str::to_string)
                            .collect()
                    })
                    .unwrap_or_default();
                let events = value
                    .get("events")
                    .cloned()
                    .unwrap_or_else(|| serde_json::json!([]));
                let count = ids.len() as u64;
                if count == 0 {
                    return Ok((0, 0, 0));
                }

                #[cfg(feature = "failpoints")]
                if crate::failpoints::take(crate::failpoints::Failpoint::AfterOutboxFetch) {
                    return Err(MsgError::Db(
                        "failpoint AfterOutboxFetch (MSG-E01)".to_string(),
                    ));
                }

                let events_text = events.to_string();
                let appended = tx
                    .query_scalar_i64_with(
                        "SELECT messaging.relay_batch($1::text::bigint, $2::text::jsonb)::bigint",
                        &[epoch_text.as_str(), events_text.as_str()],
                    )
                    .await
                    .map_err(MsgError::from)?;

                #[cfg(feature = "failpoints")]
                if crate::failpoints::take(crate::failpoints::Failpoint::BeforeCommit) {
                    return Err(MsgError::Db("failpoint BeforeCommit (MSG-E02)".to_string()));
                }

                let ids_literal = format!("{{{}}}", ids.join(","));
                let ack_sql = format!("SELECT {schema_str}.outbox_ack($1::text::uuid[])::bigint");
                let acked = tx
                    .query_scalar_i64_with(&ack_sql, &[ids_literal.as_str()])
                    .await
                    .map_err(MsgError::from)?;
                Ok((
                    count,
                    u64::try_from(appended).unwrap_or(0),
                    u64::try_from(acked).unwrap_or(0),
                ))
            }
            .await;
            match step {
                Ok((f, a, k)) => {
                    tx.commit().await.map_err(MsgError::from)?;
                    fetched += f;
                    appended += a;
                    acked += k;
                }
                Err(err) => {
                    let _ = tx.rollback().await;
                    // A stale epoch or expired lease makes `relay_batch` fail
                    // with a serialization error. Probe the lease so the caller
                    // gets `LeaseLost` (409) and this relay stops trusting its
                    // epoch instead of retrying with a stale fence.
                    if let Ok(false) = self.renew().await {
                        self.epoch = None;
                        return Err(MsgError::LeaseLost);
                    }
                    return Err(err);
                }
            }
        }

        // relay:wake is best effort; a Valkey failure never affects correctness (E-10).
        if let Some(wake) = &self.wake {
            let _ = wake.notify();
        }
        Ok(RelayOutcome::Drained {
            epoch,
            fetched,
            appended,
            acked,
        })
    }

    /// Release the held lease (best effort).
    ///
    /// # Errors
    /// Returns [`MsgError::Db`] when the release call fails.
    pub async fn release(&mut self) -> Result<(), MsgError> {
        let Some(epoch) = self.epoch else {
            return Ok(());
        };
        let epoch_text = epoch.to_string();
        let mut tx = self
            .pool
            .begin(TxProfile::Background)
            .await
            .map_err(MsgError::from)?;
        tx.execute_with(
            "SELECT messaging.release_lease($1::text::bigint)",
            &[epoch_text.as_str()],
        )
        .await
        .map_err(MsgError::from)?;
        tx.commit().await.map_err(MsgError::from)?;
        self.epoch = None;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used)]

    use ums_db::lease::HolderId;

    use super::{RelayConfig, DEFAULT_LEASE_TTL, DEFAULT_RELAY_BATCH, WRITER_LEASE_NAME};

    // trace: PF-T12, MSG-E03, SAD-17.4
    #[test]
    fn relay_defaults_and_lease_name_are_fixed() {
        assert_eq!(WRITER_LEASE_NAME, "messaging.relay_writer");
        assert_eq!(DEFAULT_RELAY_BATCH, 100);
        assert_eq!(DEFAULT_LEASE_TTL.as_secs(), 15);
        let holder = HolderId::new("relay-1").expect("holder");
        let config = RelayConfig {
            holder,
            schemas: Vec::new(),
            batch: DEFAULT_RELAY_BATCH,
            lease_ttl: DEFAULT_LEASE_TTL,
        };
        assert_eq!(config.batch, 100);
    }
}
