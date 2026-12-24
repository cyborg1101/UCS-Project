//! Standalone SeaweedFS S3 container helper for object-store integration tests
//! (`PF-T15`; `DEC-PF-09`, `ADR-45`).

use std::net::{SocketAddr, TcpStream};
use std::thread;
use std::time::{Duration, Instant};

use testcontainers::core::IntoContainerPort;
use testcontainers::runners::SyncRunner;
use testcontainers::{Container, GenericImage, ImageExt};

use crate::containers;
use crate::TestKitResult;

/// Static S3 credentials used by the test SeaweedFS gateway.
pub const SEAWEED_ACCESS_KEY: &str = "ucs-test-access";
/// Static S3 secret used by the test SeaweedFS gateway.
pub const SEAWEED_SECRET_KEY: &str = "ucs-test-secret-key";
/// Region used for the test S3 gateway.
pub const SEAWEED_REGION: &str = "us-east-1";

const S3_CONFIG: &str = r#"{
  "identities": [
    {
      "name": "ucs-test",
      "credentials": [
        { "accessKey": "ucs-test-access", "secretKey": "ucs-test-secret-key" }
      ],
      "actions": ["Admin", "Read", "List", "Tagging", "Write"]
    }
  ]
}
"#;

/// A standalone SeaweedFS container with the S3 gateway on port 8333.
#[derive(Debug)]
pub struct SeaweedServer {
    container: Container<GenericImage>,
    port: u16,
}

impl SeaweedServer {
    /// Start SeaweedFS (`weed server -s3`) with static S3 credentials and wait
    /// until the S3 port accepts connections.
    pub fn start() -> TestKitResult<Self> {
        let container = containers::SEAWEEDFS
            .image()
            .with_exposed_port(8333.tcp())
            .with_copy_to("/etc/seaweedfs/s3.json", S3_CONFIG.to_string())
            .with_cmd(["server", "-s3", "-s3.config=/etc/seaweedfs/s3.json"])
            .with_startup_timeout(Duration::from_secs(120))
            .start()?;
        let port = container.get_host_port_ipv4(8333.tcp())?;
        wait_for_port(port, Duration::from_secs(120), &container)?;
        Ok(Self { container, port })
    }

    /// The S3 endpoint URL (`http://127.0.0.1:{port}`).
    #[must_use]
    pub fn endpoint(&self) -> String {
        format!("http://127.0.0.1:{}", self.port)
    }

    /// The host port of the S3 gateway.
    #[must_use]
    pub fn port(&self) -> u16 {
        self.port
    }

    /// The static access key for the test gateway.
    #[must_use]
    pub fn access_key(&self) -> &'static str {
        SEAWEED_ACCESS_KEY
    }

    /// The static secret key for the test gateway.
    #[must_use]
    pub fn secret_key(&self) -> &'static str {
        SEAWEED_SECRET_KEY
    }

    /// Stop the container (for outage tests).
    pub fn stop(&self) -> TestKitResult<()> {
        self.container.stop()?;
        Ok(())
    }
}

fn wait_for_port(
    port: u16,
    timeout: Duration,
    container: &Container<GenericImage>,
) -> TestKitResult<()> {
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    let deadline = Instant::now() + timeout;
    loop {
        if TcpStream::connect_timeout(&addr, Duration::from_secs(2)).is_ok() {
            // Give the S3 gateway a moment to finish registering its router
            // after the port opens.
            thread::sleep(Duration::from_millis(750));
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
                "seaweedfs: port {port} did not open within {timeout:?}; logs: {tail}"
            )
            .into());
        }
        thread::sleep(Duration::from_millis(250));
    }
}
