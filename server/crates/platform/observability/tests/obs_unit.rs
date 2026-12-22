//! Acceptance tests for `PF-T03` `ums-observability` (`OBS-01..OBS-03`).
#![allow(clippy::expect_used, clippy::unwrap_used)]

use std::io;
use std::sync::{Arc, Mutex};

use serde_json::Value;
use ums_observability::metrics::{Metrics, ALL};
use ums_observability::{json_subscriber, request_span, resolve_correlation_id};
use ums_problem::CorrelationId;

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

// trace: PF-T03, OBS-01, SAD-24.1
#[test]
fn obs_01_every_log_record_in_request_span_carries_correlation_id() {
    let capture = Capture::default();
    let subscriber = json_subscriber(capture.clone());
    let cid = CorrelationId::generate();
    tracing::subscriber::with_default(subscriber, || {
        let span = request_span(&cid);
        let _entered = span.enter();
        tracing::info!(target: "obs_test", "first record");
        tracing::debug!(target: "obs_test", "second record");
    });
    let output = capture.text();
    let lines: Vec<&str> = output.lines().filter(|l| !l.trim().is_empty()).collect();
    assert!(
        lines.len() >= 2,
        "expected at least two JSON records, got: {output}"
    );
    for line in lines {
        let record: Value = serde_json::from_str(line).expect("each line is JSON");
        assert_eq!(
            record["span"]["correlation_id"],
            Value::String(cid.as_str().to_string()),
            "record must carry the span correlation_id: {line}"
        );
    }
}

// trace: PF-T03, OBS-02, SAD-12.4, SAD-24.1
#[test]
fn obs_02_valid_incoming_correlation_id_is_reused_invalid_replaced() {
    let valid = CorrelationId::generate();
    let reused = resolve_correlation_id(Some(valid.as_str()));
    assert_eq!(
        reused.as_str(),
        valid.as_str(),
        "a valid incoming ULID must be reused"
    );

    let replaced = resolve_correlation_id(Some("not-a-ulid"));
    assert_ne!(replaced.as_str(), "not-a-ulid");
    assert!(
        CorrelationId::parse(replaced.as_str()).is_some(),
        "invalid input must be replaced by a valid ULID"
    );

    let generated = resolve_correlation_id(None);
    assert!(CorrelationId::parse(generated.as_str()).is_some());
}

// trace: PF-T03, OBS-03, SAD-24.1, DEC-PF-10, ADR-47
#[test]
fn obs_03_metrics_exposes_minimum_names_from_single_constants_module() {
    let metrics = Metrics::new();
    let response = metrics.http_response();
    assert_eq!(response.status(), http::StatusCode::OK);
    let content_type = response
        .headers()
        .get(http::header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default();
    assert!(
        content_type.starts_with("text/plain"),
        "unexpected content type: {content_type}"
    );
    let body = response.body();
    for name in ALL {
        assert!(
            name.starts_with("ucs_"),
            "metric name must use the ucs_ prefix: {name}"
        );
        assert!(
            body.contains(name),
            "/metrics body is missing {name}: {body}"
        );
    }
    assert!(
        ALL.len() >= 9,
        "the minimum metric list must cover the plan §5.3 list"
    );
}
