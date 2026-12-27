//! Permission scope: Valkey → local LRU 60 s → Identity, invalidated by
//! `identity.permissions_changed` (plan §5.12; SAD §7.4.3, §14.3; `ATH-11`).
//!
//! RED phase: public contracts and compiling stubs only
//! (`// TODO(PF-T14 green)`).

use std::collections::BTreeMap;
use std::fmt;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use tokio::task::JoinHandle;
use ums_cache::{LocalLru, ValkeyCache};
use uuid::Uuid;

use crate::error::ScopeError;

/// Pub/Sub channel for permission-scope invalidation (`SAD §14.3`).
pub const PERMISSION_CHANGED_CHANNEL: &str = "identity.permissions_changed";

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
            env: "ucs".to_string(),
            tasks: Mutex::new(Vec::new()),
        }
    }

    /// Invalidate one user's cached scope in the local LRU and in Valkey.
    pub async fn invalidate(&self, tenant: &Uuid, user: &Uuid) {
        let _ = (self.cache.as_ref(), tenant, user, &self.identity);
    }

    /// Start the Pub/Sub listener that invalidates the local LRU and Valkey on
    /// `identity.permissions_changed` (`SAD §14.3`).
    pub async fn start_invalidation(
        self: &Arc<Self>,
        pubsub_url: String,
        channel: String,
    ) -> Result<(), ScopeError> {
        let _ = (pubsub_url, channel);
        Err(ScopeError::NotImplemented(
            "CachedPermissionScopeSource::start_invalidation",
        ))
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
        let _ = (
            &self.identity,
            &self.cache,
            &self.lru,
            &self.env,
            tenant,
            user,
        );
        Err(ScopeError::NotImplemented(
            "CachedPermissionScopeSource::scope",
        ))
    }
}

/// The 60 s local permission-scope TTL (`SAD §7.4.1`).
pub const PERMISSION_SCOPE_TTL: Duration = Duration::from_secs(60);
