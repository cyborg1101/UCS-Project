//! `Anchorer` — hourly WORM anchor to the `audit-anchor` bucket through
//! `ObjectStore` (`AUD-07`, plan §5.10; SAD v3.2 §15.5, §18.7; `DEC-PF-17`).
//!
//! The anchor carries each tenant's latest chained hash. The bucket is
//! encrypted (presigned URLs are rejected on it), so the payload is sealed
//! with the tenant DEK/KEK through `ums-object-store` before it reaches S3.
//! The production WORM storage product remains open under `SAD-OI-23`.

use std::fmt;
use std::sync::Arc;
use std::time::Duration;

use chrono::{DateTime, SecondsFormat, Utc};
use serde::{Deserialize, Serialize};
use ums_db::ModulePool;
use ums_object_store::{Bucket, KeyWrapper, ObjectStore};
use uuid::Uuid;

use crate::AuditError;

/// Default bucket for audit anchors (SAD v3.2 §18.7, §15.5).
pub const DEFAULT_ANCHOR_BUCKET: &str = "audit-anchor";

/// Anchor cadence required by SAD v3.2 §15.5 (hourly).
pub const ANCHOR_INTERVAL: Duration = Duration::from_secs(3600);

/// Anchor payload schema identifier.
pub const ANCHOR_SCHEMA: &str = "ucs.audit-anchor/1";

/// Anchor content stored in the object body.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AnchorPayload {
    /// Payload schema version.
    pub schema: String,
    /// Tenant whose chain tip is anchored.
    pub tenant_id: Uuid,
    /// Latest chained position for the tenant.
    pub chain_pos: i64,
    /// Hex-encoded latest `entry_hash`.
    pub entry_hash_hex: String,
    /// Time the anchor was written (RFC 3339 UTC).
    pub anchored_at: String,
}

/// Result of writing one tenant anchor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnchorReport {
    /// Bucket the anchor was written to.
    pub bucket: String,
    /// Object key inside the bucket.
    pub key: String,
    /// Latest chained position carried by the anchor.
    pub chain_pos: i64,
    /// Hex-encoded latest hash carried by the anchor.
    pub entry_hash_hex: String,
    /// Payload length in bytes before sealing.
    pub payload_bytes: usize,
}

/// WORM anchor writer over `ObjectStore` + `KeyWrapper`.
pub struct Anchorer {
    reader_pool: ModulePool,
    store: Arc<dyn ObjectStore>,
    wrapper: Arc<dyn KeyWrapper>,
    bucket: Bucket,
}

impl fmt::Debug for Anchorer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Anchorer")
            .field("bucket", &self.bucket.name())
            .field("reader_module", &self.reader_pool.module())
            .finish_non_exhaustive()
    }
}

impl Anchorer {
    /// Build an anchorer over an `audit_reader` pool, an S3 object store and
    /// the tenant key wrapper.
    ///
    /// # Errors
    /// Returns [`AuditError::Store`] when the bucket name is rejected.
    pub fn new(
        reader_pool: ModulePool,
        store: Arc<dyn ObjectStore>,
        wrapper: Arc<dyn KeyWrapper>,
    ) -> Result<Self, AuditError> {
        let bucket = Bucket::encrypted(DEFAULT_ANCHOR_BUCKET)?;
        Ok(Self {
            reader_pool,
            store,
            wrapper,
            bucket,
        })
    }

    /// Bucket used for anchors.
    #[must_use]
    pub fn bucket(&self) -> &Bucket {
        &self.bucket
    }

    /// Build the object key for one tenant anchor (`anchors/{tenant}/{utc}.json`).
    #[must_use]
    pub fn anchor_key(tenant: &Uuid, at: DateTime<Utc>) -> String {
        format!(
            "anchors/{tenant}/{}.json",
            at.to_rfc3339_opts(SecondsFormat::Secs, true)
        )
    }

    /// AAD bound to the anchor envelope (`{tenant}:{bucket}:{key}`).
    #[must_use]
    pub fn anchor_aad(tenant: &Uuid, bucket: &Bucket, key: &str) -> Vec<u8> {
        format!("{tenant}:{}:{key}", bucket.name()).into_bytes()
    }

    /// Anchor the latest chained hash for `tenant` at `at`.
    ///
    /// # Errors
    /// Returns [`AuditError::InvalidEntry`] when the tenant has no chained
    /// entry yet, and [`AuditError::Db`] or [`AuditError::Store`] when
    /// reading the tip or writing the anchor fails.
    pub async fn anchor_tenant(
        &self,
        tenant: Uuid,
        at: DateTime<Utc>,
    ) -> Result<AnchorReport, AuditError> {
        let _ = (&self.reader_pool, &self.store, &self.wrapper, tenant, at);
        // RED STUB (PF-T11): contract only.
        Err(AuditError::Db(
            "audit anchorer is not implemented yet (PF-T11 red)".to_string(),
        ))
    }
}
