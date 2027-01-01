//! WS gateway on axum (plan §5.13; SAD v3.2 §15.3, ADR-33).
//!
//! Red-phase stubs: the route exists and answers `501`; the real handler,
//! close codes, ping and revocation listener arrive in the green phase.

use std::fmt;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::routing::get;
use axum::Router;
use chrono::{DateTime, Utc};
use tokio::task::JoinHandle;
use ums_cache::LocalLru;
use uuid::Uuid;

use crate::error::RealtimeError;
use crate::ticket::{TicketUseStore, TicketVerifier, MAX_CONNECTION_SECS, PING_INTERVAL_SECS};

/// Clock port so lifetime and ticket expiry tests never sleep (`RT-04`).
pub trait RealtimeClock: Send + Sync + fmt::Debug {
    /// The current instant as seen by the gateway.
    fn now(&self) -> DateTime<Utc>;
}

/// Wall-clock implementation of [`RealtimeClock`].
#[derive(Debug, Default, Clone, Copy)]
pub struct SystemClock;

impl RealtimeClock for SystemClock {
    fn now(&self) -> DateTime<Utc> {
        Utc::now()
    }
}

/// In-memory session revocations fed by the `identity.tokens_revoked` Pub/Sub
/// channel (`RT-05`, SAD §14.3).
pub struct SessionRevocations {
    local: Arc<LocalLru>,
    tasks: Mutex<Vec<JoinHandle<()>>>,
}

impl fmt::Debug for SessionRevocations {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SessionRevocations")
            .field("retained", &self.local.len())
            .finish_non_exhaustive()
    }
}

impl Default for SessionRevocations {
    fn default() -> Self {
        Self::new()
    }
}

impl SessionRevocations {
    /// Build an empty revocation set.
    #[must_use]
    pub fn new() -> Self {
        Self {
            local: Arc::new(LocalLru::new(
                Duration::from_secs(24 * 60 * 60),
                4096,
                Arc::new(ums_cache::SystemClock),
            )),
            tasks: Mutex::new(Vec::new()),
        }
    }

    /// Mark session id `id` revoked.
    pub fn mark_revoked(&self, id: &str) {
        let _ = id;
    }

    /// Whether session id `id` is revoked.
    #[must_use]
    pub fn is_revoked(&self, id: &str) -> bool {
        let _ = id;
        false
    }

    /// Subscribe to `identity.tokens_revoked` on `pubsub_url`.
    pub async fn start(self: &Arc<Self>, pubsub_url: String) -> Result<(), RealtimeError> {
        let _ = pubsub_url;
        Err(RealtimeError::NotImplemented("SessionRevocations::start"))
    }

    /// Stop the background subscription.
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

/// Gateway configuration (wired by the composition root in `PF-T19`).
pub struct GatewayConfig {
    /// Ticket verifier with the key loaded at startup.
    pub verifier: TicketVerifier,
    /// Single-use ticket store.
    pub store: Arc<dyn TicketUseStore>,
    /// Session revocations.
    pub revocations: Arc<SessionRevocations>,
    /// Injected clock.
    pub clock: Arc<dyn RealtimeClock>,
    /// Optional tenant binding for the deployment/connection scope.
    pub tenant: Option<Uuid>,
    /// Optional exam binding for the deployment/connection scope.
    pub exam: Option<Uuid>,
    /// Ping interval (default 25 s).
    pub ping_interval: Duration,
    /// Maximum connection lifetime (default 15 min).
    pub max_connection: Duration,
    /// Poll interval for lifetime and revocation checks.
    pub poll_interval: Duration,
}

impl fmt::Debug for GatewayConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("GatewayConfig")
            .field("tenant", &self.tenant)
            .field("exam", &self.exam)
            .field("ping_interval", &self.ping_interval)
            .field("max_connection", &self.max_connection)
            .field("poll_interval", &self.poll_interval)
            .finish_non_exhaustive()
    }
}

impl GatewayConfig {
    /// Build a configuration with the SAD §15.3 defaults (25 s ping, 15 min
    /// connection, 100 ms poll) and no tenant/exam binding.
    #[must_use]
    pub fn new(
        verifier: TicketVerifier,
        store: Arc<dyn TicketUseStore>,
        revocations: Arc<SessionRevocations>,
        clock: Arc<dyn RealtimeClock>,
    ) -> Self {
        Self {
            verifier,
            store,
            revocations,
            clock,
            tenant: None,
            exam: None,
            ping_interval: Duration::from_secs(PING_INTERVAL_SECS),
            max_connection: Duration::from_secs(MAX_CONNECTION_SECS),
            poll_interval: Duration::from_millis(100),
        }
    }
}

/// The WS gateway (`/ws?ticket=...`).
pub struct Gateway {
    config: Arc<GatewayConfig>,
}

impl fmt::Debug for Gateway {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Gateway")
            .field("config", &self.config)
            .finish_non_exhaustive()
    }
}

impl Gateway {
    /// Build a gateway from `config`.
    #[must_use]
    pub fn new(config: GatewayConfig) -> Self {
        Self {
            config: Arc::new(config),
        }
    }

    /// The axum router exposing `GET /ws`.
    pub fn router(&self) -> Router {
        let _ = Arc::clone(&self.config);
        Router::new().route("/ws", get(stub_ws))
    }
}

async fn stub_ws() -> http::StatusCode {
    http::StatusCode::NOT_IMPLEMENTED
}
