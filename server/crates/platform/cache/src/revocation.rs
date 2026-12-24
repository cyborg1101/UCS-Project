//! The revocation pulse: Pub/Sub invalidation plus a periodic authoritative
//! sync every 5 seconds (SAD 14.3, 15.1; `CCH-07`).

use std::fmt;
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use futures_util::StreamExt;
use tokio::task::JoinHandle;

use crate::{CacheError, LocalLru};

/// Periodic authoritative revocation sync interval (SAD 14.3: every 5 s).
pub const DEFAULT_REVOCATION_SYNC_INTERVAL: Duration = Duration::from_secs(5);
/// Upper bound on one Pub/Sub connect or subscribe attempt.
const PUBSUB_OPERATION_TIMEOUT: Duration = Duration::from_secs(5);
/// First wait before reconnecting the Pub/Sub stream after a failure.
const PUBSUB_RECONNECT_BACKOFF: Duration = Duration::from_millis(500);
/// Largest wait between Pub/Sub reconnect attempts (capped backoff).
const PUBSUB_MAX_BACKOFF: Duration = Duration::from_secs(5);

/// The authoritative revocation list source (`identity.token_revocation` in
/// green; SAD 14.1, X-08).
#[async_trait]
pub trait RevocationSource: Send + Sync {
    /// The currently revoked ids from the source of truth.
    async fn revoked_ids(&self) -> Result<Vec<String>, CacheError>;
}

async fn subscribe(pubsub_url: &str, channel: &str) -> Result<redis::aio::PubSub, CacheError> {
    let client = redis::Client::open(pubsub_url)
        .map_err(|error| CacheError::Unavailable(format!("invalid Valkey URL: {error}")))?;
    let mut pubsub = tokio::time::timeout(PUBSUB_OPERATION_TIMEOUT, client.get_async_pubsub())
        .await
        .map_err(|_| CacheError::Unavailable("Valkey Pub/Sub connect timed out".to_string()))?
        .map_err(|error| CacheError::Unavailable(error.to_string()))?;
    tokio::time::timeout(PUBSUB_OPERATION_TIMEOUT, pubsub.subscribe(channel))
        .await
        .map_err(|_| CacheError::Unavailable("Valkey Pub/Sub subscribe timed out".to_string()))?
        .map_err(|error| CacheError::Unavailable(error.to_string()))?;
    Ok(pubsub)
}

/// Pub/Sub pulse plus periodic sync for the local revocation (first `jti`)
/// layer (SAD 14.3).
pub struct RevocationPulse {
    pubsub_url: String,
    channel: String,
    local: Arc<LocalLru>,
    sync_interval: Duration,
    tasks: std::sync::Mutex<Vec<JoinHandle<()>>>,
}

impl fmt::Debug for RevocationPulse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RevocationPulse")
            .field("channel", &self.channel)
            .field("sync_interval", &self.sync_interval)
            .finish_non_exhaustive()
    }
}

impl RevocationPulse {
    /// Build a pulse with the Pub/Sub URL, channel, shared local LRU, and
    /// periodic sync interval.
    #[must_use]
    pub fn new(
        pubsub_url: String,
        channel: String,
        local: Arc<LocalLru>,
        sync_interval: Duration,
    ) -> Self {
        Self {
            pubsub_url,
            channel,
            local,
            sync_interval,
            tasks: std::sync::Mutex::new(Vec::new()),
        }
    }

    /// Start the periodic authoritative sync and the Pub/Sub invalidation
    /// listener. The two paths are independent: if Valkey is unavailable at
    /// startup the periodic PostgreSQL sync still runs and the listener
    /// reconnects with capped backoff (SAD 14.4, ADR-40; `CCH-07`).
    pub async fn start(
        self: &Arc<Self>,
        source: Arc<dyn RevocationSource>,
    ) -> Result<(), CacheError> {
        // Validate the URL eagerly; a malformed URL is a configuration error.
        redis::Client::open(self.pubsub_url.as_str())
            .map_err(|error| CacheError::Unavailable(format!("invalid Valkey URL: {error}")))?;

        // Replace any tasks from an earlier `start` call.
        self.shutdown().await;

        let weak = Arc::downgrade(self);
        let sync_source = source;
        let sync_interval = self.sync_interval;
        let sync_task = tokio::spawn(async move {
            let mut ticker = tokio::time::interval(sync_interval);
            ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
            loop {
                ticker.tick().await;
                let Some(pulse) = weak.upgrade() else {
                    break;
                };
                if let Err(error) = pulse.sync_once(sync_source.as_ref()).await {
                    tracing::warn!(
                        %error,
                        "periodic revocation sync failed; will retry on the next tick"
                    );
                }
            }
        });

        let url = self.pubsub_url.clone();
        let channel = self.channel.clone();
        // Establish the subscription before `start` returns when Valkey is
        // reachable, so a message published right after `start` is not lost
        // (CCH-07). When Valkey is down, the periodic sync task above already
        // runs and the listener retries the subscription in the background.
        let initial = match subscribe(&url, &channel).await {
            Ok(pubsub) => Some(pubsub),
            Err(error) => {
                tracing::warn!(
                    %error,
                    "revocation pulse initial Pub/Sub subscription failed; retrying in background"
                );
                None
            }
        };
        let local = Arc::clone(&self.local);
        let pubsub_task = tokio::spawn(async move {
            let mut backoff = PUBSUB_RECONNECT_BACKOFF;
            let mut pending = initial;
            loop {
                let mut pubsub = match pending.take() {
                    Some(pubsub) => pubsub,
                    None => match subscribe(&url, &channel).await {
                        Ok(pubsub) => pubsub,
                        Err(error) => {
                            tracing::warn!(
                                %error,
                                "revocation pulse Pub/Sub subscribe failed; retrying"
                            );
                            tokio::time::sleep(backoff).await;
                            backoff = backoff.saturating_mul(2).min(PUBSUB_MAX_BACKOFF);
                            continue;
                        }
                    },
                };
                backoff = PUBSUB_RECONNECT_BACKOFF;
                let mut messages = pubsub.on_message();
                while let Some(message) = messages.next().await {
                    match message.get_payload::<String>() {
                        Ok(id) => {
                            local.remove(&id);
                        }
                        Err(error) => {
                            tracing::warn!(
                                %error,
                                "revocation pulse message was not a string id"
                            );
                        }
                    }
                }
                tracing::warn!("revocation pulse Pub/Sub stream ended; reconnecting");
                tokio::time::sleep(backoff).await;
            }
        });

        let mut tasks = self
            .tasks
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        tasks.push(sync_task);
        tasks.push(pubsub_task);
        Ok(())
    }

    /// Run one authoritative sync against `source`, returning how many ids
    /// were reconciled in the local LRU.
    pub async fn sync_once(&self, source: &dyn RevocationSource) -> Result<usize, CacheError> {
        let ids = source.revoked_ids().await?;
        let mut removed = 0usize;
        for id in ids {
            if self.local.remove(&id) {
                removed += 1;
            }
        }
        Ok(removed)
    }

    /// The shared local revocation LRU.
    #[must_use]
    pub fn local(&self) -> &Arc<LocalLru> {
        &self.local
    }

    /// Stop the background tasks started by `start`.
    pub async fn shutdown(&self) {
        let handles: Vec<JoinHandle<()>> = {
            let mut tasks = self
                .tasks
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            tasks.drain(..).collect()
        };
        for handle in &handles {
            handle.abort();
        }
        for handle in handles {
            let _ = handle.await;
        }
    }
}
