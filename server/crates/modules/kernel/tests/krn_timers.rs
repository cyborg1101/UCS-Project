//! `KRN-01`, `KRN-02`, `KRN-03`, `KRN-09`, `KRN-10` acceptance tests for
//! `ums-kernel` (`PF-T16`, plan §5.14; SAD v3.2 §7.6, §12.3, §12.5).
//!
//! Container tests (PostgreSQL 17 via `ums-test-kit`); verified on Linux CI
//! (`DEC-17`) and BLOCKED on a host without Docker.
#![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)]

mod common;

use std::time::Duration;

use chrono::{DateTime, Months, Utc};
use serde_json::json;
use ums_db::lease::HolderId;
use ums_db::{ModuleName, TxProfile};
use ums_kernel::{
    ensure_maintenance_schedules, ensure_maintenance_schedules_for_directory, job_consumer,
    schedule_job, KernelError, MaintenanceJobs, MaintenancePools, PgTenantDirectory,
    ScheduleRequest, TimerLeader, TimerOutcome,
};
use ums_messaging::{PollOutcome, Relay, RelayConfig, SchemaName};
use ums_test_kit::identity;
use uuid::Uuid;

/// Schedule one one-shot job due `minutes_ago` minutes in the past.
async fn schedule_due(
    pool: &ums_db::ModulePool,
    tenant: Uuid,
    job_type: &str,
    unique_key: &str,
) -> Uuid {
    let request = ScheduleRequest {
        module: "kernel",
        job_type,
        due_at: Utc::now() - chrono::Duration::minutes(1),
        payload: json!({ "probe": true }),
        recurrence: None,
        unique_key: Some(unique_key),
    };
    schedule_job(pool, tenant, &request, &common::correlation())
        .await
        .expect("schedule due job")
}

/// Publish every due job through one timer tick and return the outcome.
async fn tick(leader: &mut TimerLeader) -> TimerOutcome {
    leader.run_once().await.expect("timer tick")
}

// trace: PF-T16, KRN-01, SAD-7.6, SAD-13.2
#[test]
fn krn_01_two_timer_leaders_publish_exactly_one_job_due_per_job_tenant_due_time() {
    let _guard = common::container_guard();
    let (db, mut admin) = common::setup();
    let rt = common::runtime();
    let tenant_aa = common::tenant(common::TENANT_AA);
    let pool_a = rt.block_on(common::pool_for(
        &db,
        "app_kernel",
        ModuleName::Kernel,
        2,
        TxProfile::Background,
    ));
    let pool_b = rt.block_on(common::pool_for(
        &db,
        "app_kernel",
        ModuleName::Kernel,
        2,
        TxProfile::Background,
    ));

    // Plan §7.5 (`EC-03`): the concurrency test runs N = 20 consecutive times;
    // a single failure is a failure. The blocking admin client stays outside
    // every `rt.block_on`.
    for round in 0..20u32 {
        let key = format!("krn-01-{round}");
        let job = rt.block_on(async {
            let job = schedule_due(&pool_a, tenant_aa, "probe_tick", &key).await;

            let mut leader_a = TimerLeader::new(
                pool_a.clone(),
                HolderId::new("krn01-timer-a").expect("holder"),
                Duration::from_secs(15),
                100,
            )
            .expect("leader a");
            let mut leader_b = TimerLeader::new(
                pool_b.clone(),
                HolderId::new("krn01-timer-b").expect("holder"),
                Duration::from_secs(15),
                100,
            )
            .expect("leader b");

            let first = tick(&mut leader_a).await;
            let epoch = match first {
                TimerOutcome::Published { published, epoch } => {
                    assert_eq!(
                        published, 1,
                        "round {round}: exactly the due job is published"
                    );
                    epoch
                }
                other => panic!("round {round}: expected Published, got {other:?}"),
            };
            assert!(
                epoch > 0,
                "round {round}: the lease carries a fencing epoch"
            );
            assert_eq!(leader_a.epoch(), Some(epoch));
            assert!(leader_a.is_leader());

            let second = tick(&mut leader_b).await;
            assert_eq!(
                second,
                TimerOutcome::NotLeader,
                "round {round}: the second leader is idle while the lease is live"
            );
            assert!(!leader_b.is_leader());

            leader_a.release_lease().await.expect("release timer lease");
            job
        });

        let rows = common::outbox_for(&mut admin, job);
        assert_eq!(
            rows.len(),
            1,
            "round {round}: exactly one job_due per (job, tenant, due time)"
        );
        assert_eq!(rows[0].event_type, "kernel.job_due");
        assert_eq!(rows[0].tenant_id, common::TENANT_AA);
        assert_eq!(
            common::schedule_rows(&mut admin, job),
            0,
            "round {round}: the one-shot schedule row is removed by the publication"
        );
    }
}

// trace: PF-T16, KRN-02, SAD-13.2
#[test]
fn krn_02_frozen_leader_resuming_after_lease_expiry_is_rejected_by_epoch() {
    let _guard = common::container_guard();
    let (db, mut admin) = common::setup();
    let rt = common::runtime();
    let tenant_aa = common::tenant(common::TENANT_AA);

    let (pool, first_job, mut frozen, first_epoch) = rt.block_on(async {
        let pool = common::pool_for(
            &db,
            "app_kernel",
            ModuleName::Kernel,
            2,
            TxProfile::Background,
        )
        .await;
        let first_job = schedule_due(&pool, tenant_aa, "probe_tick", "krn-02-first").await;

        let mut frozen = TimerLeader::new(
            pool.clone(),
            HolderId::new("krn02-frozen").expect("holder"),
            Duration::from_secs(1),
            100,
        )
        .expect("frozen leader");
        let first = tick(&mut frozen).await;
        let first_epoch = match first {
            TimerOutcome::Published { published, epoch } => {
                assert_eq!(published, 1);
                epoch
            }
            other => panic!("expected Published, got {other:?}"),
        };
        (pool, first_job, frozen, first_epoch)
    });

    // The leader is frozen: no renewal. Simulate the 1 s lease TTL elapsing
    // deterministically through the admin connection (the blocking client stays
    // outside the Tokio runtime; same pattern as the messaging lease tests) so
    // the test has no wall-clock sleep margin to flake on.
    admin
        .execute(
            "UPDATE kernel.leader_lease SET expires_at = now() - interval '1 second' \
             WHERE name = 'kernel.timers'",
            &[],
        )
        .expect("expire the timer lease");

    let second_job = rt.block_on(async move {
        let mut fresh = TimerLeader::new(
            pool.clone(),
            HolderId::new("krn02-fresh").expect("holder"),
            Duration::from_secs(15),
            100,
        )
        .expect("fresh leader");
        let takeover = tick(&mut fresh).await;
        let second_epoch = match takeover {
            TimerOutcome::Published { published, epoch } => {
                assert_eq!(published, 0, "nothing else is due yet");
                epoch
            }
            other => panic!("expected Published, got {other:?}"),
        };
        assert!(
            second_epoch > first_epoch,
            "the takeover bumps the epoch ({second_epoch} <= {first_epoch})"
        );

        let second_job = schedule_due(&pool, tenant_aa, "probe_tick", "krn-02-second").await;

        // The frozen leader resumes with its stale epoch: the renewal is
        // rejected by the epoch and nothing is written.
        let resumed = tick(&mut frozen).await;
        assert_eq!(
            resumed,
            TimerOutcome::LeaseLost,
            "a stale epoch cannot publish"
        );
        assert!(
            !frozen.is_leader(),
            "the fenced leader drops the stale lease"
        );

        fresh.release_lease().await.expect("release fresh lease");
        second_job
    });

    assert_eq!(
        common::outbox_for(&mut admin, first_job).len(),
        1,
        "the first job was published by the leader that held the lease"
    );
    assert_eq!(
        common::outbox_for(&mut admin, second_job).len(),
        0,
        "a frozen leader resuming after expiry writes nothing"
    );
    assert_eq!(
        common::schedule_rows(&mut admin, second_job),
        1,
        "the unpublished job is still pending for the live leader"
    );
}

// trace: PF-T16, KRN-03, SAD-12.3, SAD-7.6
#[test]
fn krn_03_two_tenants_produce_two_events_with_correct_tenant_ids() {
    let _guard = common::container_guard();
    let (db, mut admin) = common::setup();
    let rt = common::runtime();
    let tenant_aa = common::tenant(common::TENANT_AA);
    let tenant_bb = common::tenant(common::TENANT_BB);

    let (job_aa, job_bb) = rt.block_on(async {
        let pool = common::pool_for(
            &db,
            "app_kernel",
            ModuleName::Kernel,
            2,
            TxProfile::Background,
        )
        .await;
        let job_aa = schedule_due(&pool, tenant_aa, "probe_tick", "krn-03").await;
        let job_bb = schedule_due(&pool, tenant_bb, "probe_tick", "krn-03").await;
        assert_ne!(job_aa, job_bb, "each tenant gets its own job row");

        let mut leader = TimerLeader::new(
            pool.clone(),
            HolderId::new("krn03-timer").expect("holder"),
            Duration::from_secs(15),
            100,
        )
        .expect("leader");
        let outcome = tick(&mut leader).await;
        match outcome {
            TimerOutcome::Published { published, .. } => {
                assert_eq!(published, 2, "two tenants produce two events");
            }
            other => panic!("expected Published, got {other:?}"),
        }
        leader.release_lease().await.expect("release");
        (job_aa, job_bb)
    });

    for (job, tenant) in [(job_aa, common::TENANT_AA), (job_bb, common::TENANT_BB)] {
        let rows = common::outbox_for(&mut admin, job);
        assert_eq!(rows.len(), 1, "one event per tenant");
        assert_eq!(rows[0].event_type, "kernel.job_due");
        assert_eq!(
            rows[0].tenant_id, tenant,
            "the event carries its own tenant"
        );
        assert_eq!(
            rows[0].payload.get("jobId").and_then(|v| v.as_str()),
            Some(job.to_string().as_str())
        );
        assert_eq!(
            rows[0].payload.get("jobType").and_then(|v| v.as_str()),
            Some("probe_tick")
        );
    }
}

// trace: PF-T16, KRN-03, KRN-09, SAD-7.6
#[test]
fn krn_03_schedule_job_rejects_an_invalid_recurrence_as_invalid_argument() {
    let _guard = common::container_guard();
    let (db, mut admin) = common::setup();
    let rt = common::runtime();
    let tenant_aa = common::tenant(common::TENANT_AA);

    rt.block_on(async {
        let pool = common::pool_for(
            &db,
            "app_kernel",
            ModuleName::Kernel,
            2,
            TxProfile::Background,
        )
        .await;
        for bad in [
            "nonsense",
            "0 seconds",
            "-1 hour",
            "1 fortnight",
            "1 day 2 hours",
        ] {
            let request = ScheduleRequest {
                module: "kernel",
                job_type: "probe_tick",
                due_at: Utc::now(),
                payload: json!({}),
                recurrence: Some(bad),
                unique_key: Some("krn-03-bad-recurrence"),
            };
            let error = schedule_job(&pool, tenant_aa, &request, &common::correlation())
                .await
                .expect_err("an invalid recurrence must be rejected");
            assert!(
                matches!(error, KernelError::InvalidArgument(_)),
                "{bad:?} must be InvalidArgument, got {error:?}"
            );
            assert_eq!(
                error.status(),
                400,
                "{bad:?} must map to HTTP 400, not a retryable database failure"
            );
            assert_eq!(
                error.retry_after_seconds(),
                None,
                "{bad:?} must not be retryable"
            );
        }
    });

    let rows: i64 = admin
        .query_one(
            "SELECT count(*)::bigint FROM kernel.job_schedule \
             WHERE unique_key = 'krn-03-bad-recurrence'",
            &[],
        )
        .expect("count schedule rows")
        .get(0);
    assert_eq!(
        rows, 0,
        "no schedule row is written for an invalid recurrence"
    );
}

// trace: PF-T16, KRN-09, IDM-06, MSG-T08, ATH-13, SAD-7.6, SAD-12.5
#[test]
fn krn_09_maintenance_jobs_are_emitted_per_tenant_and_executed_by_the_jobs_role_runner() {
    let _guard = common::container_guard();
    let (db, mut admin) = common::setup();
    let rt = common::runtime();

    // Seed rows every purge must delete (expired) and rows it must keep (live).
    let two_hours_ago = (Utc::now() - chrono::Duration::hours(2)).to_rfc3339();
    let twenty_hours_ahead = (Utc::now() + chrono::Duration::hours(20)).to_rfc3339();
    admin
        .execute(
            "INSERT INTO kernel.idempotency_key
               (tenant_id, key, request_hash, status, response_status, response_body, expires_at)
             VALUES
               ($1::text::uuid, 'krn09-expired', decode(repeat('ab', 32), 'hex'), 'completed', 200,
                decode('7b7d', 'hex'), $2::text::timestamptz),
               ($1::text::uuid, 'krn09-live', decode(repeat('ab', 32), 'hex'), 'completed', 200,
                decode('7b7d', 'hex'), $3::text::timestamptz)",
            &[&common::TENANT_AA, &two_hours_ago, &twenty_hours_ahead],
        )
        .expect("seed idempotency keys");
    identity::seed_revocation(
        &mut admin,
        common::TENANT_AA,
        "krn09-old-revocation",
        &(Utc::now() - chrono::Duration::hours(25)).to_rfc3339(),
    )
    .expect("seed old revocation");
    identity::seed_revocation(
        &mut admin,
        common::TENANT_AA,
        "krn09-fresh-revocation",
        &(Utc::now() - chrono::Duration::hours(1)).to_rfc3339(),
    )
    .expect("seed fresh revocation");
    identity::seed_used_jti(
        &mut admin,
        common::TENANT_AA,
        "krn09-old-dpop",
        &(Utc::now() - chrono::Duration::minutes(11)).to_rfc3339(),
    )
    .expect("seed old dpop jti");
    identity::seed_used_jti(
        &mut admin,
        common::TENANT_AA,
        "krn09-fresh-dpop",
        &(Utc::now() - chrono::Duration::minutes(1)).to_rfc3339(),
    )
    .expect("seed fresh dpop jti");
    admin
        .batch_execute(
            "INSERT INTO messaging.event_dedup (event_id, log_seq, inserted_at) VALUES
               ('0193e4f0-0000-7000-8000-000000000101', 1, now() - interval '31 days'),
               ('0193e4f0-0000-7000-8000-000000000102', 2, now() - interval '1 day');",
        )
        .expect("seed event_dedup rows");

    rt.block_on(async {
        let kernel_pool = common::pool_for(
            &db,
            "app_kernel",
            ModuleName::Kernel,
            2,
            TxProfile::Background,
        )
        .await;
        let directory = PgTenantDirectory::new(kernel_pool.clone());
        let corr = common::correlation();
        let first_due = Utc::now() - chrono::Duration::minutes(1);

        let created =
            ensure_maintenance_schedules_for_directory(&kernel_pool, &directory, first_due, &corr)
                .await
                .expect("ensure maintenance schedules");
        assert_eq!(created, 10, "five maintenance jobs for each dev tenant");
        let again =
            ensure_maintenance_schedules_for_directory(&kernel_pool, &directory, first_due, &corr)
                .await
                .expect("ensure idempotent");
        assert_eq!(again, 0, "a second registration creates nothing");

        // The jobs-role runner subscribes first: `subscribe` seeds the cursor
        // at the head of the log, so the events appended afterwards are the
        // ones it consumes (a consumer starts at the head, K09-T19).
        let consumer_pool = common::pool_for(
            &db,
            "app_kernel",
            ModuleName::Kernel,
            1,
            TxProfile::Background,
        )
        .await;
        let identity_pool = common::pool_for(
            &db,
            "app_identity",
            ModuleName::Identity,
            1,
            TxProfile::Background,
        )
        .await;
        let jobs = MaintenanceJobs::new(MaintenancePools {
            kernel: kernel_pool.clone(),
            identity: identity_pool,
        });
        let consumer = job_consumer(consumer_pool, jobs).expect("job consumer");
        consumer.subscribe().await.expect("subscribe kernel_jobs");

        let mut leader = TimerLeader::new(
            kernel_pool.clone(),
            HolderId::new("krn09-timer").expect("holder"),
            Duration::from_secs(15),
            100,
        )
        .expect("timer leader");
        match leader.run_once().await.expect("timer tick") {
            TimerOutcome::Published { published, .. } => {
                assert_eq!(published, 10, "every due schedule is published once");
            }
            other => panic!("expected Published, got {other:?}"),
        }
        leader.release_lease().await.expect("release timer lease");

        // The Relay drains kernel.outbox into messaging.event_log.
        let relay_pool = common::pool_for(
            &db,
            "app_relay",
            ModuleName::Relay,
            1,
            TxProfile::Background,
        )
        .await;
        let mut relay = Relay::new(
            relay_pool,
            RelayConfig {
                holder: HolderId::new("krn09-relay").expect("holder"),
                schemas: vec![SchemaName::new("kernel").expect("kernel schema")],
                batch: 100,
                lease_ttl: Duration::from_secs(15),
            },
        )
        .expect("relay");
        match relay.run_once().await.expect("relay tick") {
            ums_messaging::RelayOutcome::Drained {
                fetched, appended, ..
            } => {
                assert_eq!(fetched, 10, "the ten due jobs are drained");
                assert_eq!(appended, 10, "the ten job_due events reach the log");
            }
            other => panic!("expected Drained, got {other:?}"),
        }

        let mut handled = 0_u64;
        let mut dead_lettered = 0_u64;
        let mut retried = 0_u64;
        for _ in 0..10 {
            match consumer.poll_once().await.expect("poll kernel.job_due") {
                PollOutcome::Processed {
                    handled: h,
                    parked,
                    dead_lettered: d,
                    retried: r,
                } => {
                    assert_eq!(parked, 0, "no maintenance job parks");
                    handled += h;
                    dead_lettered += d;
                    retried += r;
                    if handled == 10 {
                        break;
                    }
                }
                PollOutcome::Idle => break,
                PollOutcome::LostLock => {}
            }
        }
        assert_eq!(
            handled, 10,
            "every maintenance job is applied by the runner"
        );
        assert_eq!(dead_lettered, 0, "no maintenance job dead-letters");
        assert_eq!(retried, 0, "no maintenance job needs a retry");
    });

    let expired_keys: i64 = admin
        .query_one(
            "SELECT count(*)::bigint FROM kernel.idempotency_key WHERE key = 'krn09-expired'",
            &[],
        )
        .expect("count expired idempotency key")
        .get(0);
    assert_eq!(expired_keys, 0, "IDM-06 purge deleted the expired key");
    let live_keys: i64 = admin
        .query_one(
            "SELECT count(*)::bigint FROM kernel.idempotency_key WHERE key = 'krn09-live'",
            &[],
        )
        .expect("count live idempotency key")
        .get(0);
    assert_eq!(live_keys, 1, "IDM-06 purge kept the live key");

    let revocations =
        identity::count_revocations(&mut admin, common::TENANT_AA).expect("count revocations");
    assert_eq!(
        revocations, 1,
        "ATH-13 purge kept only the fresh revocation"
    );
    let jtis = identity::count_used_jtis(&mut admin, common::TENANT_AA).expect("count dpop jtis");
    assert_eq!(jtis, 1, "ATH-13 purge kept only the fresh DPoP jti");

    let old_dedup: i64 = admin
        .query_one(
            "SELECT count(*)::bigint FROM messaging.event_dedup
              WHERE event_id = '0193e4f0-0000-7000-8000-000000000101'",
            &[],
        )
        .expect("count old dedup row")
        .get(0);
    assert_eq!(
        old_dedup, 0,
        "MSG-T08 purge deleted the 31-day-old dedup row"
    );
    let fresh_dedup: i64 = admin
        .query_one(
            "SELECT count(*)::bigint FROM messaging.event_dedup
              WHERE event_id = '0193e4f0-0000-7000-8000-000000000102'",
            &[],
        )
        .expect("count fresh dedup row")
        .get(0);
    assert_eq!(fresh_dedup, 1, "MSG-T08 purge kept the 1-day-old dedup row");
}

/// Poll a job consumer until it reaches `Idle`, summing the outcomes.
async fn drain(consumer: &ums_messaging::Consumer<MaintenanceJobs>) -> (u64, u64, u64) {
    let mut handled = 0_u64;
    let mut dead_lettered = 0_u64;
    let mut retried = 0_u64;
    for _ in 0..10 {
        match consumer.poll_once().await.expect("poll kernel.job_due") {
            PollOutcome::Processed {
                handled: h,
                parked,
                dead_lettered: d,
                retried: r,
            } => {
                assert_eq!(parked, 0, "no maintenance job parks");
                handled += h;
                dead_lettered += d;
                retried += r;
            }
            PollOutcome::Idle => break,
            PollOutcome::LostLock => {}
        }
    }
    (handled, dead_lettered, retried)
}

// trace: PF-T16, KRN-10, AUD-09, MSG-T09, SAD-12.5
#[test]
fn krn_10_partition_precreation_runs_on_schedule_and_forced_failure_raises_metric() {
    let _guard = common::container_guard();
    let (db, mut admin) = common::setup();
    let rt = common::runtime();
    let tenant_aa = common::tenant(common::TENANT_AA);
    let tenant_bb = common::tenant(common::TENANT_BB);
    let next_month: DateTime<Utc> = Utc::now() + Months::new(1);
    let suffix = next_month.format("%Y%m").to_string();

    rt.block_on(async {
        let kernel_pool = common::pool_for(
            &db,
            "app_kernel",
            ModuleName::Kernel,
            2,
            TxProfile::Background,
        )
        .await;
        let identity_pool = common::pool_for(
            &db,
            "app_identity",
            ModuleName::Identity,
            1,
            TxProfile::Background,
        )
        .await;
        let corr = common::correlation();
        let first_due = Utc::now() - chrono::Duration::minutes(1);

        let created = ensure_maintenance_schedules(&kernel_pool, &[tenant_aa], first_due, &corr)
            .await
            .expect("ensure schedules");
        assert_eq!(created, 5, "the five maintenance jobs are registered");

        // The jobs-role runner subscribes before the events are appended: the
        // cursor seeds at the head of the log on first use (K09-T19).
        let consumer_pool = common::pool_for(
            &db,
            "app_kernel",
            ModuleName::Kernel,
            1,
            TxProfile::Background,
        )
        .await;
        let jobs = MaintenanceJobs::new(MaintenancePools {
            kernel: kernel_pool.clone(),
            identity: identity_pool.clone(),
        });
        let consumer = job_consumer(consumer_pool.clone(), jobs).expect("job consumer");
        consumer.subscribe().await.expect("subscribe kernel_jobs");

        let mut leader = TimerLeader::new(
            kernel_pool.clone(),
            HolderId::new("krn10-timer").expect("holder"),
            Duration::from_secs(15),
            100,
        )
        .expect("timer leader");
        match leader.run_once().await.expect("timer tick") {
            TimerOutcome::Published { published, .. } => assert_eq!(published, 5),
            other => panic!("expected Published, got {other:?}"),
        }
        leader.release_lease().await.expect("release timer lease");

        let relay_pool = common::pool_for(
            &db,
            "app_relay",
            ModuleName::Relay,
            1,
            TxProfile::Background,
        )
        .await;
        let mut relay = Relay::new(
            relay_pool,
            RelayConfig {
                holder: HolderId::new("krn10-relay").expect("holder"),
                schemas: vec![SchemaName::new("kernel").expect("kernel schema")],
                batch: 100,
                lease_ttl: Duration::from_secs(15),
            },
        )
        .expect("relay");
        relay.run_once().await.expect("relay tick");

        let (handled, dead_lettered, retried) = drain(&consumer).await;
        assert_eq!(handled, 5, "the five scheduled maintenance jobs ran");
        assert_eq!(dead_lettered, 0);
        assert_eq!(retried, 0);
        // Release the phase-one connection before the failing consumer opens one
        // (app_kernel CONNECTION LIMIT is 4).
        drop(consumer);
        consumer_pool.close().await;

        // Forced failure: the same partition jobs on a role without EXECUTE.
        let audit_before = ums_audit::partition_failure_metrics().audit_partition_failures_total();
        let messaging_before =
            ums_messaging::partition_failure_metrics().messaging_partition_failures_total();
        for (module, job_type, key) in [
            ("audit", "ensure_month_partition", "krn-10-fail-audit"),
            (
                "messaging",
                "ensure_event_log_partition",
                "krn-10-fail-messaging",
            ),
        ] {
            schedule_job(
                &kernel_pool,
                tenant_bb,
                &ScheduleRequest {
                    module,
                    job_type,
                    due_at: Utc::now() - chrono::Duration::minutes(1),
                    payload: json!({}),
                    recurrence: None,
                    unique_key: Some(key),
                },
                &corr,
            )
            .await
            .expect("schedule failing partition job");
        }
        let mut leader = TimerLeader::new(
            kernel_pool.clone(),
            HolderId::new("krn10-timer-2").expect("holder"),
            Duration::from_secs(15),
            100,
        )
        .expect("second timer leader");
        match leader.run_once().await.expect("second timer tick") {
            TimerOutcome::Published { published, .. } => assert_eq!(published, 2),
            other => panic!("expected Published, got {other:?}"),
        }
        leader.release_lease().await.expect("release second lease");

        // The same relay instance drains the two new events (app_relay has
        // CONNECTION LIMIT 1 and its lease is still held).
        relay.run_once().await.expect("second relay tick");

        let failing_pool = common::pool_for(
            &db,
            "app_tenancy",
            ModuleName::Tenancy,
            1,
            TxProfile::Background,
        )
        .await;
        let failing_consumer_pool = common::pool_for(
            &db,
            "app_kernel",
            ModuleName::Kernel,
            1,
            TxProfile::Background,
        )
        .await;
        let failing_jobs = MaintenanceJobs::new(MaintenancePools {
            kernel: failing_pool,
            identity: identity_pool,
        });
        let failing_consumer =
            job_consumer(failing_consumer_pool, failing_jobs).expect("failing job consumer");
        failing_consumer
            .subscribe()
            .await
            .expect("subscribe kernel_jobs");
        // One poll only: a retry rewinds the cursor, so further polls would
        // retry the same two jobs again and raise the metrics once more.
        let outcome = failing_consumer
            .poll_once()
            .await
            .expect("failing poll kernel.job_due");
        match outcome {
            PollOutcome::Processed {
                handled: h,
                parked,
                dead_lettered: d,
                retried: r,
            } => {
                assert_eq!(parked, 0);
                assert_eq!(h, 0, "both partition jobs were attempted and failed");
                assert_eq!(d, 0, "a permission failure is retryable, not dead");
                assert_eq!(r, 2, "both partition jobs fail and wait for retry");
            }
            other => panic!("expected Processed with retries, got {other:?}"),
        }

        assert_eq!(
            ums_audit::partition_failure_metrics().audit_partition_failures_total(),
            audit_before + 1,
            "the audit partition alert metric rises on failure"
        );
        assert_eq!(
            ums_messaging::partition_failure_metrics().messaging_partition_failures_total(),
            messaging_before + 1,
            "the messaging partition alert metric rises on failure"
        );
    });

    for (schema, name) in [
        ("audit", format!("audit_entry_{suffix}")),
        ("messaging", format!("event_log_{suffix}")),
    ] {
        assert!(
            common::relation_exists(&mut admin, schema, &name),
            "partition {schema}.{name} must be pre-created by the scheduled job"
        );
    }
}
