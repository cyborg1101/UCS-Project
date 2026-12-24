//! `KeyWrapper` port and the OpenBao Transit adapter (SAD §15.4; plan §5.8;
//! `DEC-PF-15`, `ADR-51`).

use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use ums_config::{ConfigError, OpenBaoSource, Secret};
use ums_crypto::Dek;
use uuid::Uuid;

use crate::error::{WrapError, WRAP_RETRY_AFTER_SECONDS};
use crate::sealed::Wrapped;

/// Wraps and unwraps per-object DEKs with the tenant KEK (OpenBao Transit).
#[async_trait]
pub trait KeyWrapper: Send + Sync {
    /// Wrap `dek` under `tenant`'s KEK.
    async fn wrap(&self, tenant: &Uuid, dek: &Dek) -> Result<Wrapped, WrapError>;

    /// Unwrap `wrapped` with `tenant`'s KEK.
    async fn unwrap(&self, tenant: &Uuid, wrapped: &Wrapped) -> Result<Dek, WrapError>;
}

/// OpenBao Transit key wrapper: one Transit key `tenant-{tenant_uuid}` per
/// tenant in the default `transit/` mount (proposed PF-T15 design).
#[derive(Debug)]
pub struct OpenBaoKeyWrapper {
    source: Arc<OpenBaoSource>,
    timeout: Duration,
}

impl OpenBaoKeyWrapper {
    /// Build a wrapper over `source` with a bounded per-operation `timeout`
    /// so an OpenBao outage fails fast (`DEC-PF-15`).
    #[must_use]
    pub fn new(source: Arc<OpenBaoSource>, timeout: Duration) -> Self {
        Self { source, timeout }
    }

    /// The Transit key name for `tenant`: `tenant-{tenant_uuid}`.
    #[must_use]
    pub fn transit_key_name(tenant: &Uuid) -> String {
        format!("tenant-{tenant}")
    }

    /// The configured per-operation timeout.
    #[must_use]
    pub fn timeout(&self) -> Duration {
        self.timeout
    }

    /// The configured OpenBao source.
    #[must_use]
    pub fn source(&self) -> &OpenBaoSource {
        &self.source
    }
}

fn unavailable() -> WrapError {
    WrapError::Unavailable {
        retry_after_seconds: WRAP_RETRY_AFTER_SECONDS,
    }
}

fn classify_config_error(error: ConfigError) -> WrapError {
    match error {
        ConfigError::Unavailable { .. } => unavailable(),
        ConfigError::Rejected { detail, .. } => WrapError::Rejected(detail),
        other => WrapError::Backend(other.to_string()),
    }
}

#[async_trait]
impl KeyWrapper for OpenBaoKeyWrapper {
    async fn wrap(&self, tenant: &Uuid, dek: &Dek) -> Result<Wrapped, WrapError> {
        let key_name = Self::transit_key_name(tenant);
        let plaintext = Secret::new(dek.expose_bytes().to_vec());
        match tokio::time::timeout(
            self.timeout,
            self.source.transit_encrypt(&key_name, &plaintext),
        )
        .await
        {
            Ok(Ok(ciphertext)) => Ok(Wrapped::new(ciphertext)),
            Ok(Err(error)) => Err(classify_config_error(error)),
            Err(_) => Err(unavailable()),
        }
    }

    async fn unwrap(&self, tenant: &Uuid, wrapped: &Wrapped) -> Result<Dek, WrapError> {
        let key_name = Self::transit_key_name(tenant);
        match tokio::time::timeout(
            self.timeout,
            self.source.transit_decrypt(&key_name, wrapped.as_str()),
        )
        .await
        {
            Ok(Ok(secret)) => Dek::from_secret_bytes(secret).map_err(|error| {
                WrapError::Backend(format!("unwrapped DEK is not a valid AES-256 key: {error}"))
            }),
            Ok(Err(error)) => Err(classify_config_error(error)),
            Err(_) => Err(unavailable()),
        }
    }
}
