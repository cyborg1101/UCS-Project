//! `PF-T18` acceptance tests for `ums-realtime`: `RT-01..RT-07` and the
//! `ATH-12.8` realtime continuity leg (plan §5.13, §5.16; SAD v3.2 §15.3,
//! §14.3; ADR-33, `DEC-PF-01`, `DEC-PF-17`).
//!
//! `RT-01..RT-05`, `RT-07` and `ATH-12.8` start a Docker Valkey container
//! through `ums_test_kit::valkey::ValkeyServer`; they require Docker and are
//! verified in Linux CI (`DEC-17`), and are BLOCKED on a host without Docker.
//! `RT-06` runs without Docker, without Valkey and without any DB variables.
#![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)]

use std::collections::HashSet;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use chrono::{DateTime, Duration as ChronoDuration, Utc};
use futures_util::{SinkExt, StreamExt};
use tokio::net::TcpListener;
use tokio_tungstenite::tungstenite::protocol::CloseFrame;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::{connect_async, MaybeTlsStream, WebSocketStream};
use ums_cache::ValkeyCache;
use ums_config::{assert_zeroize_on_drop, OpenBaoSource, Secret};
use ums_realtime::{
    Gateway, GatewayConfig, RealtimeClock, RealtimeError, RevocationWatch, SessionRevocations,
    TicketClaims, TicketKey, TicketRequest, TicketSigner, TicketUseStore, TicketVerifier,
    ValkeyTicketUseStore, CLOSE_CODE_LIFETIME, CLOSE_CODE_UNAUTHORIZED, MAX_CONNECTION_SECS,
    PING_INTERVAL_SECS, TICKET_TTL_SECS,
};
use ums_test_kit::valkey::ValkeyServer;
use uuid::Uuid;

const TENANT_A: &str = "11111111-1111-4111-8111-111111111111";
const TENANT_B: &str = "22222222-2222-4222-8222-222222222222";
const USER: &str = "00000000-0000-7000-8000-0000000000c1";
const EXAM_A: &str = "019a6f0a-1b22-7c55-8d10-6a0e4b77c9aa";
const EXAM_B: &str = "019a6f0a-1b22-7c55-8d10-6a0e4b77c9ab";
const SESSION: &str = "session-access-token-jti-1";
const CORRELATION: &str = "01JGZ0000000000000000000AB";

type Ws = WebSocketStream<MaybeTlsStream<tokio::net::TcpStream>>;

/// Serialize container-backed tests in this binary.
fn container_guard() -> MutexGuard<'static, ()> {
    static LOCK: Mutex<()> = Mutex::new(());
    LOCK.lock().unwrap_or_else(PoisonError::into_inner)
}

fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("tokio runtime")
}

/// Frozen, manually advanced clock implementing [`RealtimeClock`].
#[derive(Debug)]
struct FixedClock {
    at: Mutex<DateTime<Utc>>,
}

impl FixedClock {
    fn new(rfc3339: &str) -> Arc<Self> {
        let at = DateTime::parse_from_rfc3339(rfc3339)
            .expect("valid RFC 3339 clock seed")
            .with_timezone(&Utc);
        Arc::new(Self { at: Mutex::new(at) })
    }

    fn now(&self) -> DateTime<Utc> {
        *self.at.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn advance(&self, by: ChronoDuration) {
        let mut at = self.at.lock().unwrap_or_else(PoisonError::into_inner);
        *at += by;
    }
}

impl RealtimeClock for FixedClock {
    fn now(&self) -> DateTime<Utc> {
        FixedClock::now(self)
    }
}

/// In-memory single-use store used only by the no-dependency operational test.
#[derive(Debug, Default)]
struct MemoryTicketUseStore {
    used: Mutex<HashSet<(Uuid, String)>>,
}

#[async_trait::async_trait]
impl TicketUseStore for MemoryTicketUseStore {
    async fn consume(&self, tid: &Uuid, jti: &str, _ttl: Duration) -> Result<bool, RealtimeError> {
        let mut used = self
            .used
            .lock()
            .map_err(|_| RealtimeError::StoreUnavailable("ticket store poisoned".to_string()))?;
        Ok(used.insert((*tid, jti.to_string())))
    }
}

fn ticket_key(kid: &str) -> TicketKey {
    let mut scalar = [0x11u8; 32];
    scalar[0] = 0x2a;
    scalar[31] = 0x37;
    TicketKey::from_secret(kid, Secret::new(scalar.to_vec())).expect("valid P-256 ticket key")
}

fn request(jti: &str, tid: &str, exam: Option<&str>, channels: &[&str]) -> TicketRequest {
    TicketRequest {
        jti: jti.to_string(),
        tid: Uuid::parse_str(tid).expect("tenant uuid"),
        sub: Uuid::parse_str(USER).expect("user uuid"),
        session: SESSION.to_string(),
        exam: exam.map(|value| Uuid::parse_str(value).expect("exam uuid")),
        channels: channels.iter().map(|value| (*value).to_string()).collect(),
    }
}

fn exam_channel(exam: &str) -> String {
    format!("exam:{exam}")
}

/// Revocation watch for the no-Valkey operational test (`RT-06`).
#[derive(Debug)]
struct AlwaysHealthyRevocations;

impl RevocationWatch for AlwaysHealthyRevocations {
    fn is_revoked(&self, _session: &str) -> bool {
        false
    }

    fn is_healthy(&self) -> bool {
        true
    }
}

/// Restores DB environment variables when the test ends (including on panic).
struct EnvRestore(Vec<(&'static str, Option<String>)>);

impl Drop for EnvRestore {
    fn drop(&mut self) {
        for (name, value) in self.0.drain(..) {
            match value {
                Some(value) => std::env::set_var(name, value),
                None => std::env::remove_var(name),
            }
        }
    }
}

fn gateway_config(
    verifier: TicketVerifier,
    store: Arc<dyn TicketUseStore>,
    revocations: Arc<dyn RevocationWatch>,
    clock: Arc<dyn RealtimeClock>,
) -> GatewayConfig {
    let mut config = GatewayConfig::new(verifier, store, revocations, clock);
    config.ping_interval = Duration::from_millis(25);
    config.poll_interval = Duration::from_millis(20);
    config
}

async fn start_revocations(revocations: &Arc<SessionRevocations>, server: &ValkeyServer) {
    revocations
        .start(server.url())
        .await
        .expect("subscribe to identity.tokens_revoked");
}

async fn serve(gateway: &Gateway) -> String {
    let app = gateway.router();
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind listener");
    let addr = listener.local_addr().expect("local addr");
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    format!("ws://{addr}/ws")
}

async fn open(base: &str, ticket: &str) -> Result<Ws, String> {
    let url = format!("{base}?ticket={ticket}");
    match connect_async(url).await {
        Ok((ws, _response)) => Ok(ws),
        Err(error) => Err(error.to_string()),
    }
}

async fn rejected_status(base: &str, ticket: &str) -> u16 {
    let url = format!("{base}?ticket={ticket}");
    match connect_async(url).await {
        Ok(_) => panic!("connection must be rejected"),
        Err(tokio_tungstenite::tungstenite::Error::Http(response)) => response.status().as_u16(),
        Err(other) => panic!("expected an HTTP rejection, got {other}"),
    }
}

async fn send_json(ws: &mut Ws, value: serde_json::Value) {
    ws.send(Message::Text(value.to_string().into()))
        .await
        .expect("send ws frame");
}

async fn next_text(ws: &mut Ws, timeout: Duration) -> Option<String> {
    let deadline = Instant::now() + timeout;
    loop {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return None;
        }
        match tokio::time::timeout(remaining, ws.next()).await {
            Ok(Some(Ok(Message::Text(text)))) => return Some(text.to_string()),
            Ok(Some(Ok(_))) => continue,
            _ => return None,
        }
    }
}

async fn wait_for_ack(ws: &mut Ws, timeout: Duration) {
    let deadline = Instant::now() + timeout;
    loop {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            panic!("no ack frame within {timeout:?}");
        }
        match tokio::time::timeout(remaining, ws.next()).await {
            Ok(Some(Ok(Message::Text(text)))) => {
                let frame: serde_json::Value =
                    serde_json::from_str(&text).expect("server frame is JSON");
                if frame.get("type").and_then(|value| value.as_str()) == Some("ack") {
                    assert!(
                        frame
                            .get("correlation_id")
                            .and_then(|value| value.as_str())
                            .is_some(),
                        "ack frame carries a correlation_id"
                    );
                    return;
                }
            }
            Ok(Some(Ok(_))) => continue,
            _ => panic!("connection ended before ack"),
        }
    }
}

async fn wait_for_close_code(ws: &mut Ws, timeout: Duration) -> Option<u16> {
    let deadline = Instant::now() + timeout;
    loop {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return None;
        }
        match tokio::time::timeout(remaining, ws.next()).await {
            Ok(Some(Ok(Message::Close(frame)))) => {
                return Some(frame.map(|frame| close_code(&frame)).unwrap_or(0));
            }
            Ok(Some(Ok(_))) => continue,
            _ => return None,
        }
    }
}

fn close_code(frame: &CloseFrame) -> u16 {
    frame.code.into()
}

fn valkey_store(server: &ValkeyServer) -> Arc<dyn TicketUseStore> {
    let cache: Arc<dyn ums_cache::Cache> =
        Arc::new(ValkeyCache::connect(&server.url(), Duration::from_secs(2)).expect("cache"));
    Arc::new(ValkeyTicketUseStore::new(cache, "test"))
}

// trace: PF-T18, RT-01, SAD-15.3, ADR-33, S-06
#[test]
fn rt_01_valid_ticket_opens_connection_and_subscribes_to_authorized_channels() {
    let _guard = container_guard();
    let server = ValkeyServer::start().expect("start Valkey");
    let store = valkey_store(&server);
    let rt = runtime();
    rt.block_on(async {
        let clock = FixedClock::new("2027-01-01T12:00:00Z");
        let signer = TicketSigner::new(ticket_key("k1"));
        let verifier = TicketVerifier::new(&ticket_key("k1"));
        let revocations = Arc::new(SessionRevocations::new());
        start_revocations(&revocations, &server).await;
        let config = gateway_config(verifier, store, revocations, clock.clone());
        let gateway = Gateway::new(config);
        let base = serve(&gateway).await;

        let channel = exam_channel(EXAM_A);
        let (ticket, _claims) = signer
            .issue(
                &request("jti-rt01", TENANT_A, Some(EXAM_A), &[&channel]),
                clock.now(),
            )
            .expect("issue ticket");
        let mut ws = open(&base, &ticket)
            .await
            .expect("valid ticket opens connection");
        send_json(
            &mut ws,
            serde_json::json!({
                "type": "subscribe",
                "correlation_id": CORRELATION,
                "channels": [channel],
            }),
        )
        .await;
        wait_for_ack(&mut ws, Duration::from_secs(3)).await;

        // The server pings (25 s default, 25 ms here) and answers client ping.
        let mut saw_ping = false;
        let deadline = Instant::now() + Duration::from_secs(3);
        while Instant::now() < deadline && !saw_ping {
            if let Ok(Some(Ok(Message::Ping(_)))) =
                tokio::time::timeout(Duration::from_millis(500), ws.next()).await
            {
                saw_ping = true;
            }
        }
        assert!(saw_ping, "server must send a WS Ping frame");
        send_json(
            &mut ws,
            serde_json::json!({"type": "ping", "correlation_id": CORRELATION}),
        )
        .await;
        let pong = next_text(&mut ws, Duration::from_secs(2))
            .await
            .expect("pong frame");
        assert!(
            pong.contains("\"pong\""),
            "client ping must be answered with a pong frame, got {pong}"
        );
    });
}

// trace: PF-T18, RT-02, SAD-15.3, S-06, ADR-33
#[test]
fn rt_02_expired_duplicated_other_exam_other_tenant_tickets_rejected() {
    let _guard = container_guard();
    let server = ValkeyServer::start().expect("start Valkey");
    let store = valkey_store(&server);
    let rt = runtime();
    rt.block_on(async {
        let clock = FixedClock::new("2027-01-01T12:00:00Z");
        let signer = TicketSigner::new(ticket_key("k1"));
        let verifier = TicketVerifier::new(&ticket_key("k1"));
        let revocations = Arc::new(SessionRevocations::new());
        start_revocations(&revocations, &server).await;
        let mut config = gateway_config(verifier, store, revocations, clock.clone());
        config.tenant = Some(Uuid::parse_str(TENANT_A).expect("tenant"));
        config.exam = Some(Uuid::parse_str(EXAM_A).expect("exam"));
        let gateway = Gateway::new(config);
        let base = serve(&gateway).await;
        let channel_a = exam_channel(EXAM_A);
        let channel_b = exam_channel(EXAM_B);

        // Expired: exp is in the past relative to the injected clock.
        let expired = TicketClaims {
            jti: "jti-rt02-expired".to_string(),
            tid: Uuid::parse_str(TENANT_A).expect("tenant"),
            sub: Uuid::parse_str(USER).expect("user"),
            session: SESSION.to_string(),
            exam: Some(Uuid::parse_str(EXAM_A).expect("exam")),
            channels: vec![channel_a.clone()],
            iat: (clock.now() - ChronoDuration::seconds(60)).timestamp(),
            exp: (clock.now() - ChronoDuration::seconds(30)).timestamp(),
        };
        let expired_ticket = signer.sign(&expired).expect("sign expired ticket");
        assert_eq!(
            rejected_status(&base, &expired_ticket).await,
            401,
            "an expired ticket must be rejected"
        );

        // Duplicated: the first use opens the connection, the second is rejected.
        let (ticket, _) = signer
            .issue(
                &request("jti-rt02-dup", TENANT_A, Some(EXAM_A), &[&channel_a]),
                clock.now(),
            )
            .expect("issue ticket");
        let _first = open(&base, &ticket).await.expect("first use opens");
        assert_eq!(
            rejected_status(&base, &ticket).await,
            401,
            "a duplicated ticket must be rejected"
        );

        // Other exam: a validly signed ticket scoped to exam B.
        let (other_exam, _) = signer
            .issue(
                &request("jti-rt02-exam", TENANT_A, Some(EXAM_B), &[&channel_b]),
                clock.now(),
            )
            .expect("issue exam B ticket");
        assert_eq!(
            rejected_status(&base, &other_exam).await,
            403,
            "a ticket for another exam must be rejected"
        );

        // Other tenant: a validly signed ticket for tenant B.
        let (other_tenant, _) = signer
            .issue(
                &request("jti-rt02-tenant", TENANT_B, Some(EXAM_A), &[&channel_a]),
                clock.now(),
            )
            .expect("issue tenant B ticket");
        assert_eq!(
            rejected_status(&base, &other_tenant).await,
            403,
            "a ticket for another tenant must be rejected"
        );
    });
}

// trace: PF-T18, RT-03, SAD-15.3, S-06
#[test]
fn rt_03_unauthorized_channel_closes_with_4003() {
    let _guard = container_guard();
    let server = ValkeyServer::start().expect("start Valkey");
    let store = valkey_store(&server);
    let rt = runtime();
    rt.block_on(async {
        let clock = FixedClock::new("2027-01-01T12:00:00Z");
        let signer = TicketSigner::new(ticket_key("k1"));
        let verifier = TicketVerifier::new(&ticket_key("k1"));
        let revocations = Arc::new(SessionRevocations::new());
        start_revocations(&revocations, &server).await;
        let config = gateway_config(verifier, store, revocations, clock.clone());
        let gateway = Gateway::new(config);
        let base = serve(&gateway).await;

        let channel_a = exam_channel(EXAM_A);
        let channel_b = exam_channel(EXAM_B);
        let (ticket, _) = signer
            .issue(
                &request("jti-rt03", TENANT_A, Some(EXAM_A), &[&channel_a]),
                clock.now(),
            )
            .expect("issue ticket");
        let mut ws = open(&base, &ticket).await.expect("open connection");
        send_json(
            &mut ws,
            serde_json::json!({
                "type": "subscribe",
                "correlation_id": CORRELATION,
                "channels": [channel_b],
            }),
        )
        .await;
        let code = wait_for_close_code(&mut ws, Duration::from_secs(3))
            .await
            .expect("connection must close");
        assert_eq!(
            code, CLOSE_CODE_UNAUTHORIZED,
            "unauthorized channel closes 4003"
        );
    });
}

// trace: PF-T18, RT-04, SAD-15.3, S-06
#[test]
fn rt_04_connection_closes_with_4001_after_15_minutes_injected_clock() {
    let _guard = container_guard();
    let server = ValkeyServer::start().expect("start Valkey");
    let store = valkey_store(&server);
    let rt = runtime();
    rt.block_on(async {
        assert_eq!(TICKET_TTL_SECS, 30, "ticket exp is 30 s");
        assert_eq!(MAX_CONNECTION_SECS, 900, "connection lifetime is 15 min");
        assert_eq!(PING_INTERVAL_SECS, 25, "ping interval is 25 s");

        let clock = FixedClock::new("2027-01-01T12:00:00Z");
        let signer = TicketSigner::new(ticket_key("k1"));
        let verifier = TicketVerifier::new(&ticket_key("k1"));
        let revocations = Arc::new(SessionRevocations::new());
        start_revocations(&revocations, &server).await;
        let config = gateway_config(verifier, store, revocations, clock.clone());
        let gateway = Gateway::new(config);
        let base = serve(&gateway).await;

        let channel_a = exam_channel(EXAM_A);
        let (ticket, _) = signer
            .issue(
                &request("jti-rt04", TENANT_A, Some(EXAM_A), &[&channel_a]),
                clock.now(),
            )
            .expect("issue ticket");
        let mut ws = open(&base, &ticket).await.expect("open connection");
        send_json(
            &mut ws,
            serde_json::json!({
                "type": "subscribe",
                "correlation_id": CORRELATION,
                "channels": [channel_a],
            }),
        )
        .await;
        wait_for_ack(&mut ws, Duration::from_secs(3)).await;

        clock.advance(ChronoDuration::minutes(15));
        let code = wait_for_close_code(&mut ws, Duration::from_secs(3))
            .await
            .expect("connection must close after 15 min");
        assert_eq!(code, CLOSE_CODE_LIFETIME, "lifetime end closes 4001");
    });
}

// trace: PF-T18, RT-05, SAD-15.3, SAD-14.3, S-06
#[test]
fn rt_05_session_revocation_closes_connection_within_5s() {
    let _guard = container_guard();
    let server = ValkeyServer::start().expect("start Valkey");
    let store = valkey_store(&server);
    let rt = runtime();
    rt.block_on(async {
        let clock = FixedClock::new("2027-01-01T12:00:00Z");
        let signer = TicketSigner::new(ticket_key("k1"));
        let verifier = TicketVerifier::new(&ticket_key("k1"));
        let revocations = Arc::new(SessionRevocations::new());
        start_revocations(&revocations, &server).await;
        let config = gateway_config(verifier, store, revocations, clock.clone());
        let gateway = Gateway::new(config);
        let base = serve(&gateway).await;

        let channel_a = exam_channel(EXAM_A);
        let (ticket, _) = signer
            .issue(
                &request("jti-rt05", TENANT_A, Some(EXAM_A), &[&channel_a]),
                clock.now(),
            )
            .expect("issue ticket");
        let mut ws = open(&base, &ticket).await.expect("open connection");
        send_json(
            &mut ws,
            serde_json::json!({
                "type": "subscribe",
                "correlation_id": CORRELATION,
                "channels": [channel_a],
            }),
        )
        .await;
        wait_for_ack(&mut ws, Duration::from_secs(3)).await;

        let started = Instant::now();
        let client = redis::Client::open(server.url()).expect("redis client");
        let mut connection = client
            .get_multiplexed_async_connection()
            .await
            .expect("redis connection");
        let receivers: i64 = redis::cmd("PUBLISH")
            .arg(ums_authn::TOKENS_REVOKED_CHANNEL)
            .arg(SESSION)
            .query_async(&mut connection)
            .await
            .expect("publish revocation");
        assert!(
            receivers >= 1,
            "the gateway must be subscribed to the channel"
        );

        let code = wait_for_close_code(&mut ws, Duration::from_secs(5))
            .await
            .expect("revocation must close the connection within 5 s");
        assert!(started.elapsed() < Duration::from_secs(5));
        assert_eq!(code, CLOSE_CODE_LIFETIME);

        let (new_ticket, _) = signer
            .issue(
                &request("jti-rt05-2", TENANT_A, Some(EXAM_A), &[&channel_a]),
                clock.now(),
            )
            .expect("issue a new ticket for the revoked session");
        assert_eq!(
            rejected_status(&base, &new_ticket).await,
            401,
            "a revoked session cannot open a new connection"
        );
    });
}

// trace: PF-T18, RT-06, SAD-15.3, DEC-17
#[test]
fn rt_06_operational_run_without_database_variables() {
    let _guard = container_guard();
    // Static half available in this crate: no database dependency at all.
    let manifest = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml"))
        .expect("read realtime Cargo.toml");
    assert!(
        !manifest.contains("ums-db") && !manifest.contains("sqlx"),
        "ums-realtime must not depend on the database"
    );
    assert!(
        !ums_config::Role::Realtime.uses_database(),
        "the realtime role opens no database connection"
    );

    // Operational half: run the gateway with no DB variables and no connection.
    let db_vars = [
        "UCS_DB_HOST",
        "UCS_DB_PORT",
        "UCS_DB_NAME",
        "UCS_DB_USER",
        "UCS_DB_PASSWORD",
        "DATABASE_URL",
    ];
    let saved: Vec<(&'static str, Option<String>)> = db_vars
        .iter()
        .map(|name| (*name, std::env::var(name).ok()))
        .collect();
    let _restore = EnvRestore(saved);
    for name in db_vars {
        std::env::remove_var(name);
    }
    for name in db_vars {
        assert!(
            std::env::var_os(name).is_none(),
            "{name} must be unset for the operational run"
        );
    }

    let rt = runtime();
    rt.block_on(async {
        let clock = FixedClock::new("2027-01-01T12:00:00Z");
        let signer = TicketSigner::new(ticket_key("k1"));
        let verifier = TicketVerifier::new(&ticket_key("k1"));
        let store: Arc<dyn TicketUseStore> = Arc::new(MemoryTicketUseStore::default());
        let revocations: Arc<dyn RevocationWatch> = Arc::new(AlwaysHealthyRevocations);
        let config = gateway_config(verifier, store, revocations, clock.clone());
        let gateway = Gateway::new(config);
        let base = serve(&gateway).await;
        let channel_a = exam_channel(EXAM_A);
        let (ticket, _) = signer
            .issue(
                &request("jti-rt06", TENANT_A, Some(EXAM_A), &[&channel_a]),
                clock.now(),
            )
            .expect("issue ticket");
        let mut ws = open(&base, &ticket).await.expect("open connection");
        send_json(
            &mut ws,
            serde_json::json!({
                "type": "subscribe",
                "correlation_id": CORRELATION,
                "channels": [channel_a],
            }),
        )
        .await;
        wait_for_ack(&mut ws, Duration::from_secs(3)).await;
    });
}

// trace: PF-T18, RT-07, SAD-15.3, SAD-14.4
#[test]
fn rt_07_valkey_stopped_rejects_new_connections_without_panic() {
    let _guard = container_guard();
    let server = ValkeyServer::start().expect("start Valkey");
    let store = valkey_store(&server);
    let rt = runtime();
    rt.block_on(async {
        let clock = FixedClock::new("2027-01-01T12:00:00Z");
        let signer = TicketSigner::new(ticket_key("k1"));
        let verifier = TicketVerifier::new(&ticket_key("k1"));
        let revocations = Arc::new(SessionRevocations::new());
        start_revocations(&revocations, &server).await;
        let config = gateway_config(verifier, store, revocations, clock.clone());
        let gateway = Gateway::new(config);
        let base = serve(&gateway).await;
        let channel_a = exam_channel(EXAM_A);

        // Testcontainers' blocking stop must run outside the Tokio runtime.
        let (stop_tx, stop_rx) = tokio::sync::oneshot::channel();
        std::thread::spawn(move || {
            let _ = stop_tx.send(server.stop());
        });
        stop_rx.await.expect("stop thread").expect("stop Valkey");
        let (ticket, _) = signer
            .issue(
                &request("jti-rt07", TENANT_A, Some(EXAM_A), &[&channel_a]),
                clock.now(),
            )
            .expect("issue ticket");
        assert_eq!(
            rejected_status(&base, &ticket).await,
            503,
            "Valkey stopped: no SET NX, the connection must be rejected with 503"
        );
        assert_eq!(
            rejected_status(&base, &ticket).await,
            503,
            "a second attempt must also fail with 503 without panicking"
        );
    });
}

// trace: PF-T18, ATH-12.8, S-07, SAD-15.9, SAD-15.3, ISSUE-AUTHN-01
#[test]
fn ath_12_8_ticket_signer_works_during_openbao_outage_single_use_enforced() {
    let _guard = container_guard();
    let server = ValkeyServer::start().expect("start Valkey");
    let store = valkey_store(&server);
    let rt = runtime();
    rt.block_on(async {
        // OpenBao is down: an unreachable endpoint fails fast.
        let openbao = OpenBaoSource::new(
            "http://127.0.0.1:1",
            Secret::new(b"test-openbao-token".to_vec()),
            "secret",
        )
        .with_timeout(Duration::from_millis(500));
        assert!(
            openbao
                .transit_decrypt("ucs-signing-key", "vault:v1:x")
                .await
                .is_err(),
            "OpenBao must be unreachable in this outage scenario"
        );

        // Tickets are signed with the in-memory TicketSigner: no OpenBao call.
        let signer = TicketSigner::new(ticket_key("k1"));
        let verifier = TicketVerifier::new(&ticket_key("k1"));
        let clock: Arc<dyn RealtimeClock> = Arc::new(ums_realtime::SystemClock);
        let revocations = Arc::new(SessionRevocations::new());
        start_revocations(&revocations, &server).await;
        let config = gateway_config(verifier, store, revocations, clock.clone());
        let gateway = Gateway::new(config);
        let base = serve(&gateway).await;
        let channel_a = exam_channel(EXAM_A);
        let (ticket, _) = signer
            .issue(
                &request("jti-ath128", TENANT_A, Some(EXAM_A), &[&channel_a]),
                clock.now(),
            )
            .expect("sign ticket in memory during the outage");

        let mut ws = open(&base, &ticket)
            .await
            .expect("gateway accepts the ticket");
        send_json(
            &mut ws,
            serde_json::json!({
                "type": "subscribe",
                "correlation_id": CORRELATION,
                "channels": [channel_a],
            }),
        )
        .await;
        wait_for_ack(&mut ws, Duration::from_secs(3)).await;

        // Single use is still enforced during the outage.
        assert!(
            open(&base, &ticket).await.is_err(),
            "the second use of the same ticket must be rejected"
        );
    });
}

// trace: PF-T18, CFG-06, SAD-15.3
#[test]
fn cfg_06_realtime_key_types_zeroize_on_drop() {
    assert_zeroize_on_drop::<TicketKey>();
    assert_zeroize_on_drop::<Secret<Vec<u8>>>();
}
