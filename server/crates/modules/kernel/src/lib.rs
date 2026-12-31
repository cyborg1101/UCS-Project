//! `ums-kernel` — implementation crate of the kernel module (SAD v3.2 §10.2).
//!
//! `PF-T16` scope: the Technical Kernel's timers and maintenance scheduling
//! (plan §5.14): the epoch-fenced timer leader, the job scheduling wrappers over
//! the migrated `kernel.*` functions, the tenant-directory reader (`DEC-05`) and
//! the maintenance job definitions and jobs-role runner. The crate still holds
//! no other business rules; the remaining Kernel capabilities are P1.
#![forbid(unsafe_code)]
// Phase 0 crates encode SAD §10.3/§10.5 dependency edges with no logic (plan
// RST-02/RST-03, NI-05); the edges are real and are enforced by `xtask
// check-arch`, so declared-but-unreferenced dependencies are intentional.
#![allow(unused_crate_dependencies)]

pub mod error;
pub mod jobs;
pub mod maintenance;
pub mod tenants;
pub mod timer;

pub use error::KernelError;
pub use jobs::{cancel_job, schedule_job, ScheduleRequest};
pub use maintenance::{
    ensure_maintenance_schedules, ensure_maintenance_schedules_for_directory, job_consumer,
    MaintenanceJob, MaintenanceJobs, MaintenancePools, DEFAULT_MAINTENANCE_BATCH, JOBS_SCHEMA,
    JOBS_SUBSCRIPTION, JOB_DUE_EVENT, MAINTENANCE_JOBS,
};
pub use tenants::PgTenantDirectory;
pub use timer::{
    TimerLeader, TimerOutcome, DEFAULT_LEASE_TTL, DEFAULT_PUBLISH_BATCH, DEFAULT_TIMER_LEASE,
};

use ums_kernel_api::KernelApi;

/// Composition placeholder for the kernel implementation.
#[derive(Debug, Default, Clone, Copy)]
pub struct KernelModule;

impl KernelApi for KernelModule {}
