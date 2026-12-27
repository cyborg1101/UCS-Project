//! DPoP `jti` single-use store: Valkey first, then `identity.dpop_jti_used`
//! (plan §5.12; SAD §15.1, §14.4; `ATH-03`, `ATH-08`).
//!
//! RED phase: public contracts and compiling stubs only
//! (`// TODO(PF-T14 green)`).

use std::fmt;
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use ums_cache::ValkeyCache;
use ums_db::ModulePool;

use crate::clock::AuthnClock;
use crate::error::JtiError;

/// Default `jti` retention (SAD §15.1: cleaned up after 10 minutes).
pub const DPOP_JTI_TTL: Duration = Duration::from_secs(600);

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
        let _ = (
            self.cache.as_ref(),
            &self.pool,
            &self.clock,
            tenant,
            jti,
            ttl,
        );
        Err(JtiError::NotImplemented("DpopJtiStore::first_use"))
    }
}
