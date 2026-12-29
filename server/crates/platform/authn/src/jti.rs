//! DPoP `jti` single-use store: Valkey first, then `identity.dpop_jti_used`
//! (plan §5.12; SAD §15.1, §14.4; `ATH-03`, `ATH-08`).

use std::fmt;
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use base64::Engine as _;
use sha2::{Digest, Sha256};
use ums_cache::{Cache, CacheKey, Ttl, ValkeyCache};
use ums_db::{tenant_tx, ModulePool, TenantTx, TxContext, TxProfile};
use ums_problem::CorrelationId;
use uuid::Uuid;

use crate::clock::AuthnClock;
use crate::error::JtiError;

/// Default `jti` retention (SAD §15.1: cleaned up after 10 minutes).
pub const DPOP_JTI_TTL: Duration = Duration::from_secs(600);

const CACHE_ENV: &str = "ucs";
const CACHE_MODULE: &str = "identity";
const CACHE_ENTITY: &str = "dpop_jti";

/// The single-use `jti` port.
#[async_trait]
pub trait JtiStore: Send + Sync {
    /// Record `jti` for `tenant`; `true` when this is its first use and
    /// `false` when it was already used within the retention window.
    async fn first_use(
        &self,
        tenant: &uuid::Uuid,
        jti: &str,
        ttl: Duration,
    ) -> Result<bool, JtiError>;
}

fn cache_key(tenant: &Uuid, jti: &str) -> Result<CacheKey, JtiError> {
    // The `jti` is client-chosen and may contain `:`, which `CacheKey` rejects;
    // the key segment is the hash of the value, never the raw value.
    let digest = Sha256::digest(jti.as_bytes());
    let id = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(digest);
    CacheKey::new(
        CACHE_ENV,
        CACHE_MODULE,
        &tenant.to_string(),
        CACHE_ENTITY,
        &id,
        1,
    )
    .map_err(|error| JtiError::Unavailable(error.to_string()))
}

/// Two-level `jti` store: Valkey (`SET NX EX`) as the first layer and the
/// `identity.dpop_jti_used` table (through `tenant_tx`) as the authoritative
/// layer when Valkey is unavailable.
pub struct DpopJtiStore {
    cache: Option<Arc<ValkeyCache>>,
    pool: Arc<ModulePool>,
    clock: Arc<dyn AuthnClock>,
}

impl fmt::Debug for DpopJtiStore {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DpopJtiStore")
            .field("has_cache", &self.cache.is_some())
            .finish_non_exhaustive()
    }
}

impl DpopJtiStore {
    /// Build the two-level store over `cache` (optional) and the Identity pool.
    #[must_use]
    pub fn new(
        cache: Option<Arc<ValkeyCache>>,
        pool: Arc<ModulePool>,
        clock: Arc<dyn AuthnClock>,
    ) -> Self {
        Self { cache, pool, clock }
    }
}

#[async_trait]
impl JtiStore for DpopJtiStore {
    async fn first_use(
        &self,
        tenant: &uuid::Uuid,
        jti: &str,
        ttl: Duration,
    ) -> Result<bool, JtiError> {
        if jti.is_empty() {
            return Err(JtiError::InvalidJti);
        }
        let ttl = Ttl::new(ttl).map_err(|error| JtiError::Unavailable(error.to_string()))?;

        if let Some(cache) = self.cache.as_ref() {
            let key = cache_key(tenant, jti)?;
            match cache.set_nx_ex(&key, b"1", ttl).await {
                Ok(first) => return Ok(first),
                Err(error) => {
                    tracing::warn!(
                        %error,
                        "Valkey jti store unavailable; falling back to PostgreSQL"
                    );
                }
            }
        }

        let ctx = TxContext {
            tenant_id: *tenant,
            user_id: None,
            correlation_id: CorrelationId::generate(),
            profile: TxProfile::Background,
        };
        let tenant_text = tenant.to_string();
        let used_at = self.clock.now().to_rfc3339();
        let inserted = tenant_tx(&self.pool, &ctx, async |tx: &mut TenantTx| {
            tx.execute_with(
                "INSERT INTO identity.dpop_jti_used (tenant_id, jti, used_at) \
                 VALUES ($1::text::uuid, $2, $3::text::timestamptz) \
                 ON CONFLICT (tenant_id, jti) DO NOTHING",
                &[&tenant_text, jti, &used_at],
            )
            .await
        })
        .await
        .map_err(|error| JtiError::Db(error.to_string()))?;
        Ok(inserted == 1)
    }
}
