//! OpenBao test support: the counting decorator (`TK-06`) and a sealed
//! OpenBao container helper (`TK-03`, plan §7.2, SAD §5.16).
//!
//! RED STUB: the HTTP client and container helper land in the green commit.

use std::sync::Mutex;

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
        // RED STUB: delegates without recording the call.
        self.inner.request(method, path, body)
    }
}

/// Result of `POST /v1/sys/init`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InitResult {
    /// The five base64 unseal shares.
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

/// A sealed-mode OpenBao container (file storage, not dev mode) for `TK-03`.
#[derive(Debug)]
pub struct SealedOpenBao;

impl SealedOpenBao {
    /// Start OpenBao in sealed mode (file storage, TLS disabled locally).
    pub fn start() -> TestKitResult<Self> {
        Err("SealedOpenBao::start is not implemented yet".into())
    }

    /// The base URL of the OpenBao container.
    #[must_use]
    pub fn addr(&self) -> String {
        String::new()
    }

    /// Initialize with `shares` shares and `threshold` required to unseal.
    pub fn init(&self, _shares: u8, _threshold: u8) -> TestKitResult<InitResult> {
        Err("SealedOpenBao::init is not implemented yet".into())
    }

    /// Read `/v1/sys/seal-status`.
    pub fn seal_status(&self) -> TestKitResult<SealStatus> {
        Err("SealedOpenBao::seal_status is not implemented yet".into())
    }

    /// Seal the server using `root_token`.
    pub fn seal(&self, _root_token: &str) -> TestKitResult<()> {
        Err("SealedOpenBao::seal is not implemented yet".into())
    }

    /// Submit one unseal share and return the new seal status.
    pub fn unseal(&self, _key: &str) -> TestKitResult<SealStatus> {
        Err("SealedOpenBao::unseal is not implemented yet".into())
    }
}
