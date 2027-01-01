# ums-kernel — Technical Kernel: timers and maintenance scheduling

| Field | Value |
|---|---|
| Component ID | `ums-kernel` |
| Name | `ums-kernel` — Technical Kernel: epoch-fenced timer leader, `kernel.job_due` publication, tenant-list trait, maintenance job schedules and job runner (`PF-T16`) |
| Parent General plan | `what_to_build/General_plans/rising_up/rising_up.md` |
| Parent Mini plan | `what_to_build/Mini_plans/phase-pf-platform-foundations/plan.md` §5.14, §9.5 `PF-T16` |
| Status lane | `what_is_built` |
| Status | `accepted` (2027-01-01; re-accepted after the same-day re-open round) |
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
  corrective expand migrations for the migrated Kernel objects it consumes (§6.1.1 rule) and the
  `kernel.ensure_job_schedule` insert-if-absent registration helper (§6.1.2, owner decision 2027-01-01,
  `DEC-PF-22`); the `K-12` parity rows; `KRN-01`, `KRN-02`, `KRN-03`, `KRN-09`, `KRN-10`.
- **Out of scope:** the `kernel.job_schedule` table and `schedule_job`/`cancel_job`/`publish_due_jobs` objects
  (already migrated, §6.1.1; defects in them are fixed by new expand migrations owned by `PF-T16`); the
  `kernel.leader_lease` table and lease functions (`PF-T08`); the maintenance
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
| `DEC-PF-22` | `PF-T16` owns `kernel.ensure_job_schedule` and the corrective expand migrations for migrated Kernel objects it consumes (amends plan §6.1.2) | `docs/where_we_are/others/decisions/pf-t16-ensure-job-schedule-ownership-2027-01-01.md` (approved 2027-01-01) |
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
  implementation reads `tenancy.tenant`. It returns every tenant regardless of `status`
  (`ACTIVE`, `SUSPENDED`, `ARCHIVED`) because retention and security purges remain due for them.
- `schedule_job` rejects an invalid `module`, `job_type`, `recurrence` (not a positive `<n> <unit>` interval) or
  non-JSON payload with [`KernelError::InvalidArgument`] (HTTP 400, no retry); it never surfaces a database
  `interval` cast error as a retryable `KernelError::Db` (503).
- Kernel tables stay unreachable for module roles (K-12 `K12.6`); `kernel.cancel_job` is scoped to the caller's
  tenant (`K12-T01.2`).
- No Kernel object is redefined by a second migration except a documented forward correction (`DBM-06`).

## Acceptance criteria

From plan §5.14 and task card `PF-T16` (quoted):

| # | Criterion (plan wording) | Evidence that settles it |
|---|---|---|
| AC-1 | `KRN-01` Two timer leaders: exactly one `job_due` per (job, tenant, due time) | `krn_01_two_timer_leaders_publish_exactly_one_job_due_per_job_tenant_due_time` (`ums-kernel` tests, `tests/krn_timers.rs`): two `TimerLeader` instances, the first publishes the due job with fencing epoch, the second returns `NotLeader`, exactly one `kernel.job_due` row, the one-shot schedule row removed; the scenario now runs N = 20 consecutive times (plan §7.5 `EC-03`); red `aeeb3393`, green `a7e13646`, 20-run loop added in the re-open round (red `f08191b3`, green `d0d0c43c`); **PASS** in CI run `53138254986` at `c83bc478` and re-verified in CI run `53174708305` at `d0d0c43c` |
| AC-2 | `KRN-02` A frozen leader resuming after lease expiry: its writes are rejected by epoch | `krn_02_frozen_leader_resuming_after_lease_expiry_is_rejected_by_epoch`: the lease is expired deterministically through the admin connection (`UPDATE kernel.leader_lease SET expires_at = now() - interval '1 second'` — no sleep margin), a fresh leader takes over with a higher epoch, the frozen leader resumes and gets `LeaseLost` without publishing the pending job (the row stays pending); re-open round red `f08191b3`, green `d0d0c43c`; **PASS** in CI run `53138254986` at `c83bc478` and re-verified in CI run `53174708305` at `d0d0c43c` |
| AC-3 | `KRN-03` Two tenants produce two events, each with the correct `tenant_id` | `krn_03_two_tenants_produce_two_events_with_correct_tenant_ids`: one due job per dev tenant, one tick publishes two `kernel.job_due` rows, each carrying its own `tenant_id` and `jobId`; also `krn_03_schedule_job_rejects_an_invalid_recurrence_as_invalid_argument` (re-open review fix): `schedule_job` rejects `nonsense`, `0 seconds`, `-1 hour`, `1 fortnight` and `1 day 2 hours` with `KernelError::InvalidArgument` (HTTP 400, no retry) and writes no schedule row; re-open round red `f08191b3`, green `d0d0c43c`; **PASS** in CI run `53138254986` at `c83bc478` and re-verified in CI run `53174708305` at `d0d0c43c` |
| AC-4 | `KRN-09` Maintenance jobs (`IDM-06`, `MSG-T08`, `ATH-13` purges) are emitted as `job_due` per tenant and executed by the `jobs`-role runner | `krn_09_maintenance_jobs_are_emitted_per_tenant_and_executed_by_the_jobs_role_runner`: `ensure_maintenance_schedules_for_directory` (via `PgTenantDirectory`, idempotent on second call) registers 10 schedules, the timer publishes 10, the Relay appends 10 `kernel.job_due` events, the `kernel_jobs` consumer applies them on `app_kernel`/`app_identity` and the purges delete the seeded expired rows (idempotency, revocation, DPoP jti, event_dedup) while keeping the fresh ones; **PASS** in CI run `53138254986` at `c83bc478` and re-verified in CI run `53174708305` at `d0d0c43c` |
| AC-5 | `KRN-10` The partition pre-creation job runs on schedule; a forced failure raises the alert metric | `krn_10_partition_precreation_runs_on_schedule_and_forced_failure_raises_metric`: the scheduled audit/messaging partition jobs pre-create next month's `audit.audit_entry` and `messaging.event_log` partitions; a second pass on a role without EXECUTE retries both jobs (`retried == 2`, no dead letter) and raises `ucs_audit_partition_failures_total` and `ucs_messaging_partition_failures_total` by one each; **PASS** in CI run `53138254986` at `c83bc478` and re-verified in CI run `53174708305` at `d0d0c43c` |
| AC-6 | `PF-T16` done-when: "tests green; `K-12` parity rows closed; `DBM-06` green (no Kernel object redefined)." | Quote reconciliation: "no Kernel object redefined" is the DBM-06 rule (plan §6.3 `DBM-06`: a `CREATE OR REPLACE FUNCTION` on an object owned elsewhere is allowed as a documented expand change by the owning task). The single change is the documented `kernel.cancel_job` redefinition pair in `ums-migrate` (owner decision `DEC-PF-22` records `PF-T16` as the owning task); `kernel.ensure_job_schedule` is created by exactly one migration; no §6.1.1 object is re-created. PREVIOUS ACCEPTANCE: CI run `53138254986` at `c83bc478` success (all stages, Stage 3 green); `K-12` rows all classified in `parity-matrix.md` (11 `EQ`, 5 `N/A` documented as `PF-T19` startup ordering, 0 `GAP`; `SRC-04` `EQ`). RE-VERIFIED in the re-open round: CI run `53174708305` at `d0d0c43c` success; `cargo xtask migrate --root ..` exit 0; `cargo test -p ums-migrate` 11 passed (including `kernel_cancel_job_redefinition_pair_is_allowed`); the comment-only amendment of the unreleased `_platform/V202701011000` in `d0d0c43c` is disclosed in `EV-PF-T16-004` |
| AC-7 | Deliverables: timer leader on `kernel.leader_lease` (consumes T08); `job_due` to the Kernel outbox through the existing `kernel.publish_due_jobs` (consumes T12); tenant-list trait over `tenancy.tenant` (`DEC-05`); schedules for `IDM-06`, `MSG-T08`, `ATH-13`, `AUD-09`, `MSG-T09`. Not a deliverable: the `kernel.job_schedule` table (already migrated). | **PASS**: `ums_kernel::TimerLeader` (lease `kernel.timers`, renew + `kernel.publish_due_jobs` in one `ums_db::background_tx` transaction), `ums_kernel::schedule_job`/`cancel_job`, `ums_tenancy_api::TenantDirectory` + `ums_kernel::PgTenantDirectory` reading `tenancy.tenant` outside any transaction (`ModulePool::query_scalar_text`), `MAINTENANCE_JOBS` (five definitions) + `ensure_maintenance_schedules` + `MaintenanceJobs`/`job_consumer`; no table is created by PF-T16 (only the forward migrations for the grants, the tenant-scoped cancel and `kernel.ensure_job_schedule`); re-verified in CI run `53174708305` at `d0d0c43c` |

## Acceptance record

| Field | Value |
|---|---|
| Component | `ums-kernel` (`PF-T16`) |
| Accepted by | ucs-agent (Orchestrator), evidence-based acceptance under `docs/how_to_build/policies/component-acceptance.md` |
| Date | 2027-01-01 (re-accepted after the same-day re-open round) |
| Commit | `d0d0c43c` (CI run `53174708305` success; re-open red `f08191b3` precedes green `d0d0c43c`; owner decision `DEC-PF-22` and reopen docs `883255d1`; evidence docs `e76680bd`, CI run `53177025991` success). First acceptance at `c83bc478` / `3a7518bc` (CI run `53138254986` success). |
| Criteria accepted | AC-1..AC-7 (`KRN-01`, `KRN-02`, `KRN-03`, `KRN-09`, `KRN-10`, done-when, deliverables) |
| Criteria **not** accepted | — |

Re-acceptance disclosure: the first acceptance (2027-01-01, `c83bc478`/`3a7518bc`) was re-opened the same day after the independent read-only review (`ucs-code-reviewer`, range `a0f2bf12..3a7518bc`) returned **CHANGES REQUESTED** with 2 major, 4 minor and 7 nit findings (triage in `execution_log.md`). The re-open round — `883255d1` (`DEC-PF-22`: `PF-T16` owns `kernel.ensure_job_schedule` and the corrective expand migrations for migrated Kernel objects it consumes; plan §6.1.2 and §0.6 amended; folder moved back to `in_building`), `f08191b3` (red: `KRN-01`, `K12-T03.1`, `K12-T08.1` run N = 20 per plan §7.5; deterministic `krn_02` lease expiry through the admin connection; new `krn_03_schedule_job_rejects_an_invalid_recurrence_as_invalid_argument`; `validate_recurrence` stub), `d0d0c43c` (green: `schedule_job` validates the recurrence literal in Rust and returns `KernelError::InvalidArgument` — 400, no retry, no row written — instead of a retryable `Db` error; `background_tx` doc correction; `tenants.rs` all-status rationale; comment-only correction of the unreleased `_platform/V202701011000` assertion comment) and `e76680bd` (records, edit logs, `EV-PF-T16-003/004`) — resolved all 13 findings. The independent re-review of `3a7518bc..e76680bd` returned **APPROVE** (all 13 findings `RESOLVED`, no Major/Minor regressions) with three Nits: `validate_recurrence` bounds no count magnitude (`"2147483648 days"` would reach PostgreSQL and fail as `interval out of range`, the same class as re-open finding 3) — recorded as `ISSUE-KRN-08` (open, Low, not blocking: the stated spec is met); the plan §0.6 amendment row duplicated the `1.5` label — corrected to `1.6`; and a confirmation that this record honestly stated the acceptance was not yet re-issued. The three re-open commits were rebased onto `origin/main` `593e5250` (parallel `PF-T18` acceptance) before the push. The comment-only amendment of the unreleased `_platform/V202701011000` changed the migration checksum a second time (unreleased: fresh CI databases only, no shared environment; disclosed in `EV-PF-T16-004`). The reviewer could not verify CI runs `53174708305`/`53177025991` from the repository and could not run container tests (no Docker on its host); local `cargo test -p ums-kernel --lib` linked and passed 5 tests on the reviewer host, which does not change the orchestrator host record (local `ring` link `LNK1143` also affecting unchanged `ums-object-store`; container tests BLOCKED without Docker and verified in Linux CI, `DEC-17`). Open follow-ups outside the accepted criteria (`Issues.md`): `ISSUE-KRN-02` (error codes not yet in the registry), `ISSUE-KRN-03` (`PF-T19` role wiring and readiness), `ISSUE-KRN-06` (`background_tx` does not raise the P-05 in-transaction flag), `ISSUE-KRN-07` (`MaintenanceJobs` uses `Utc::now()`), `ISSUE-KRN-08` (recurrence count magnitude bound).

### First acceptance (2027-01-01; re-opened the same day)

| Field | Value |
|---|---|
| Component | `ums-kernel` (`PF-T16`) |
| Accepted by | ucs-agent (Orchestrator), evidence-based acceptance under `docs/how_to_build/policies/component-acceptance.md` |
| Date | 2027-01-01 |
| Commit | `c83bc478` (CI run `53138254986` success; red `aeeb3393` precedes green `a7e13646`; CI harness fixes `7fb8d3b4`, `fe611474`, `c83bc478`) |
| Criteria accepted | AC-1..AC-7 (`KRN-01`, `KRN-02`, `KRN-03`, `KRN-09`, `KRN-10`, done-when, deliverables) |
| Criteria **not** accepted | — |
| Re-opened | 2027-01-01 — independent review of `a0f2bf12..3a7518bc` returned `CHANGES REQUESTED` (findings recorded in `execution_log.md`) |

Disclosed: CI run `53057991374` (red `aeeb3393`) failed as intended (Stage 3 stubs) and also flagged `DR-A6` in the red test harness (direct `pool.begin` in module-crate tests), fixed in green; CI runs `53062635503` (`a7e13646`: `publish_due_jobs` int4 read as bigint; blocking admin client inside the Tokio runtime), `53065055503` (`7fb8d3b4`: `app_kernel` lacked `USAGE` on schema `tenancy`; the consumer subscribed after the events, seeding the cursor at the head) and `53069287443` (`fe611474`: `msg_t08` seeded a back-dated `event_log` row into a month with no partition on 2027-01-01 — a pre-existing date-boundary fragility of the PF-T12 test, fixed by ensuring the seeded months' partitions without weakening any assertion) all failed only Stage 3 and are fixed in `7fb8d3b4`, `fe611474` and `c83bc478`. The red-phase embedded PostgreSQL 17.12 probes found and fixed a cross-tenant defect in the migrated `kernel.cancel_job` (tenant BB cancelled tenant AA's job; forward migration `kernel/V202701011010` + DBM-06 documented redefinition; ISSUE-KRN-04 closed) and the missing `app_kernel` EXECUTE grants for the maintenance functions (`_platform/V202701011000`; ISSUE-KRN-05 closed; closes ISSUE-AUDIT-03/12 for the scheduling path). Independent code/security review could not be completed: the subagent reviewer tool errored three times in this environment; the orchestrator performed a self-review of `a0f2bf12..c83bc478` instead (recorded as a residual gap). Residual risks recorded in `Issues.md`: ISSUE-KRN-01 (`kernel.ensure_job_schedule` is a new owner-rights function beyond the migrated set), ISSUE-KRN-02 (error codes not in the registry), ISSUE-KRN-03 (PF-T19 role wiring), ISSUE-KRN-06 (`background_tx` does not raise the P-05 in-transaction flag), ISSUE-KRN-07 (`MaintenanceJobs` uses `Utc::now()` rather than an injected clock). `app_kernel` now holds EXECUTE on the messaging purge and partition functions and USAGE on `tenancy` — the least-privilege resolution of ISSUE-AUDIT-12 (not a member of any `owner_*`, no BYPASSRLS, no table privilege on `kernel.outbox`/`kernel.job_schedule`). Container tests are BLOCKED on the Windows host (no Docker; the local zig/`ring` link fails with `LNK1143`, also affecting unchanged `ums-object-store`) and verified in Linux CI (`DEC-17`). Nightly workflow failures predate PF-T16 and are not part of this acceptance.
## Canonical plan link

- Plan: `what_to_build/Mini_plans/phase-pf-platform-foundations/plan.md` §5.14, §9.5 `PF-T16`
- Records: `execution_log.md`, `Issues.md`, `edit_log.md`
