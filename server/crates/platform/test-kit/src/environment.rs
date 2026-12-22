//! The full test environment: all six pinned containers started together so the
//! boot time can be recorded as a reference (plan §7.2).

use std::net::{SocketAddr, TcpStream};
use std::thread;
use std::time::{Duration, Instant};

use testcontainers::core::IntoContainerPort;
use testcontainers::runners::SyncRunner;
use testcontainers::{Container, GenericImage, ImageExt};

use crate::containers;
use crate::db::TestDb;
use crate::openbao::SealedOpenBao;
use crate::TestKitResult;

const OTEL_CONFIG: &str = r#"receivers:
  otlp:
    protocols:
      grpc:
        endpoint: 0.0.0.0:4317
exporters:
  debug:
    verbosity: basic
service:
  pipelines:
    traces:
      receivers: [otlp]
      exporters: [debug]
"#;

/// PostgreSQL, PgBouncer, Valkey, OpenBao, SeaweedFS and the OTLP collector.
#[derive(Debug)]
pub struct TestEnvironment {
    /// The fresh database with PgBouncer in front of it.
    pub db: TestDb,
    /// Sealed OpenBao (file storage, not dev mode).
    pub openbao: SealedOpenBao,
    _valkey: Container<GenericImage>,
    _seaweedfs: Container<GenericImage>,
    _otlp: Container<GenericImage>,
}

impl TestEnvironment {
    /// Start every container and wait until each dependency answers.
    pub fn start() -> TestKitResult<Self> {
        let db = TestDb::fresh_with_pgbouncer()?;

        let valkey = containers::VALKEY
            .image()
            .with_exposed_port(6379.tcp())
            .with_startup_timeout(Duration::from_secs(60))
            .start()?;
        let valkey_port = valkey.get_host_port_ipv4(6379.tcp())?;
        wait_for_tcp(valkey_port, Duration::from_secs(60), &valkey, "valkey")?;

        let openbao = SealedOpenBao::start()?;

        // `weed server -s3` runs master, volume, filer and the S3 gateway.
        let seaweedfs = containers::SEAWEEDFS
            .image()
            .with_exposed_port(8333.tcp())
            .with_cmd(["server", "-s3"])
            .with_startup_timeout(Duration::from_secs(120))
            .start()?;
        let seaweedfs_port = seaweedfs.get_host_port_ipv4(8333.tcp())?;
        wait_for_tcp(
            seaweedfs_port,
            Duration::from_secs(120),
            &seaweedfs,
            "seaweedfs",
        )?;

        let otlp = containers::OTEL_COLLECTOR
            .image()
            .with_exposed_port(4317.tcp())
            .with_env_var("UCS_TEST_OTEL_CONFIG", OTEL_CONFIG)
            .with_cmd(["--config=env:UCS_TEST_OTEL_CONFIG"])
            .with_startup_timeout(Duration::from_secs(60))
            .start()?;
        let otlp_port = otlp.get_host_port_ipv4(4317.tcp())?;
        wait_for_tcp(otlp_port, Duration::from_secs(60), &otlp, "otel-collector")?;

        Ok(Self {
            db,
            openbao,
            _valkey: valkey,
            _seaweedfs: seaweedfs,
            _otlp: otlp,
        })
    }
}

fn wait_for_tcp(
    port: u16,
    timeout: Duration,
    container: &Container<GenericImage>,
    name: &str,
) -> TestKitResult<()> {
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    let deadline = Instant::now() + timeout;
    loop {
        if TcpStream::connect_timeout(&addr, Duration::from_secs(2)).is_ok() {
            return Ok(());
        }
        if Instant::now() >= deadline {
            let mut bytes = container.stdout_to_vec().unwrap_or_default();
            bytes.extend(container.stderr_to_vec().unwrap_or_default());
            let text = String::from_utf8_lossy(&bytes);
            let tail: String = text
                .lines()
                .rev()
                .take(12)
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
                .collect::<Vec<_>>()
                .join(" | ");
            return Err(format!(
                "{name}: port {port} did not open within {timeout:?}; logs: {tail}"
            )
            .into());
        }
        thread::sleep(Duration::from_millis(250));
    }
}
