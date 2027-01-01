//! WS gateway on axum (plan §5.13; SAD v3.2 §15.3, ADR-33).
//!
//! `GET /ws?ticket=...` verifies the ES256 ticket with the key loaded at
//! startup, consumes `jti` with `SET NX` (`RT-02`, `RT-07`), subscribes to
//! authorized channels (`RT-01`, `RT-03`), pings every 25 s, closes with `4001`
//! after 15 min on the injected clock (`RT-04`) and closes when the session is
//! revoked through `identity.tokens_revoked` within 5 s (`RT-05`).

use std::fmt;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use axum::body::Bytes;
use axum::extract::ws::{CloseFrame, Message, WebSocket, WebSocketUpgrade};
use axum::extract::{Query, State};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::Router;
use chrono::{DateTime, Utc};
use futures_util::{SinkExt, StreamExt};
use serde::Deserialize;
use tokio::task::JoinHandle;
use ums_authn::TOKENS_REVOKED_CHANNEL;
use ums_cache::LocalLru;
use ums_problem::CorrelationId;
use uuid::Uuid;

use crate::error::RealtimeError;
use crate::ticket::{
    authorize_channels, remaining_ticket_ttl, TicketClaims, TicketUseStore, TicketVerifier,
    CLOSE_CODE_LIFETIME, CLOSE_CODE_UNAUTHORIZED, MAX_CONNECTION_SECS, PING_INTERVAL_SECS,
};

/// Retention of one revoked session id in memory (24 h; SAD §12.5).
const REVOCATION_RETENTION: Duration = Duration::from_secs(24 * 60 * 60);
const PUBSUB_OPERATION_TIMEOUT: Duration = Duration::from_secs(5);
const PUBSUB_RECONNECT_BACKOFF: Duration = Duration::from_millis(500);
const PUBSUB_MAX_BACKOFF: Duration = Duration::from_secs(5);
const CLOSE_CODE_PROTOCOL_ERROR: u16 = 1002;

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

/// Token ids carried by an `identity.tokens_revoked` pulse payload.
fn pulse_ids(payload: &str) -> Vec<String> {
    let trimmed = payload.trim();
    if trimmed.is_empty() {
        return Vec::new();
    }
    match serde_json::from_str::<serde_json::Value>(trimmed) {
        Ok(serde_json::Value::String(id)) => vec![id],
        Ok(serde_json::Value::Array(items)) => items
            .into_iter()
            .filter_map(|item| item.as_str().map(str::to_string))
            .collect(),
        Ok(serde_json::Value::Object(map)) => {
            if let Some(id) = map.get("jti").and_then(serde_json::Value::as_str) {
                vec![id.to_string()]
            } else if let Some(ids) = map.get("ids").and_then(serde_json::Value::as_array) {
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

async fn subscribe_channel(pubsub_url: &str) -> Result<redis::aio::PubSub, RealtimeError> {
    let client = redis::Client::open(pubsub_url)
        .map_err(|error| RealtimeError::StoreUnavailable(format!("invalid Valkey URL: {error}")))?;
    let mut pubsub = tokio::time::timeout(PUBSUB_OPERATION_TIMEOUT, client.get_async_pubsub())
        .await
        .map_err(|_| {
            RealtimeError::StoreUnavailable("Valkey Pub/Sub connect timed out".to_string())
        })?
        .map_err(|error| RealtimeError::StoreUnavailable(error.to_string()))?;
    tokio::time::timeout(
        PUBSUB_OPERATION_TIMEOUT,
        pubsub.subscribe(TOKENS_REVOKED_CHANNEL),
    )
    .await
    .map_err(|_| RealtimeError::StoreUnavailable("Valkey Pub/Sub subscribe timed out".to_string()))?
    .map_err(|error| RealtimeError::StoreUnavailable(error.to_string()))?;
    Ok(pubsub)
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
                REVOCATION_RETENTION,
                4096,
                Arc::new(ums_cache::SystemClock),
            )),
            tasks: Mutex::new(Vec::new()),
        }
    }

    /// Mark session id `id` revoked.
    pub fn mark_revoked(&self, id: &str) {
        if id.is_empty() {
            return;
        }
        self.local.insert(id, vec![1], REVOCATION_RETENTION);
    }

    /// Whether session id `id` is revoked.
    #[must_use]
    pub fn is_revoked(&self, id: &str) -> bool {
        !id.is_empty() && self.local.get(id).is_some()
    }

    /// Subscribe to `identity.tokens_revoked` on `pubsub_url`.
    ///
    /// The subscription is established before `start` returns when Valkey is
    /// reachable; when Valkey is down the listener retries in the background
    /// and a failed subscription never panics.
    pub async fn start(self: &Arc<Self>, pubsub_url: String) -> Result<(), RealtimeError> {
        redis::Client::open(pubsub_url.as_str()).map_err(|error| {
            RealtimeError::StoreUnavailable(format!("invalid Valkey URL: {error}"))
        })?;
        self.shutdown().await;

        let initial = match subscribe_channel(&pubsub_url).await {
            Ok(pubsub) => Some(pubsub),
            Err(error) => {
                tracing::warn!(
                    %error,
                    "realtime revocation subscription failed; retrying in background"
                );
                None
            }
        };
        let weak = Arc::downgrade(self);
        let url = pubsub_url;
        let task = tokio::spawn(async move {
            let mut backoff = PUBSUB_RECONNECT_BACKOFF;
            let mut pending = initial;
            loop {
                let mut pubsub = match pending.take() {
                    Some(pubsub) => pubsub,
                    None => match subscribe_channel(&url).await {
                        Ok(pubsub) => pubsub,
                        Err(error) => {
                            tracing::warn!(%error, "realtime revocation subscribe failed; retrying");
                            tokio::time::sleep(backoff).await;
                            backoff = backoff.saturating_mul(2).min(PUBSUB_MAX_BACKOFF);
                            continue;
                        }
                    },
                };
                backoff = PUBSUB_RECONNECT_BACKOFF;
                let mut messages = pubsub.on_message();
                while let Some(message) = messages.next().await {
                    let Some(revocations) = weak.upgrade() else {
                        return;
                    };
                    match message.get_payload::<String>() {
                        Ok(payload) => {
                            for id in pulse_ids(&payload) {
                                revocations.mark_revoked(&id);
                            }
                        }
                        Err(error) => {
                            tracing::warn!(
                                %error,
                                "realtime revocation payload was not a string"
                            );
                        }
                    }
                }
                tracing::warn!("realtime revocation stream ended; reconnecting");
                tokio::time::sleep(backoff).await;
            }
        });

        let mut tasks = self.tasks.lock().unwrap_or_else(PoisonError::into_inner);
        tasks.push(task);
        Ok(())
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
        Router::new()
            .route("/ws", get(ws_handler))
            .with_state(Arc::clone(&self.config))
    }
}

#[derive(Deserialize)]
struct WsQuery {
    ticket: String,
}

#[derive(Deserialize)]
struct ClientFrame {
    #[serde(rename = "type")]
    kind: String,
    #[serde(default)]
    correlation_id: Option<String>,
    #[serde(default)]
    channels: Option<Vec<String>>,
}

enum FrameOutcome {
    Ack(String),
    Pong(String),
    Unauthorized,
    Malformed,
}

fn correlation_of(frame: &ClientFrame) -> String {
    frame
        .correlation_id
        .as_deref()
        .and_then(CorrelationId::parse)
        .map(|id| id.as_str().to_string())
        .unwrap_or_else(|| CorrelationId::generate().as_str().to_string())
}

fn handle_client_frame(
    text: &str,
    claims: &TicketClaims,
    subscribed: &mut Vec<String>,
) -> FrameOutcome {
    let Ok(frame) = serde_json::from_str::<ClientFrame>(text) else {
        return FrameOutcome::Malformed;
    };
    let correlation = correlation_of(&frame);
    match frame.kind.as_str() {
        "subscribe" => {
            let Some(channels) = frame.channels else {
                return FrameOutcome::Malformed;
            };
            if authorize_channels(claims, &channels).is_err() {
                return FrameOutcome::Unauthorized;
            }
            for channel in channels {
                if !subscribed.contains(&channel) {
                    subscribed.push(channel);
                }
            }
            FrameOutcome::Ack(correlation)
        }
        "unsubscribe" => {
            let Some(channels) = frame.channels else {
                return FrameOutcome::Malformed;
            };
            subscribed.retain(|channel| !channels.contains(channel));
            FrameOutcome::Ack(correlation)
        }
        "ping" => FrameOutcome::Pong(correlation),
        _ => FrameOutcome::Malformed,
    }
}

fn close_message(code: u16, reason: &'static str) -> Message {
    Message::Close(Some(CloseFrame {
        code,
        reason: reason.into(),
    }))
}

fn reject(error: &RealtimeError) -> Response {
    tracing::warn!(code = error.code(), %error, "realtime connection rejected");
    (error.status(), error.code()).into_response()
}

async fn ws_handler(
    State(config): State<Arc<GatewayConfig>>,
    Query(query): Query<WsQuery>,
    ws: WebSocketUpgrade,
) -> Response {
    let now = config.clock.now();
    let claims = match config.verifier.verify(&query.ticket, now) {
        Ok(claims) => claims,
        Err(error) => return reject(&error),
    };
    if let Some(tenant) = config.tenant {
        if claims.tid != tenant {
            return reject(&RealtimeError::WrongScope("tenant"));
        }
    }
    if let Some(exam) = config.exam {
        if claims.exam != Some(exam) {
            return reject(&RealtimeError::WrongScope("exam"));
        }
    }
    let ttl = remaining_ticket_ttl(&claims, now);
    match config.store.consume(&claims.tid, &claims.jti, ttl).await {
        Ok(true) => {}
        Ok(false) => return reject(&RealtimeError::DuplicateTicket),
        Err(error) => return reject(&error),
    }
    let started_at = config.clock.now();
    ws.on_upgrade(move |socket| handle_socket(socket, config, claims, started_at))
}

async fn handle_socket(
    socket: WebSocket,
    config: Arc<GatewayConfig>,
    claims: TicketClaims,
    started_at: DateTime<Utc>,
) {
    let (mut sender, mut receiver) = socket.split();
    let mut ping = tokio::time::interval(config.ping_interval);
    ping.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    ping.tick().await;
    let mut poll = tokio::time::interval(config.poll_interval);
    poll.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    poll.tick().await;
    let max_ms = i64::try_from(config.max_connection.as_millis()).unwrap_or(i64::MAX);
    let mut subscribed: Vec<String> = Vec::new();

    loop {
        tokio::select! {
            _ = ping.tick() => {
                if sender.send(Message::Ping(Bytes::new())).await.is_err() {
                    break;
                }
            }
            _ = poll.tick() => {
                if config.revocations.is_revoked(&claims.session) {
                    let _ = sender
                        .send(close_message(CLOSE_CODE_LIFETIME, "session revoked; reconnect with a new ticket"))
                        .await;
                    break;
                }
                let elapsed_ms = config
                    .clock
                    .now()
                    .signed_duration_since(started_at)
                    .num_milliseconds();
                if elapsed_ms >= max_ms {
                    let _ = sender
                        .send(close_message(CLOSE_CODE_LIFETIME, "connection lifetime ended; reconnect with a new ticket"))
                        .await;
                    break;
                }
            }
            incoming = receiver.next() => {
                let Some(Ok(message)) = incoming else {
                    break;
                };
                match message {
                    Message::Text(text) => {
                        match handle_client_frame(&text, &claims, &mut subscribed) {
                            FrameOutcome::Ack(correlation) => {
                                let frame = serde_json::json!({
                                    "type": "ack",
                                    "correlation_id": correlation,
                                });
                                if sender.send(Message::Text(frame.to_string().into())).await.is_err() {
                                    break;
                                }
                            }
                            FrameOutcome::Pong(correlation) => {
                                let frame = serde_json::json!({
                                    "type": "pong",
                                    "correlation_id": correlation,
                                });
                                if sender.send(Message::Text(frame.to_string().into())).await.is_err() {
                                    break;
                                }
                            }
                            FrameOutcome::Unauthorized => {
                                let _ = sender
                                    .send(close_message(CLOSE_CODE_UNAUTHORIZED, "unauthorized channel requested"))
                                    .await;
                                break;
                            }
                            FrameOutcome::Malformed => {
                                let _ = sender
                                    .send(close_message(CLOSE_CODE_PROTOCOL_ERROR, "invalid client frame"))
                                    .await;
                                break;
                            }
                        }
                    }
                    Message::Close(_) => break,
                    _ => {}
                }
            }
        }
    }
}
