//! OpenBao adapter for KV v2 secrets and Transit (plan §5.2, §5.16).

use std::fmt;
use std::time::Duration;

use async_trait::async_trait;
use base64::Engine as _;
use reqwest::header::HeaderValue;
use serde_json::{json, Value};

use crate::secret::Secret;
use crate::settings::{ConfigError, SecretSource};

/// OpenBao client used at startup: KV v2 reads and Transit encrypt/decrypt.
pub struct OpenBaoSource {
    client: reqwest::Client,
    base_url: String,
    mount: String,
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
            client: reqwest::Client::new(),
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
    ///
    /// # Errors
    /// Returns [`ConfigError::Unavailable`] or [`ConfigError::InvalidSecret`].
    pub async fn transit_encrypt(
        &self,
        key: &str,
        plaintext: &Secret<Vec<u8>>,
    ) -> Result<String, ConfigError> {
        let encoded = base64::engine::general_purpose::STANDARD.encode(plaintext.expose());
        let payload = json!({ "plaintext": encoded });
        let value = self
            .post_json(&format!("/v1/transit/encrypt/{key}"), &payload)
            .await?;
        value
            .get("data")
            .and_then(|data| data.get("ciphertext"))
            .and_then(Value::as_str)
            .map(str::to_string)
            .ok_or_else(|| ConfigError::InvalidSecret {
                path: format!("transit/{key}"),
                reason: "ciphertext missing from response".to_string(),
            })
    }

    /// Decrypt `ciphertext` with the Transit key `key`.
    ///
    /// # Errors
    /// Returns [`ConfigError::Unavailable`] or [`ConfigError::InvalidSecret`].
    pub async fn transit_decrypt(
        &self,
        key: &str,
        ciphertext: &str,
    ) -> Result<Secret<Vec<u8>>, ConfigError> {
        let payload = json!({ "ciphertext": ciphertext });
        let value = self
            .post_json(&format!("/v1/transit/decrypt/{key}"), &payload)
            .await?;
        let encoded = value
            .get("data")
            .and_then(|data| data.get("plaintext"))
            .and_then(Value::as_str)
            .ok_or_else(|| ConfigError::InvalidSecret {
                path: format!("transit/{key}"),
                reason: "plaintext missing from response".to_string(),
            })?;
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(encoded)
            .map_err(|_| ConfigError::InvalidSecret {
                path: format!("transit/{key}"),
                reason: "plaintext is not valid base64".to_string(),
            })?;
        Ok(Secret::new(bytes))
    }

    fn auth_header(&self) -> Result<HeaderValue, ConfigError> {
        HeaderValue::from_bytes(self.token.expose()).map_err(|_| ConfigError::InvalidValue {
            key: "OPENBAO_TOKEN".to_string(),
            reason: "token is not a valid header value".to_string(),
        })
    }

    async fn post_json(&self, path: &str, payload: &Value) -> Result<Value, ConfigError> {
        let url = format!("{}{}", self.base_url.trim_end_matches('/'), path);
        let response = self
            .client
            .post(&url)
            .header("X-Vault-Token", self.auth_header()?)
            .json(payload)
            .timeout(self.timeout)
            .send()
            .await
            .map_err(|err| ConfigError::Unavailable {
                source: "openbao".to_string(),
                detail: err.to_string(),
            })?;
        let status = response.status();
        if !status.is_success() {
            let code = status.as_u16();
            return Err(match code {
                // Client errors (bad request, forbidden, missing/destroyed
                // key) are permanent rejections; 429 and 5xx are transient.
                400..=404 | 422 => ConfigError::Rejected {
                    source: "openbao".to_string(),
                    status: code,
                    detail: format!("HTTP {code}"),
                },
                _ => ConfigError::Unavailable {
                    source: "openbao".to_string(),
                    detail: format!("HTTP {code}"),
                },
            });
        }
        response
            .json()
            .await
            .map_err(|_| ConfigError::InvalidSecret {
                path: path.to_string(),
                reason: "response is not JSON".to_string(),
            })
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
    async fn read(&self, path: &str) -> Result<Option<Secret<Vec<u8>>>, ConfigError> {
        let rest = path
            .strip_prefix("kv/")
            .ok_or_else(|| ConfigError::InvalidSecret {
                path: path.to_string(),
                reason: "expected kv/<secret-path>#<field>".to_string(),
            })?;
        let (secret_path, field) =
            rest.split_once('#')
                .ok_or_else(|| ConfigError::InvalidSecret {
                    path: path.to_string(),
                    reason: "expected kv/<secret-path>#<field>".to_string(),
                })?;
        if secret_path.is_empty() || field.is_empty() {
            return Err(ConfigError::InvalidSecret {
                path: path.to_string(),
                reason: "empty secret path or field".to_string(),
            });
        }
        let url = format!(
            "{}/v1/{}/data/{}",
            self.base_url.trim_end_matches('/'),
            self.mount,
            secret_path
        );
        let response = self
            .client
            .get(&url)
            .header("X-Vault-Token", self.auth_header()?)
            .timeout(self.timeout)
            .send()
            .await
            .map_err(|err| ConfigError::Unavailable {
                source: "openbao".to_string(),
                detail: err.to_string(),
            })?;
        let status = response.status();
        if status.as_u16() == 404 {
            return Ok(None);
        }
        if !status.is_success() {
            return Err(ConfigError::Unavailable {
                source: "openbao".to_string(),
                detail: format!("HTTP {}", status.as_u16()),
            });
        }
        let value: Value = response
            .json()
            .await
            .map_err(|_| ConfigError::InvalidSecret {
                path: path.to_string(),
                reason: "response is not JSON".to_string(),
            })?;
        let field_value = value
            .get("data")
            .and_then(|data| data.get("data"))
            .and_then(|data| data.get(field))
            .and_then(Value::as_str)
            .ok_or_else(|| ConfigError::InvalidSecret {
                path: path.to_string(),
                reason: "field missing or not a string".to_string(),
            })?;
        Ok(Some(Secret::new(field_value.as_bytes().to_vec())))
    }
}
