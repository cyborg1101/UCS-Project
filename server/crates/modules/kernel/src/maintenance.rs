//! Platform maintenance job schedules and the jobs-role job runner (`PF-T16`,
//! plan §5.14; SAD v3.2 §7.6, §12.5; `KRN-09`, `KRN-10`).
//!
//! The timer publishes `kernel.job_due`; the Relay drains the Kernel outbox into
//! `messaging.event_log`; the jobs-role runner is a `ums-messaging` consumer on
//! the `kernel` schema subscribed to `kernel.job_due` that dispatches each event
//! to the maintenance executor of its crate:
//!
//! | module | job_type | executor |
//! |---|---|---|
//! | `kernel` | `idempotency_purge` | `ums-idempotency::purge_expired` (`IDM-06`) |
//! | `messaging` | `purge_retention` | `ums-messaging::purge_retention` (`MSG-T08`) |
//! | `identity` | `purge_security_tables` | `ums-authn::purge_security_tables` (`ATH-13`) |
//! | `audit` | `ensure_month_partition` | `ums-audit::ensure_partition` (`AUD-09`) |
//! | `messaging` | `ensure_event_log_partition` | `ums-messaging::ensure_event_log_partitions` (`MSG-T09`) |

use std::fmt;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use ums_db::{ModulePool, TenantTx};
use ums_messaging::{
    Consumer, ConsumerConfig, Handler, HandlerError, RawEnvelope, SchemaName, SubscriptionId,
};
use ums_problem::CorrelationId;
use ums_tenancy_api::TenantDirectory;
use uuid::Uuid;

use crate::KernelError;

/// Event type the jobs-role runner subscribes to.
pub const JOB_DUE_EVENT: &str = "kernel.job_due";

/// Consumer name of the jobs-role runner (`messaging.subscription.consumer`;
/// `SubscriptionId` allows `[a-z0-9][a-z0-9_-]{0,63}`, no dots).
pub const JOBS_SUBSCRIPTION: &str = "kernel_jobs";

/// Module schema that owns the jobs runner's inbox, cursor and dead letters.
pub const JOBS_SCHEMA: &str = "kernel";

/// Default rows purged per maintenance tick per table.
pub const DEFAULT_MAINTENANCE_BATCH: usize = 1000;

/// One platform maintenance job definition scheduled per tenant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MaintenanceJob {
    /// Module named in `kernel.job_schedule.module` and `kernel.job_due.payload.module`.
    pub module: &'static str,
    /// Job type named in `kernel.job_schedule.job_type` and `payload.jobType`.
    pub job_type: &'static str,
    /// SQL interval literal of the recurrence.
    pub recurrence: &'static str,
    /// Tenant-scoped unique key (`kernel.job_schedule_unique_key_idx`).
    pub unique_key: &'static str,
}

/// The five maintenance schedules `PF-T16` owns (plan §5.14).
pub const MAINTENANCE_JOBS: [MaintenanceJob; 5] = [
    MaintenanceJob {
        module: "kernel",
        job_type: "idempotency_purge",
        recurrence: "1 hour",
        unique_key: "maintenance:idempotency_purge",
    },
    MaintenanceJob {
        module: "messaging",
        job_type: "purge_retention",
        recurrence: "1 hour",
        unique_key: "maintenance:messaging_retention",
    },
    MaintenanceJob {
        module: "identity",
        job_type: "purge_security_tables",
        recurrence: "1 hour",
        unique_key: "maintenance:authn_security_purge",
    },
    MaintenanceJob {
        module: "audit",
        job_type: "ensure_month_partition",
        recurrence: "1 day",
        unique_key: "maintenance:audit_partition",
    },
    MaintenanceJob {
        module: "messaging",
        job_type: "ensure_event_log_partition",
        recurrence: "1 day",
        unique_key: "maintenance:messaging_partition",
    },
];

/// Pools the maintenance executors run on (least-privilege `jobs`-role roles).
pub struct MaintenancePools {
    /// `app_kernel` pool: idempotency purge, messaging retention, partition
    /// pre-creation and the `kernel` consumer.
    pub kernel: ModulePool,
    /// `app_identity` pool: security-table purge (`ATH-13`).
    pub identity: ModulePool,
}

impl fmt::Debug for MaintenancePools {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MaintenancePools")
            .field("kernel", &self.kernel)
            .field("identity", &self.identity)
            .finish()
    }
}

/// Handler of `kernel.job_due` events: dispatches to the maintenance executors.
#[derive(Debug)]
pub struct MaintenanceJobs {
    pools: MaintenancePools,
}

impl MaintenanceJobs {
    /// Build the dispatcher over the executors' pools.
    #[must_use]
    pub fn new(pools: MaintenancePools) -> Self {
        Self { pools }
    }
}

#[async_trait]
impl Handler for MaintenanceJobs {
    async fn handle(&self, _tx: &mut TenantTx, _ev: &RawEnvelope) -> Result<(), HandlerError> {
        let _ = &self.pools;
        Err(HandlerError::Temporary(
            "maintenance dispatcher not implemented".to_string(),
        ))
    }
}

/// Ensure the five maintenance schedules exist for every tenant in `tenants`.
///
/// Idempotent: a tenant that already has a schedule row is left untouched.
/// Returns the number of schedule rows created.
///
/// # Errors
/// Returns [`KernelError::Db`] for a database failure.
pub async fn ensure_maintenance_schedules(
    _pool: &ModulePool,
    _tenants: &[Uuid],
    _first_due: DateTime<Utc>,
    _correlation: &CorrelationId,
) -> Result<usize, KernelError> {
    Err(KernelError::NotImplemented("maintenance schedules"))
}

/// Ensure the maintenance schedules for every tenant returned by `directory`
/// (`ums-tenancy-api::TenantDirectory`, read outside any transaction).
///
/// # Errors
/// Returns [`KernelError::Db`] when reading the directory or the database fails.
pub async fn ensure_maintenance_schedules_for_directory(
    _pool: &ModulePool,
    _directory: &dyn TenantDirectory,
    _first_due: DateTime<Utc>,
    _correlation: &CorrelationId,
) -> Result<usize, KernelError> {
    Err(KernelError::NotImplemented("maintenance schedules"))
}

/// Build the jobs-role consumer for `kernel.job_due` over `pool` (`app_kernel`).
///
/// # Errors
/// Returns [`KernelError::InvalidArgument`] when the subscription or schema
/// identifiers cannot be built, and [`KernelError::Db`] when the consumer
/// cannot be constructed.
pub fn job_consumer(
    _pool: ModulePool,
    _jobs: MaintenanceJobs,
) -> Result<Consumer<MaintenanceJobs>, KernelError> {
    let _config = ConsumerConfig::new(
        SubscriptionId::new(JOBS_SUBSCRIPTION)
            .map_err(|err| KernelError::InvalidArgument(err.to_string()))?,
        SchemaName::new(JOBS_SCHEMA)
            .map_err(|err| KernelError::InvalidArgument(err.to_string()))?,
        vec![JOB_DUE_EVENT.to_string()],
    );
    Err(KernelError::NotImplemented("job consumer"))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used)]

    use super::{JOBS_SCHEMA, JOBS_SUBSCRIPTION, JOB_DUE_EVENT, MAINTENANCE_JOBS};
    use ums_messaging::{SchemaName, SubscriptionId};

    // trace: PF-T16, KRN-09, KRN-10, SAD-7.6
    #[test]
    fn maintenance_definitions_are_unique_and_valid() {
        assert_eq!(MAINTENANCE_JOBS.len(), 5);
        let mut keys: Vec<&str> = MAINTENANCE_JOBS.iter().map(|j| j.unique_key).collect();
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(keys.len(), 5, "unique keys must be distinct");
        for job in MAINTENANCE_JOBS {
            assert!(!job.module.is_empty());
            assert!(!job.job_type.is_empty());
            assert!(!job.recurrence.is_empty());
        }
        assert!(SubscriptionId::new(JOBS_SUBSCRIPTION).is_ok());
        assert!(SchemaName::new(JOBS_SCHEMA).is_ok());
        assert_eq!(JOB_DUE_EVENT, "kernel.job_due");
    }
}
