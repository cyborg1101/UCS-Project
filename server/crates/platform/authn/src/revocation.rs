//! In-memory revocation list: `identity.token_revocation` synced every 5 s
//! plus a Pub/Sub pulse (plan §5.12; SAD §15.1, §14.3; `ATH-09`, `ATH-10`).
//!
//! RED phase: public contracts and compiling stubs only
//! (`// TODO(PF-T14 green)`).

use std::fmt;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::task::JoinHandle;
use ums_cache::{CacheError, LocalLru, RevocationSource, DEFAULT_REVOCATION_SYNC_INTERVAL};

/// Retention of one revoked id in memory (SAD §12.5: 24 h after `revoked_at`).
pub const REVOCATION_RETENTION: Duration = Duration::from_secs(24 * 60 * 60);

/// Pub/Sub channel for revocations (`SAD §14.3`).
pub const TOKENS_REVOKED_CHANNEL: &str = "identity.tokens_revoked";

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
        let _ = (self.local.get(id), id, ttl);
    }

    /// Whether `id` is currently in the revoked set.
    #[must_use]
    pub fn is_revoked(&self, id: &str) -> bool {
        let _ = id;
        self.local.get(id).is_some()
    }

    /// Apply one authoritative sync from `source`, returning how many ids were
    /// newly marked revoked.
    pub async fn sync_once(&self, source: &dyn RevocationSource) -> Result<usize, CacheError> {
        let _ = source;
        Err(CacheError::Unavailable(
            "RevocationList::sync_once is not implemented yet".to_string(),
        ))
    }

    /// Start the 5 s periodic authoritative sync and the Pub/Sub listener.
    pub async fn start(
        self: &Arc<Self>,
        pubsub_url: String,
        channel: String,
        source: Arc<dyn RevocationSource>,
    ) -> Result<(), CacheError> {
        let _ = (
            pubsub_url,
            channel,
            source,
            DEFAULT_REVOCATION_SYNC_INTERVAL,
        );
        Err(CacheError::Unavailable(
            "RevocationList::start is not implemented yet".to_string(),
        ))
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
