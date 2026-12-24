//! The revocation pulse: Pub/Sub invalidation plus a periodic authoritative
//! sync every 5 seconds (SAD 14.3, 15.1; `CCH-07`).

use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;

use crate::{CacheError, LocalLru};

/// Periodic authoritative revocation sync interval (SAD 14.3: every 5 s).
pub const DEFAULT_REVOCATION_SYNC_INTERVAL: Duration = Duration::from_secs(5);

/// The authoritative revocation list source (`identity.token_revocation` in
/// green; SAD 14.1, X-08).
#[async_trait]
pub trait RevocationSource: Send + Sync {
    /// The currently revoked ids from the source of truth.
    async fn revoked_ids(&self) -> Result<Vec<String>, CacheError>;
}

/// Pub/Sub pulse plus periodic sync for the local revocation (first `jti`)
/// layer (SAD 14.3).
#[derive(Debug)]
pub struct RevocationPulse {
    _pubsub_url: String,
    _channel: String,
    _local: Arc<LocalLru>,
    _sync_interval: Duration,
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
            _pubsub_url: pubsub_url,
            _channel: channel,
            _local: local,
            _sync_interval: sync_interval,
        }
    }

    /// Subscribe to Pub/Sub and start the background invalidation and periodic
    /// sync tasks (`CCH-07`).
    pub async fn start(
        self: &Arc<Self>,
        _source: Arc<dyn RevocationSource>,
    ) -> Result<(), CacheError> {
        // TODO(PF-T09 green): subscribe with an explicit reconnect loop and
        // spawn the Pub/Sub and periodic-sync tasks.
        Err(CacheError::Unavailable("not implemented".to_string()))
    }

    /// Run one authoritative sync against `source`, returning how many ids
    /// were reconciled in the local LRU.
    pub async fn sync_once(&self, _source: &dyn RevocationSource) -> Result<usize, CacheError> {
        // TODO(PF-T09 green): reconcile the local LRU with the source ids.
        Err(CacheError::Unavailable("not implemented".to_string()))
    }

    /// The shared local revocation LRU.
    #[must_use]
    pub fn local(&self) -> &Arc<LocalLru> {
        &self._local
    }

    /// Stop the background tasks started by `start`.
    pub async fn shutdown(&self) {
        // TODO(PF-T09 green): cancel and join the Pub/Sub and sync tasks.
    }
}
