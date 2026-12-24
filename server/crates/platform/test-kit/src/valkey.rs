//! Standalone Valkey container helper for cache integration tests
//! (plan §7.2, `DEC-PF-02`; `CCH-01..05`, `CCH-07`).

use std::net::{SocketAddr, TcpStream};
use std::thread;
use std::time::{Duration, Instant};

use testcontainers::core::IntoContainerPort;
use testcontainers::runners::SyncRunner;
use testcontainers::{Container, GenericImage, ImageExt};

use crate::containers;
use crate::TestKitResult;

/// A standalone Valkey container (digest-pinned `VALKEY`) with a host URL.
#[derive(Debug)]
pub struct ValkeyServer {
    container: Container<GenericImage>,
    port: u16,
}

impl ValkeyServer {
    /// Start Valkey and wait until the port answers.
    pub fn start() -> TestKitResult<Self> {
        let container = containers::VALKEY
            .image()
            .with_exposed_port(6379.tcp())
            .with_startup_timeout(Duration::from_secs(60))
            .start()?;
        let port = container.get_host_port_ipv4(6379.tcp())?;
        wait_for_tcp(port, Duration::from_secs(60), &container)?;
        Ok(Self { container, port })
    }

    /// `redis://` URL for the running container.
    #[must_use]
    pub fn url(&self) -> String {
        format!("redis://127.0.0.1:{}", self.port)
    }

    /// Host port of the container.
    #[must_use]
    pub fn port(&self) -> u16 {
        self.port
    }

    /// Stop the container to test outage behaviour (`CCH-03`, `CCH-05`).
    pub fn stop(&self) -> TestKitResult<()> {
        self.container.stop()?;
        Ok(())
    }
}

fn wait_for_tcp(
    port: u16,
    timeout: Duration,
    container: &Container<GenericImage>,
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
                "valkey: port {port} did not open within {timeout:?}; logs: {tail}"
            )
            .into());
        }
        thread::sleep(Duration::from_millis(250));
    }
}
