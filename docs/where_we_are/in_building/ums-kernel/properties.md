# ums-kernel — Technical Kernel: timers and maintenance scheduling

| Field | Value |
|---|---|
| Component ID | `ums-kernel` |
| Name | `ums-kernel` — Technical Kernel: epoch-fenced timer leader, `kernel.job_due` publication, tenant-list trait, maintenance job schedules and job runner (`PF-T16`) |
| Parent General plan | `what_to_build/General_plans/rising_up/rising_up.md` |
| Parent Mini plan | `what_to_build/Mini_plans/phase-pf-platform-foundations/plan.md` §5.14, §9.4 `PF-T16` |
| Status lane | `in_building` |
| Status | `active` |
| Owner | WS-5 / Runtime lead |

## Purpose

Provide the `PF-T16` capability of SAD v3.2 §7.6 (Background Processing) and §12.3/§12.5: the Technical Kernel's
timer leader (one leader holding an epoch lease in `kernel.leader_lease`), the `kernel.job_due` event for each
(job, tenant) written to the Kernel outbox through the migrated `kernel.publish_due_jobs`, the tenant-list trait in
`ums-tenancy-api` (implemented over `tenancy.tenant`, `DEC-05`), and the platform maintenance schedules
(`IDM-06`, `MSG-T08`, `ATH-13`, `AUD-09`, `MSG-T09`) with their jobs-role executors. The Kernel never executes
module work: it materialises `kernel.job_due` rows that the Relay drains like any other producer.

## Scope and boundaries

- **In scope:** `PF-T16`: `TimerLeader` on `kernel.leader_lease` (consumes `PF-T08`); `kernel.publish_due_jobs`
  through the Kernel outbox (consumes `PF-T12`); `TenantDirectory` trait in `ums-tenancy-api` and the
  `tenancy.tenant` reader (`DEC-05`); maintenance job definitions and schedule registration for `IDM-06`,
  `MSG-T08`, `ATH-13`, `AUD-09`, `MSG-T09`; the jobs-role job runner (consumer of `kernel.job_due` dispatching to
  the maintenance executors); the least-privilege EXECUTE grants the jobs-role pools need for those functions; the
  `K-12` parity rows; `KRN-01`, `KRN-02`, `KRN-03`, `KRN-09`, `KRN-10`.
- **Out of scope:** the `kernel.job_schedule` table and `schedule_job`/`cancel_job`/`publish_due_jobs` objects
  (already migrated, §6.1.1); the `kernel.leader_lease` table and lease functions (`PF-T08`); the maintenance
  functions themselves (`ums-idempotency`, `ums-messaging`, `ums-authn`, `ums-audit`); composition root, role
  wiring and readiness (`PF-T19`); middleware (`PF-T17`); the Relay (`PF-T12`); consumer registry health
  (`PF-T19`); the legacy NestJS worker startup ordering (`PF-T19`); `ADR-0001` change (none).

## Dependencies

| Depends on | Kind | Evidence |
|---|---|---|
| `PF-T08` | plan dependency (`T16 -> T08`); `ums-db::lease` + `kernel.leader_lease` | `ums-db` accepted (`pf-m3-completion-2026-12-25.md`) |
| `PF-T10` | plan dependency (`T16 -> T10`); `IDM-06` `purge_expired` | `ums-idempotency` accepted |
| `PF-T11` | plan dependency (`T16 -> T11`); `AUD-09` `ensure_partition` | `ums-audit` accepted |
| `PF-T12` | plan dependency (`T16 -> T12`); `MSG-T08` `purge_retention`, `MSG-T09` `ensure_event_log_partitions` | `ums-messaging` part A accepted |
| `PF-T13` | plan dependency (`T16 -> T13`); jobs runner (`Runner`/`Consumer`, kernel schema consumer template) | `ums-messaging` part B accepted |
| `PF-T14` | plan dependency (`T16 -> T14`); `ATH-13` `purge_security_tables` | `ums-authn` accepted |
| `DEC-05` | technical tenant table `tenancy.tenant` (already migrated `V202612061035`) | `pf-decisions-log.md` |
| `ADR-0001` | timer recurrence semantics (Option A: replay-all kept, no schema change) | `adr-0001-timer-recurrence-semantics.md` (approved 2026-12-18) |
| `DEC-11` | idempotency TTL 24 h (`IDM-06`) | `pf-decisions-log.md` |
| `SAD v3.2 §7.6, §12.2, §12.3, §12.5, §13.4` | requirement / architecture | `docs/what_to_build/SAD/SAD_v3.2.md` |
| `kernel.job_schedule`, `schedule_job`, `cancel_job`, `publish_due_jobs`, `kernel.outbox` | existing objects | `db/migrations/_platform/V202612061040__expand_platform_kernel.sql` |
| `kernel.leader_lease` + lease functions | existing objects | `db/migrations/kernel/V202612241000__expand_kernel_leader_lease.sql` |
| `kernel` consumer template (inbox, offset, dead_letter) | existing objects | `db/migrations/kernel/V202612291000__expand_kernel_consumer.sql` |

## Expected behaviour

- Exactly one timer leader publishes: a second instance is idle (`NotLeader`) while the lease is live (`KRN-01`).
- The leader publishes `kernel.job_due` through `kernel.publish_due_jobs` inside one transaction that also renews
  the lease by its fencing epoch; a frozen leader resuming after lease expiry is rejected (`LeaseLost`) and writes
  nothing (`KRN-02`).
- One event per due (job, tenant, due time), each carrying the correct `tenant_id` (`KRN-03`).
- Maintenance jobs (`IDM-06`, `MSG-T08`, `ATH-13`, `AUD-09`, `MSG-T09`) are registered per tenant as recurring
  `kernel.job_schedule` rows (idempotent on the tenant-scoped unique key), published as `kernel.job_due` and
  executed by the jobs-role runner: the purge/partition functions run and a forced partition failure raises the
  alert metric (`KRN-09`, `KRN-10`).
- The tenant list comes from `ums_tenancy_api::TenantDirectory`, read outside any transaction; the PF
  implementation reads `tenancy.tenant`.
- Kernel tables stay unreachable for module roles (K-12 `K12.6`); `kernel.cancel_job` is scoped to the caller's
  tenant (`K12-T01.2`).
- No Kernel object is redefined by a second migration except a documented forward correction (`DBM-06`).

## Acceptance criteria

From plan §5.14 and task card `PF-T16` (quoted):

| # | Criterion (plan wording) | Evidence that settles it |
|---|---|---|
| AC-1 | `KRN-01` Two timer leaders: exactly one `job_due` per (job, tenant, due time) | `krn_01_two_timer_leaders_publish_exactly_one_job_due_per_job_tenant_due_time` (`ums-kernel` tests) — pending |
| AC-2 | `KRN-02` A frozen leader resuming after lease expiry: its writes are rejected by epoch | `krn_02_frozen_leader_resuming_after_lease_expiry_is_rejected_by_epoch` — pending |
| AC-3 | `KRN-03` Two tenants produce two events, each with the correct `tenant_id` | `krn_03_two_tenants_produce_two_events_with_correct_tenant_ids` — pending |
| AC-4 | `KRN-09` Maintenance jobs (`IDM-06`, `MSG-T08`, `ATH-13` purges) are emitted as `job_due` per tenant and executed by the `jobs`-role runner | `krn_09_maintenance_jobs_are_emitted_per_tenant_and_executed_by_the_jobs_role_runner` — pending |
| AC-5 | `KRN-10` The partition pre-creation job runs on schedule; a forced failure raises the alert metric | `krn_10_partition_precreation_runs_on_schedule_and_forced_failure_raises_metric` — pending |
| AC-6 | `PF-T16` done-when: "tests green; `K-12` parity rows closed; `DBM-06` green (no Kernel object redefined)." | pending |
| AC-7 | Deliverables: timer leader on `kernel.leader_lease` (consumes T08); `job_due` to the Kernel outbox through the existing `kernel.publish_due_jobs` (consumes T12); tenant-list trait over `tenancy.tenant` (`DEC-05`); schedules for `IDM-06`, `MSG-T08`, `ATH-13`, `AUD-09`, `MSG-T09`. Not a deliverable: the `kernel.job_schedule` table (already migrated). | pending |

## Canonical plan link

- Plan: `what_to_build/Mini_plans/phase-pf-platform-foundations/plan.md` §5.14, §9.4 `PF-T16`
- Records: `execution_log.md`, `Issues.md`, `edit_log.md`
