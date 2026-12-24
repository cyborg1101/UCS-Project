//! `ObjectStore` port and the S3 adapter (ADR-32, ADR-45; plan §5.8).
//!
//! Every `ObjectStore` operation must call `ums_db::assert_outside_tx` first
//! (`P-05`, plan §5.8 line 698; `OBJ-05`).

use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;

use crate::bucket::Bucket;
use crate::error::StoreError;
use crate::key::Key;
use crate::sealed::{Sealed, Url};
use crate::wrapper::KeyWrapper;

/// Maximum presigned URL lifetime (SAD §18.7: presigned uploads valid for
/// 5 minutes).
pub const PRESIGN_MAX_TTL: Duration = Duration::from_secs(300);

/// The S3 interface used by modules (ADR-32).
#[async_trait]
pub trait ObjectStore: Send + Sync {
    /// Store an already-sealed object envelope.
    async fn put(&self, bucket: &Bucket, key: &Key, body: &Sealed) -> Result<(), StoreError>;

    /// Fetch a stored object envelope.
    async fn get(&self, bucket: &Bucket, key: &Key) -> Result<Sealed, StoreError>;

    /// Create a presigned GET URL. Allowed only for unencrypted buckets
    /// (`DEC-PF-17`).
    async fn presign_get(
        &self,
        bucket: &Bucket,
        key: &Key,
        ttl: Duration,
    ) -> Result<Url, StoreError>;

    /// Create a presigned PUT URL. Allowed only for unencrypted buckets
    /// (`DEC-PF-17`).
    async fn presign_put(
        &self,
        bucket: &Bucket,
        key: &Key,
        ttl: Duration,
    ) -> Result<Url, StoreError>;
}

/// The `aws-sdk-s3` adapter (ADR-45).
#[derive(Debug)]
pub struct S3ObjectStore;

impl S3ObjectStore {
    /// Build an S3 adapter for `endpoint` with static credentials and
    /// path-style addressing.
    ///
    /// # Errors
    /// Returns a classified [`StoreError`] when the client configuration is
    /// invalid.
    pub fn new(
        _endpoint: &str,
        _region: &str,
        _access_key: &str,
        _secret_key: &str,
        _wrapper: Arc<dyn KeyWrapper>,
        _timeout: Duration,
    ) -> Result<Self, StoreError> {
        // TODO(PF-T15 green): build the aws-sdk-s3 client with path-style
        // addressing, static credentials and the configured timeout.
        Ok(Self)
    }
}

#[async_trait]
impl ObjectStore for S3ObjectStore {
    async fn put(&self, _bucket: &Bucket, _key: &Key, _body: &Sealed) -> Result<(), StoreError> {
        // TODO(PF-T15 green): ums_db::assert_outside_tx("object-store:put") first;
        // reject presign-less encrypted writes without an envelope; upload the
        // envelope bytes to S3 with SSE disabled.
        Err(StoreError::Backend(
            "not implemented: PF-T15 green".to_string(),
        ))
    }

    async fn get(&self, _bucket: &Bucket, _key: &Key) -> Result<Sealed, StoreError> {
        // TODO(PF-T15 green): ums_db::assert_outside_tx("object-store:get") first;
        // download the object and decode the envelope.
        Err(StoreError::Backend(
            "not implemented: PF-T15 green".to_string(),
        ))
    }

    async fn presign_get(
        &self,
        _bucket: &Bucket,
        _key: &Key,
        _ttl: Duration,
    ) -> Result<Url, StoreError> {
        // TODO(PF-T15 green): ums_db::assert_outside_tx("object-store:presign_get")
        // first; reject encrypted buckets (`DEC-PF-17`); validate TTL; presign.
        Err(StoreError::Backend(
            "not implemented: PF-T15 green".to_string(),
        ))
    }

    async fn presign_put(
        &self,
        _bucket: &Bucket,
        _key: &Key,
        _ttl: Duration,
    ) -> Result<Url, StoreError> {
        // TODO(PF-T15 green): ums_db::assert_outside_tx("object-store:presign_put")
        // first; reject encrypted buckets (`DEC-PF-17`); validate TTL; presign.
        Err(StoreError::Backend(
            "not implemented: PF-T15 green".to_string(),
        ))
    }
}
