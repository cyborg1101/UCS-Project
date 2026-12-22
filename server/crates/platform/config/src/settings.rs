//! `Settings`, `Role`, `SecretSource` and `load` (plan §5.2).
//!
//! RED STUB for PF-T03: `load_with` returns `NotImplemented` so the CFG tests fail.

use std::fmt;
use std::path::PathBuf;

use async_trait::async_trait;

use crate::secret::Secret;

/// The six `UMS_ROLE` values (SAD §7).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Role {
    /// API role.
    Api,
    /// Background jobs role.
    Jobs,
    /// Scheduler role.
    Scheduler,
    /// Relay role.
    Relay,
    /// Realtime role (no database).
    Realtime,
    /// One-shot migration task.
    Migrate,
}

impl Role {
    /// All accepted roles.
    pub const ALL: [Role; 6] = [
        Role::Api,
        Role::Jobs,
        Role::Scheduler,
        Role::Relay,
        Role::Realtime,
        Role::Migrate,
    ];

    /// Parse a `UMS_ROLE` value.
    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "api" => Some(Self::Api),
            "jobs" => Some(Self::Jobs),
            "scheduler" => Some(Self::Scheduler),
            "relay" => Some(Self::Relay),
            "realtime" => Some(Self::Realtime),
            "migrate" => Some(Self::Migrate),
            _ => None,
        }
    }

    /// The wire name of the role.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Api => "api",
            Self::Jobs => "jobs",
            Self::Scheduler => "scheduler",
            Self::Relay => "relay",
            Self::Realtime => "realtime",
            Self::Migrate => "migrate",
        }
    }

    /// Pool file name under `server/bin/ums-server/pools/` (SAD §10.2); none
    /// for `realtime` (no database) and `migrate` (migrator role).
    #[must_use]
    pub fn pools_file_name(self) -> Option<&'static str> {
        match self {
            Self::Api => Some("api.toml"),
            Self::Jobs => Some("jobs.toml"),
            Self::Scheduler => Some("scheduler.toml"),
            Self::Relay => Some("relay.toml"),
            Self::Realtime | Self::Migrate => None,
        }
    }

    /// Whether the role opens database connections.
    #[must_use]
    pub fn uses_database(self) -> bool {
        !matches!(self, Self::Realtime)
    }
}

/// Database connection settings; the password is held in `Secret`.
pub struct DbSettings {
    /// Database host.
    pub host: String,
    /// Database port.
    pub port: u16,
    /// Database name.
    pub database: String,
    /// Database role.
    pub user: String,
    /// Database password.
    pub password: Secret<Vec<u8>>,
}

impl fmt::Debug for DbSettings {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DbSettings")
            .field("host", &self.host)
            .field("port", &self.port)
            .field("database", &self.database)
            .field("user", &self.user)
            .field("password", &"<redacted>")
            .finish()
    }
}

/// Process settings loaded at startup.
pub struct Settings {
    /// The role this process runs.
    pub role: Role,
    /// The pool file for this role, when the role has one.
    pub pools_file: Option<PathBuf>,
    /// Database settings; `None` for `realtime`.
    pub db: Option<DbSettings>,
}

impl fmt::Debug for Settings {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Settings")
            .field("role", &self.role)
            .field("pools_file", &self.pools_file)
            .field("db", &self.db)
            .finish()
    }
}

/// Configuration failure; messages name the key or path, never a secret value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConfigError {
    /// A required configuration key is absent.
    MissingKey {
        /// Key name.
        key: String,
    },
    /// A key is present but invalid.
    InvalidValue {
        /// Key name.
        key: String,
        /// Reason (no raw value).
        reason: String,
    },
    /// A required secret is absent.
    MissingSecret {
        /// Secret path.
        path: String,
    },
    /// OpenBao is unavailable or returned a non-success status.
    Unavailable {
        /// Source name.
        source: String,
        /// Safe detail (never a token or secret).
        detail: String,
    },
    /// A secret exists but cannot be parsed.
    InvalidSecret {
        /// Secret path.
        path: String,
        /// Reason.
        reason: String,
    },
    /// A required file is absent.
    MissingFile {
        /// Key name.
        key: String,
        /// Path.
        path: String,
    },
    /// RED STUB only.
    NotImplemented,
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingKey { key } => write!(f, "missing required configuration key: {key}"),
            Self::InvalidValue { key, reason } => {
                write!(f, "invalid configuration value for key {key}: {reason}")
            }
            Self::MissingSecret { path } => write!(f, "missing required secret: {path}"),
            Self::Unavailable { source, detail } => {
                write!(f, "{source} unavailable: {detail}")
            }
            Self::InvalidSecret { path, reason } => {
                write!(f, "invalid secret at {path}: {reason}")
            }
            Self::MissingFile { key, path } => {
                write!(f, "missing file for key {key}: {path}")
            }
            Self::NotImplemented => f.write_str("not implemented"),
        }
    }
}

impl std::error::Error for ConfigError {}

/// Source of secrets fetched at startup (OpenBao adapter in production).
#[async_trait]
pub trait SecretSource: Send + Sync {
    /// Read the secret at `path`; `Ok(None)` means the secret does not exist.
    async fn read(&self, path: &str) -> Result<Option<Secret<Vec<u8>>>, ConfigError>;
}

/// Load settings for `role`, reading environment variables from the process.
pub async fn load(role: Role, src: &dyn SecretSource) -> Result<Settings, ConfigError> {
    load_with(role, src, |key| std::env::var(key).ok()).await
}

/// Load settings for `role` using `get` for environment values (testable).
pub async fn load_with<F>(
    _role: Role,
    _src: &dyn SecretSource,
    _get: F,
) -> Result<Settings, ConfigError>
where
    F: Fn(&str) -> Option<String>,
{
    // RED STUB: no configuration loading yet.
    Err(ConfigError::NotImplemented)
}

/// Compile-time assertion helper used by `CFG-06` and by future key types.
pub fn assert_zeroize_on_drop<T: zeroize::ZeroizeOnDrop>() {}
