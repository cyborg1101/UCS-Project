//! Permission scope: Valkey → local LRU 60 s → Identity, invalidated by
//! `identity.permissions_changed` (plan §5.12; SAD §7.4.3, §14.3; `ATH-11`).

use std::collections::BTreeMap;
use std::fmt;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use async_trait::async_trait;
use futures_util::StreamExt as _;
use serde::{Deserialize, Serialize};
use tokio::task::JoinHandle;
use ums_cache::{Cache, CacheKey, LocalLru, Ttl, ValkeyCache};
use uuid::Uuid;

use crate::error::ScopeError;

/// Pub/Sub channel for permission-scope invalidation (`SAD §14.3`).
pub const PERMISSION_CHANGED_CHANNEL: &str = "identity.permissions_changed";

const CACHE_ENV: &str = "ucs";
const CACHE_MODULE: &str = "identity";
const CACHE_ENTITY: &str = "permission_scope";
const PUBSUB_OPERATION_TIMEOUT: Duration = Duration::from_secs(5);
const PUBSUB_RECONNECT_BACKOFF: Duration = Duration::from_millis(500);
const PUBSUB_MAX_BACKOFF: Duration = Duration::from_secs(5);

/// One permission level in a permission scope.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PermissionLevel {
    /// No access.
    None,
    /// Read access.
    Read,
    /// Read and write access.
    ReadWrite,
}

/// A user's permission scope: module/feature key → permission level
/// (`SAD §7.4.3` example: `{"finance": "READ_WRITE", "exams": "NONE"}`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(transparent)]
pub struct PermissionScope(pub BTreeMap<String, PermissionLevel>);

impl PermissionScope {
    /// Build a scope from `(key, level)` pairs.
    #[must_use]
    pub fn new(entries: impl IntoIterator<Item = (String, PermissionLevel)>) -> Self {
        Self(entries.into_iter().collect())
    }

    /// The level for `key`, if present.
    #[must_use]
    pub fn get(&self, key: &str) -> Option<PermissionLevel> {
        self.0.get(key).copied()
    }

    /// The underlying entries.
    #[must_use]
    pub fn entries(&self) -> &BTreeMap<String, PermissionLevel> {
        &self.0
    }

    /// Insert one entry.
    pub fn insert(&mut self, key: impl Into<String>, level: PermissionLevel) {
        self.0.insert(key.into(), level);
    }
}

/// The permission-scope port.
#[async_trait]
pub trait PermissionScopeSource: Send + Sync {
    /// The permission scope of `user` in `tenant`.
    async fn scope(&self, tenant: &Uuid, user: &Uuid) -> Result<PermissionScope, ScopeError>;
}

/// The Identity interface port (P1 implements it against
/// `identity.permission_matrix`).
#[async_trait]
pub trait IdentityScopeBackend: Send + Sync {
    /// Load the authoritative scope from Identity.
    async fn load_scope(&self, tenant: &Uuid, user: &Uuid) -> Result<PermissionScope, ScopeError>;
}

fn lru_key(tenant: &Uuid, user: &Uuid) -> String {
    format!("{tenant}:{user}")
}

fn cache_key(env: &str, tenant: &Uuid, user: &Uuid) -> Result<CacheKey, ScopeError> {
    CacheKey::new(
        env,
        CACHE_MODULE,
        &tenant.to_string(),
        CACHE_ENTITY,
        &user.to_string(),
        1,
    )
    .map_err(|error| ScopeError::Unavailable(error.to_string()))
}

async fn subscribe(pubsub_url: &str, channel: &str) -> Result<redis::aio::PubSub, ScopeError> {
    let client = redis::Client::open(pubsub_url)
        .map_err(|error| ScopeError::Unavailable(format!("invalid Valkey URL: {error}")))?;
    let mut pubsub = tokio::time::timeout(PUBSUB_OPERATION_TIMEOUT, client.get_async_pubsub())
        .await
        .map_err(|_| ScopeError::Unavailable("Valkey Pub/Sub connect timed out".to_string()))?
        .map_err(|error| ScopeError::Unavailable(error.to_string()))?;
    tokio::time::timeout(PUBSUB_OPERATION_TIMEOUT, pubsub.subscribe(channel))
        .await
        .map_err(|_| ScopeError::Unavailable("Valkey Pub/Sub subscribe timed out".to_string()))?
        .map_err(|error| ScopeError::Unavailable(error.to_string()))?;
    Ok(pubsub)
}

/// `(tenant_id, user_id)` from an `identity.permissions_changed` payload.
fn invalidation_targets(payload: &str) -> Vec<(Uuid, Uuid)> {
    #[derive(Deserialize)]
    struct Single {
        tenant_id: Option<Uuid>,
        user_id: Option<Uuid>,
    }
    if let Ok(single) = serde_json::from_str::<Single>(payload) {
        if let (Some(tenant), Some(user)) = (single.tenant_id, single.user_id) {
            return vec![(tenant, user)];
        }
    }
    if let Ok(list) = serde_json::from_str::<Vec<Single>>(payload) {
        return list
            .into_iter()
            .filter_map(|item| match (item.tenant_id, item.user_id) {
                (Some(tenant), Some(user)) => Some((tenant, user)),
                _ => None,
            })
            .collect();
    }
    Vec::new()
}

/// Cached permission-scope source: Valkey → local LRU (60 s) → Identity.
pub struct CachedPermissionScopeSource {
    identity: Arc<dyn IdentityScopeBackend>,
    cache: Option<Arc<ValkeyCache>>,
    lru: Arc<LocalLru>,
    env: String,
    tasks: Mutex<Vec<JoinHandle<()>>>,
}

impl fmt::Debug for CachedPermissionScopeSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CachedPermissionScopeSource")
            .field("env", &self.env)
            .field("has_cache", &self.cache.is_some())
            .finish_non_exhaustive()
    }
}

impl CachedPermissionScopeSource {
    /// Build the cached scope source over `identity`, the optional Valkey
    /// cache and the 60 s local LRU.
    #[must_use]
    pub fn new(
        identity: Arc<dyn IdentityScopeBackend>,
        cache: Option<Arc<ValkeyCache>>,
        lru: Arc<LocalLru>,
    ) -> Self {
        Self {
            identity,
            cache,
            lru,
            env: CACHE_ENV.to_string(),
            tasks: Mutex::new(Vec::new()),
        }
    }

    /// Invalidate one user's cached scope in the local LRU and in Valkey.
    pub async fn invalidate(&self, tenant: &Uuid, user: &Uuid) {
        self.lru.remove(&lru_key(tenant, user));
        if let Some(cache) = self.cache.as_ref() {
            match cache_key(&self.env, tenant, user) {
                Ok(key) => {
                    if let Err(error) = cache.delete(&key).await {
                        tracing::warn!(
                            %error,
                            "Valkey permission_scope invalidation failed; local entry cleared"
                        );
                    }
                }
                Err(error) => {
                    tracing::warn!(%error, "could not build permission_scope cache key");
                }
            }
        }
    }

    /// Start the Pub/Sub listener that invalidates the local LRU and Valkey on
    /// `identity.permissions_changed` (`SAD §14.3`).
    pub async fn start_invalidation(
        self: &Arc<Self>,
        pubsub_url: String,
        channel: String,
    ) -> Result<(), ScopeError> {
        redis::Client::open(pubsub_url.as_str())
            .map_err(|error| ScopeError::Unavailable(format!("invalid Valkey URL: {error}")))?;
        self.shutdown().await;

        let initial = match subscribe(&pubsub_url, &channel).await {
            Ok(pubsub) => Some(pubsub),
            Err(error) => {
                tracing::warn!(
                    %error,
                    "permission_scope invalidation subscription failed; retrying in background"
                );
                None
            }
        };
        let weak = Arc::downgrade(self);
        let task = tokio::spawn(async move {
            let mut backoff = PUBSUB_RECONNECT_BACKOFF;
            let mut pending = initial;
            loop {
                let mut pubsub = match pending.take() {
                    Some(pubsub) => pubsub,
                    None => match subscribe(&pubsub_url, &channel).await {
                        Ok(pubsub) => pubsub,
                        Err(error) => {
                            tracing::warn!(
                                %error,
                                "permission_scope invalidation subscribe failed; retrying"
                            );
                            tokio::time::sleep(backoff).await;
                            backoff = backoff.saturating_mul(2).min(PUBSUB_MAX_BACKOFF);
                            continue;
                        }
                    },
                };
                backoff = PUBSUB_RECONNECT_BACKOFF;
                let mut messages = pubsub.on_message();
                while let Some(message) = messages.next().await {
                    let Some(source) = weak.upgrade() else {
                        return;
                    };
                    match message.get_payload::<String>() {
                        Ok(payload) => {
                            let targets = invalidation_targets(&payload);
                            if targets.is_empty() {
                                tracing::warn!(
                                    "permission_scope invalidation payload carried no tenant/user pair"
                                );
                            }
                            for (tenant, user) in targets {
                                source.invalidate(&tenant, &user).await;
                            }
                        }
                        Err(error) => {
                            tracing::warn!(
                                %error,
                                "permission_scope invalidation payload was not a string"
                            );
                        }
                    }
                }
                tracing::warn!("permission_scope invalidation stream ended; reconnecting");
                tokio::time::sleep(backoff).await;
            }
        });

        let mut tasks = self.tasks.lock().unwrap_or_else(PoisonError::into_inner);
        tasks.push(task);
        Ok(())
    }

    /// Stop the background listener started by
    /// [`CachedPermissionScopeSource::start_invalidation`].
    pub async fn shutdown(&self) {
        let handles: Vec<JoinHandle<()>> = match self.tasks.lock() {
            Ok(mut tasks) => tasks.drain(..).collect(),
            Err(poisoned) => poisoned.into_inner().drain(..).collect(),
        };
        for handle in &handles {
            handle.abort();
        }
        for handle in handles {
            let _ = handle.await;
        }
    }
}

#[async_trait]
impl PermissionScopeSource for CachedPermissionScopeSource {
    async fn scope(&self, tenant: &Uuid, user: &Uuid) -> Result<PermissionScope, ScopeError> {
        let key = lru_key(tenant, user);
        if let Some(bytes) = self.lru.get(&key) {
            match serde_json::from_slice::<PermissionScope>(&bytes) {
                Ok(scope) => return Ok(scope),
                Err(error) => {
                    tracing::warn!(%error, "local permission_scope entry is corrupt; reloading");
                    self.lru.remove(&key);
                }
            }
        }

        if let Some(cache) = self.cache.as_ref() {
            match cache_key(&self.env, tenant, user) {
                Ok(cache_key) => match cache.get(&cache_key).await {
                    Ok(Some(bytes)) => match serde_json::from_slice::<PermissionScope>(&bytes) {
                        Ok(scope) => {
                            self.lru.insert(&key, bytes, PERMISSION_SCOPE_TTL);
                            return Ok(scope);
                        }
                        Err(error) => {
                            tracing::warn!(
                                %error,
                                "Valkey permission_scope entry is corrupt; reloading from Identity"
                            );
                            if let Err(error) = cache.delete(&cache_key).await {
                                tracing::warn!(%error, "could not delete corrupt permission_scope key");
                            }
                        }
                    },
                    Ok(None) => {}
                    Err(error) => {
                        tracing::warn!(
                            %error,
                            "Valkey permission_scope read failed; loading from Identity"
                        );
                    }
                },
                Err(error) => {
                    tracing::warn!(%error, "could not build permission_scope cache key");
                }
            }
        }

        let scope = self.identity.load_scope(tenant, user).await?;
        match serde_json::to_vec(&scope) {
            Ok(bytes) => {
                self.lru.insert(&key, bytes.clone(), PERMISSION_SCOPE_TTL);
                if let Some(cache) = self.cache.as_ref() {
                    if let Ok(cache_key) = cache_key(&self.env, tenant, user) {
                        match Ttl::new(PERMISSION_SCOPE_TTL) {
                            Ok(ttl) => {
                                if let Err(error) = cache.set(&cache_key, &bytes, ttl).await {
                                    tracing::warn!(
                                        %error,
                                        "Valkey permission_scope write failed; served from Identity"
                                    );
                                }
                            }
                            Err(error) => {
                                tracing::warn!(%error, "permission_scope TTL rejected");
                            }
                        }
                    }
                }
            }
            Err(error) => {
                tracing::warn!(%error, "permission_scope serialisation failed; not cached");
            }
        }
        Ok(scope)
    }
}

/// The 60 s local permission-scope TTL (`SAD §7.4.1`).
pub const PERMISSION_SCOPE_TTL: Duration = Duration::from_secs(60);
