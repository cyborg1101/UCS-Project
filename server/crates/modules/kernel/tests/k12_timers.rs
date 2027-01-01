//! `K-12` parity tests for `ums-kernel` (`PF-T16`): the legacy `k12-timers`
//! oracle behaviour against the migrated `kernel.job_schedule`,
//! `kernel.schedule_job`, `kernel.cancel_job`, `kernel.publish_due_jobs` and the
//! Rust wrappers around them.
//!
//! Container tests (PostgreSQL 17 via `ums-test-kit`); verified on Linux CI
//! (`DEC-17`) and BLOCKED on a host without Docker.
#![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)]

mod common;

use chrono::{Duration as ChronoDuration, Utc};
use postgres::Client;
use serde_json::json;
use ums_db::{ModuleName, ModulePool, TxProfile};
use ums_kernel::{cancel_job, schedule_job, ScheduleRequest};
use ums_problem::CorrelationId;
use uuid::Uuid;

fn due_in(minutes: i64) -> chrono::DateTime<Utc> {
    Utc::now() + ChronoDuration::minutes(minutes)
}

#[allow(clippy::too_many_arguments)]
async fn schedule(
    pool: &ModulePool,
    tenant: Uuid,
    module: &str,
    job_type: &str,
    due_at: chrono::DateTime<Utc>,
    payload: serde_json::Value,
    recurrence: Option<&str>,
    unique_key: Option<&str>,
) -> Uuid {
    let correlation = common::correlation();
    schedule_job(
        pool,
        tenant,
        &ScheduleRequest {
            module,
            job_type,
            due_at,
            payload,
            recurrence,
            unique_key,
        },
        &correlation,
    )
    .await
    .expect("schedule job")
}

async fn cancel(pool: &ModulePool, tenant: Uuid, job: Uuid) -> bool {
    let correlation: CorrelationId = common::correlation();
    cancel_job(pool, tenant, job, &correlation)
        .await
        .expect("cancel job")
}

fn schedule_payload(admin: &mut Client, job: Uuid) -> (String, String, String, String) {
    let row = admin
        .query_one(
            "SELECT module, job_type, payload::text, tenant_id::text
               FROM kernel.job_schedule WHERE id = $1::text::uuid",
            &[&job.to_string()],
        )
        .expect("read job_schedule row");
    (row.get(0), row.get(1), row.get(2), row.get(3))
}

fn schedule_due_future(admin: &mut Client, job: Uuid) -> bool {
    let row = admin
        .query_one(
            "SELECT (due_at > now()) FROM kernel.job_schedule WHERE id = $1::text::uuid",
            &[&job.to_string()],
        )
        .expect("read due_at against now()");
    row.get(0)
}

// trace: PF-T16, K12-T01.1, SAD-7.6
#[test]
fn k12_t01_1_schedule_persists_module_type_time_payload_and_unique_key() {
    let _guard = common::container_guard();
    let (db, mut admin) = common::setup();
    let rt = common::runtime();
    let tenant_aa = common::tenant(common::TENANT_AA);

    let (first, second) = rt.block_on(async {
        let pool = common::pool_for(
            &db,
            "app_kernel",
            ModuleName::Kernel,
            2,
            TxProfile::Background,
        )
        .await;
        let first = schedule(
            &pool,
            tenant_aa,
            "kernel",
            "probe_reminder",
            due_in(60),
            json!({ "studentId": "S-1" }),
            None,
            Some("reminder-1"),
        )
        .await;
        let second = schedule(
            &pool,
            tenant_aa,
            "kernel",
            "probe_reminder",
            due_in(61),
            json!({ "studentId": "S-1", "updated": true }),
            None,
            Some("reminder-1"),
        )
        .await;
        (first, second)
    });
    assert_eq!(
        second, first,
        "the tenant-scoped unique key upserts the row"
    );

    let (module, job_type, payload, tenant_id) = schedule_payload(&mut admin, first);
    assert_eq!(module, "kernel");
    assert_eq!(job_type, "probe_reminder");
    assert_eq!(tenant_id, common::TENANT_AA);
    assert!(
        payload.contains("\"updated\": true") || payload.contains("\"updated\":true"),
        "the payload is replaced by the upsert: {payload}"
    );
}

// trace: PF-T16, K12-T01.2, SAD-12.3
#[test]
fn k12_t01_2_cancel_is_scoped_to_the_owning_tenant() {
    let _guard = common::container_guard();
    let (db, mut admin) = common::setup();
    let rt = common::runtime();
    let tenant_aa = common::tenant(common::TENANT_AA);
    let tenant_bb = common::tenant(common::TENANT_BB);

    let pool = rt.block_on(common::pool_for(
        &db,
        "app_kernel",
        ModuleName::Kernel,
        2,
        TxProfile::Background,
    ));
    let (job, by_other_tenant) = rt.block_on(async {
        let job = schedule(
            &pool,
            tenant_aa,
            "kernel",
            "probe_reminder",
            due_in(60),
            json!({}),
            None,
            None,
        )
        .await;
        let by_other_tenant = cancel(&pool, tenant_bb, job).await;
        (job, by_other_tenant)
    });
    assert!(
        !by_other_tenant,
        "another tenant must not cancel this tenant's job"
    );
    assert_eq!(
        common::schedule_rows(&mut admin, job),
        1,
        "the other tenant's cancel deleted nothing"
    );
    let (by_owner, again) = rt.block_on(async {
        let by_owner = cancel(&pool, tenant_aa, job).await;
        let again = cancel(&pool, tenant_aa, job).await;
        (by_owner, again)
    });
    assert!(by_owner, "the owning tenant cancels its pending job");
    assert!(!again, "a second cancel finds nothing");
    assert_eq!(common::schedule_rows(&mut admin, job), 0);
}

// trace: PF-T16, K12-T02.1, KRN-01, SAD-7.6
#[test]
fn k12_t02_1_due_job_is_published_as_job_due_and_one_shot_row_removed() {
    let _guard = common::container_guard();
    let (db, mut admin) = common::setup();
    let rt = common::runtime();
    let tenant_aa = common::tenant(common::TENANT_AA);

    let job = rt.block_on(async {
        let pool = common::pool_for(
            &db,
            "app_kernel",
            ModuleName::Kernel,
            2,
            TxProfile::Background,
        )
        .await;
        let job = schedule(
            &pool,
            tenant_aa,
            "notifications",
            "send_reminder",
            due_in(-1),
            json!({ "invoiceId": "INV-9" }),
            None,
            None,
        )
        .await;
        assert_eq!(common::publish(&pool, 100, "k12-test").await, 1);
        job
    });

    let rows = common::outbox_for(&mut admin, job);
    assert_eq!(rows.len(), 1, "the due job is published exactly once");
    assert_eq!(rows[0].event_type, "kernel.job_due");
    assert_eq!(rows[0].tenant_id, common::TENANT_AA);
    assert_eq!(
        rows[0].payload.get("jobId").and_then(|v| v.as_str()),
        Some(job.to_string().as_str())
    );
    assert_eq!(
        rows[0].payload.get("module").and_then(|v| v.as_str()),
        Some("notifications")
    );
    assert_eq!(
        rows[0].payload.get("jobType").and_then(|v| v.as_str()),
        Some("send_reminder")
    );
    assert_eq!(
        rows[0]
            .payload
            .get("payload")
            .and_then(|v| v.get("invoiceId"))
            .and_then(|v| v.as_str()),
        Some("INV-9")
    );
    assert_eq!(
        common::schedule_rows(&mut admin, job),
        0,
        "the one-shot schedule row is removed"
    );
}

// trace: PF-T16, K12-T02.2, SAD-7.6
#[test]
fn k12_t02_2_not_due_job_is_not_published() {
    let _guard = common::container_guard();
    let (db, mut admin) = common::setup();
    let rt = common::runtime();
    let tenant_aa = common::tenant(common::TENANT_AA);

    let job = rt.block_on(async {
        let pool = common::pool_for(
            &db,
            "app_kernel",
            ModuleName::Kernel,
            2,
            TxProfile::Background,
        )
        .await;
        let job = schedule(
            &pool,
            tenant_aa,
            "kernel",
            "probe_reminder",
            due_in(60),
            json!({}),
            None,
            None,
        )
        .await;
        assert_eq!(common::publish(&pool, 100, "k12-test").await, 0);
        job
    });
    assert_eq!(common::outbox_for(&mut admin, job).len(), 0);
}

// trace: PF-T16, K12-T03.1, KRN-01, SAD-13.2
#[test]
fn k12_t03_1_two_workers_publish_a_due_job_once() {
    let _guard = common::container_guard();
    let (db, mut admin) = common::setup();
    let rt = common::runtime();
    let tenant_aa = common::tenant(common::TENANT_AA);
    let pool = rt.block_on(common::pool_for(
        &db,
        "app_kernel",
        ModuleName::Kernel,
        2,
        TxProfile::Background,
    ));

    // Plan §7.5 (`EC-03`): the concurrency test runs N = 20 consecutive times.
    for round in 0..20u32 {
        let job = rt.block_on(async {
            let job = schedule(
                &pool,
                tenant_aa,
                "kernel",
                "probe_reminder",
                due_in(-1),
                json!({}),
                None,
                None,
            )
            .await;

            let barrier = std::sync::Arc::new(tokio::sync::Barrier::new(2));
            let (barrier_a, barrier_b) = (barrier.clone(), barrier.clone());
            let sql = "SELECT kernel.publish_due_jobs($1::text::int, $2::text)::bigint";
            let (a, b) = tokio::join!(
                ums_db::background_tx(&pool, async |tx: &mut ums_db::Tx<'static>| {
                    let count = tx.query_scalar_i64_with(sql, &["10", "worker-a"]).await?;
                    let _ = barrier_a.wait().await;
                    Ok(count)
                }),
                ums_db::background_tx(&pool, async |tx: &mut ums_db::Tx<'static>| {
                    let count = tx.query_scalar_i64_with(sql, &["10", "worker-b"]).await?;
                    let _ = barrier_b.wait().await;
                    Ok(count)
                }),
            );
            let a = a.expect("publish a");
            let b = b.expect("publish b");
            assert_eq!(
                a + b,
                1,
                "round {round}: only one concurrent publisher acquires the row"
            );
            job
        });
        assert_eq!(
            common::outbox_for(&mut admin, job).len(),
            1,
            "round {round}: the due job is published once"
        );
    }
}

// trace: PF-T16, K12-T04.1, ADR-0001, SAD-7.6
#[test]
fn k12_t04_1_recurring_job_advances_due_at_in_the_same_publication() {
    let _guard = common::container_guard();
    let (db, mut admin) = common::setup();
    let rt = common::runtime();
    let tenant_aa = common::tenant(common::TENANT_AA);

    let job = rt.block_on(async {
        let pool = common::pool_for(
            &db,
            "app_kernel",
            ModuleName::Kernel,
            2,
            TxProfile::Background,
        )
        .await;
        let job = schedule(
            &pool,
            tenant_aa,
            "kernel",
            "probe_recurring",
            due_in(-1),
            json!({}),
            Some("1 hour"),
            None,
        )
        .await;
        assert_eq!(common::publish(&pool, 100, "k12-test").await, 1);
        assert_eq!(
            common::publish(&pool, 100, "k12-test").await,
            0,
            "the advanced recurrence is not due again"
        );
        job
    });

    assert_eq!(
        common::schedule_rows(&mut admin, job),
        1,
        "a recurring job survives its publication"
    );
    let advanced: bool = admin
        .query_one(
            "SELECT (due_at > now() + interval '55 minutes') FROM kernel.job_schedule
              WHERE id = $1::text::uuid",
            &[&job.to_string()],
        )
        .expect("read advanced due_at")
        .get(0);
    assert!(advanced, "due_at is advanced by one recurrence interval");
    let rows = common::outbox_for(&mut admin, job);
    assert_eq!(rows.len(), 1, "the occurrence is published once");
    assert_eq!(rows[0].aggregate_seq, "1");
}

// trace: PF-T16, K12-T05.1, SAD-7.6
#[test]
fn k12_t05_1_cancelling_a_job_before_its_time_publishes_nothing() {
    let _guard = common::container_guard();
    let (db, mut admin) = common::setup();
    let rt = common::runtime();
    let tenant_aa = common::tenant(common::TENANT_AA);

    let (cancelled, kept) = rt.block_on(async {
        let pool = common::pool_for(
            &db,
            "app_kernel",
            ModuleName::Kernel,
            2,
            TxProfile::Background,
        )
        .await;
        let cancelled = schedule(
            &pool,
            tenant_aa,
            "kernel",
            "probe_reminder",
            due_in(60),
            json!({}),
            None,
            None,
        )
        .await;
        let kept = schedule(
            &pool,
            tenant_aa,
            "kernel",
            "probe_reminder",
            due_in(-1),
            json!({}),
            None,
            None,
        )
        .await;
        assert!(cancel(&pool, tenant_aa, cancelled).await);
        assert_eq!(common::publish(&pool, 100, "k12-test").await, 1);
        (cancelled, kept)
    });
    assert_eq!(common::outbox_for(&mut admin, cancelled).len(), 0);
    assert_eq!(common::outbox_for(&mut admin, kept).len(), 1);
}

// trace: PF-T16, K12-T06.1, ADR-0001, SAD-7.6
#[test]
fn k12_t06_1_overdue_recurring_job_replays_each_missed_occurrence() {
    let _guard = common::container_guard();
    let (db, mut admin) = common::setup();
    let rt = common::runtime();
    let tenant_aa = common::tenant(common::TENANT_AA);

    let pool = rt.block_on(common::pool_for(
        &db,
        "app_kernel",
        ModuleName::Kernel,
        2,
        TxProfile::Background,
    ));
    let job = rt.block_on(schedule(
        &pool,
        tenant_aa,
        "kernel",
        "probe_recurring_overdue",
        Utc::now() - ChronoDuration::minutes(150),
        json!({}),
        Some("1 hour"),
        None,
    ));
    // Two hours thirty minutes overdue on a one-hour recurrence: exactly three
    // occurrences are in the past and the fourth lands in the future. The
    // synchronous admin client stays outside the Tokio runtime.
    assert_eq!(rt.block_on(common::publish(&pool, 100, "k12-test")), 1);
    assert!(
        common::schedule_overdue(&mut admin, job),
        "after occurrence 1 the row is still overdue"
    );
    assert_eq!(common::outbox_for(&mut admin, job).len(), 1);

    assert_eq!(rt.block_on(common::publish(&pool, 100, "k12-test")), 1);
    assert!(
        common::schedule_overdue(&mut admin, job),
        "after occurrence 2 the row is still overdue"
    );
    assert_eq!(common::outbox_for(&mut admin, job).len(), 2);

    assert_eq!(rt.block_on(common::publish(&pool, 100, "k12-test")), 1);
    assert!(
        !common::schedule_overdue(&mut admin, job),
        "after occurrence 3 the row is in the future"
    );
    assert_eq!(common::outbox_for(&mut admin, job).len(), 3);

    assert_eq!(
        rt.block_on(common::publish(&pool, 100, "k12-test")),
        0,
        "the replay stops at the present"
    );

    let rows = common::outbox_for(&mut admin, job);
    let seqs: Vec<&str> = rows.iter().map(|r| r.aggregate_seq.as_str()).collect();
    assert_eq!(seqs, ["1", "2", "3"]);
    assert!(rows.iter().all(|r| r.event_type == "kernel.job_due"));
    assert!(rows.iter().all(|r| r.tenant_id == common::TENANT_AA));
    assert_eq!(
        rows[0].payload.get("jobType").and_then(|v| v.as_str()),
        Some("probe_recurring_overdue")
    );
}

// trace: PF-T16, K12-T07.1, ADR-0001, SAD-7.6
#[test]
fn k12_t07_1_duplicate_claim_in_same_transaction_publishes_nothing_twice() {
    let _guard = common::container_guard();
    let (db, mut admin) = common::setup();
    let rt = common::runtime();
    let tenant_aa = common::tenant(common::TENANT_AA);

    let job = rt.block_on(async {
        let pool = common::pool_for(
            &db,
            "app_kernel",
            ModuleName::Kernel,
            2,
            TxProfile::Background,
        )
        .await;
        let job = schedule(
            &pool,
            tenant_aa,
            "kernel",
            "probe_recurring_claim",
            due_in(-1),
            json!({}),
            Some("1 hour"),
            None,
        )
        .await;

        let (first, second) = ums_db::background_tx(&pool, async |tx: &mut ums_db::Tx<'static>| {
            let claimed_once = tx
                .query_scalar_i64_with(
                    "SELECT kernel.publish_due_jobs($1::text::int, $2::text)::bigint",
                    &["100", "claim-a"],
                )
                .await?;
            let claimed_twice = tx
                .query_scalar_i64_with(
                    "SELECT kernel.publish_due_jobs($1::text::int, $2::text)::bigint",
                    &["100", "claim-b"],
                )
                .await?;
            Ok((claimed_once, claimed_twice))
        })
        .await
        .expect("duplicate claim");
        assert!(first >= 1, "the first claim publishes the job");
        assert_eq!(second, 0, "the duplicate claim publishes nothing");
        job
    });

    let rows = common::outbox_for(&mut admin, job);
    assert_eq!(rows.len(), 1, "a single event survives the duplicate claim");
    assert_eq!(rows[0].aggregate_seq, "1");
    assert!(
        !common::schedule_overdue(&mut admin, job),
        "the advanced row is no longer due"
    );
}

// trace: PF-T16, K12-T08.1, KRN-01, SAD-13.2
#[test]
fn k12_t08_1_two_concurrent_workers_publish_each_recurring_job_once() {
    let _guard = common::container_guard();
    let (db, mut admin) = common::setup();
    let rt = common::runtime();
    let tenant_aa = common::tenant(common::TENANT_AA);
    let pool = rt.block_on(common::pool_for(
        &db,
        "app_kernel",
        ModuleName::Kernel,
        2,
        TxProfile::Background,
    ));

    // Plan §7.5 (`EC-03`): the concurrency test runs N = 20 consecutive times.
    for round in 0..20u32 {
        let created = rt.block_on(async {
            let mut created = Vec::new();
            for i in 0..12 {
                let key = format!("concurrent-{round}-{i}");
                created.push(
                    schedule(
                        &pool,
                        tenant_aa,
                        "kernel",
                        "probe_recurring_concurrent",
                        due_in(-1),
                        json!({}),
                        Some("1 hour"),
                        Some(&key),
                    )
                    .await,
                );
            }
            let unique: std::collections::BTreeSet<Uuid> = created.iter().copied().collect();
            assert_eq!(
                unique.len(),
                12,
                "round {round}: twelve distinct jobs are scheduled"
            );

            let barrier = std::sync::Arc::new(tokio::sync::Barrier::new(2));
            let (barrier_a, barrier_b) = (barrier.clone(), barrier.clone());
            let sql = "SELECT kernel.publish_due_jobs($1::text::int, $2::text)::bigint";
            let (a, b) = tokio::join!(
                ums_db::background_tx(&pool, async |tx: &mut ums_db::Tx<'static>| {
                    let count = tx.query_scalar_i64_with(sql, &["100", "worker-a"]).await?;
                    let _ = barrier_a.wait().await;
                    Ok(count)
                }),
                ums_db::background_tx(&pool, async |tx: &mut ums_db::Tx<'static>| {
                    let count = tx.query_scalar_i64_with(sql, &["100", "worker-b"]).await?;
                    let _ = barrier_b.wait().await;
                    Ok(count)
                }),
            );
            let a = a.expect("publish a");
            let b = b.expect("publish b");
            assert_eq!(
                a + b,
                12,
                "round {round}: the due set is split without duplication"
            );
            created
        });

        for job in created {
            let rows = common::outbox_for(&mut admin, job);
            assert_eq!(
                rows.len(),
                1,
                "round {round}: each recurring job publishes one occurrence"
            );
            assert_eq!(rows[0].aggregate_seq, "1");
            assert!(
                schedule_due_future(&mut admin, job),
                "round {round}: each row is advanced by one interval and is no longer due"
            );
        }
    }
}

// trace: PF-T16, K12.6, SAD-12.2, SAD-12.3
#[test]
fn k12_6_module_role_cannot_read_kernel_outbox() {
    let _guard = common::container_guard();
    let (db, mut admin) = common::setup();
    let rt = common::runtime();

    let allowed: bool = admin
        .query_one(
            "SELECT has_table_privilege('app_tenancy', 'kernel.outbox', 'SELECT')",
            &[],
        )
        .expect("has_table_privilege")
        .get(0);
    assert!(
        !allowed,
        "a module role holds no table privilege on kernel.outbox"
    );

    rt.block_on(async {
        let pool = common::pool_for(
            &db,
            "app_tenancy",
            ModuleName::Tenancy,
            1,
            TxProfile::Background,
        )
        .await;
        let result = ums_db::background_tx(&pool, async |tx: &mut ums_db::Tx<'static>| {
            tx.query_scalar_i64("SELECT count(*)::bigint FROM kernel.outbox")
                .await
        })
        .await;
        assert!(
            result.is_err(),
            "a module role must not read kernel.outbox directly"
        );
    });
}
