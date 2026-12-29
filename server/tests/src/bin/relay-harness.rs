//! `relay-harness` — standalone relay process for `MSG-E04` (PF-T12, plan
//! §5.11.4; SAD v3.2 §17.5; `DEC-PF-13`).
//!
//! Runs the real [`ums_messaging::Relay`] in its own process so the test can
//! freeze it (SIGSTOP), let its writer lease expire, let a new leader take
//! over, then resume it (SIGCONT) and assert its writes are rejected.
//!
//! Environment: `UMS_HARNESS_HOST`, `UMS_HARNESS_PORT`, `UMS_HARNESS_DB`,
//! `UMS_HARNESS_USER`, `UMS_HARNESS_PASSWORD`, `UMS_HARNESS_HOLDER`,
//! `UMS_HARNESS_SCHEMAS` (comma-separated), `UMS_HARNESS_BATCH`,
//! `UMS_HARNESS_LEASE_TTL_SECS`.
#![allow(clippy::expect_used)]

use std::time::Duration;

use ums_config::{DbSettings, Secret};
use ums_db::lease::HolderId;
use ums_db::{ModuleName, ModulePool, PoolSpec, TxProfile};
use ums_messaging::{Relay, RelayConfig, SchemaName};

fn env_or(name: &str, default: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| default.to_string())
}

#[tokio::main]
async fn main() {
    let port: u16 = env_or("UMS_HARNESS_PORT", "5432").parse().expect("port");
    let settings = DbSettings {
        host: env_or("UMS_HARNESS_HOST", "127.0.0.1"),
        port,
        database: env_or("UMS_HARNESS_DB", "postgres"),
        user: env_or("UMS_HARNESS_USER", "app_relay"),
        password: Secret::new(env_or("UMS_HARNESS_PASSWORD", "").into_bytes()),
    };
    let holder = HolderId::new(&env_or("UMS_HARNESS_HOLDER", "relay-harness")).expect("holder");
    let schemas: Vec<SchemaName> = env_or("UMS_HARNESS_SCHEMAS", "tenancy")
        .split(',')
        .filter(|value| !value.trim().is_empty())
        .map(|value| SchemaName::new(value.trim()).expect("schema"))
        .collect();
    let lease_ttl_secs: u64 = env_or("UMS_HARNESS_LEASE_TTL_SECS", "15")
        .parse()
        .expect("lease ttl");
    let batch: usize = env_or("UMS_HARNESS_BATCH", "100").parse().expect("batch");

    let pool = ModulePool::connect(
        &settings,
        &PoolSpec::new(ModuleName::Relay, 1, TxProfile::Background),
    )
    .await
    .expect("connect relay pool");
    let mut relay = Relay::new(
        pool,
        RelayConfig {
            holder,
            schemas,
            batch,
            lease_ttl: Duration::from_secs(lease_ttl_secs),
        },
    )
    .expect("relay");

    println!("READY");
    loop {
        match relay.run_once().await {
            Ok(outcome) => println!("OUTCOME {outcome:?}"),
            Err(err) => println!("ERROR {err}"),
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}
