//! OpenBao test support: the counting decorator (`TK-06`) and a sealed
//! OpenBao container helper (`TK-03`, plan §7.2, SAD §5.16).

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::sync::Mutex;
use std::thread;
use std::time::{Duration, Instant};

use serde_json::Value;
use testcontainers::core::IntoContainerPort;
use testcontainers::runners::SyncRunner;
use testcontainers::{Container, GenericImage, ImageExt};

use crate::containers;
use crate::TestKitResult;

/// One recorded call on the OpenBao client.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenBaoCall {
    /// HTTP method (`GET`, `PUT`, ...).
    pub method: String,
    /// Request path, e.g. `/v1/sys/seal-status`.
    pub path: String,
}

/// The minimal OpenBao client port the counting decorator wraps.
pub trait OpenBaoClient {
    /// Perform one request and return the response body, or a classified error.
    fn request(&self, method: &str, path: &str, body: Option<&str>) -> Result<String, String>;
}

/// Test-only counting decorator around an [`OpenBaoClient`] (`TK-06`).
///
/// It records every call, including calls whose inner client fails, so the
/// "no OpenBao call on the request path" invariant (SAD §5.16) can be asserted.
#[derive(Debug)]
pub struct CountingOpenBao<C> {
    inner: C,
    calls: Mutex<Vec<OpenBaoCall>>,
}

impl<C> CountingOpenBao<C> {
    /// Wrap `inner`.
    pub fn new(inner: C) -> Self {
        Self {
            inner,
            calls: Mutex::new(Vec::new()),
        }
    }

    /// Every call recorded so far, in order.
    #[must_use]
    pub fn calls(&self) -> Vec<OpenBaoCall> {
        self.calls
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }

    /// How many calls have been recorded.
    #[must_use]
    pub fn call_count(&self) -> usize {
        self.calls
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .len()
    }

    /// Clear the recorded calls.
    pub fn reset(&self) {
        self.calls
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clear();
    }
}

impl<C: OpenBaoClient> OpenBaoClient for CountingOpenBao<C> {
    fn request(&self, method: &str, path: &str, body: Option<&str>) -> Result<String, String> {
        {
            let mut calls = self
                .calls
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            calls.push(OpenBaoCall {
                method: method.to_string(),
                path: path.to_string(),
            });
        }
        self.inner.request(method, path, body)
    }
}

/// Result of `POST /v1/sys/init`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InitResult {
    /// The five unseal shares (base64).
    pub keys_b64: Vec<String>,
    /// The initial root token.
    pub root_token: String,
}

/// `GET /v1/sys/seal-status`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SealStatus {
    /// Whether the server is sealed.
    pub sealed: bool,
    /// Total number of unseal shares.
    pub shares: u64,
    /// Threshold of shares needed to unseal.
    pub threshold: u64,
    /// Shares submitted towards the threshold in the current attempt.
    pub progress: u64,
}

// OpenBao 2.7 dropped the `file` storage backend and the `disable_mlock`
// field; the in-memory backend keeps the server in real sealed mode for the
// lifetime of the test container (plan §7.2: sealed mode, not dev mode).
const OPENBAO_CONFIG: &str = r#"ui = false
api_addr = "http://127.0.0.1:8200"

storage "inmem" {}

listener "tcp" {
  address = "0.0.0.0:8200"
  tls_disable = 1
}
"#;

/// A sealed-mode OpenBao container (file storage, not dev mode) for `TK-03`.
#[derive(Debug)]
pub struct SealedOpenBao {
    _container: Container<GenericImage>,
    port: u16,
}

impl SealedOpenBao {
    /// Start OpenBao in sealed mode (file storage, TLS disabled locally).
    pub fn start() -> TestKitResult<Self> {
        // Bypass the image entrypoint: it injects `-dev-*` flags meant for the
        // default dev mode. `bao server -config=<file>` starts a real sealed
        // server backed by file storage.
        let container = containers::OPENBAO
            .image()
            .with_entrypoint("/usr/bin/bao")
            .with_exposed_port(8200.tcp())
            .with_copy_to("/openbao/config/config.hcl", OPENBAO_CONFIG)
            .with_cmd(["server", "-config=/openbao/config/config.hcl"])
            .with_startup_timeout(Duration::from_secs(90))
            .start()?;
        let port = container.get_host_port_ipv4(8200.tcp())?;
        let bao = Self {
            _container: container,
            port,
        };

        let deadline = Instant::now() + Duration::from_secs(60);
        loop {
            match bao.seal_status() {
                Ok(_) => return Ok(bao),
                Err(err) => {
                    if Instant::now() >= deadline {
                        let logs = container_logs(&bao._container);
                        return Err(format!(
                            "OpenBao did not become reachable: {err}; logs: {logs}"
                        )
                        .into());
                    }
                    thread::sleep(Duration::from_millis(250));
                }
            }
        }
    }

    /// The base URL of the OpenBao container.
    #[must_use]
    pub fn addr(&self) -> String {
        format!("http://127.0.0.1:{}", self.port)
    }

    /// Perform one request against the OpenBao HTTP API (for test setup and
    /// outage tests in other crates' integration tests).
    pub fn api_request(
        &self,
        method: &str,
        path: &str,
        token: Option<&str>,
        body: Option<&str>,
    ) -> TestKitResult<(u16, String)> {
        self.request(method, path, token, body)
    }

    /// Stop the container (to test behaviour after OpenBao becomes unavailable).
    pub fn stop(&self) -> TestKitResult<()> {
        self._container.stop()?;
        Ok(())
    }

    /// Initialize with `shares` shares and `threshold` required to unseal.
    pub fn init(&self, shares: u8, threshold: u8) -> TestKitResult<InitResult> {
        let body = serde_json::json!({
            "secret_shares": shares,
            "secret_threshold": threshold,
        })
        .to_string();
        let (status, response) = self.request("POST", "/v1/sys/init", None, Some(&body))?;
        if status != 200 {
            return Err(format!("POST /v1/sys/init returned {status}: {response}").into());
        }
        let value: Value = serde_json::from_str(&response)?;
        let keys = value
            .get("keys_base64")
            .or_else(|| value.get("keys"))
            .and_then(Value::as_array)
            .ok_or("init: no unseal keys in response")?;
        let mut keys_b64 = Vec::with_capacity(keys.len());
        for key in keys {
            let key = key.as_str().ok_or("init: unseal key is not a string")?;
            keys_b64.push(key.to_string());
        }
        let root_token = value
            .get("root_token")
            .and_then(Value::as_str)
            .ok_or("init: no root_token in response")?
            .to_string();
        Ok(InitResult {
            keys_b64,
            root_token,
        })
    }

    /// Read `/v1/sys/seal-status`.
    pub fn seal_status(&self) -> TestKitResult<SealStatus> {
        let (status, body) = self.request("GET", "/v1/sys/seal-status", None, None)?;
        if status != 200 {
            return Err(format!("GET /v1/sys/seal-status returned {status}: {body}").into());
        }
        parse_seal_status(&body)
    }

    /// Seal the server using `root_token`.
    pub fn seal(&self, root_token: &str) -> TestKitResult<()> {
        let (status, body) = self.request("PUT", "/v1/sys/seal", Some(root_token), None)?;
        if status != 200 && status != 204 {
            return Err(format!("PUT /v1/sys/seal returned {status}: {body}").into());
        }
        Ok(())
    }

    /// Submit one unseal share and return the new seal status.
    pub fn unseal(&self, key: &str) -> TestKitResult<SealStatus> {
        let body = serde_json::json!({ "key": key }).to_string();
        let (status, response) = self.request("PUT", "/v1/sys/unseal", None, Some(&body))?;
        if status != 200 {
            return Err(format!("PUT /v1/sys/unseal returned {status}: {response}").into());
        }
        parse_seal_status(&response)
    }

    /// Mount the Transit secrets engine at `transit/` (idempotent).
    pub fn mount_transit(&self, token: &str) -> TestKitResult<()> {
        let (status, body) = self.request(
            "POST",
            "/v1/sys/mounts/transit",
            Some(token),
            Some(r#"{"type":"transit"}"#),
        )?;
        if status == 200
            || status == 204
            || (status == 400
                && (body.contains("already in use") || body.contains("already exists")))
        {
            Ok(())
        } else {
            Err(format!("mount transit/ failed: HTTP {status}: {body}").into())
        }
    }

    /// Create the Transit key `key` with deletion allowed (idempotent).
    pub fn ensure_transit_key(&self, token: &str, key: &str) -> TestKitResult<()> {
        let body = serde_json::json!({
            "config": { "deletion_allowed": true },
        })
        .to_string();
        let (status, response) = self.request(
            "POST",
            &format!("/v1/transit/keys/{key}"),
            Some(token),
            Some(&body),
        )?;
        if status == 200
            || status == 204
            || (status == 400
                && (response.contains("already exists") || response.contains("already in use")))
        {
            Ok(())
        } else {
            Err(format!("create transit key {key} failed: HTTP {status}: {response}").into())
        }
    }

    /// Destroy the Transit key `key` (crypto-shredding, `OBJ-03`).
    pub fn destroy_transit_key(&self, token: &str, key: &str) -> TestKitResult<()> {
        let config = serde_json::json!({ "deletion_allowed": true }).to_string();
        let (status, body) = self.request(
            "POST",
            &format!("/v1/transit/keys/{key}/config"),
            Some(token),
            Some(&config),
        )?;
        if status != 200 && status != 204 {
            return Err(format!(
                "set deletion_allowed on transit key {key} failed: HTTP {status}: {body}"
            )
            .into());
        }
        let (status, body) = self.request(
            "DELETE",
            &format!("/v1/transit/keys/{key}"),
            Some(token),
            None,
        )?;
        if status == 200 || status == 204 {
            Ok(())
        } else {
            Err(format!("destroy transit key {key} failed: HTTP {status}: {body}").into())
        }
    }

    fn request(
        &self,
        method: &str,
        path: &str,
        token: Option<&str>,
        body: Option<&str>,
    ) -> TestKitResult<(u16, String)> {
        let addr = SocketAddr::from(([127, 0, 0, 1], self.port));
        let mut stream = TcpStream::connect_timeout(&addr, Duration::from_secs(5))?;
        stream.set_read_timeout(Some(Duration::from_secs(20)))?;
        stream.set_write_timeout(Some(Duration::from_secs(20)))?;

        let payload = body.unwrap_or("");
        let mut head = format!(
            "{method} {path} HTTP/1.1\r\n\
             Host: 127.0.0.1\r\n\
             Connection: close\r\n\
             Content-Type: application/json\r\n\
             Content-Length: {}\r\n",
            payload.len()
        );
        if let Some(token) = token {
            head.push_str(&format!("X-Vault-Token: {token}\r\n"));
        }
        head.push_str("\r\n");
        stream.write_all(head.as_bytes())?;
        if !payload.is_empty() {
            stream.write_all(payload.as_bytes())?;
        }

        let mut raw = Vec::new();
        stream.read_to_end(&mut raw)?;
        let text = String::from_utf8(raw)?;
        let (head, body) = text
            .split_once("\r\n\r\n")
            .ok_or("malformed HTTP response from OpenBao")?;
        let mut parts = head.split_whitespace();
        let _version = parts.next().ok_or("missing HTTP version")?;
        let status: u16 = parts.next().ok_or("missing HTTP status")?.parse()?;
        let chunked = head
            .to_ascii_lowercase()
            .contains("transfer-encoding: chunked");
        let body = if chunked {
            decode_chunked(body)?
        } else {
            body.to_string()
        };
        Ok((status, body))
    }
}

/// One-line tail of a container's stdout/stderr for failure diagnostics.
fn container_logs(container: &Container<GenericImage>) -> String {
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
    if tail.len() > 1200 {
        tail[tail.len() - 1200..].to_string()
    } else {
        tail
    }
}

fn parse_seal_status(body: &str) -> TestKitResult<SealStatus> {
    let value: Value = serde_json::from_str(body)?;
    Ok(SealStatus {
        sealed: value
            .get("sealed")
            .and_then(Value::as_bool)
            .ok_or("seal-status: sealed missing")?,
        shares: value
            .get("n")
            .and_then(Value::as_u64)
            .ok_or("seal-status: n missing")?,
        threshold: value
            .get("t")
            .and_then(Value::as_u64)
            .ok_or("seal-status: t missing")?,
        progress: value.get("progress").and_then(Value::as_u64).unwrap_or(0),
    })
}

fn decode_chunked(mut input: &str) -> TestKitResult<String> {
    let mut out = String::new();
    loop {
        let (size_line, rest) = input
            .split_once("\r\n")
            .ok_or("malformed chunked response body")?;
        let size_text = size_line.split(';').next().unwrap_or(size_line).trim();
        let size = usize::from_str_radix(size_text, 16).map_err(|_| "invalid chunk size")?;
        if size == 0 {
            break;
        }
        if rest.len() < size + 2 {
            return Err("truncated chunked response body".into());
        }
        out.push_str(&rest[..size]);
        input = &rest[size + 2..];
    }
    Ok(out)
}
