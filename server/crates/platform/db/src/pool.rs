//! Module pools, pool-file registry and transaction profiles (PF-T06/T08).
//!
//! SAD v3.2 §13.1–13.3: one pool per module, pool budgets from the role Pools
//! file, and transaction-local timeouts. The underlying `sqlx::PgPool` never
//! leaves this crate (DR-A6: `check-runtime` rejects raw pools in modules).

use std::collections::BTreeMap;
use std::fmt;
use std::path::Path;
use std::time::{Duration, Instant};

use serde::Deserialize;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions, PgSslMode};
use sqlx::{Postgres, Transaction};
use ums_config::{DbSettings, Role};

use crate::DbError;

/// One of the schema/module names that may own a pool in a role Pools file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ModuleName {
    Academic,
    Aigrading,
    Attendance,
    Audit,
    Cohort,
    Conversation,
    Exam,
    Facilities,
    Files,
    Identity,
    Integrity,
    Kernel,
    Notification,
    Payment,
    Platform,
    Qbank,
    Relay,
    Reporting,
    Tenancy,
}

impl ModuleName {
    /// All known pool module names.
    pub const ALL: [ModuleName; 19] = [
        Self::Academic,
        Self::Aigrading,
        Self::Attendance,
        Self::Audit,
        Self::Cohort,
        Self::Conversation,
        Self::Exam,
        Self::Facilities,
        Self::Files,
        Self::Identity,
        Self::Integrity,
        Self::Kernel,
        Self::Notification,
        Self::Payment,
        Self::Platform,
        Self::Qbank,
        Self::Relay,
        Self::Reporting,
        Self::Tenancy,
    ];

    /// Wire name as written in `pools/{role}.toml`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Academic => "academic",
            Self::Aigrading => "aigrading",
            Self::Attendance => "attendance",
            Self::Audit => "audit",
            Self::Cohort => "cohort",
            Self::Conversation => "conversation",
            Self::Exam => "exam",
            Self::Facilities => "facilities",
            Self::Files => "files",
            Self::Identity => "identity",
            Self::Integrity => "integrity",
            Self::Kernel => "kernel",
            Self::Notification => "notification",
            Self::Payment => "payment",
            Self::Platform => "platform",
            Self::Qbank => "qbank",
            Self::Relay => "relay",
            Self::Reporting => "reporting",
            Self::Tenancy => "tenancy",
        }
    }

    /// Parse a pool-file module key.
    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|module| module.as_str() == value)
    }

    /// The PostgreSQL login role for this module pool (SAD §12.2).
    #[must_use]
    pub const fn db_role(self) -> &'static str {
        match self {
            Self::Academic => "app_academic",
            Self::Aigrading => "app_aigrading",
            Self::Attendance => "app_attendance",
            Self::Audit => "app_audit_chainer",
            Self::Cohort => "app_cohort",
            Self::Conversation => "app_conversation",
            Self::Exam => "app_exam",
            Self::Facilities => "app_facilities",
            Self::Files => "app_files",
            Self::Identity => "app_identity",
            Self::Integrity => "app_integrity",
            Self::Kernel => "app_kernel",
            Self::Notification => "app_notification",
            Self::Payment => "app_payment",
            Self::Platform => "app_platform",
            Self::Qbank => "app_qbank",
            Self::Relay => "app_relay",
            Self::Reporting => "app_reporting",
            Self::Tenancy => "app_tenancy",
        }
    }
}

/// Transaction profile controlling SAD §13.3 transaction-local timeouts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TxProfile {
    /// Interactive request path.
    Interactive,
    /// Background job path.
    Background,
}

impl TxProfile {
    /// Profile used by a process role for pool acquisition defaults.
    #[must_use]
    pub const fn for_role(role: Role) -> Self {
        match role {
            Role::Api => Self::Interactive,
            Role::Jobs | Role::Scheduler | Role::Relay | Role::Realtime | Role::Migrate => {
                Self::Background
            }
        }
    }

    /// Transaction-local `statement_timeout`.
    #[must_use]
    pub const fn statement_timeout(self) -> Duration {
        match self {
            Self::Interactive => Duration::from_secs(5),
            Self::Background => Duration::from_secs(300),
        }
    }

    /// Transaction-local `idle_in_transaction_session_timeout`.
    #[must_use]
    pub const fn idle_in_transaction_session_timeout(self) -> Duration {
        match self {
            Self::Interactive => Duration::from_secs(10),
            Self::Background => Duration::from_secs(60),
        }
    }

    /// Transaction-local `lock_timeout`.
    #[must_use]
    pub const fn lock_timeout(self) -> Duration {
        match self {
            Self::Interactive => Duration::from_secs(2),
            Self::Background => Duration::from_secs(10),
        }
    }

    /// Pool borrow timeout (SAD §13.3).
    #[must_use]
    pub const fn borrow_timeout(self) -> Duration {
        match self {
            Self::Interactive => Duration::from_millis(1_000),
            Self::Background => Duration::from_secs(30),
        }
    }
}

/// One module pool specification read from a role Pools file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PoolSpec {
    /// Module that owns the pool.
    pub module: ModuleName,
    /// Maximum connections (`max_connections`, SAD §13.1).
    pub size: u32,
    /// Pool borrow/acquire timeout (role profile default).
    pub acquire_timeout: Duration,
    /// Idle timeout (SAD §13.3: 30 s).
    pub idle: Duration,
    /// Maximum connection lifetime (SAD §13.3: 30 min).
    pub max_lifetime: Duration,
}

impl PoolSpec {
    /// Build a spec with SAD §13.3 defaults for `profile`.
    #[must_use]
    pub fn new(module: ModuleName, size: u32, profile: TxProfile) -> Self {
        Self {
            module,
            size,
            acquire_timeout: profile.borrow_timeout(),
            idle: Duration::from_secs(30),
            max_lifetime: Duration::from_secs(30 * 60),
        }
    }
}

/// Pools declared by one role's Pools file.
#[derive(Debug, Clone)]
pub struct PoolRegistry {
    role: Role,
    specs: BTreeMap<ModuleName, PoolSpec>,
}

#[derive(Debug, Deserialize)]
struct PoolsFile {
    role: RoleSection,
    modules: BTreeMap<String, u32>,
}

#[derive(Debug, Deserialize)]
struct RoleSection {
    name: String,
    instances: u32,
}

impl PoolRegistry {
    /// Load and validate `pools/{role}.toml`.
    pub fn load(path: &Path, role: Role) -> Result<Self, DbError> {
        let text = std::fs::read_to_string(path).map_err(|err| {
            DbError::InvalidPoolsConfig(format!("cannot read {}: {err}", path.display()))
        })?;
        Self::parse(role, &text)
    }

    /// Parse `pools/{role}.toml` text.
    pub fn parse(role: Role, text: &str) -> Result<Self, DbError> {
        if role.pools_file_name().is_none() {
            return Err(DbError::InvalidPoolsConfig(format!(
                "role {} does not open module pools",
                role.as_str()
            )));
        }
        let file: PoolsFile = toml::from_str(text)
            .map_err(|_| DbError::InvalidPoolsConfig("malformed role pools TOML".to_string()))?;
        if file.role.name != role.as_str() {
            return Err(DbError::InvalidPoolsConfig(format!(
                "pools file declares role {:?}, expected {:?}",
                file.role.name,
                role.as_str()
            )));
        }
        if file.role.instances == 0 {
            return Err(DbError::InvalidPoolsConfig(
                "role instances must be positive".to_string(),
            ));
        }
        let profile = TxProfile::for_role(role);
        let mut specs = BTreeMap::new();
        for (name, size) in file.modules {
            let module = ModuleName::parse(&name).ok_or(DbError::UnknownModule(name))?;
            if size == 0 {
                return Err(DbError::InvalidPoolsConfig(format!(
                    "module {} pool size must be positive",
                    module.as_str()
                )));
            }
            specs.insert(module, PoolSpec::new(module, size, profile));
        }
        Ok(Self { role, specs })
    }

    /// Role this registry belongs to.
    #[must_use]
    pub fn role(&self) -> Role {
        self.role
    }

    /// Number of registered module pools.
    #[must_use]
    pub fn len(&self) -> usize {
        self.specs.len()
    }

    /// Whether no pools are registered.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.specs.is_empty()
    }

    /// Whether a module has a pool in this role file.
    #[must_use]
    pub fn contains(&self, module: ModuleName) -> bool {
        self.specs.contains_key(&module)
    }

    /// Spec for a module, or `PoolNotConfigured`.
    pub fn spec_for(&self, module: ModuleName) -> Result<&PoolSpec, DbError> {
        self.specs
            .get(&module)
            .ok_or(DbError::PoolNotConfigured(module))
    }
}

/// One module's connection pool; the underlying `sqlx::PgPool` is never public.
#[derive(Clone)]
pub struct ModulePool {
    pub(crate) pool: sqlx::PgPool,
    module: ModuleName,
}

impl fmt::Debug for ModulePool {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ModulePool")
            .field("module", &self.module)
            .finish_non_exhaustive()
    }
}

pub(crate) fn map_sqlx_error(err: sqlx::Error) -> DbError {
    match err {
        sqlx::Error::PoolTimedOut => DbError::PoolTimeout,
        sqlx::Error::Database(database_error) => match database_error.code().as_deref() {
            Some("57014") => DbError::StatementTimeout,
            Some("55P03") => DbError::LockTimeout,
            _ => DbError::QueryFailed,
        },
        sqlx::Error::PoolClosed | sqlx::Error::Configuration(_) => DbError::ConnectFailed,
        _ => DbError::QueryFailed,
    }
}

impl ModulePool {
    /// Connect a pool for `spec.module` using `settings` (PgBouncer or direct).
    pub async fn connect(settings: &DbSettings, spec: &PoolSpec) -> Result<Self, DbError> {
        if spec.size == 0 {
            return Err(DbError::InvalidPoolsConfig(
                "pool size must be positive".to_string(),
            ));
        }
        // CFG-10 allowlisted expose site (`pool.rs` in secret-handling.md); the
        // password is copied into the sqlx connect options as a transient copy
        // recorded under R-PF-15.
        let password =
            std::str::from_utf8(settings.password.expose()).map_err(|_| DbError::ConnectFailed)?;
        let options = PgConnectOptions::new()
            .host(&settings.host)
            .port(settings.port)
            .database(&settings.database)
            .username(&settings.user)
            .password(password)
            .ssl_mode(PgSslMode::Prefer);
        let pool = PgPoolOptions::new()
            .min_connections(0)
            .max_connections(spec.size)
            .acquire_timeout(spec.acquire_timeout)
            .idle_timeout(spec.idle)
            .max_lifetime(spec.max_lifetime)
            .connect_with(options)
            .await
            .map_err(map_sqlx_error)?;
        Ok(Self {
            pool,
            module: spec.module,
        })
    }

    /// Module that owns this pool.
    #[must_use]
    pub fn module(&self) -> ModuleName {
        self.module
    }

    /// Begin a transaction with transaction-local timeouts for `profile`.
    pub async fn begin(&self, profile: TxProfile) -> Result<Tx<'static>, DbError> {
        let started = Instant::now();
        let inner = self.pool.begin().await.map_err(map_sqlx_error)?;
        tracing::debug!(
            metric = ums_observability::metrics::POOL_BORROW_DURATION_SECONDS,
            module = self.module.as_str(),
            duration_ms = started.elapsed().as_millis(),
            "module pool borrow"
        );
        let mut tx = Tx { inner, profile };
        tx.apply_profile().await?;
        Ok(tx)
    }

    /// Run one scalar integer query directly on the pool.
    pub async fn query_scalar_i64(&self, sql: &str) -> Result<i64, DbError> {
        sqlx::query_scalar::<_, i64>(sql)
            .fetch_one(&self.pool)
            .await
            .map_err(map_sqlx_error)
    }

    /// Run one nullable scalar text query directly on the pool (one statement,
    /// no transaction). Platform boundary for module crates (DR-A6) that read
    /// outside any transaction, e.g. the tenant-directory read (`PF-T16`).
    pub async fn query_scalar_text(&self, sql: &str) -> Result<Option<String>, DbError> {
        sqlx::query_scalar::<_, Option<String>>(sql)
            .fetch_one(&self.pool)
            .await
            .map_err(map_sqlx_error)
    }

    /// Close the pool, waiting for checked-out connections.
    pub async fn close(&self) {
        self.pool.close().await;
    }
}

/// Transaction wrapper used internally by `tenant_tx` and pool tests.
pub struct Tx<'a> {
    pub(crate) inner: Transaction<'a, Postgres>,
    profile: TxProfile,
}

impl fmt::Debug for Tx<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Tx")
            .field("profile", &self.profile)
            .finish_non_exhaustive()
    }
}

impl Tx<'_> {
    /// The profile applied to this transaction.
    #[must_use]
    pub fn profile(&self) -> TxProfile {
        self.profile
    }

    async fn apply_profile(&mut self) -> Result<(), DbError> {
        for (setting, value) in [
            (
                "statement_timeout",
                self.profile.statement_timeout().as_millis().to_string(),
            ),
            (
                "idle_in_transaction_session_timeout",
                self.profile
                    .idle_in_transaction_session_timeout()
                    .as_millis()
                    .to_string(),
            ),
            (
                "lock_timeout",
                self.profile.lock_timeout().as_millis().to_string(),
            ),
        ] {
            let sql = format!("SELECT set_config('{setting}', $1, true)");
            sqlx::query(&sql)
                .bind(format!("{value}ms"))
                .execute(&mut *self.inner)
                .await
                .map_err(map_sqlx_error)?;
        }
        Ok(())
    }

    /// Execute a simple statement.
    pub async fn execute_simple(&mut self, sql: &str) -> Result<(), DbError> {
        sqlx::query(sql)
            .execute(&mut *self.inner)
            .await
            .map(|_| ())
            .map_err(map_sqlx_error)
    }

    /// Execute a simple scalar integer query.
    pub async fn query_scalar_i64(&mut self, sql: &str) -> Result<i64, DbError> {
        sqlx::query_scalar::<_, i64>(sql)
            .fetch_one(&mut *self.inner)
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
            .fetch_one(&mut *self.inner)
            .await
            .map_err(map_sqlx_error)
    }

    /// Execute a statement with text parameters.
    pub async fn execute_with(&mut self, sql: &str, binds: &[&str]) -> Result<u64, DbError> {
        let mut query = sqlx::query(sql);
        for value in binds {
            query = query.bind(*value);
        }
        query
            .execute(&mut *self.inner)
            .await
            .map(|result| result.rows_affected())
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
            .fetch_one(&mut *self.inner)
            .await
            .map_err(map_sqlx_error)
    }

    /// Commit the transaction.
    pub async fn commit(self) -> Result<(), DbError> {
        self.inner.commit().await.map_err(map_sqlx_error)
    }

    /// Roll back the transaction.
    pub async fn rollback(self) -> Result<(), DbError> {
        self.inner.rollback().await.map_err(map_sqlx_error)
    }
}
