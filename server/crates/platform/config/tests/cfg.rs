//! Acceptance tests for `PF-T03` `ums-config` (`CFG-01..CFG-06`, `CFG-08`, `CFG-09`).
//! `CFG-07` lives in `tests/compile_fail.rs`; `CFG-10` is the `check-secrets` gate.
#![allow(clippy::expect_used, clippy::unwrap_used)]

use std::collections::HashMap;
use std::io;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use async_trait::async_trait;
use ums_config::{
    load_with, ConfigError, DbSettings, OpenBaoSource, Role, Secret, SecretSource, Settings,
};
use ums_problem::{CorrelationId, DomainError, ErrorCode, Problem};
use ums_test_kit::openbao::SealedOpenBao;
use zeroize::Zeroize;

static CONTAINER_LOCK: Mutex<()> = Mutex::new(());

const PASSWORD_PATH: &str = "kv/ucs/database#password";

fn pools_dir() -> String {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../bin/ums-server/pools")
        .to_string_lossy()
        .into_owned()
}

fn base_env(password_path: &str) -> HashMap<String, String> {
    let mut env = HashMap::new();
    env.insert("UCS_DB_HOST".to_string(), "127.0.0.1".to_string());
    env.insert("UCS_DB_PORT".to_string(), "5432".to_string());
    env.insert("UCS_DB_NAME".to_string(), "ucs_test".to_string());
    env.insert("UCS_DB_USER".to_string(), "app_tenancy".to_string());
    env.insert(
        "UCS_DB_PASSWORD_PATH".to_string(),
        password_path.to_string(),
    );
    env.insert("UCS_POOLS_DIR".to_string(), pools_dir());
    env
}

#[derive(Debug)]
struct MapSource {
    values: HashMap<String, Vec<u8>>,
    reads: Arc<AtomicUsize>,
}

impl MapSource {
    fn new(path: &str, value: &str) -> Self {
        let mut values = HashMap::new();
        values.insert(path.to_string(), value.as_bytes().to_vec());
        Self {
            values,
            reads: Arc::new(AtomicUsize::new(0)),
        }
    }
}

#[async_trait]
impl SecretSource for MapSource {
    async fn read(&self, path: &str) -> Result<Option<Secret<Vec<u8>>>, ConfigError> {
        self.reads.fetch_add(1, Ordering::SeqCst);
        Ok(self.values.get(path).map(|v| Secret::new(v.clone())))
    }
}

#[derive(Debug)]
struct CountingSource<S> {
    inner: S,
    reads: Arc<AtomicUsize>,
}

#[async_trait]
impl<S: SecretSource> SecretSource for CountingSource<S> {
    async fn read(&self, path: &str) -> Result<Option<Secret<Vec<u8>>>, ConfigError> {
        self.reads.fetch_add(1, Ordering::SeqCst);
        self.inner.read(path).await
    }
}

#[derive(Clone, Default)]
struct Capture(Arc<Mutex<Vec<u8>>>);

impl Capture {
    fn text(&self) -> String {
        String::from_utf8_lossy(&self.0.lock().unwrap()).into_owned()
    }
}

impl io::Write for Capture {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl<'a> tracing_subscriber::fmt::MakeWriter<'a> for Capture {
    type Writer = Capture;

    fn make_writer(&'a self) -> Self::Writer {
        self.clone()
    }
}

fn mount_ok((status, body): (u16, String), what: &str) {
    assert!(
        status == 200 || status == 204 || (status == 400 && body.contains("already in use")),
        "{what} failed: HTTP {status}: {body}"
    );
}

/// Init OpenBao with 5/3 shares, seal, unseal with 3 shares, mount KV v2 and
/// Transit, write the KV secret `ucs/database#password = canary`, and create
/// Transit key `ucs-test`. Returns the root token.
fn prepare_openbao(bao: &SealedOpenBao, canary: &str) -> String {
    let init = bao.init(5, 3).unwrap();
    assert_eq!(init.keys_b64.len(), 5);
    bao.seal(&init.root_token).unwrap();
    bao.unseal(&init.keys_b64[0]).unwrap();
    bao.unseal(&init.keys_b64[1]).unwrap();
    let status = bao.unseal(&init.keys_b64[2]).unwrap();
    assert!(!status.sealed, "3 of 5 shares must unseal OpenBao");

    let token = init.root_token;
    mount_ok(
        bao.api_request(
            "POST",
            "/v1/sys/mounts/secret",
            Some(&token),
            Some(r#"{"type":"kv","options":{"version":"2"}}"#),
        )
        .unwrap(),
        "mount secret/",
    );
    let payload = serde_json::json!({ "data": { "password": canary } }).to_string();
    let (status, body) = bao
        .api_request(
            "POST",
            "/v1/secret/data/ucs/database",
            Some(&token),
            Some(&payload),
        )
        .unwrap();
    assert_eq!(status, 200, "KV write failed: {body}");

    mount_ok(
        bao.api_request(
            "POST",
            "/v1/sys/mounts/transit",
            Some(&token),
            Some(r#"{"type":"transit"}"#),
        )
        .unwrap(),
        "mount transit/",
    );
    mount_ok(
        bao.api_request(
            "POST",
            "/v1/transit/keys/ucs-test",
            Some(&token),
            Some("{}"),
        )
        .unwrap(),
        "create transit key",
    );
    token
}

// trace: PF-T03, CFG-01, SAD-12.2, SAD-15.9
#[tokio::test]
async fn cfg_01_missing_configuration_names_the_key() {
    let source = MapSource::new(PASSWORD_PATH, "pw");
    let mut env = base_env(PASSWORD_PATH);
    env.remove("UCS_DB_HOST");
    let err = load_with(Role::Api, &source, |key| env.get(key).cloned())
        .await
        .expect_err("missing UCS_DB_HOST must fail");
    assert!(
        err.to_string().contains("UCS_DB_HOST"),
        "error must name the missing key: {err}"
    );

    let mut env = base_env(PASSWORD_PATH);
    env.insert("UCS_DB_PORT".to_string(), "not-a-port".to_string());
    let err = load_with(Role::Api, &source, |key| env.get(key).cloned())
        .await
        .expect_err("invalid UCS_DB_PORT must fail");
    assert!(
        err.to_string().contains("UCS_DB_PORT"),
        "error must name the invalid key: {err}"
    );

    let mut env = base_env("kv/ucs/missing#password");
    env.insert(
        "UCS_DB_PASSWORD_PATH".to_string(),
        "kv/ucs/missing#password".to_string(),
    );
    let err = load_with(Role::Api, &source, |key| env.get(key).cloned())
        .await
        .expect_err("missing secret must fail");
    assert!(
        err.to_string().contains("kv/ucs/missing#password"),
        "error must name the missing secret path: {err}"
    );
}

// trace: PF-T03, CFG-02, S-09, SAD-15.9
#[tokio::test]
async fn cfg_02_secret_never_appears_in_tracing_output() {
    let canary = "CANARY-CFG-02-6a1f0c2e";
    let source = MapSource::new(PASSWORD_PATH, canary);
    let env = base_env(PASSWORD_PATH);
    let settings = load_with(Role::Api, &source, |key| env.get(key).cloned())
        .await
        .expect("config must load");
    let capture = Capture::default();
    let subscriber = tracing_subscriber::fmt()
        .json()
        .with_current_span(true)
        .with_writer(capture.clone())
        .with_max_level(tracing::Level::TRACE)
        .finish();
    tracing::subscriber::with_default(subscriber, || {
        tracing::trace!(?settings, "trace settings");
        tracing::debug!(?settings, "debug settings");
        tracing::info!(?settings, "info settings");
        tracing::warn!(?settings, "warn settings");
        tracing::error!(?settings, "error settings");
    });
    let output = capture.text();
    assert!(!output.trim().is_empty(), "subscriber must capture output");
    assert!(
        !output.contains(canary),
        "secret canary leaked into tracing output: {output}"
    );
}

// trace: PF-T03, CFG-03, SAD-15.4, SAD-12.2
#[test]
fn cfg_03_real_secret_from_sealed_then_unsealed_openbao() {
    let _guard = CONTAINER_LOCK.lock().unwrap();
    let canary = "CANARY-CFG-03-5e2b7a91";
    let bao = SealedOpenBao::start().unwrap();
    let token = prepare_openbao(&bao, canary);

    let source = OpenBaoSource::new(bao.addr(), Secret::new(token.into_bytes()), "secret");
    // testcontainers' sync runner owns a Tokio runtime; start the container
    // before creating this test's runtime for the async OpenBao calls.
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    runtime.block_on(async {
        let secret = source
            .read(PASSWORD_PATH)
            .await
            .expect("KV read must succeed")
            .expect("secret must exist");
        assert_eq!(secret.expose(), canary.as_bytes());
        assert!(
            source
                .read("kv/ucs/missing#password")
                .await
                .expect("missing read must not fail")
                .is_none(),
            "missing secret must return None"
        );

        let plaintext = Secret::new(b"cfg-03-transit-plaintext".to_vec());
        let ciphertext = source
            .transit_encrypt("ucs-test", &plaintext)
            .await
            .expect("transit encrypt must succeed");
        assert!(
            !ciphertext.contains("cfg-03-transit-plaintext"),
            "ciphertext must not contain the plaintext"
        );
        let opened = source
            .transit_decrypt("ucs-test", &ciphertext)
            .await
            .expect("transit decrypt must succeed");
        assert_eq!(opened.expose(), plaintext.expose());
    });
    drop(runtime);
    drop(source);
    drop(bao);
}

// trace: PF-T03, CFG-04, SAD-15.9
#[tokio::test]
async fn cfg_04_openbao_unavailable_at_startup_fails_fast() {
    let canary_token = "CANARY-CFG-04-token-3d9a";
    let source = OpenBaoSource::new(
        "http://127.0.0.1:1",
        Secret::new(canary_token.as_bytes().to_vec()),
        "secret",
    )
    .with_timeout(Duration::from_millis(500));
    let env = base_env(PASSWORD_PATH);
    let started = Instant::now();
    let result = load_with(Role::Api, &source, |key| env.get(key).cloned()).await;
    let elapsed = started.elapsed();
    let err = result.expect_err("unavailable OpenBao must fail startup");
    assert!(
        matches!(err, ConfigError::Unavailable { .. }),
        "expected Unavailable, got {err:?}"
    );
    assert!(
        elapsed < Duration::from_secs(5),
        "startup must fail fast, took {elapsed:?}"
    );
    assert!(
        !err.to_string().contains(canary_token),
        "token leaked in error: {err}"
    );
}

// trace: PF-T03, CFG-05, SAD-15.9, SAD-5.16
#[test]
fn cfg_05_openbao_stops_after_startup_loaded_secrets_keep_working() {
    let _guard = CONTAINER_LOCK.lock().unwrap();
    let canary = "CANARY-CFG-05-2c7d4b10";
    let bao = SealedOpenBao::start().unwrap();
    let token = prepare_openbao(&bao, canary);
    let reads = Arc::new(AtomicUsize::new(0));
    let source = CountingSource {
        inner: OpenBaoSource::new(bao.addr(), Secret::new(token.into_bytes()), "secret"),
        reads: Arc::clone(&reads),
    };
    let env = base_env(PASSWORD_PATH);
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    let settings = runtime
        .block_on(load_with(Role::Api, &source, |key| env.get(key).cloned()))
        .expect("config must load");
    drop(runtime);
    assert_eq!(reads.load(Ordering::SeqCst), 1, "one startup read");

    let db = settings.db.as_ref().expect("api role has db settings");
    assert_eq!(db.password.expose(), canary.as_bytes());

    bao.stop().unwrap();
    // Reading the already-loaded secret does not call OpenBao again.
    assert_eq!(
        reads.load(Ordering::SeqCst),
        1,
        "no call on the request path"
    );
    assert_eq!(
        db.password.expose(),
        canary.as_bytes(),
        "in-memory secret keeps working after OpenBao stops"
    );
}

// trace: PF-T03, CFG-08, SAD-15.9
#[test]
fn cfg_08_zeroize_is_deterministic() {
    let mut secret = Secret::new(vec![7u8; 16]);
    assert_eq!(secret.expose().len(), 16);
    secret.zeroize();
    assert!(
        secret.expose().is_empty(),
        "Vec zeroize must wipe and clear the owned buffer"
    );

    let mut fixed = Secret::new([9u8; 8]);
    fixed.zeroize();
    assert_eq!(fixed.expose(), &[0u8; 8], "fixed buffer must be all zero");

    #[derive(Debug)]
    struct CountingZeroize {
        calls: Arc<AtomicUsize>,
    }
    impl Zeroize for CountingZeroize {
        fn zeroize(&mut self) {
            self.calls.fetch_add(1, Ordering::SeqCst);
        }
    }
    let calls = Arc::new(AtomicUsize::new(0));
    {
        let _secret = Secret::new(CountingZeroize {
            calls: Arc::clone(&calls),
        });
    }
    assert_eq!(
        calls.load(Ordering::SeqCst),
        1,
        "drop must call zeroize exactly once"
    );
}

#[derive(Debug)]
struct CanaryDomainError {
    canary: String,
}

impl std::fmt::Display for CanaryDomainError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "internal failure with {}", self.canary)
    }
}

impl std::error::Error for CanaryDomainError {}

impl DomainError for CanaryDomainError {
    fn code(&self) -> ErrorCode {
        ErrorCode {
            code: "EXAM-012",
            module: "EXAM",
            http_status: None,
            title_ar: None,
        }
    }

    fn status(&self) -> http::StatusCode {
        http::StatusCode::INTERNAL_SERVER_ERROR
    }
}

// trace: PF-T03, CFG-09, S-09, SAD-7.5
#[tokio::test]
async fn cfg_09_exposure_paths_do_not_leak_canary() {
    let canary = "CANARY-CFG-09-8f3e1a55";
    let source = OpenBaoSource::new(
        "http://127.0.0.1:1",
        Secret::new(canary.as_bytes().to_vec()),
        "secret",
    )
    .with_timeout(Duration::from_millis(500));
    let env = base_env(PASSWORD_PATH);
    let err = load_with(Role::Api, &source, |key| env.get(key).cloned())
        .await
        .expect_err("unavailable OpenBao must fail");
    assert!(matches!(err, ConfigError::Unavailable { .. }));
    assert!(!err.to_string().contains(canary));
    assert!(!format!("{err:?}").contains(canary));

    let cid = CorrelationId::generate();
    let fake = CanaryDomainError {
        canary: canary.to_string(),
    };
    let problem = Problem::from_error(&fake, cid.clone());
    assert!(
        !problem.to_json().contains(canary),
        "Problem body leaked the canary"
    );
    assert!(!Problem::internal(cid).to_json().contains(canary));

    let settings = Settings {
        role: Role::Api,
        pools_file: None,
        db: Some(DbSettings {
            host: "127.0.0.1".to_string(),
            port: 5432,
            database: "ucs_test".to_string(),
            user: "app_tenancy".to_string(),
            password: Secret::new(canary.as_bytes().to_vec()),
        }),
        middleware: ums_config::MiddlewareSettings::default(),
    };
    let capture = Capture::default();
    let subscriber = tracing_subscriber::fmt()
        .json()
        .with_writer(capture.clone())
        .with_max_level(tracing::Level::TRACE)
        .finish();
    tracing::subscriber::with_default(subscriber, || {
        tracing::trace!(?settings, "settings loaded");
        tracing::info!(error = %err, "startup failed");
    });
    let logs = capture.text();
    assert!(!logs.trim().is_empty());
    assert!(!logs.contains(canary), "logs leaked the canary: {logs}");
}
