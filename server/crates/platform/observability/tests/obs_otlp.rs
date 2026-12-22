//! `OBS-04`: a trace is exported to an OTLP collector container and received.
#![allow(clippy::expect_used, clippy::unwrap_used)]

use std::net::{SocketAddr, TcpStream};
use std::thread;
use std::time::{Duration, Instant};

use testcontainers::core::IntoContainerPort;
use testcontainers::runners::SyncRunner;
use testcontainers::ImageExt;
use ums_test_kit::containers;

const OTEL_CONFIG: &str = r#"receivers:
  otlp:
    protocols:
      grpc:
        endpoint: 0.0.0.0:4317
exporters:
  debug:
    verbosity: detailed
service:
  pipelines:
    traces:
      receivers: [otlp]
      exporters: [debug]
"#;

fn wait_for_tcp(port: u16, timeout: Duration) -> bool {
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    let deadline = Instant::now() + timeout;
    loop {
        if TcpStream::connect_timeout(&addr, Duration::from_secs(2)).is_ok() {
            return true;
        }
        if Instant::now() >= deadline {
            return false;
        }
        thread::sleep(Duration::from_millis(250));
    }
}

// trace: PF-T03, OBS-04, SAD-24.1
#[test]
fn obs_04_trace_is_exported_to_otlp_collector_and_received() {
    let container = containers::OTEL_COLLECTOR
        .image()
        .with_exposed_port(4317.tcp())
        .with_env_var("UCS_TEST_OTEL_CONFIG", OTEL_CONFIG)
        .with_cmd(["--config=env:UCS_TEST_OTEL_CONFIG"])
        .with_startup_timeout(Duration::from_secs(60))
        .start()
        .expect("OTLP collector starts");
    let port = container
        .get_host_port_ipv4(4317.tcp())
        .expect("OTLP port is mapped");
    assert!(
        wait_for_tcp(port, Duration::from_secs(60)),
        "collector gRPC port did not open"
    );
    // TCP may be open before the collector finishes initialising its gRPC
    // receiver; wait for the documented readiness log line.
    let ready_deadline = Instant::now() + Duration::from_secs(60);
    let mut ready = false;
    let mut ready_logs = String::new();
    while Instant::now() < ready_deadline {
        let mut bytes = container.stdout_to_vec().unwrap_or_default();
        bytes.extend(container.stderr_to_vec().unwrap_or_default());
        ready_logs = String::from_utf8_lossy(&bytes).into_owned();
        if ready_logs.contains("Everything is ready") {
            ready = true;
            break;
        }
        thread::sleep(Duration::from_millis(250));
    }
    assert!(
        ready,
        "Error: collector did not become ready; logs: {ready_logs}"
    );

    let endpoint = format!("http://127.0.0.1:{port}");
    // The tonic/hyper OTLP exporter needs a Tokio runtime context; the
    // container was started outside it because testcontainers' sync runner
    // owns its own runtime.
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("test runtime builds");
    let shutdown = {
        let _entered = runtime.enter();
        let guard = ums_observability::init_otlp_tracing(&endpoint, "ucs-observability-test")
            .expect("OTLP tracing initialises");
        {
            let span = tracing::info_span!("obs_04_probe_span", marker = "obs-04");
            let _span_entered = span.enter();
            tracing::info!(target: "obs_otlp_test", "obs-04 export probe");
        }
        guard.shutdown()
    };
    drop(runtime);
    let shutdown_ok = match shutdown {
        Ok(()) => true,
        Err(err) => {
            eprintln!("Error: OTLP provider shutdown failed: {err}");
            false
        }
    };
    assert!(shutdown_ok, "provider shutdown failed");

    let deadline = Instant::now() + Duration::from_secs(30);
    let mut received = false;
    let mut last_logs = String::new();
    while Instant::now() < deadline {
        let mut bytes = container.stdout_to_vec().unwrap_or_default();
        bytes.extend(container.stderr_to_vec().unwrap_or_default());
        last_logs = String::from_utf8_lossy(&bytes).into_owned();
        if last_logs.contains("obs_04_probe_span") {
            received = true;
            break;
        }
        thread::sleep(Duration::from_millis(250));
    }
    assert!(
        received,
        "Error: collector did not receive the span; logs: {last_logs}"
    );
}
