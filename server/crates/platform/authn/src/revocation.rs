//! In-memory revocation list: `identity.token_revocation` synced every 5 s
//! plus a Pub/Sub pulse (plan §5.12; SAD §15.1, §14.3; `ATH-09`, `ATH-10`).

use std::fmt;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use futures_util::StreamExt as _;
use serde_json::Value;
use tokio::task::JoinHandle;
use ums_cache::{CacheError, LocalLru, RevocationSource, DEFAULT_REVOCATION_SYNC_INTERVAL};

/// Retention of one revoked id in memory (SAD §12.5: 24 h after `revoked_at`).
pub const REVOCATION_RETENTION: Duration = Duration::from_secs(24 * 60 * 60);

/// Pub/Sub channel for revocations (`SAD §14.3`).
pub const TOKENS_REVOKED_CHANNEL: &str = "identity.tokens_revoked";

const PUBSUB_OPERATION_TIMEOUT: Duration = Duration::from_secs(5);
const PUBSUB_RECONNECT_BACKOFF: Duration = Duration::from_millis(500);
const PUBSUB_MAX_BACKOFF: Duration = Duration::from_secs(5);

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

/// Token ids carried by a `identity.tokens_revoked` pulse payload.
fn pulse_ids(payload: &str) -> Vec<String> {
    let trimmed = payload.trim();
    if trimmed.is_empty() {
        return Vec::new();
    }
    match serde_json::from_str::<Value>(trimmed) {
        Ok(Value::String(id)) => vec![id],
        Ok(Value::Array(items)) => items
            .into_iter()
            .filter_map(|item| item.as_str().map(str::to_string))
            .collect(),
        Ok(Value::Object(map)) => {
            if let Some(id) = map.get("jti").and_then(Value::as_str) {
                vec![id.to_string()]
            } else if let Some(ids) = map.get("ids").and_then(Value::as_array) {
                ids.iter()
                    .filter_map(|item| item.as_str().map(str::to_string))
                    .collect()
            } else {
                Vec::new()
            }
        }
        Ok(_) => Vec::new(),
        Err(_) => vec![trimmed.to_string()],
    }
}

/// In-memory revoked-token list backed by a `LocalLru` keyed by token id
/// (`jti`), synced from the authoritative source every 5 s and invalidated by
/// the `identity.tokens_revoked` Pub/Sub pulse.
pub struct RevocationList {
    local: Arc<LocalLru>,
    tasks: Mutex<Vec<JoinHandle<()>>>,
}

impl fmt::Debug for RevocationList {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RevocationList")
            .field("retained", &self.local.len())
            .finish_non_exhaustive()
    }
}

impl RevocationList {
    /// Build a list over the shared local LRU.
    #[must_use]
    pub fn new(local: Arc<LocalLru>) -> Self {
        Self {
            local,
            tasks: Mutex::new(Vec::new()),
        }
    }

    /// The shared local LRU of revoked ids.
    #[must_use]
    pub fn local(&self) -> &Arc<LocalLru> {
        &self.local
    }

    /// Mark `id` revoked in memory for `ttl`.
    pub fn mark_revoked(&self, id: &str, ttl: Duration) {
        if id.is_empty() {
            return;
        }
        self.local.insert(id, vec![1], ttl);
    }

    /// Whether `id` is currently in the revoked set.
    #[must_use]
    pub fn is_revoked(&self, id: &str) -> bool {
        self.local.get(id).is_some()
    }

    /// Apply one authoritative sync from `source`, returning how many ids were
    /// newly marked revoked.
    pub async fn sync_once(&self, source: &dyn RevocationSource) -> Result<usize, CacheError> {
        let ids = source.revoked_ids().await?;
        let mut newly_revoked = 0usize;
        for id in ids {
            if id.is_empty() {
                continue;
            }
            if !self.is_revoked(&id) {
                newly_revoked += 1;
            }
            self.mark_revoked(&id, REVOCATION_RETENTION);
        }
        Ok(newly_revoked)
    }

    async fn apply_pulse(&self, source: &dyn RevocationSource, payload: &str) {
        for id in pulse_ids(payload) {
            self.mark_revoked(&id, REVOCATION_RETENTION);
        }
        if let Err(error) = self.sync_once(source).await {
            tracing::warn!(%error, "revocation pulse sync failed; periodic sync will retry");
        }
    }

    /// Start the 5 s periodic authoritative sync and the Pub/Sub listener.
    pub async fn start(
        self: &Arc<Self>,
        pubsub_url: String,
        channel: String,
        source: Arc<dyn RevocationSource>,
    ) -> Result<(), CacheError> {
        // Validate the URL eagerly; a malformed URL is a configuration error.
        redis::Client::open(pubsub_url.as_str())
            .map_err(|error| CacheError::Unavailable(format!("invalid Valkey URL: {error}")))?;
        self.shutdown().await;

        let weak = Arc::downgrade(self);
        let sync_source = Arc::clone(&source);
        let sync_task = tokio::spawn(async move {
            let mut ticker = tokio::time::interval(DEFAULT_REVOCATION_SYNC_INTERVAL);
            ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
            loop {
                ticker.tick().await;
                let Some(list) = weak.upgrade() else {
                    break;
                };
                if let Err(error) = list.sync_once(sync_source.as_ref()).await {
                    tracing::warn!(
                        %error,
                        "periodic revocation sync failed; will retry on the next tick"
                    );
                }
            }
        });

        let url = pubsub_url;
        // Subscribe before `start` returns so a pulse published right after
        // `start` is not lost; when Valkey is down the periodic sync still runs
        // and the listener retries in the background (SAD §14.4).
        let initial = match subscribe(&url, &channel).await {
            Ok(pubsub) => Some(pubsub),
            Err(error) => {
                tracing::warn!(
                    %error,
                    "revocation Pub/Sub subscription failed; retrying in background"
                );
                None
            }
        };
        let weak = Arc::downgrade(self);
        let pubsub_task = tokio::spawn(async move {
            let mut backoff = PUBSUB_RECONNECT_BACKOFF;
            let mut pending = initial;
            loop {
                let mut pubsub = match pending.take() {
                    Some(pubsub) => pubsub,
                    None => match subscribe(&url, &channel).await {
                        Ok(pubsub) => pubsub,
                        Err(error) => {
                            tracing::warn!(%error, "revocation Pub/Sub subscribe failed; retrying");
                            tokio::time::sleep(backoff).await;
                            backoff = backoff.saturating_mul(2).min(PUBSUB_MAX_BACKOFF);
                            continue;
                        }
                    },
                };
                backoff = PUBSUB_RECONNECT_BACKOFF;
                let mut messages = pubsub.on_message();
                while let Some(message) = messages.next().await {
                    let Some(list) = weak.upgrade() else {
                        return;
                    };
                    match message.get_payload::<String>() {
                        Ok(payload) => list.apply_pulse(source.as_ref(), &payload).await,
                        Err(error) => {
                            tracing::warn!(%error, "revocation pulse payload was not a string");
                        }
                    }
                }
                tracing::warn!("revocation Pub/Sub stream ended; reconnecting");
                tokio::time::sleep(backoff).await;
            }
        });

        let mut tasks = self.tasks.lock().unwrap_or_else(PoisonError::into_inner);
        tasks.push(sync_task);
        tasks.push(pubsub_task);
        Ok(())
    }

    /// Stop the background tasks started by [`RevocationList::start`].
    pub async fn shutdown(&self) {
        let handles: Vec<JoinHandle<()>> = match self.tasks.lock() {
            Ok(mut tasks) => tasks.drain(..).collect(),
            Err(poisoned) => poisoned.into_inner().drain(..).collect(),
        };
        for handle in &handles {
            handle.abort();
        }
        for handle in handles {
            let _ = handle.await;
        }
    }
}
