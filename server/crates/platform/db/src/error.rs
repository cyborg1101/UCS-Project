//! Classified `ums-db` failures; never carries SQL text or credentials (PRB-02).

use std::fmt;

use crate::pool::ModuleName;

/// Database operation failure classes used by callers and HTTP mapping.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DbError {
    /// The role's pool file does not declare a pool for this module.
    PoolNotConfigured(ModuleName),
    /// A module name is not one of the known platform/module schema names.
    UnknownModule(String),
    /// The role Pools file is missing, unreadable, or malformed.
    InvalidPoolsConfig(String),
    /// A connection or pool acquisition could not be established.
    ConnectFailed,
    /// Pool acquisition exceeded the configured borrow timeout (503 + Retry-After).
    PoolTimeout,
    /// PostgreSQL cancelled the statement because `statement_timeout` elapsed.
    StatementTimeout,
    /// PostgreSQL cancelled the statement because `lock_timeout` elapsed.
    LockTimeout,
    /// Any other query failure; SQL text is deliberately not exposed.
    QueryFailed,
    /// A lease was lost, expired, or fenced by a newer epoch.
    LeaseLost,
    /// Nested `tenant_tx()` calls are not allowed.
    NestedTransaction,
    /// A lease name, holder id or TTL argument is invalid.
    InvalidLease(String),
    /// An SQL identifier argument is not a plain PostgreSQL identifier.
    InvalidIdentifier(String),
}

impl DbError {
    /// Stable machine-readable classification used by tests and mapping.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::PoolNotConfigured(_) => "pool_not_configured",
            Self::UnknownModule(_) => "unknown_module",
            Self::InvalidPoolsConfig(_) => "invalid_pools_config",
            Self::ConnectFailed => "connect_failed",
            Self::PoolTimeout => "pool_timeout",
            Self::StatementTimeout => "statement_timeout",
            Self::LockTimeout => "lock_timeout",
            Self::QueryFailed => "query_failed",
            Self::LeaseLost => "lease_lost",
            Self::NestedTransaction => "nested_transaction",
            Self::InvalidLease(_) => "invalid_lease",
            Self::InvalidIdentifier(_) => "invalid_identifier",
        }
    }

    /// HTTP status for the upper mapping layer; pool exhaustion maps to 503.
    #[must_use]
    pub const fn status(&self) -> u16 {
        match self {
            Self::PoolTimeout => 503,
            _ => 500,
        }
    }

    /// Integer `Retry-After` seconds when the failure is retryable.
    #[must_use]
    pub const fn retry_after_seconds(&self) -> Option<u32> {
        match self {
            Self::PoolTimeout => Some(1),
            _ => None,
        }
    }
}

impl fmt::Display for DbError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PoolNotConfigured(module) => {
                write!(
                    f,
                    "no database pool is configured for module {}",
                    module.as_str()
                )
            }
            Self::UnknownModule(name) => write!(f, "unknown module pool name: {name}"),
            Self::InvalidPoolsConfig(reason) => write!(f, "invalid role pools file: {reason}"),
            Self::ConnectFailed => f.write_str("database connection failed"),
            Self::PoolTimeout => f.write_str("database pool acquire timeout"),
            Self::StatementTimeout => f.write_str("database statement timeout"),
            Self::LockTimeout => f.write_str("database lock timeout"),
            Self::QueryFailed => f.write_str("database query failed"),
            Self::LeaseLost => f.write_str("lease lost or stale epoch"),
            Self::NestedTransaction => f.write_str("nested tenant transaction"),
            Self::InvalidLease(reason) => write!(f, "invalid lease argument: {reason}"),
            Self::InvalidIdentifier(reason) => write!(f, "invalid SQL identifier: {reason}"),
        }
    }
}

impl std::error::Error for DbError {}
