//! `ObjectStore` port and the S3 adapter (ADR-32, ADR-45; plan §5.8).
//!
//! Every `ObjectStore` operation calls `ums_db::assert_outside_tx` first
//! (`P-05`, plan §5.8 line 698; `OBJ-05`).

use std::fmt;
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use aws_sdk_s3::config::{
    BehaviorVersion, Credentials, Region, RequestChecksumCalculation, ResponseChecksumValidation,
};
use aws_sdk_s3::presigning::PresigningConfig;
use aws_sdk_s3::primitives::ByteStream;
use aws_sdk_s3::Client;

use crate::bucket::Bucket;
use crate::error::{StoreError, WRAP_RETRY_AFTER_SECONDS};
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
pub struct S3ObjectStore {
    client: Client,
    timeout: Duration,
    // Kept for callers that build the store with its key wrapper; put/get
    // operate on already-sealed envelopes and presigning never encrypts.
    _wrapper: Arc<dyn KeyWrapper>,
}

impl fmt::Debug for S3ObjectStore {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("S3ObjectStore")
            .field("timeout", &self.timeout)
            .finish_non_exhaustive()
    }
}

fn unavailable() -> StoreError {
    StoreError::Unavailable {
        retry_after_seconds: WRAP_RETRY_AFTER_SECONDS,
    }
}

fn validate_presign(bucket: &Bucket, ttl: Duration) -> Result<(), StoreError> {
    if bucket.is_encrypted() {
        return Err(StoreError::Unsupported(
            "presigned URLs are not allowed for DEK-encrypted buckets (DEC-PF-17)".to_string(),
        ));
    }
    if ttl.is_zero() || ttl > PRESIGN_MAX_TTL {
        return Err(StoreError::Rejected(format!(
            "presigned URL TTL must be between 1 s and {} s",
            PRESIGN_MAX_TTL.as_secs()
        )));
    }
    Ok(())
}

impl S3ObjectStore {
    /// Build an S3 adapter for `endpoint` with static credentials and
    /// path-style addressing.
    ///
    /// # Errors
    /// Returns a classified [`StoreError`] when the client configuration is
    /// invalid.
    pub fn new(
        endpoint: &str,
        region: &str,
        access_key: &str,
        secret_key: &str,
        wrapper: Arc<dyn KeyWrapper>,
        timeout: Duration,
    ) -> Result<Self, StoreError> {
        if endpoint.trim().is_empty() || region.trim().is_empty() {
            return Err(StoreError::Rejected(
                "S3 endpoint and region must not be empty".to_string(),
            ));
        }
        let credentials = Credentials::new(access_key, secret_key, None, None, "ucs-object-store");
        let config = aws_sdk_s3::config::Builder::new()
            .behavior_version(BehaviorVersion::latest())
            .region(Region::new(region.to_string()))
            .credentials_provider(credentials)
            .endpoint_url(endpoint)
            .force_path_style(true)
            // S3-compatible stores may reject the optional default checksum
            // headers/query parameters; only send them when required.
            .request_checksum_calculation(RequestChecksumCalculation::WhenRequired)
            .response_checksum_validation(ResponseChecksumValidation::WhenRequired)
            .build();
        Ok(Self {
            client: Client::from_conf(config),
            timeout,
            _wrapper: wrapper,
        })
    }
}

#[async_trait]
impl ObjectStore for S3ObjectStore {
    async fn put(&self, bucket: &Bucket, key: &Key, body: &Sealed) -> Result<(), StoreError> {
        ums_db::assert_outside_tx("object-store:put");
        let bytes = body.to_bytes()?;
        let request = self
            .client
            .put_object()
            .bucket(bucket.name())
            .key(key.as_str())
            .body(ByteStream::from(bytes));
        match tokio::time::timeout(self.timeout, request.send()).await {
            Ok(Ok(_)) => Ok(()),
            Ok(Err(error)) => Err(classify_service_error(&error.to_string())),
            Err(_) => Err(unavailable()),
        }
    }

    async fn get(&self, bucket: &Bucket, key: &Key) -> Result<Sealed, StoreError> {
        ums_db::assert_outside_tx("object-store:get");
        let request = self
            .client
            .get_object()
            .bucket(bucket.name())
            .key(key.as_str());
        let output = match tokio::time::timeout(self.timeout, request.send()).await {
            Ok(Ok(output)) => output,
            Ok(Err(error)) => {
                if error
                    .as_service_error()
                    .is_some_and(|service| service.is_no_such_key())
                {
                    return Err(StoreError::NotFound);
                }
                return Err(classify_service_error(&error.to_string()));
            }
            Err(_) => return Err(unavailable()),
        };
        let bytes = match tokio::time::timeout(self.timeout, output.body.collect()).await {
            Ok(Ok(body)) => body.into_bytes(),
            Ok(Err(_)) | Err(_) => return Err(unavailable()),
        };
        Sealed::from_bytes(&bytes)
    }

    async fn presign_get(
        &self,
        bucket: &Bucket,
        key: &Key,
        ttl: Duration,
    ) -> Result<Url, StoreError> {
        ums_db::assert_outside_tx("object-store:presign_get");
        validate_presign(bucket, ttl)?;
        let config = presigning_config(ttl)?;
        let presigned = self
            .client
            .get_object()
            .bucket(bucket.name())
            .key(key.as_str())
            .customize()
            .presigned(config);
        match tokio::time::timeout(self.timeout, presigned).await {
            Ok(Ok(request)) => Ok(Url::new(request.uri())),
            Ok(Err(error)) => Err(classify_service_error(&error.to_string())),
            Err(_) => Err(unavailable()),
        }
    }

    async fn presign_put(
        &self,
        bucket: &Bucket,
        key: &Key,
        ttl: Duration,
    ) -> Result<Url, StoreError> {
        ums_db::assert_outside_tx("object-store:presign_put");
        validate_presign(bucket, ttl)?;
        let config = presigning_config(ttl)?;
        let presigned = self
            .client
            .put_object()
            .bucket(bucket.name())
            .key(key.as_str())
            .customize()
            .presigned(config);
        match tokio::time::timeout(self.timeout, presigned).await {
            Ok(Ok(request)) => Ok(Url::new(request.uri())),
            Ok(Err(error)) => Err(classify_service_error(&error.to_string())),
            Err(_) => Err(unavailable()),
        }
    }
}

fn presigning_config(ttl: Duration) -> Result<PresigningConfig, StoreError> {
    PresigningConfig::expires_in(ttl)
        .map_err(|error| StoreError::Rejected(format!("invalid presigning TTL: {error}")))
}

fn classify_service_error(detail: &str) -> StoreError {
    // Missing bucket/object is a client rejection; transient transport errors
    // surface as Unavailable with the DEC-PF-15 working Retry-After value.
    if detail.contains("NoSuchKey") || detail.contains("NoSuchBucket") {
        StoreError::NotFound
    } else if detail.contains("AccessDenied") || detail.contains("InvalidRequest") {
        StoreError::Rejected(detail.to_string())
    } else {
        StoreError::Unavailable {
            retry_after_seconds: WRAP_RETRY_AFTER_SECONDS,
        }
    }
}
