//! `Settings`, `Role`, `SecretSource` and `load` (plan §5.2).

use std::fmt;
use std::path::PathBuf;

use async_trait::async_trait;

use crate::middleware::MiddlewareSettings;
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
    /// The `PF-T17` middleware settings group (`DEC-PF-18`, `DEC-PF-20`, `DEC-PF-21`):
    /// route groups and request timeout.
    pub middleware: MiddlewareSettings,
}

impl fmt::Debug for Settings {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Settings")
            .field("role", &self.role)
            .field("pools_file", &self.pools_file)
            .field("db", &self.db)
            .field("middleware", &self.middleware)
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
    /// OpenBao is unavailable or returned a transient non-success status.
    Unavailable {
        /// Source name.
        source: String,
        /// Safe detail (never a token or secret).
        detail: String,
    },
    /// OpenBao rejected the request (for example a forbidden or missing key or
    /// a malformed request); retrying the same request will not succeed.
    Rejected {
        /// Source name.
        source: String,
        /// HTTP status returned by OpenBao.
        status: u16,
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
            Self::Rejected {
                source,
                status,
                detail,
            } => {
                write!(f, "{source} rejected the request (HTTP {status}): {detail}")
            }
            Self::InvalidSecret { path, reason } => {
                write!(f, "invalid secret at {path}: {reason}")
            }
            Self::MissingFile { key, path } => {
                write!(f, "missing file for key {key}: {path}")
            }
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
///
/// Configuration keys: `UCS_DB_HOST`, `UCS_DB_PORT`, `UCS_DB_NAME`, `UCS_DB_USER`,
/// `UCS_DB_PASSWORD_PATH`, and optionally `UCS_POOLS_DIR` (default
/// `server/bin/ums-server/pools`). `realtime` loads no database settings.
///
/// # Errors
/// Returns [`ConfigError`] naming the missing/invalid key or secret path.
pub async fn load(role: Role, src: &dyn SecretSource) -> Result<Settings, ConfigError> {
    load_with(role, src, |key| std::env::var(key).ok()).await
}

/// Load settings for `role` using `get` for environment values (testable).
///
/// # Errors
/// Returns [`ConfigError`] naming the missing/invalid key or secret path.
pub async fn load_with<F>(
    role: Role,
    src: &dyn SecretSource,
    get: F,
) -> Result<Settings, ConfigError>
where
    F: Fn(&str) -> Option<String>,
{
    let middleware = MiddlewareSettings::from_env(&get)?;

    if !role.uses_database() {
        return Ok(Settings {
            role,
            pools_file: None,
            db: None,
            middleware,
        });
    }

    let host = required(&get, "UCS_DB_HOST")?;
    let port_text = required(&get, "UCS_DB_PORT")?;
    let port = port_text
        .parse::<u16>()
        .map_err(|_| ConfigError::InvalidValue {
            key: "UCS_DB_PORT".to_string(),
            reason: "must be a valid TCP port".to_string(),
        })?;
    let database = required(&get, "UCS_DB_NAME")?;
    let user = required(&get, "UCS_DB_USER")?;
    let password_path = required(&get, "UCS_DB_PASSWORD_PATH")?;
    let password = src
        .read(&password_path)
        .await?
        .ok_or_else(|| ConfigError::MissingSecret {
            path: password_path.clone(),
        })?;

    let pools_file = if let Some(name) = role.pools_file_name() {
        let dir = get("UCS_POOLS_DIR")
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| "server/bin/ums-server/pools".to_string());
        let path = PathBuf::from(&dir).join(name);
        if !path.is_file() {
            return Err(ConfigError::MissingFile {
                key: "UCS_POOLS_DIR".to_string(),
                path: path.display().to_string(),
            });
        }
        Some(path)
    } else {
        None
    };

    Ok(Settings {
        role,
        pools_file,
        db: Some(DbSettings {
            host,
            port,
            database,
            user,
            password,
        }),
        middleware,
    })
}

fn required<F: Fn(&str) -> Option<String>>(
    get: &F,
    key: &'static str,
) -> Result<String, ConfigError> {
    match get(key) {
        Some(value) if !value.is_empty() => Ok(value),
        _ => Err(ConfigError::MissingKey {
            key: key.to_string(),
        }),
    }
}

/// Compile-time assertion helper used by `CFG-06` and by future key types.
pub fn assert_zeroize_on_drop<T: zeroize::ZeroizeOnDrop>() {}
