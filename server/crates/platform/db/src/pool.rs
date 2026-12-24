//! Module pools, pool-file registry and transaction profiles (PF-T06/T08).
//!
//! RED stub API: types and signatures only; behaviour is implemented in the
//! green commit after the failing acceptance tests.

use std::collections::BTreeMap;
use std::fmt;
use std::path::Path;
use std::time::Duration;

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

impl PoolRegistry {
    /// Load and validate `pools/{role}.toml`.
    pub fn load(_path: &Path, _role: Role) -> Result<Self, DbError> {
        Err(DbError::InvalidPoolsConfig("not implemented".to_string()))
    }

    /// Parse `pools/{role}.toml` text.
    pub fn parse(_role: Role, _text: &str) -> Result<Self, DbError> {
        Err(DbError::InvalidPoolsConfig("not implemented".to_string()))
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
    _role: ModuleName,
}

impl fmt::Debug for ModulePool {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ModulePool")
            .field("module", &self._role)
            .finish_non_exhaustive()
    }
}

impl ModulePool {
    /// Connect a pool for `spec.module` using `settings` (PgBouncer or direct).
    pub async fn connect(_settings: &DbSettings, _spec: &PoolSpec) -> Result<Self, DbError> {
        Err(DbError::ConnectFailed)
    }

    /// Module that owns this pool.
    #[must_use]
    pub fn module(&self) -> ModuleName {
        self._role
    }

    /// Begin a transaction with transaction-local timeouts for `profile`.
    pub async fn begin(&self, _profile: TxProfile) -> Result<Tx<'_>, DbError> {
        Err(DbError::QueryFailed)
    }

    /// Run one simple scalar query on the pool (used by prepared-statement test).
    pub async fn query_scalar_i64(&self, _sql: &str) -> Result<i64, DbError> {
        Err(DbError::QueryFailed)
    }
}

/// Transaction wrapper used internally by `tenant_tx` and pool tests.
pub struct Tx<'a> {
    _marker: std::marker::PhantomData<&'a ()>,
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

    /// Execute a simple statement.
    pub async fn execute_simple(&mut self, _sql: &str) -> Result<(), DbError> {
        Err(DbError::QueryFailed)
    }

    /// Execute a simple scalar integer query.
    pub async fn query_scalar_i64(&mut self, _sql: &str) -> Result<i64, DbError> {
        Err(DbError::QueryFailed)
    }
}
