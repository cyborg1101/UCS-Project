//! `MSG-E04` — frozen old leader (SIGSTOP/SIGCONT) acceptance test for
//! `ums-messaging` (PF-T12, plan §5.11.4; SAD v3.2 §17.5; legacy K-08).
//!
//! Runs the real relay in a separate `relay-harness` process, freezes it past
//! its lease expiry, lets a new leader take over, resumes it and asserts its
//! writes are rejected. Unix-only (SIGSTOP/SIGCONT); verified on Linux CI
//! (`DEC-17`), 20 consecutive runs per plan §7.5.
#![cfg(unix)]
#![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)]

use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use ums_config::{DbSettings, Secret};
use ums_db::lease::HolderId;
use ums_db::{ModuleName, ModulePool, PoolSpec, TxProfile};
use ums_messaging::{
    outbox_sql, Relay, RelayConfig, RelayOutcome, SchemaName, DEFAULT_LEASE_TTL,
    DEFAULT_RELAY_BATCH,
};
use ums_test_kit::db::TestDb;
use uuid::Uuid;

const TENANT_A: &str = "11111111-1111-4111-8111-111111111111";

fn container_guard() -> MutexGuard<'static, ()> {
    static LOCK: Mutex<()> = Mutex::new(());
    LOCK.lock().unwrap_or_else(PoisonError::into_inner)
}

fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(4)
        .enable_all()
        .build()
        .expect("tokio runtime")
}

fn settings_for(db: &TestDb, user: &str) -> DbSettings {
    DbSettings {
        host: "127.0.0.1".to_string(),
        port: db.host_port(),
        database: db.database().to_string(),
        user: user.to_string(),
        password: Secret::new(Vec::new()),
    }
}

async fn relay_pool(db: &TestDb) -> ModulePool {
    ModulePool::connect(
        &settings_for(db, "app_relay"),
        &PoolSpec::new(ModuleName::Relay, 1, TxProfile::Background),
    )
    .await
    .expect("connect relay pool")
}

fn in_process_relay(pool: &ModulePool, holder: &str, schema: SchemaName) -> Relay {
    Relay::new(
        pool.clone(),
        RelayConfig {
            holder: HolderId::new(holder).expect("holder id"),
            schemas: vec![schema],
            batch: DEFAULT_RELAY_BATCH,
            lease_ttl: DEFAULT_LEASE_TTL,
        },
    )
    .expect("relay")
}

fn seed_outbox(admin: &mut postgres::Client, id: Uuid, event_type: &str) {
    let id_text = id.to_string();
    let aggregate = Uuid::from_u128(0x0000_0000_0000_7000_8000_0000_0000_0001).to_string();
    admin
        .execute(
            "INSERT INTO tenancy.outbox
               (id, tenant_id, aggregate_type, aggregate_id, aggregate_seq,
                event_type, event_version, payload, occurred_at)
             VALUES ($1::text::uuid, $2::text::uuid, 'item', $3::text::uuid, 1,
                     $4, 1, '{}'::jsonb, now())",
            &[&id_text, &TENANT_A, &aggregate, &event_type],
        )
        .expect("seed outbox row");
}

fn expire_lease(admin: &mut postgres::Client) {
    admin
        .execute(
            "UPDATE messaging.writer_lease SET expires_at = now() - interval '1 second' WHERE id = 1",
            &[],
        )
        .expect("expire writer lease");
}

fn event_log_count(admin: &mut postgres::Client, event_type: &str) -> i64 {
    admin
        .query_one(
            "SELECT count(*)::bigint FROM messaging.event_log WHERE event_type = $1",
            &[&event_type],
        )
        .expect("count event_log")
        .get(0)
}

struct Harness {
    child: Child,
    rx: Receiver<String>,
}

impl Harness {
    fn spawn(db: &TestDb, holder: &str, ttl_secs: u64) -> Self {
        let mut child = Command::new(env!("CARGO_BIN_EXE_relay-harness"))
            .env("UMS_HARNESS_HOST", "127.0.0.1")
            .env("UMS_HARNESS_PORT", db.host_port().to_string())
            .env("UMS_HARNESS_DB", db.database())
            .env("UMS_HARNESS_USER", "app_relay")
            .env("UMS_HARNESS_PASSWORD", "")
            .env("UMS_HARNESS_HOLDER", holder)
            .env("UMS_HARNESS_SCHEMAS", "tenancy")
            .env("UMS_HARNESS_BATCH", DEFAULT_RELAY_BATCH.to_string())
            .env("UMS_HARNESS_LEASE_TTL_SECS", ttl_secs.to_string())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("spawn relay-harness");
        let stdout = child.stdout.take().expect("stdout");
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let reader = BufReader::new(stdout);
            for line in reader.lines() {
                let Ok(line) = line else { break };
                if tx.send(line).is_err() {
                    break;
                }
            }
        });
        Self { child, rx }
    }

    /// Wait for a line containing `needle`; returns it.
    fn wait_for(&self, needle: &str, timeout: Duration) -> Option<String> {
        let deadline = Instant::now() + timeout;
        while Instant::now() < deadline {
            let remaining = deadline.saturating_duration_since(Instant::now());
            match self.rx.recv_timeout(remaining) {
                Ok(line) => {
                    if line.contains(needle) {
                        return Some(line);
                    }
                }
                Err(_) => return None,
            }
        }
        None
    }

    /// Drain any lines already queued (non-blocking).
    fn drain(&self) {
        while self.rx.try_recv().is_ok() {}
    }

    fn signal(&self, signal: &str) {
        let status = Command::new("kill")
            .args([signal, &self.child.id().to_string()])
            .status()
            .expect("run kill");
        assert!(status.success(), "kill {signal} failed");
    }

    fn shutdown(mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

// trace: PF-T12, MSG-E04, E-04, K08-T06, SAD-17.5
#[test]
fn msg_e04_frozen_old_leader_writes_rejected_20_times() {
    let _guard = container_guard();
    let db = TestDb::fresh().expect("test database");
    let mut admin = db.client_as("postgres").expect("postgres client");
    // E-04 runs two relay instances as `app_relay` against PostgreSQL directly
    // (no PgBouncer to multiplex over the role's single backend connection):
    // lift the role's CONNECTION LIMIT 1 (db/bootstrap/0001_roles.sql, SAD
    // §13.4 pool_size = 1) for this throwaway test cluster so the frozen
    // harness and the live leader can both stay connected.
    admin
        .batch_execute("ALTER ROLE app_relay CONNECTION LIMIT 4")
        .expect("relax app_relay connection limit for the two-instance test");
    admin
        .batch_execute(&outbox_sql("tenancy", "app_tenancy"))
        .expect("apply outbox template");
    let schema = SchemaName::new("tenancy").expect("schema");
    let rt = runtime();

    for iteration in 0..20u128 {
        expire_lease(&mut admin);
        let old_type = format!("tenancy.e04_{iteration}_old");
        let new_type = format!("tenancy.e04_{iteration}_new");
        let stale_type = format!("tenancy.e04_{iteration}_stale");
        seed_outbox(
            &mut admin,
            Uuid::from_u128(0x0000_0000_0000_7000_8000_0000_0000_4000 + iteration * 4),
            &old_type,
        );

        // Old leader process acquires the lease (2 s TTL) and drains its row.
        let old = Harness::spawn(&db, &format!("relay-old-{iteration}"), 2);
        let ready = old.wait_for("READY", Duration::from_secs(10));
        assert!(ready.is_some(), "harness must print READY");
        let drained = old.wait_for("OUTCOME Drained", Duration::from_secs(10));
        assert!(
            drained.is_some(),
            "old leader must acquire the lease and drain"
        );
        old.signal("-STOP");

        // Lease expires; the new leader takes over and drains its row.
        expire_lease(&mut admin);
        seed_outbox(
            &mut admin,
            Uuid::from_u128(0x0000_0000_0000_7000_8000_0000_0000_4001 + iteration * 4),
            &new_type,
        );
        let new_leader = rt.block_on(async {
            let pool = relay_pool(&db).await;
            let mut relay =
                in_process_relay(&pool, &format!("relay-new-{iteration}"), schema.clone());
            relay.run_once().await.expect("new leader drains")
        });
        assert!(
            matches!(new_leader, RelayOutcome::Drained { .. }),
            "new leader must drain, got {new_leader:?}"
        );

        // A row is waiting when the old leader resumes.
        seed_outbox(
            &mut admin,
            Uuid::from_u128(0x0000_0000_0000_7000_8000_0000_0000_4002 + iteration * 4),
            &stale_type,
        );
        old.drain();
        old.signal("-CONT");
        let resumed = old.wait_for("OUTCOME", Duration::from_secs(5));
        let line = resumed.expect("old leader reports its next cycle");
        assert!(
            !line.contains("Drained"),
            "frozen old leader must not drain after resume: {line}"
        );
        assert_eq!(
            event_log_count(&mut admin, &stale_type),
            0,
            "frozen old leader must not append after resume"
        );

        // The live new leader completes the remaining row.
        rt.block_on(async {
            let pool = relay_pool(&db).await;
            let mut relay =
                in_process_relay(&pool, &format!("relay-new-{iteration}"), schema.clone());
            let done = relay.run_once().await.expect("new leader drains stale row");
            assert!(matches!(done, RelayOutcome::Drained { .. }));
        });
        assert_eq!(event_log_count(&mut admin, &old_type), 1);
        assert_eq!(event_log_count(&mut admin, &new_type), 1);
        assert_eq!(event_log_count(&mut admin, &stale_type), 1);
        old.shutdown();
    }
}
