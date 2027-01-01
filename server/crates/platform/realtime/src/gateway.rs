//! WS gateway on axum (plan §5.13; SAD v3.2 §15.3, ADR-33).
//!
//! `GET /ws?ticket=...` verifies the ES256 ticket with the key loaded at
//! startup, consumes `jti` with `SET NX` (`RT-02`, `RT-07`), subscribes to
//! authorized channels (`RT-01`, `RT-03`), pings every 25 s, closes with `4001`
//! after 15 min on the injected clock (`RT-04`) and closes when the session is
//! revoked through `identity.tokens_revoked` within 5 s (`RT-05`).
//!
//! The gateway has no database, so revocation is delivered by the Valkey
//! Pub/Sub pulse from `ums-authn`. To keep the 5 s bound when the pulse feed is
//! lost, the gateway **fails closed**: while the revocation subscription is
//! unhealthy, new connections are rejected (503) and existing connections are
//! closed (`4001`). `contracts/realtime/ws-messages.schema.json` names only
//! `4001` and `4003`, so revocation uses `4001` (no other application code is
//! invented, CON-03) with a "session revoked" reason; the client's next ticket
//! request fails because the session is revoked.

use std::fmt;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use axum::body::Bytes;
use axum::extract::ws::{CloseFrame, Message, WebSocket, WebSocketUpgrade};
use axum::extract::{Query, State};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::Router;
use chrono::{DateTime, Utc};
use futures_util::stream::SplitSink;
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
    CLOSE_CODE_LIFETIME, CLOSE_CODE_UNAUTHORIZED, MAX_CHANNELS, MAX_CONNECTION_SECS,
    PING_INTERVAL_SECS,
};

/// Retention of one revoked session id in memory (24 h; SAD §12.5).
const REVOCATION_RETENTION: Duration = Duration::from_secs(24 * 60 * 60);
const PUBSUB_OPERATION_TIMEOUT: Duration = Duration::from_secs(2);
const PUBSUB_RECONNECT_BACKOFF: Duration = Duration::from_millis(500);
const PUBSUB_MAX_BACKOFF: Duration = Duration::from_secs(2);
const CLOSE_CODE_PROTOCOL_ERROR: u16 = 1002;
/// Upper bound on one WS send; a stalled client cannot park the connection
/// loop past its lifetime/revocation deadline.
const SEND_TIMEOUT: Duration = Duration::from_secs(5);
/// Client frame limits (well above the schema's 32 channels of <= 256 bytes).
const MAX_MESSAGE_SIZE: usize = 64 * 1024;
const MAX_FRAME_SIZE: usize = 16 * 1024;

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

/// Session revocation port (`RT-05`).
pub trait RevocationWatch: Send + Sync {
    /// Whether session id `session` is revoked.
    fn is_revoked(&self, session: &str) -> bool;
    /// Whether the revocation feed is healthy; when false the gateway fails
    /// closed (rejects new connections and closes existing ones).
    fn is_healthy(&self) -> bool;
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
    // Do not echo the URL in errors: it may carry credentials.
    let client = redis::Client::open(pubsub_url)
        .map_err(|_| RealtimeError::StoreUnavailable("invalid Valkey URL".to_string()))?;
    let mut pubsub = tokio::time::timeout(PUBSUB_OPERATION_TIMEOUT, client.get_async_pubsub())
        .await
        .map_err(|_| {
            RealtimeError::StoreUnavailable("Valkey Pub/Sub connect timed out".to_string())
        })?
        .map_err(|_| {
            RealtimeError::StoreUnavailable("Valkey Pub/Sub connect failed".to_string())
        })?;
    tokio::time::timeout(
        PUBSUB_OPERATION_TIMEOUT,
        pubsub.subscribe(TOKENS_REVOKED_CHANNEL),
    )
    .await
    .map_err(|_| RealtimeError::StoreUnavailable("Valkey Pub/Sub subscribe timed out".to_string()))?
    .map_err(|_| RealtimeError::StoreUnavailable("Valkey Pub/Sub subscribe failed".to_string()))?;
    Ok(pubsub)
}

/// In-memory session revocations fed by the `identity.tokens_revoked` Pub/Sub
/// channel (`RT-05`, SAD §14.3). Unhealthy until subscribed, and unhealthy
/// again whenever the feed drops; the gateway fails closed while unhealthy.
pub struct SessionRevocations {
    local: Arc<LocalLru>,
    healthy: AtomicBool,
    tasks: Mutex<Vec<JoinHandle<()>>>,
}

impl fmt::Debug for SessionRevocations {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SessionRevocations")
            .field("retained", &self.local.len())
            .field("healthy", &self.healthy.load(Ordering::SeqCst))
            .finish_non_exhaustive()
    }
}

impl Default for SessionRevocations {
    fn default() -> Self {
        Self::new()
    }
}

impl SessionRevocations {
    /// Build an empty, not-yet-subscribed revocation set.
    #[must_use]
    pub fn new() -> Self {
        Self {
            local: Arc::new(LocalLru::new(
                REVOCATION_RETENTION,
                4096,
                Arc::new(ums_cache::SystemClock),
            )),
            healthy: AtomicBool::new(false),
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

    /// Subscribe to `identity.tokens_revoked` on `pubsub_url`.
    ///
    /// The subscription is established before `start` returns when Valkey is
    /// reachable; when Valkey is down the listener retries in the background
    /// (capped backoff) and the feed stays unhealthy, so the gateway fails
    /// closed. A failed subscription never panics.
    pub async fn start(self: &Arc<Self>, pubsub_url: String) -> Result<(), RealtimeError> {
        redis::Client::open(pubsub_url.as_str())
            .map_err(|_| RealtimeError::StoreUnavailable("invalid Valkey URL".to_string()))?;
        self.shutdown().await;

        let initial = match subscribe_channel(&pubsub_url).await {
            Ok(pubsub) => {
                self.healthy.store(true, Ordering::SeqCst);
                Some(pubsub)
            }
            Err(error) => {
                self.healthy.store(false, Ordering::SeqCst);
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
                            if let Some(revocations) = weak.upgrade() {
                                revocations.healthy.store(false, Ordering::SeqCst);
                            }
                            tokio::time::sleep(backoff).await;
                            backoff = backoff.saturating_mul(2).min(PUBSUB_MAX_BACKOFF);
                            continue;
                        }
                    },
                };
                if let Some(revocations) = weak.upgrade() {
                    revocations.healthy.store(true, Ordering::SeqCst);
                }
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
                if let Some(revocations) = weak.upgrade() {
                    revocations.healthy.store(false, Ordering::SeqCst);
                }
                tracing::warn!("realtime revocation stream ended; reconnecting");
                tokio::time::sleep(backoff).await;
            }
        });

        let mut tasks = self.tasks.lock().unwrap_or_else(PoisonError::into_inner);
        tasks.push(task);
        Ok(())
    }

    /// Stop the background subscription; the feed becomes unhealthy.
    pub async fn shutdown(&self) {
        self.healthy.store(false, Ordering::SeqCst);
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

impl RevocationWatch for SessionRevocations {
    fn is_revoked(&self, session: &str) -> bool {
        !session.is_empty() && self.local.get(session).is_some()
    }

    fn is_healthy(&self) -> bool {
        self.healthy.load(Ordering::SeqCst)
    }
}

/// Gateway configuration (wired by the composition root in `PF-T19`).
pub struct GatewayConfig {
    /// Ticket verifier with the key loaded at startup.
    pub verifier: TicketVerifier,
    /// Single-use ticket store.
    pub store: Arc<dyn TicketUseStore>,
    /// Session revocations and their feed health.
    pub revocations: Arc<dyn RevocationWatch>,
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
        revocations: Arc<dyn RevocationWatch>,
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
#[serde(deny_unknown_fields)]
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
            if channels.is_empty() || channels.len() > MAX_CHANNELS {
                return FrameOutcome::Malformed;
            }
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
            if channels.is_empty() || channels.len() > MAX_CHANNELS {
                return FrameOutcome::Malformed;
            }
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

async fn send_with_timeout(sender: &mut SplitSink<WebSocket, Message>, message: Message) -> bool {
    matches!(
        tokio::time::timeout(SEND_TIMEOUT, sender.send(message)).await,
        Ok(Ok(()))
    )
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
    if !config.revocations.is_healthy() {
        return reject(&RealtimeError::RevocationUnavailable);
    }
    if config.revocations.is_revoked(&claims.session) {
        return reject(&RealtimeError::Revoked);
    }
    let ttl = remaining_ticket_ttl(&claims, now);
    match config.store.consume(&claims.tid, &claims.jti, ttl).await {
        Ok(true) => {}
        Ok(false) => return reject(&RealtimeError::DuplicateTicket),
        Err(error) => return reject(&error),
    }
    let started_at = config.clock.now();
    ws.max_message_size(MAX_MESSAGE_SIZE)
        .max_frame_size(MAX_FRAME_SIZE)
        .on_upgrade(move |socket| handle_socket(socket, config, claims, started_at))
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
                if !send_with_timeout(&mut sender, Message::Ping(Bytes::new())).await {
                    break;
                }
            }
            _ = poll.tick() => {
                if !config.revocations.is_healthy() {
                    let _ = send_with_timeout(
                        &mut sender,
                        close_message(CLOSE_CODE_LIFETIME, "revocation feed unavailable; connection closed"),
                    )
                    .await;
                    break;
                }
                if config.revocations.is_revoked(&claims.session) {
                    let _ = send_with_timeout(
                        &mut sender,
                        close_message(CLOSE_CODE_LIFETIME, "session revoked"),
                    )
                    .await;
                    break;
                }
                let elapsed_ms = config
                    .clock
                    .now()
                    .signed_duration_since(started_at)
                    .num_milliseconds();
                if elapsed_ms >= max_ms {
                    let _ = send_with_timeout(
                        &mut sender,
                        close_message(CLOSE_CODE_LIFETIME, "connection lifetime ended; reconnect with a new ticket"),
                    )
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
                                if !send_with_timeout(
                                    &mut sender,
                                    Message::Text(frame.to_string().into()),
                                )
                                .await
                                {
                                    break;
                                }
                            }
                            FrameOutcome::Pong(correlation) => {
                                let frame = serde_json::json!({
                                    "type": "pong",
                                    "correlation_id": correlation,
                                });
                                if !send_with_timeout(
                                    &mut sender,
                                    Message::Text(frame.to_string().into()),
                                )
                                .await
                                {
                                    break;
                                }
                            }
                            FrameOutcome::Unauthorized => {
                                let _ = send_with_timeout(
                                    &mut sender,
                                    close_message(CLOSE_CODE_UNAUTHORIZED, "unauthorized channel requested"),
                                )
                                .await;
                                break;
                            }
                            FrameOutcome::Malformed => {
                                let _ = send_with_timeout(
                                    &mut sender,
                                    close_message(CLOSE_CODE_PROTOCOL_ERROR, "invalid client frame"),
                                )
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
