//! `DB-T16`: pools exist only for modules in the role file; requesting an
//! unregistered pool fails. Also pins the SAD §13.3 defaults parsed from the
//! role Pools files.
#![allow(clippy::expect_used, clippy::unwrap_used)]

mod common;

use std::time::Duration;

use common::pools_dir;
use ums_config::Role;
use ums_db::{DbError, ModuleName, PoolRegistry, TxProfile};

// trace: PF-T06, DB-T16, SAD-13.1, SAD-13.3
#[test]
fn db_t16_pools_exist_only_for_modules_in_the_role_file() {
    let dir = pools_dir();
    let api = PoolRegistry::load(&dir.join("api.toml"), Role::Api).expect("api.toml parses");
    assert_eq!(api.role(), Role::Api);
    assert_eq!(api.len(), 16);
    assert!(api.contains(ModuleName::Exam));
    assert!(api.contains(ModuleName::Platform));
    assert!(!api.contains(ModuleName::Reporting));
    assert!(!api.contains(ModuleName::Audit));

    let exam = api.spec_for(ModuleName::Exam).expect("api has exam");
    assert_eq!(exam.module, ModuleName::Exam);
    assert_eq!(exam.size, 4);
    assert_eq!(exam.acquire_timeout, Duration::from_millis(1_000));
    assert_eq!(exam.idle, Duration::from_secs(30));
    assert_eq!(exam.max_lifetime, Duration::from_secs(30 * 60));

    assert_eq!(
        api.spec_for(ModuleName::Reporting),
        Err(DbError::PoolNotConfigured(ModuleName::Reporting))
    );

    let jobs = PoolRegistry::load(&dir.join("jobs.toml"), Role::Jobs).expect("jobs.toml parses");
    assert_eq!(jobs.len(), 15);
    assert!(jobs.contains(ModuleName::Reporting));
    assert!(jobs.contains(ModuleName::Kernel));
    assert!(!jobs.contains(ModuleName::Platform));
    let kernel = jobs.spec_for(ModuleName::Kernel).expect("jobs has kernel");
    assert_eq!(kernel.size, 1);
    assert_eq!(kernel.acquire_timeout, Duration::from_secs(30));

    let relay =
        PoolRegistry::load(&dir.join("relay.toml"), Role::Relay).expect("relay.toml parses");
    assert_eq!(relay.len(), 1);
    assert!(relay.contains(ModuleName::Relay));
    assert!(!relay.contains(ModuleName::Kernel));

    let scheduler = PoolRegistry::load(&dir.join("scheduler.toml"), Role::Scheduler)
        .expect("scheduler.toml parses");
    assert_eq!(scheduler.len(), 2);
    assert!(scheduler.contains(ModuleName::Kernel));
    assert!(scheduler.contains(ModuleName::Audit));
    assert!(scheduler.spec_for(ModuleName::Audit).is_ok());

    assert_eq!(ModuleName::parse("kernel"), Some(ModuleName::Kernel));
    assert_eq!(ModuleName::parse("bogus"), None);
    assert_eq!(ModuleName::Kernel.db_role(), "app_kernel");
    assert_eq!(ModuleName::Audit.db_role(), "app_audit_chainer");
    assert_eq!(ModuleName::Relay.db_role(), "app_relay");
    assert_eq!(ModuleName::Reporting.db_role(), "app_reporting");
}

// trace: PF-T06, DB-T16, SAD-13.1
#[test]
fn db_t16_invalid_role_files_are_rejected() {
    // Control: a minimal valid role file parses (so the rejection checks below
    // cannot pass vacuously).
    assert!(PoolRegistry::parse(
        Role::Api,
        "[role]\nname = \"api\"\ninstances = 1\n[modules]\nexam = 1\n"
    )
    .is_ok());
    assert!(PoolRegistry::parse(
        Role::Api,
        "[role]\nname = \"api\"\ninstances = 1\n[modules]\nbogus = 1\n"
    )
    .is_err());
    assert!(PoolRegistry::parse(
        Role::Api,
        "[role]\nname = \"jobs\"\ninstances = 1\n[modules]\nexam = 1\n"
    )
    .is_err());
    assert!(PoolRegistry::parse(
        Role::Api,
        "[role]\nname = \"api\"\ninstances = 1\n[modules]\nexam = 0\n"
    )
    .is_err());
    assert!(PoolRegistry::parse(
        Role::Api,
        "[role]\nname = \"api\"\ninstances = 0\n[modules]\nexam = 1\n"
    )
    .is_err());
    assert!(PoolRegistry::parse(
        Role::Api,
        "[role]\nname = \"api\"\ninstances = 1\n[modules]\nexam = 1\nexam = 2\n"
    )
    .is_err());
    assert!(PoolRegistry::parse(
        Role::Realtime,
        "[role]\nname = \"realtime\"\ninstances = 1\n[modules]\nexam = 1\n"
    )
    .is_err());
    assert_eq!(TxProfile::for_role(Role::Api), TxProfile::Interactive);
    assert_eq!(TxProfile::for_role(Role::Jobs), TxProfile::Background);
}
