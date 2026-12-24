//! `KeyWrapper` port and the OpenBao Transit adapter (SAD §15.4; plan §5.8;
//! `DEC-PF-15`, `ADR-51`).

use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use ums_config::OpenBaoSource;
use ums_crypto::Dek;
use uuid::Uuid;

use crate::error::WrapError;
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

#[async_trait]
impl KeyWrapper for OpenBaoKeyWrapper {
    async fn wrap(&self, _tenant: &Uuid, _dek: &Dek) -> Result<Wrapped, WrapError> {
        // TODO(PF-T15 green): transit_encrypt on `transit_key_name(tenant)` with
        // `self.timeout`, classifying outage as `WrapError::Unavailable { 1 }`
        // and a rejected/destroyed key as `WrapError::Rejected`.
        Err(WrapError::Backend(
            "not implemented: PF-T15 green".to_string(),
        ))
    }

    async fn unwrap(&self, _tenant: &Uuid, _wrapped: &Wrapped) -> Result<Dek, WrapError> {
        // TODO(PF-T15 green): transit_decrypt on `transit_key_name(tenant)` with
        // `self.timeout`, classifying outage as `WrapError::Unavailable { 1 }`
        // and a rejected/destroyed key as `WrapError::Rejected`.
        Err(WrapError::Backend(
            "not implemented: PF-T15 green".to_string(),
        ))
    }
}
