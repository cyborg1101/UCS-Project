//! Tenant transaction boundary: `tenant_tx`, `TxContext`, `TenantTx` and
//! transaction-level lock helpers (PF-T08, SAD v3.2 §11.3, §12.3, §13.2–13.3).
//!
//! Binding behaviour:
//! * `set_config('app.tenant_id' / 'app.user_id' / 'app.correlation_id', ..., true)`
//!   is set inside the transaction only (never session-level `SET`);
//! * the P-05 task-local flag (`IN_TX`) is raised for the whole transaction
//!   future and lowered on every exit, including panic and cancellation;
//! * closure errors roll back, panics and dropped futures roll back through the
//!   `sqlx::Transaction` guard (the connection returns to the pool);
//! * only transaction-scoped advisory locks (`pg_advisory_xact_lock` /
//!   `pg_try_advisory_xact_lock`) are exposed (SAD §13.2).

use std::fmt;

use sqlx::Postgres;
use ums_problem::CorrelationId;
use uuid::Uuid;

use crate::guard::{InTxScope, IN_TX};
use crate::pool::map_sqlx_error;
use crate::{DbError, ModulePool, Tx, TxProfile};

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
    inner: Tx<'static>,
    tenant_id: Uuid,
    correlation_id: CorrelationId,
    profile: TxProfile,
}

impl fmt::Debug for TenantTx {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TenantTx")
            .field("tenant_id", &self.tenant_id)
            .field("correlation_id", &self.correlation_id)
            .field("profile", &self.profile)
            .finish_non_exhaustive()
    }
}

async fn set_local(
    inner: &mut sqlx::Transaction<'_, Postgres>,
    key: &str,
    value: &str,
) -> Result<(), DbError> {
    let sql = format!("SELECT set_config('{key}', $1, true)");
    sqlx::query(&sql)
        .bind(value)
        .execute(&mut **inner)
        .await
        .map_err(map_sqlx_error)?;
    Ok(())
}

/// Run `f` inside a tenant transaction on `pool` with `ctx`.
///
/// The closure runs with `app.tenant_id`, `app.user_id` and `app.correlation_id`
/// set transaction-locally, the `P-05` task-local flag raised, and the
/// `TxProfile` timeouts applied. A closure error rolls back; a commit failure
/// is returned as a classified `DbError`.
pub async fn tenant_tx<F, T>(pool: &ModulePool, ctx: &TxContext, f: F) -> Result<T, DbError>
where
    F: for<'t> AsyncFnOnce(&'t mut TenantTx) -> Result<T, DbError> + Send,
    T: Send,
{
    if crate::guard::in_transaction() {
        return Err(DbError::NestedTransaction);
    }

    let mut tx = pool.begin(ctx.profile).await?;
    set_local(&mut tx.inner, "app.tenant_id", &ctx.tenant_id.to_string()).await?;
    let user = ctx.user_id.map(|id| id.to_string()).unwrap_or_default();
    set_local(&mut tx.inner, "app.user_id", &user).await?;
    set_local(
        &mut tx.inner,
        "app.correlation_id",
        ctx.correlation_id.as_str(),
    )
    .await?;

    let handle = TenantTx {
        inner: tx,
        tenant_id: ctx.tenant_id,
        correlation_id: ctx.correlation_id.clone(),
        profile: ctx.profile,
    };

    IN_TX
        .scope((), async {
            let mut handle = handle;
            match f(&mut handle).await {
                Ok(value) => {
                    handle.inner.inner.commit().await.map_err(map_sqlx_error)?;
                    Ok(value)
                }
                Err(err) => {
                    // Surface the closure error; the transaction guard also rolls
                    // back on drop if this rollback itself fails.
                    let _ = handle.inner.inner.rollback().await;
                    Err(err)
                }
            }
        })
        .await
}

/// Run `f` inside one background-profile transaction on `pool` and commit on
/// success (rollback on error). No tenant GUC is set.
///
/// Platform transaction boundary for module crates (`DR-A6`, `PF-T16`) that
/// must operate without a tenant context: the Kernel timer's lease renewal +
/// `kernel.publish_due_jobs` transaction. The tenant-directory read does **not**
/// use this helper: `PgTenantDirectory` reads `tenancy.tenant` outside any
/// transaction through [`ModulePool::query_scalar_text`] (`SAD` §7.6). The same
/// nesting rule as [`tenant_tx`] applies.
///
/// # Errors
/// Returns [`DbError::NestedTransaction`] when called inside a transaction,
/// and the closure or database error otherwise.
pub async fn background_tx<F, T>(pool: &ModulePool, f: F) -> Result<T, DbError>
where
    F: for<'t> AsyncFnOnce(&'t mut Tx<'static>) -> Result<T, DbError> + Send,
    T: Send,
{
    if crate::guard::in_transaction() {
        return Err(DbError::NestedTransaction);
    }
    let mut tx = pool.begin(TxProfile::Background).await?;
    match f(&mut tx).await {
        Ok(value) => {
            tx.commit().await?;
            Ok(value)
        }
        Err(err) => {
            let _ = tx.rollback().await;
            Err(err)
        }
    }
}

/// Validate a savepoint name: a plain PostgreSQL identifier
/// (`[A-Za-z_][A-Za-z0-9_]*`, at most 63 bytes). Savepoint names are
/// interpolated into SQL text (PostgreSQL cannot bind an identifier), so the
/// public savepoint helpers refuse anything else.
fn check_savepoint_name(name: &str) -> Result<(), DbError> {
    let mut chars = name.chars();
    let valid = name.len() <= 63
        && chars
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_');
    if valid {
        Ok(())
    } else {
        Err(DbError::InvalidIdentifier(format!(
            "savepoint name {name:?} is not a plain identifier"
        )))
    }
}

impl TenantTx {
    /// Wrap an already-open transaction in a tenant handle (`PF-T13`
    /// consumer path: one batch transaction is opened once for the advisory
    /// lock and each event re-scopes it with [`TenantTx::rescope`]).
    ///
    /// Requires the [`InTxScope`] token produced by [`crate::in_tx_scope`] so
    /// the P-05 in-transaction flag is raised for the whole batch; the token
    /// cannot be constructed outside `ums-db`.
    #[must_use]
    pub fn from_tx(
        inner: Tx<'static>,
        tenant_id: Uuid,
        correlation_id: CorrelationId,
        _scope: &InTxScope,
    ) -> Self {
        let profile = inner.profile();
        Self {
            inner,
            tenant_id,
            correlation_id,
            profile,
        }
    }

    /// Re-scope the open transaction to an event's tenant context
    /// (SAD §12.3: "Events carry tenant_id, and the consumer sets the context
    /// from it"): sets `app.tenant_id`, `app.correlation_id` and an empty
    /// `app.user_id` transaction-locally and updates the handle.
    ///
    /// # Errors
    /// Returns [`DbError`] when the setting cannot be applied.
    pub async fn rescope(
        &mut self,
        tenant_id: Uuid,
        correlation_id: &CorrelationId,
    ) -> Result<(), DbError> {
        set_local(
            &mut self.inner.inner,
            "app.tenant_id",
            &tenant_id.to_string(),
        )
        .await?;
        set_local(&mut self.inner.inner, "app.user_id", "").await?;
        set_local(
            &mut self.inner.inner,
            "app.correlation_id",
            correlation_id.as_str(),
        )
        .await?;
        self.tenant_id = tenant_id;
        self.correlation_id = correlation_id.clone();
        Ok(())
    }

    /// Open a savepoint (`SAVEPOINT`) inside the transaction (consumer
    /// per-event boundary, plan §5.11.3). The name is validated as a plain
    /// identifier because it is interpolated into SQL text.
    ///
    /// # Errors
    /// Returns [`DbError::InvalidIdentifier`] for an unsafe name, or
    /// [`DbError`] when the statement fails.
    pub async fn savepoint(&mut self, name: &str) -> Result<(), DbError> {
        check_savepoint_name(name)?;
        self.inner
            .execute_simple(&format!("SAVEPOINT {name}"))
            .await
    }

    /// Roll back to a savepoint, keeping the batch transaction usable.
    ///
    /// # Errors
    /// Returns [`DbError::InvalidIdentifier`] for an unsafe name, or
    /// [`DbError`] when the statement fails.
    pub async fn rollback_to_savepoint(&mut self, name: &str) -> Result<(), DbError> {
        check_savepoint_name(name)?;
        self.inner
            .execute_simple(&format!("ROLLBACK TO SAVEPOINT {name}"))
            .await
    }

    /// Release a savepoint, merging its work into the batch transaction.
    ///
    /// # Errors
    /// Returns [`DbError::InvalidIdentifier`] for an unsafe name, or
    /// [`DbError`] when the statement fails.
    pub async fn release_savepoint(&mut self, name: &str) -> Result<(), DbError> {
        check_savepoint_name(name)?;
        self.inner
            .execute_simple(&format!("RELEASE SAVEPOINT {name}"))
            .await
    }

    /// Return the underlying transaction so the consumer commits the batch
    /// once.
    #[must_use]
    pub fn into_tx(self) -> Tx<'static> {
        self.inner
    }

    /// Tenant id this transaction was opened for (or last re-scoped to).
    #[must_use]
    pub fn tenant_id(&self) -> Uuid {
        self.tenant_id
    }

    /// Profile the transaction was opened with.
    #[must_use]
    pub fn profile(&self) -> TxProfile {
        self.profile
    }

    /// Correlation id propagated to `app.correlation_id`.
    #[must_use]
    pub fn correlation_id(&self) -> &CorrelationId {
        &self.correlation_id
    }

    /// Execute a simple statement inside the transaction.
    pub async fn execute(&mut self, sql: &str) -> Result<u64, DbError> {
        sqlx::query(sql)
            .execute(&mut *self.inner.inner)
            .await
            .map(|result| result.rows_affected())
            .map_err(map_sqlx_error)
    }

    /// Execute a statement with text parameters inside the transaction.
    pub async fn execute_with(&mut self, sql: &str, binds: &[&str]) -> Result<u64, DbError> {
        let mut query = sqlx::query(sql);
        for value in binds {
            query = query.bind(*value);
        }
        query
            .execute(&mut *self.inner.inner)
            .await
            .map(|result| result.rows_affected())
            .map_err(map_sqlx_error)
    }

    /// Run a scalar `bigint` query inside the transaction.
    pub async fn query_scalar_i64(&mut self, sql: &str) -> Result<i64, DbError> {
        sqlx::query_scalar::<_, i64>(sql)
            .fetch_one(&mut *self.inner.inner)
            .await
            .map_err(map_sqlx_error)
    }

    /// Run a scalar `bigint` query with text parameters.
    pub async fn query_scalar_i64_with(
        &mut self,
        sql: &str,
        binds: &[&str],
    ) -> Result<i64, DbError> {
        let mut query = sqlx::query_scalar::<_, i64>(sql);
        for value in binds {
            query = query.bind(*value);
        }
        query
            .fetch_one(&mut *self.inner.inner)
            .await
            .map_err(map_sqlx_error)
    }

    /// Run a nullable scalar `bigint` query with text parameters.
    pub async fn query_scalar_opt_i64_with(
        &mut self,
        sql: &str,
        binds: &[&str],
    ) -> Result<Option<i64>, DbError> {
        let mut query = sqlx::query_scalar::<_, Option<i64>>(sql);
        for value in binds {
            query = query.bind(*value);
        }
        query
            .fetch_one(&mut *self.inner.inner)
            .await
            .map_err(map_sqlx_error)
    }

    /// Run a scalar `boolean` query with text parameters.
    pub async fn query_scalar_bool_with(
        &mut self,
        sql: &str,
        binds: &[&str],
    ) -> Result<bool, DbError> {
        let mut query = sqlx::query_scalar::<_, bool>(sql);
        for value in binds {
            query = query.bind(*value);
        }
        query
            .fetch_one(&mut *self.inner.inner)
            .await
            .map_err(map_sqlx_error)
    }

    /// Run a scalar `boolean` query inside the transaction.
    pub async fn query_scalar_bool(&mut self, sql: &str) -> Result<bool, DbError> {
        sqlx::query_scalar::<_, bool>(sql)
            .fetch_one(&mut *self.inner.inner)
            .await
            .map_err(map_sqlx_error)
    }

    /// Run a nullable scalar `text` query inside the transaction.
    pub async fn query_scalar_text(&mut self, sql: &str) -> Result<Option<String>, DbError> {
        sqlx::query_scalar::<_, Option<String>>(sql)
            .fetch_one(&mut *self.inner.inner)
            .await
            .map_err(map_sqlx_error)
    }

    /// Run a nullable scalar `text` query with text parameters.
    pub async fn query_scalar_text_with(
        &mut self,
        sql: &str,
        binds: &[&str],
    ) -> Result<Option<String>, DbError> {
        let mut query = sqlx::query_scalar::<_, Option<String>>(sql);
        for value in binds {
            query = query.bind(*value);
        }
        query
            .fetch_one(&mut *self.inner.inner)
            .await
            .map_err(map_sqlx_error)
    }

    /// Take a transaction-scoped advisory lock, waiting for it (SAD §13.2).
    pub async fn advisory_xact_lock(&mut self, key: i64) -> Result<(), DbError> {
        sqlx::query("SELECT pg_advisory_xact_lock($1)")
            .bind(key)
            .execute(&mut *self.inner.inner)
            .await
            .map(|_| ())
            .map_err(map_sqlx_error)
    }

    /// Try to take a transaction-scoped advisory lock without waiting.
    pub async fn try_advisory_xact_lock(&mut self, key: i64) -> Result<bool, DbError> {
        sqlx::query_scalar::<_, bool>("SELECT pg_try_advisory_xact_lock($1)")
            .bind(key)
            .fetch_one(&mut *self.inner.inner)
            .await
            .map_err(map_sqlx_error)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::unwrap_used)]

    use ums_problem::CorrelationId;
    use uuid::Uuid;

    use super::TxContext;
    use crate::TxProfile;

    // trace: PF-T08, DB-T01, SAD-12.3
    #[test]
    fn tx_context_exposes_optional_user_and_profile() {
        let ctx = TxContext {
            tenant_id: Uuid::nil(),
            user_id: None,
            correlation_id: CorrelationId::parse("01JGZ0000000000000000000AB").expect("valid id"),
            profile: TxProfile::Background,
        };
        assert_eq!(ctx.user_id, None);
        assert_eq!(ctx.profile, TxProfile::Background);
    }

    // trace: PF-T08, DB-T01, DEC-12, SAD-13.2 (review M3)
    #[test]
    fn tenant_tx_future_is_send() {
        use super::{tenant_tx, TenantTx};
        use crate::{ModulePool, TxContext};

        fn assert_send<F: std::future::Future + Send>(_: F) {}

        fn check(pool: &ModulePool, ctx: &TxContext) {
            assert_send(tenant_tx(pool, ctx, async |tx: &mut TenantTx| {
                tx.query_scalar_i64("SELECT 1::bigint").await
            }));
        }
        let _ = check;
    }
}
