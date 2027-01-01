# ums-kernel — Execution log

**Newest summary at the top; chronology underneath.** Earlier entries are not rewritten.

## Status summary

| Date | Summary | Evidence | Next action |
|---|---|---|---|
| 2027-01-01 | `PF-T16` `ums-kernel` **accepted** (`what_is_built`): `KRN-01/02/03/09/10` green, K-12 parity closed (11 `EQ`, 5 `N/A`, 0 `GAP`), `DBM-06` documented redefinition, ISSUE-KRN-04/05 and ISSUE-AUDIT-03/12 closed | CI run `53138254986` at `c83bc478` **success** (all stages incl. Stage 3); `cargo test -p ums-migrate` PASS; `cargo test -p ums-db --lib` 8 passed; all ten xtask gates PASS; embedded PostgreSQL 17.12 SQL checks | moved to `what_is_built/rising_up/phase-pf-platform-foundations/ums-kernel`; next PF-M5 task `PF-T17` (middleware and concurrency quota) |
| 2027-01-01 | `PF-T16` GREEN phase: `TimerLeader` (epoch-fenced renew + publish in one background transaction), `schedule_job`/`cancel_job`, `PgTenantDirectory`, maintenance schedules (`kernel.ensure_job_schedule`) and `kernel_job_due` dispatcher, three forward migrations, `ums-db` `background_tx`/`query_scalar_text`, `ums-migrate` DBM-06 tuple | `cargo clippy -p ums-kernel -p ums-tenancy-api -p ums-db -p ums-migrate --all-targets -- -D warnings` exit 0; `cargo test -p ums-migrate` passed; `cargo test -p ums-db --lib` 8 passed; all ten xtask gates PASS; embedded PG 17.12 SQL checks pass; `cargo test -p ums-kernel` BLOCKED locally (no Docker; local zig/`ring` linker `LNK1143` also hits unchanged `ums-object-store`) | push green, verify CI Stage 3, close K-12 parity rows, independent review |
| 2027-01-01 | `PF-T16` RED phase: `KRN-01/02/03/09/10` + `K-12` container tests and compiling stubs committed; embedded-PG probe confirmed a cross-tenant `kernel.cancel_job` defect (tenant B cancelled tenant A's job) and the missing `app_kernel` EXECUTE grants for the maintenance functions | commit `aeeb3393`; `cargo clippy -p ums-kernel -p ums-tenancy-api --all-targets -- -D warnings` exit 0; `cargo xtask check-arch --root ..` PASS; container tests BLOCKED locally (no Docker) | green: implement `TimerLeader`, `schedule_job`/`cancel_job`, `PgTenantDirectory`, maintenance schedules + dispatcher, cancels/job grants migrations, `ums-migrate` DBM-06 tuple |
| 2027-01-01 | Component claimed for `PF-M5` (`PF-T16`): Technical Kernel timers and maintenance scheduling | starting commit `a0f2bf12` (branch `main`, clean except pre-existing untracked graphify files) | red phase: `KRN-01/02/03/09/10` + `K-12` container tests and stubs |

---

## 2027-01-01 — Claim and start `PF-T16` `ums-kernel`

- **Commit at start:** `a0f2bf12` (branch `main`; tree clean except pre-existing untracked `.graphifyignore`,
  `.opencode/plugins/`, `.opencode/skills/graphify/`, `graphify-out/`, which are left untouched).
- **Goal:** implement `PF-T16` per plan §5.14 / §9.4: epoch-fenced timer leader on `kernel.leader_lease`,
  `kernel.job_due` publication through the migrated `kernel.publish_due_jobs`, the tenant-list trait over
  `tenancy.tenant` (`DEC-05`), maintenance schedules for `IDM-06`, `MSG-T08`, `ATH-13`, `AUD-09`, `MSG-T09`, the
  jobs-role runner, `KRN-01`, `KRN-02`, `KRN-03`, `KRN-09`, `KRN-10`, `K-12` parity rows, `DBM-06` green.
- **Commands run:** none yet.
- **Outcome:** `NOT RUN` — component claimed and exploration started.
- **Not proven by this round:** everything.
- **Files touched:** `docs/where_we_are/in_building/ums-kernel/{properties,execution_log,Issues,edit_log}.md`.
- **Next action:** red phase — failing tests and stubs.

---

## 2027-01-01 — `PF-T16` RED phase

- **Commit at start:** `a0f2bf12` (branch `main`, tree clean except pre-existing untracked graphify files).
- **Goal:** write the failing acceptance and parity tests first (`KRN-01`, `KRN-02`, `KRN-03`, `KRN-09`,
  `KRN-10`; `K-12` rows `K12-T01.1`..`K12-T08.1`, `K12.6`) with compiling stubs for the new `ums-kernel` API
  (`TimerLeader`, `schedule_job`, `cancel_job`, `PgTenantDirectory`, maintenance schedules and dispatcher) and
  the `ums_tenancy_api::TenantDirectory` trait.
- **Commands run:**

  | Command | Exit | Observed |
  |---|---|---|
  | `cargo fmt --all` | `0` | formatted |
  | `cargo clippy -p ums-kernel -p ums-tenancy-api --all-targets -- -D warnings` | `0` | clean after fixing `assertions_on_constants`, `too_many_arguments`, `unused_mut` |
  | `cargo test -p ums-kernel --lib` | `1` | 4 unit tests: 3 passed, `maintenance_definitions_are_unique_and_valid` failed because `kernel.jobs` is not a valid `SubscriptionId` (dots are not allowed); fixed to `kernel_jobs`, re-run not yet repeated |
  | `cargo xtask check-arch --root ..` | `0` | PASS (0 violations): new `ums-kernel` → `ums-authn`, `ums-tenancy-api` edges are legal |

- **Embedded PostgreSQL 17.12 probe (Docker unavailable, scratch DBs `ucs_t16_*` cloned from `ucs_local`):**
  - `kernel.cancel_job(uuid)` executed by `app_kernel` with tenant `BB` in `app.tenant_id` deleted tenant `AA`'s
    pending job and returned `true`. Root cause: `V202612061040__expand_platform_kernel` transferred
    `cancel_job` to `owner_kernel`, and the `kernel.job_schedule` policy carries
    `OR pg_has_role(current_user, 'owner_kernel', 'member')`, so the SECURITY DEFINER function bypasses the
    tenant policy (legacy 0008 scoped the bypass to `relay_reader`, which did not own `cancel_job`).
    This breaks legacy `K12-T01.2`; forward migration `kernel/V202701011010__expand_kernel_cancel_job_tenant.sql`
    drafted (tenant context required, `tenant_id = v_tenant` in the delete, DBM-06 documented redefinition).
  - `app_kernel` holds `EXECUTE` only on `kernel.purge_expired_idempotency`; it has none of
    `audit.ensure_month_partition`, `messaging.ensure_month_partition`, `messaging.purge_event_dedup`,
    `messaging.purge_event_log`, `messaging.purge_outbox`, `messaging.purge_dead_letter`,
    `kernel.purge_dead_letter`. The `jobs` role opens `app_kernel`/`app_identity` only (SAD §13.4), so
    `KRN-09`/`KRN-10` need the least-privilege grants of `ISSUE-AUDIT-03`/`ISSUE-AUDIT-12`; forward migration
    `_platform/V202701011000__expand_maintenance_scheduler_grants.sql` drafted.
  - `kernel.schedule_job`, `kernel.publish_due_jobs` (two tenants → two `kernel.job_due` rows with their own
    `tenant_id`), `kernel.acquire_lease` (second live holder gets `NULL`) behaved as designed.
- **Outcome:** `PASS` — red tests and stubs committed; container tests compile and are **BLOCKED** locally (no
  Docker) and will run in Linux CI (`DEC-17`).
- **Not proven by this round:** the container tests have not run anywhere yet; the two migrations are drafted
  but not yet applied (green).
- **Files touched:** `server/crates/modules/tenancy-api/{Cargo.toml,src/lib.rs}`,
  `server/crates/modules/kernel/{Cargo.toml,src/{lib,error,timer,jobs,tenants,maintenance}.rs}`,
  `server/crates/modules/kernel/tests/{common/mod.rs,krn_timers.rs,k12_timers.rs}`, `server/Cargo.lock`,
  `docs/where_we_are/in_building/ums-kernel/*`.
- **Next action:** green phase (implementation, migrations, `ums-migrate` DBM-06 tuple).

---

## 2027-01-01 — `PF-T16` GREEN phase

- **Commit at start:** `aeeb3393` (branch `main`, tree clean except pre-existing untracked graphify files).
- **Goal:** implement the timer leader, the scheduling wrappers and tenant directory, the maintenance schedules and
  dispatcher, the forward migrations found in the red probes, and the `DBM-06` documented redefinition.
- **Implementation:**
  - `ums-kernel` `TimerLeader::run_once`: acquire (when not held) or renew by epoch inside one
    `ums_db::background_tx` transaction together with `kernel.publish_due_jobs`; `renew_lease` false → `LeaseLost`
    and the stale lease is dropped; `release_lease` releases by epoch.
  - `ums-kernel` `schedule_job`/`cancel_job`: `tenant_tx` + `kernel.schedule_job`/`kernel.cancel_job`.
  - `ums-kernel` `PgTenantDirectory::tenant_ids`: `tenancy.tenant` read outside any transaction through
    `ModulePool::query_scalar_text` (list ordered by id, all statuses).
  - `ums-kernel` `ensure_maintenance_schedules`: per tenant `tenant_tx` calling
    `kernel.ensure_job_schedule` for the five definitions (insert-if-absent, due_at untouched on re-registration);
    `ensure_maintenance_schedules_for_directory` reads the tenant list through `TenantDirectory`;
    `job_consumer` builds the `kernel_jobs` consumer on schema `kernel` subscribed to `kernel.job_due`;
    `MaintenanceJobs` dispatches `(module, jobType)` to `ums-idempotency::purge_expired`,
    `ums-messaging::purge_retention`, `ums-authn::purge_security_tables`, `ums-audit::ensure_partition`
    and `ums-messaging::ensure_event_log_partitions` (next month), mapping unknown jobs to `Permanent` and
    executor failures to `Temporary` (retry).
  - Migrations (forward-only, unreleased): `_platform/V202701011000__expand_maintenance_scheduler_grants.sql`
    (EXECUTE to `app_kernel` on the seven maintenance functions — resolves `ISSUE-AUDIT-03`/`ISSUE-AUDIT-12`
    for the scheduling path), `kernel/V202701011010__expand_kernel_cancel_job_tenant.sql` (tenant-scoped
    `kernel.cancel_job`, DBM-06 documented redefinition), `kernel/V202701011020__expand_kernel_ensure_job_schedule.sql`
    (`kernel.ensure_job_schedule` returning whether a row was created).
  - `ums-db`: additive `background_tx` and `ModulePool::query_scalar_text` (platform transaction boundary for
    module crates, `DR-A6`).
  - `ums-migrate`: `DOCUMENTED_REDEFINITIONS` tuple for `kernel.cancel_job` + unit test
    `kernel_cancel_job_redefinition_pair_is_allowed`.
  - Tests: `krn_10` phase 2 uses one poll (a retry rewinds the cursor; further polls would retry again and
    double-count the alert metric), and the same `Relay` instance drains both phases (`app_relay` has
    CONNECTION LIMIT 1 and the second relay would not take over a live lease).
- **Commands run:**

  | Command | Exit | Observed |
  |---|---|---|
  | `cargo fmt --all` | `0` | formatted |
  | `cargo clippy -p ums-kernel -p ums-tenancy-api -p ums-db -p ums-migrate --all-targets -- -D warnings` | `0` | clean |
  | `cargo test -p ums-migrate` | `0` | passed (incl. the new DBM-06 redefinition test) |
  | `cargo test -p ums-db --lib` | `0` | 8 passed |
  | `cargo test -p ums-kernel --lib` / `--tests --no-run` | `101` | **local linker failure** (`LNK1143` on `ring`'s object file) after `cargo clean -p ring` rebuilt the local ring artifact with the zig/MSVC link wrapper; the same failure hits unchanged `ums-object-store --lib --no-run`, so it is the local toolchain, not this change. Unit tests and container tests are BLOCKED locally (no Docker + linker) and verified in Linux CI (`DEC-17`) |
  | `cargo xtask check-arch/check-sql/check-pools/check-runtime/check-secrets/check-contracts/check-legacy/check-doc/check-trace/migrate --root ..` | `0` | all PASS (0 violations); earlier run caught `DR-A6`, `SQL-SECDEF-PUBLIC`, `SQL-SECDEF-SEARCHPATH`, fixed before this round's green |

- **Embedded PostgreSQL 17.12 verification (scratch DBs `ucs_t16v_*`, `ucs_t16g_*` cloned from `ucs_local`):**
  the three migrations apply; `kernel.cancel_job` from tenant BB → `false` (row kept), from tenant AA → `true`,
  no tenant context → `42501`; `app_kernel` holds EXECUTE on all seven maintenance functions and they execute
  (`audit.ensure_month_partition`, `messaging.ensure_month_partition`, the four purge functions,
  `kernel.purge_dead_letter`); `app_kernel` still cannot `SELECT kernel.outbox` / `kernel.job_schedule`;
  `kernel.ensure_job_schedule` returns `true` for 5 jobs × 2 tenants then `false` on re-registration;
  `publish_due_jobs` writes one `kernel.job_due` per tenant with the right `tenant_id`;
  `messaging.subscribe('kernel_jobs','kernel.job_due')` and `kernel.consumer_cursor('kernel_jobs')` work as
  `app_kernel`.
- **Outcome:** `PASS` at compile/gates/SQL level; container tests not yet run in CI.
- **Not proven by this round:** the Rust container tests (`KRN-01/02/03/09/10`, `K12-*`) have not executed.
- **Files touched:** `server/crates/modules/kernel/src/{lib,error,timer,jobs,tenants,maintenance}.rs`,
  `server/crates/modules/kernel/tests/{common/mod.rs,krn_timers.rs,k12_timers.rs}`,
  `server/crates/platform/db/src/{lib,tx,pool}.rs`, `server/crates/internal/migrate/src/lib.rs`,
  `db/migrations/kernel/V202701011010__expand_kernel_cancel_job_tenant.sql`,
  `db/migrations/kernel/V202701011020__expand_kernel_ensure_job_schedule.sql`,
  `db/migrations/_platform/V202701011000__expand_maintenance_scheduler_grants.sql`.
- **Next action:** push green, verify CI Stage 3, close K-12 parity rows, review.

---

## 2027-01-01 — CI rounds: test-harness and date-boundary fixes (`7fb8d3b4`, `fe611474`, `c83bc478`)

- **Commit at start:** `a7e13646` (green, pushed).
- **CI run `53062635503` at `a7e13646` — Stage 3 failure:** `ums-kernel` `k12_timers` failed on nine tests. Causes (from the
  annotations, line numbers and the local reproduction against embedded PostgreSQL):
  1. `kernel.publish_due_jobs` returns `integer`; the tests read it through `Tx::query_scalar_i64_with` (bigint) without a
     cast → sqlx type mismatch. Fixed by `::bigint` in `common::publish` and the three direct-SQL calls (`7fb8d3b4`).
  2. `k12_t01_2` and `k12_t06_1` called the blocking `postgres::Client` (admin) inside `rt.block_on` — the PF-T11
     harness lesson (the sync client must stay outside the Tokio runtime). Restructured to keep admin assertions outside
     the runtime (`7fb8d3b4`).
- **CI run `53065055503` at `7fb8d3b4` — K-12 green, KRN-09/KRN-10 failed:**
  1. `krn_09` failed in `ensure_maintenance_schedules_for_directory`: `PgTenantDirectory` read `tenancy.tenant` as
     `app_kernel`, but `app_kernel` had `SELECT` on the table without `USAGE` on schema `tenancy` (`V202612061035` grants
     the table to every `app_*`, `V202612061010` grants schema usage only to `app_tenancy`). Fixed in
     `_platform/V202701011000` with `GRANT USAGE ON SCHEMA tenancy TO app_kernel` plus an assertion (`fe611474`).
  2. `krn_10` consumed zero events: `Consumer::subscribe` seeds the cursor at the head of the log (`consumer_ensure`),
     and the tests subscribed after the Relay had appended the events. The tests now subscribe before the timer/relay
     (`fe611474`).
- **CI run `53069287443` at `fe611474` — `ums-kernel` green, `msg_t08` failed at its seed:**
  - `msg_t08_purge_retention_applies_windows_with_injected_clock` inserts `messaging.event_log` rows dated
    `now() - 10 days` and `now() - 100 days`. The chain (`V202612061030`) pre-creates only the migration month and the
    next month; on 2027-01-01 the 10-day-old row (December 2026) had no partition, so the seed failed with "no partition
    of relation event_log found for row" (the test passed in December when the migration month covered it). The test now
    calls `messaging.ensure_month_partition(now())` and `now() - interval '10 days'` before inserting (`c83bc478`) —
    date-boundary harness fix, no assertion weakened. Recorded in `ums-messaging/edit_log.md`.
- **Commands run:** `cargo fmt --all` exit 0; `cargo clippy -p ums-kernel -p ums-messaging --all-targets -- -D warnings`
  exit 0; all ten xtask gates PASS after each commit; container tests only in Linux CI (`DEC-17`).
- **Outcome:** `PASS` locally at compile/gate level; awaiting CI on `c83bc478`.
- **Not proven by this round:** container tests on `c83bc478` (CI in progress).
- **Next action:** confirm CI green, close K-12, review.

---

## 2027-01-01 — CI green, K-12 closed and acceptance

- **Commit at start:** `c83bc478` (branch `main`).
- **CI run:** `53138254986` at `c83bc478` — **completed success**: Affected paths, Stage 1 fmt+clippy, Stage 2/4/6
  arch/pools/contracts/vectors/gen/migrate, Stage 3 Rust unit + container tests (KRN-01/02/03/09/10,
  K12-T01.1..T08.1, K12.6, msg_t08), Stage 5 migrate/hardening/invariants/seeds, Blocked gates and Stage 8 all green.
- **Commands run:** `cargo fmt --all` exit 0; `cargo clippy -p ums-kernel -p ums-tenancy-api -p ums-db -p ums-migrate
  --all-targets -- -D warnings` exit 0; `cargo test -p ums-migrate` PASS; `cargo test -p ums-db --lib` 8 passed; all ten
  xtask gates (`check-arch/sql/pools/runtime/secrets/contracts/legacy/doc/trace`, `migrate`) PASS; embedded PostgreSQL
  17.12 SQL verification of the three migrations and the schedule/publish/cancel/consumer flow.
- **Parity:** K-12 rows classified in `parity-matrix.md` (11 `EQ`, 5 `N/A` for PF-T19 startup ordering, 0 `GAP`; `SRC-04`
  `EQ` on `k12_t06_1`).
- **Acceptance:** evidence-based acceptance under `docs/how_to_build/policies/component-acceptance.md`; AC-1..AC-7
  recorded in `properties.md`; open follow-ups in `Issues.md` are outside the accepted criteria (ISSUE-KRN-01/02/03);
  `ISSUE-KRN-04` (cross-tenant `kernel.cancel_job`) and `ISSUE-KRN-05` (`app_kernel` maintenance grants) closed;
  `ISSUE-AUDIT-03`/`ISSUE-AUDIT-12` closed in `ums-audit/Issues.md`; `ums-db/edit_log.md` and
  `ums-messaging/edit_log.md` record the additive helpers and the msg_t08 harness fix.
- **Outcome:** `ACCEPT` — `PF-T16` accepted at `c83bc478`.
- **Review:** independent code/security review could not be completed — the subagent reviewer tool errored three
  times in this environment (`The last message must have role=user`); the orchestrator performed a self-review of
  `a0f2bf12..c83bc478` and recorded the residual gap plus two self-review findings (ISSUE-KRN-06 `background_tx`
  P-05 flag, ISSUE-KRN-07 `Utc::now()` clock) in `Issues.md`.
- **Not proven by this round:** the remaining PF-M5 tasks (`PF-T17`, `PF-T18`, `PF-T19`); production `migrator`-owned
  migration path beyond CI fresh databases; the PF-T19 role wiring of the timer and the `kernel_jobs` consumer.
- **Next action:** `PF-T17` (middleware and concurrency quota) per plan order.
