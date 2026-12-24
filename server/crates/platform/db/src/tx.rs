//! Tenant transaction boundary: `tenant_tx`, `TxContext`, `TenantTx` and
//! transaction-level lock helpers (PF-T08, SAD v3.2 §11.3, §12.3, §13.2–13.3).
//!
//! RED stub: the public surface exists so the acceptance tests compile; the
//! transaction boundary, settings, rollback and lock helpers are not
//! implemented yet.

use std::fmt;

use ums_problem::CorrelationId;
use uuid::Uuid;

use crate::{DbError, ModulePool, TxProfile};

/// Explicit request/background context for one tenant transaction (SAD §7.4.3).
#[derive(Debug, Clone)]
pub struct TxContext {
    /// Tenant the transaction is scoped to.
    pub tenant_id: Uuid,
    /// Acting user, when the transaction is user-initiated.
    pub user_id: Option<Uuid>,
    /// Correlation id propagated to `app.correlation_id`.
    pub correlation_id: CorrelationId,
    /// Transaction profile controlling the local timeouts.
    pub profile: TxProfile,
}

/// Handle to the active tenant transaction handed to the `tenant_tx` closure.
pub struct TenantTx {
    tenant_id: Uuid,
    profile: TxProfile,
}

impl fmt::Debug for TenantTx {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TenantTx")
            .field("tenant_id", &self.tenant_id)
            .field("profile", &self.profile)
            .finish_non_exhaustive()
    }
}

/// Run `f` inside a tenant transaction on `pool` with `ctx`.
///
/// RED stub: returns `QueryFailed` without opening a transaction.
pub async fn tenant_tx<F, T>(_pool: &ModulePool, _ctx: &TxContext, _f: F) -> Result<T, DbError>
where
    F: for<'t> AsyncFnOnce(&'t mut TenantTx) -> Result<T, DbError>,
{
    Err(DbError::QueryFailed)
}

impl TenantTx {
    /// Tenant id this transaction was opened for.
    #[must_use]
    pub fn tenant_id(&self) -> Uuid {
        self.tenant_id
    }

    /// Profile the transaction was opened with.
    #[must_use]
    pub fn profile(&self) -> TxProfile {
        self.profile
    }

    /// Execute a simple statement inside the transaction.
    pub async fn execute(&mut self, _sql: &str) -> Result<u64, DbError> {
        Err(DbError::QueryFailed)
    }

    /// Execute a statement with text parameters inside the transaction.
    pub async fn execute_with(&mut self, _sql: &str, _binds: &[&str]) -> Result<u64, DbError> {
        Err(DbError::QueryFailed)
    }

    /// Run a scalar `bigint` query inside the transaction.
    pub async fn query_scalar_i64(&mut self, _sql: &str) -> Result<i64, DbError> {
        Err(DbError::QueryFailed)
    }

    /// Run a scalar `bigint` query with text parameters.
    pub async fn query_scalar_i64_with(
        &mut self,
        _sql: &str,
        _binds: &[&str],
    ) -> Result<i64, DbError> {
        Err(DbError::QueryFailed)
    }

    /// Run a nullable scalar `bigint` query with text parameters.
    pub async fn query_scalar_opt_i64_with(
        &mut self,
        _sql: &str,
        _binds: &[&str],
    ) -> Result<Option<i64>, DbError> {
        Err(DbError::QueryFailed)
    }

    /// Run a scalar `boolean` query with text parameters.
    pub async fn query_scalar_bool_with(
        &mut self,
        _sql: &str,
        _binds: &[&str],
    ) -> Result<bool, DbError> {
        Err(DbError::QueryFailed)
    }

    /// Run a scalar `boolean` query inside the transaction.
    pub async fn query_scalar_bool(&mut self, _sql: &str) -> Result<bool, DbError> {
        Err(DbError::QueryFailed)
    }

    /// Run a nullable scalar `text` query inside the transaction.
    pub async fn query_scalar_text(&mut self, _sql: &str) -> Result<Option<String>, DbError> {
        Err(DbError::QueryFailed)
    }

    /// Take a transaction-scoped advisory lock, waiting for it (A§13.2).
    pub async fn advisory_xact_lock(&mut self, _key: i64) -> Result<(), DbError> {
        Err(DbError::QueryFailed)
    }

    /// Try to take a transaction-scoped advisory lock without waiting.
    pub async fn try_advisory_xact_lock(&mut self, _key: i64) -> Result<bool, DbError> {
        Err(DbError::QueryFailed)
    }
}
