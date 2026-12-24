//! `TestDb` — a fresh database per test with roles and the chain applied
//! (PF-T02, `TK-01`), and PgBouncer in front of it (`TK-02`, `SP-01`).

use std::fs;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use postgres::{Client, NoTls};
use testcontainers::core::{IntoContainerPort, WaitFor};
use testcontainers::runners::SyncRunner;
use testcontainers::{Container, GenericImage, ImageExt};

use crate::containers;
use crate::TestKitResult;

/// PgBouncer settings for the test front (plan §5.6/SP-01).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PgBouncerOptions {
    /// `default_pool_size` for server connections.
    pub default_pool_size: u32,
    /// `[users] app_kernel = pool_size=...`.
    pub app_kernel_pool_size: u32,
    /// `max_prepared_statements` (SAD §13.2 / plan §5.6: 200).
    pub max_prepared_statements: u32,
}

impl Default for PgBouncerOptions {
    fn default() -> Self {
        Self {
            default_pool_size: 5,
            app_kernel_pool_size: 4,
            max_prepared_statements: 200,
        }
    }
}

/// A fresh test database with roles bootstrapped and the migration chain applied.
#[derive(Debug)]
pub struct TestDb {
    // Declared before `container` so PgBouncer is removed before PostgreSQL.
    _pgbouncer: Option<Container<GenericImage>>,
    _container: Container<GenericImage>,
    host_port: u16,
    pgbouncer_port: Option<u16>,
    database: String,
    root: PathBuf,
}

impl TestDb {
    /// Start PostgreSQL 17 in a container, bootstrap roles and apply the chain.
    pub fn fresh() -> TestKitResult<Self> {
        Self::start(false, PgBouncerOptions::default())
    }

    /// `fresh()` plus a PgBouncer container configured per `SP-01`.
    pub fn fresh_with_pgbouncer() -> TestKitResult<Self> {
        Self::start(true, PgBouncerOptions::default())
    }

    /// `fresh()` plus a PgBouncer container with explicit pool/prepared settings
    /// (`DB-T02` forces one backend with `default_pool_size=1` and
    /// `app_kernel=1`; `DB-T17` needs `max_prepared_statements=200`).
    pub fn fresh_with_pgbouncer_options(options: PgBouncerOptions) -> TestKitResult<Self> {
        Self::start(true, options)
    }

    fn start(with_pgbouncer: bool, options: PgBouncerOptions) -> TestKitResult<Self> {
        let root = repo_root()?;
        let suffix = unique_suffix();
        let network = format!("ucs-tk-net-{suffix}");

        let container = containers::POSTGRES
            .image()
            .with_exposed_port(5432.tcp())
            .with_wait_for(WaitFor::message_on_stderr(
                "database system is ready to accept connections",
            ))
            .with_env_var("POSTGRES_USER", "postgres")
            .with_env_var("POSTGRES_PASSWORD", "postgres")
            .with_env_var("POSTGRES_HOST_AUTH_METHOD", "trust")
            .with_network((network.as_str(), ["pg", "postgres"]))
            .with_startup_timeout(Duration::from_secs(120))
            .start()?;
        let host_port = container.get_host_port_ipv4(5432.tcp())?;

        // A16: role creation is a cluster-superuser bootstrap step.
        let superuser_url = format!("postgres://postgres@127.0.0.1:{host_port}/postgres");
        let mut superuser = connect_retry(&superuser_url, Duration::from_secs(60))?;
        let bootstrap = fs::read_to_string(root.join("db/bootstrap/0001_roles.sql"))?;
        superuser.batch_execute(&bootstrap)?;

        // One fresh database per test, owned by migrator (A16/A12.9).
        let database = format!("ucs_test_{}", suffix.replace('-', "_"));
        superuser.batch_execute(&format!("CREATE DATABASE \"{database}\""))?;
        superuser.batch_execute(&format!("ALTER DATABASE \"{database}\" OWNER TO migrator"))?;
        drop(superuser);

        // The chain is applied through the shared migrate library (plan §7.2).
        let migrator_url = format!("postgres://migrator@127.0.0.1:{host_port}/{database}");
        ums_migrate::apply(&root, &migrator_url).map_err(
            |issues| -> Box<dyn std::error::Error + Send + Sync> {
                issues
                    .iter()
                    .map(|issue| format!("{}: {}", issue.rule, issue.message))
                    .collect::<Vec<_>>()
                    .join("; ")
                    .into()
            },
        )?;

        // Hardening (superuser-only event triggers), as in the real environment.
        let superuser_db_url = format!("postgres://postgres@127.0.0.1:{host_port}/{database}");
        let mut superuser = connect_retry(&superuser_db_url, Duration::from_secs(30))?;
        for file in sql_files(&root.join("db/hardening"))? {
            let sql = fs::read_to_string(&file)?;
            superuser
                .batch_execute(&sql)
                .map_err(|err| format!("hardening {} failed: {err}", file.display()))?;
        }
        drop(superuser);

        let (pgbouncer, pgbouncer_port) = if with_pgbouncer {
            let (pgbouncer, port) = start_pgbouncer(&network, &database, options)?;
            (Some(pgbouncer), Some(port))
        } else {
            (None, None)
        };

        Ok(Self {
            _pgbouncer: pgbouncer,
            _container: container,
            host_port,
            pgbouncer_port,
            database,
            root,
        })
    }

    /// The host port of the PostgreSQL container.
    #[must_use]
    pub fn host_port(&self) -> u16 {
        self.host_port
    }

    /// The unique database name created for this test.
    #[must_use]
    pub fn database(&self) -> &str {
        &self.database
    }

    /// A connection URL for `role` on the test database.
    #[must_use]
    pub fn url_for(&self, role: &str) -> String {
        format!(
            "postgres://{role}@127.0.0.1:{}/{}",
            self.host_port, self.database
        )
    }

    /// The host port of the PgBouncer container, when present.
    #[must_use]
    pub fn pgbouncer_port(&self) -> Option<u16> {
        self.pgbouncer_port
    }

    /// A connection URL for `role` through PgBouncer, when present.
    #[must_use]
    pub fn pgbouncer_url(&self, role: &str) -> Option<String> {
        self.pgbouncer_port
            .map(|port| format!("postgres://{role}@127.0.0.1:{port}/{}", self.database))
    }

    /// Connect to the test database as `role`.
    pub fn client_as(&self, role: &str) -> TestKitResult<Client> {
        Ok(Client::connect(&self.url_for(role), NoTls)?)
    }

    /// Apply `db/seeds/dev` to the test database (as the superuser executor).
    pub fn seed_dev(&self) -> TestKitResult<()> {
        let mut client = self.client_as("postgres")?;
        for file in sql_files(&self.root.join("db/seeds/dev"))? {
            let sql = fs::read_to_string(&file)?;
            client
                .batch_execute(&sql)
                .map_err(|err| format!("seed {} failed: {err}", file.display()))?;
        }
        Ok(())
    }

    /// The repository root the test database was built from.
    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }
}

fn start_pgbouncer(
    network: &str,
    database: &str,
    options: PgBouncerOptions,
) -> TestKitResult<(Container<GenericImage>, u16)> {
    // SP-01: per-user pool_size lives in [users]; pool_mode = transaction.
    let config = format!(
        "[databases]\n\
         {database} = host=pg port=5432 dbname={database}\n\
         \n\
         [users]\n\
         app_kernel = pool_size={}\n\
         \n\
         [pgbouncer]\n\
         listen_addr = 0.0.0.0\n\
         listen_port = 5432\n\
         auth_type = trust\n\
         auth_file = /etc/pgbouncer/userlist.txt\n\
         pool_mode = transaction\n\
         max_client_conn = 100\n\
         default_pool_size = {}\n\
         max_prepared_statements = {}\n\
         ignore_startup_parameters = extra_float_digits\n\
         admin_users = postgres\n\
         log_connections = 1\n\
         log_disconnections = 1\n",
        options.app_kernel_pool_size, options.default_pool_size, options.max_prepared_statements,
    );
    let userlist =
        "\"app_kernel\" \"\"\n\"postgres\" \"\"\n\"migrator\" \"\"\n\"app_tenancy\" \"\"\n";

    let container = containers::PGBOUNCER
        .image()
        .with_exposed_port(5432.tcp())
        .with_network(network)
        .with_copy_to("/etc/pgbouncer/pgbouncer.ini", config)
        .with_copy_to("/etc/pgbouncer/userlist.txt", userlist.to_string())
        .with_startup_timeout(Duration::from_secs(60))
        .start()?;
    let port = container.get_host_port_ipv4(5432.tcp())?;
    let probe = format!("postgres://postgres@127.0.0.1:{port}/{database}");
    let _probe_client = connect_retry(&probe, Duration::from_secs(60))?;
    Ok((container, port))
}

fn sql_files(dir: &Path) -> TestKitResult<Vec<PathBuf>> {
    let mut files: Vec<PathBuf> = fs::read_dir(dir)?
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| path.extension().and_then(|ext| ext.to_str()) == Some("sql"))
        .collect();
    files.sort();
    Ok(files)
}

fn repo_root() -> TestKitResult<PathBuf> {
    Ok(Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../..")
        .to_path_buf())
}

fn unique_suffix() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or(0);
    format!("{}-{nanos}", std::process::id())
}

fn connect_retry(url: &str, timeout: Duration) -> TestKitResult<Client> {
    let deadline = Instant::now() + timeout;
    loop {
        match Client::connect(url, NoTls) {
            Ok(client) => return Ok(client),
            Err(err) => {
                if Instant::now() >= deadline {
                    return Err(format!("could not connect within {timeout:?}: {err}").into());
                }
                thread::sleep(Duration::from_millis(200));
            }
        }
    }
}
