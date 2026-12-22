//! OpenBao adapter for KV v2 secrets and Transit (plan §5.2, §5.16).
//!
//! RED STUB for PF-T03: requests return `NotImplemented`.

use std::fmt;
use std::time::Duration;

use async_trait::async_trait;

use crate::secret::Secret;
use crate::settings::{ConfigError, SecretSource};

/// OpenBao client used at startup: KV v2 reads and Transit encrypt/decrypt.
pub struct OpenBaoSource {
    base_url: String,
    mount: String,
    #[allow(dead_code)]
    token: Secret<Vec<u8>>,
    timeout: Duration,
}

impl OpenBaoSource {
    /// Build a source for `base_url`, `token` and KV mount (default `"secret"`).
    #[must_use]
    pub fn new(
        base_url: impl Into<String>,
        token: Secret<Vec<u8>>,
        mount: impl Into<String>,
    ) -> Self {
        Self {
            base_url: base_url.into(),
            mount: mount.into(),
            token,
            timeout: Duration::from_secs(5),
        }
    }

    /// Override the per-request timeout.
    #[must_use]
    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// The configured base URL.
    #[must_use]
    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    /// The configured KV mount.
    #[must_use]
    pub fn mount(&self) -> &str {
        &self.mount
    }

    /// The configured request timeout.
    #[must_use]
    pub fn timeout(&self) -> Duration {
        self.timeout
    }

    /// Encrypt `plaintext` with the Transit key `key`.
    pub async fn transit_encrypt(
        &self,
        _key: &str,
        _plaintext: &Secret<Vec<u8>>,
    ) -> Result<String, ConfigError> {
        Err(ConfigError::NotImplemented)
    }

    /// Decrypt `ciphertext` with the Transit key `key`.
    pub async fn transit_decrypt(
        &self,
        _key: &str,
        _ciphertext: &str,
    ) -> Result<Secret<Vec<u8>>, ConfigError> {
        Err(ConfigError::NotImplemented)
    }
}

impl fmt::Debug for OpenBaoSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OpenBaoSource")
            .field("base_url", &self.base_url)
            .field("mount", &self.mount)
            .field("token", &"<redacted>")
            .field("timeout", &self.timeout)
            .finish()
    }
}

#[async_trait]
impl SecretSource for OpenBaoSource {
    async fn read(&self, _path: &str) -> Result<Option<Secret<Vec<u8>>>, ConfigError> {
        Err(ConfigError::NotImplemented)
    }
}
