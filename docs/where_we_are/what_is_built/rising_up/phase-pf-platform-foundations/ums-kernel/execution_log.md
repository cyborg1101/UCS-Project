# ums-kernel — Execution log

**Newest summary at the top; chronology underneath.** Earlier entries are not rewritten.

## Status summary

| Date | Summary | Evidence | Next action |
|---|---|---|---|
| 2027-01-01 | `PF-T16` `ums-kernel` **re-accepted** (`what_is_built`, `accepted`) after the re-open round: independent re-review of `3a7518bc..e76680bd` returned **APPROVE** (13/13 prior findings resolved, 3 Nits: `ISSUE-KRN-08` interval magnitude, plan §0.6 label `1.5`->`1.6` fixed, confirmation) | re-review verdict recorded in this file and `EV-PF-T16-005`; CI run `53174708305` at `d0d0c43c` success, CI run `53177025991` at `e76680bd` success; folder moved with `git mv` to `what_is_built/rising_up/phase-pf-platform-foundations/ums-kernel` | next PF-M5 tasks: `PF-T17` (middleware and concurrency quota), `PF-T18` accepted in parallel, `PF-T19` wiring (`ISSUE-KRN-03`), `PF-T20..T26` |
| 2027-01-01 | `PF-T16` re-open round resolved: recurrence validated in Rust (`InvalidArgument`/400), `KRN-01`/`K12-T03.1`/`K12-T08.1` run N = 20 (plan §7.5), `krn_02` deterministic lease expiry, doc/comment corrections; `DEC-PF-22` records `PF-T16` ownership of `kernel.ensure_job_schedule` | red `f08191b3`, green `d0d0c43c` (rebased onto `origin/main` `593e5250`); CI run `53174708305` at `d0d0c43c` **success** (all stages); `cargo fmt --all -- --check` exit 0; `cargo clippy -p ums-kernel -p ums-tenancy-api -p ums-db -p ums-migrate --all-targets -- -D warnings` exit 0; `cargo test -p ums-db --lib` 8 passed; `cargo test -p ums-migrate` 11 passed; ten xtask gates exit 0; `cargo test -p ums-kernel` BLOCKED locally (no Docker; local zig/`ring` link `LNK1143` also hits unchanged `ums-object-store`) | independent re-review of `a0f2bf12..HEAD`; on APPROVE write the final acceptance record and move the folder to `what_is_built` |
| 2027-01-01 | `PF-T16` `ums-kernel` **re-opened** (`in_building`, `active`) after independent review `CHANGES REQUESTED`; `DEC-PF-22` records `PF-T16` ownership of `kernel.ensure_job_schedule`; review findings being resolved | owner decision `pf-t16-ensure-job-schedule-ownership-2027-01-01.md`; plan §6.1.2 amendment; review findings triaged in the entry below | red/green fix round: KRN-01/K12-T03.1/K12-T08.1 20 runs, recurrence validation, doc corrections; re-verify in CI; re-review; re-accept |
| 2027-01-01 | `PF-T16` `ums-kernel` **accepted** (`what_is_built`): `KRN-01/02/03/09/10` green, K-12 parity closed (11 `EQ`, 5 `N/A`, 0 `GAP`), `DBM-06` documented redefinition, ISSUE-KRN-04/05 and ISSUE-AUDIT-03/12 closed | CI run `53138254986` at `c83bc478` **success** (all stages incl. Stage 3); `cargo test -p ums-migrate` PASS; `cargo test -p ums-db --lib` 8 passed; all ten xtask gates PASS; embedded PostgreSQL 17.12 SQL checks | moved to `what_is_built/rising_up/phase-pf-platform-foundations/ums-kernel`; next PF-M5 task `PF-T17` (middleware and concurrency quota) — superseded by the re-open |
| 2027-01-01 | `PF-T16` GREEN phase: `TimerLeader` (epoch-fenced renew + publish in one background transaction), `schedule_job`/`cancel_job`, `PgTenantDirectory`, maintenance schedules (`kernel.ensure_job_schedule`) and `kernel.job_due` dispatcher, three forward migrations, `ums-db` `background_tx`/`query_scalar_text`, `ums-migrate` DBM-06 tuple | `cargo clippy -p ums-kernel -p ums-tenancy-api -p ums-db -p ums-migrate --all-targets -- -D warnings` exit 0; `cargo test -p ums-migrate` passed; `cargo test -p ums-db --lib` 8 passed; all ten xtask gates PASS; embedded PG 17.12 SQL checks pass; `cargo test -p ums-kernel` BLOCKED locally (no Docker; local zig/`ring` linker `LNK1143` also hits unchanged `ums-object-store`) | push green, verify CI Stage 3, close K-12 parity rows, independent review |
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

---

## 2027-01-01 — Independent review `CHANGES REQUESTED`: triage, owner decision and re-open

- **Commit at start:** `3a7518bc` (branch `main`, tree clean except pre-existing untracked graphify files).
- **Independent review:** `ucs-code-reviewer` on `a0f2bf12..3a7518bc` (code `a0f2bf12..c83bc478`, docs
  `3a7518bc`) returned **CHANGES REQUESTED** — 2 major, 4 minor, 7 nits; product code, tenant isolation,
  grants, lease fence, red-before-green order and the folder move were confirmed sound. The reviewer could
  not verify CI run `53138254986`, the local gates or embedded-PG probes from its read-only position; those
  are re-run in this round.
- **Findings and resolution:**
  1. (Major) `kernel.ensure_job_schedule` ownership not in plan §6.1.2, records wrongly cited §6.1.2 →
     owner decision 2027-01-01 (`DEC-PF-22`,
     `docs/where_we_are/others/decisions/pf-t16-ensure-job-schedule-ownership-2027-01-01.md`): `PF-T16` owns
     the expand migration and the corrective expand migrations for migrated Kernel objects it consumes;
     plan §6.1.2 amended (ownership row + paragraph + §0.6 revision row); `ISSUE-KRN-01` closed.
  2. (Major) `KRN-01` (plan §7.5 concurrency N = 20) ran once, and `K12-T03.1`/`K12-T08.1` are also
     concurrency tests → fix: 20 consecutive runs in `krn_timers.rs` / `k12_timers.rs`.
  3. (Minor) invalid `recurrence` reached the SQL `interval` cast / positivity check and surfaced as
     retryable `KernelError::Db` (503) → fix: validate in `ums-kernel::schedule_job` and return
     `KernelError::InvalidArgument` (400, no retry).
  4. (Minor) `properties.md` cited plan §9.4 for the task cards → corrected to §9.5 (task cards heading).
  5. (Minor) `ums-db` `background_tx` doc claimed the tenant-directory read uses it → doc corrected; the
     directory reads through `ModulePool::query_scalar_text` outside any transaction (`DR-A6`), recorded in
     `ums-db/edit_log.md`.
  6. (Minor) grants migration comment said "exactly the seven maintenance functions" while the assertion
     checks all seven listed grants and PUBLIC revocation → comment reworded to match the assertion
     (comment-only change to the unreleased migration; checksum change disclosed).
  7. (Nit) `pf-test-manifest.json` (`XC-PF-03`) does not exist → owned by `PF-T21` (plan §7.6); no `PF-T16`
     record cites it; nothing to change here.
  8. (Nit) `MaintenanceJobs` uses `Utc::now()` → already `ISSUE-KRN-07` (open, Info).
  9. (Nit) `PgTenantDirectory` returns all tenant statuses → deliberate: retention and security purges
     remain due for `SUSPENDED`/`ARCHIVED` tenants; documented in `tenants.rs` and `properties.md`.
  10. (Nit) `krn_02` 1 s lease TTL + 1400 ms sleep margin → replace the sleep with deterministic lease
      expiry through the admin client (`UPDATE kernel.leader_lease SET expires_at = now() - interval '1
      second' WHERE name = 'kernel.timers'`), the same pattern as the messaging `expire_lease` helper.
  11. (Nit) `kernel_job_due` dispatcher typo in the status summary → corrected in the summary row; the
      chronology entries above are not rewritten.
  12. (Nit) AC-6 quote reconciliation → AC-6 evidence now explains "no Kernel object redefined" under the
      DBM-06 rule (documented expand change by the owning task: `kernel.cancel_job` pair in `ums-migrate`;
      `DEC-PF-22` records `PF-T16` as the owning task).
  13. (Nit) in-place amendment of the unreleased `_platform/V202701011000` in `fe611474` → disclosed: the
      migration is unreleased (fresh CI databases only, no shared environment); the comment-only change of
      this round changes its checksum again and is disclosed in `EV-PF-T16-003`.
- **Decision ID:** recorded as `DEC-PF-22`; the parallel `pf-t17` worktree had already allocated
  `DEC-PF-18..21` (`9a8ef8c8`) before this decision was committed, so the next free ID was used to avoid
  a collision when `pf-t17` merges.
- **Re-open:** `git mv docs/where_we_are/what_is_built/rising_up/phase-pf-platform-foundations/ums-kernel
  docs/where_we_are/in_building/ums-kernel`; `properties.md` lane `in_building`, state `active`; the earlier
  acceptance is recorded as superseded by the re-open.
- **Commands run:** `git mv` (renamed four record files, `git status` shows `R` entries); no build command yet.
- **Outcome:** `PASS` — findings triaged; owner decision recorded; component re-opened.
- **Not proven by this round:** fixes 2, 3, 5, 6, 9, 10 and their verification.
- **Files touched:** `docs/where_we_are/others/decisions/{pf-t16-ensure-job-schedule-ownership-2027-01-01.md,README.md,pf-decisions-log.md}`,
  `docs/what_to_build/Mini_plans/phase-pf-platform-foundations/plan.md`,
  `docs/where_we_are/in_building/ums-kernel/{properties,Issues,execution_log}.md` (renamed).
- **Next action:** red phase — failing recurrence-validation test, 20-run loops, deterministic `krn_02`.

---

## 2027-01-01 — Re-open round: red/green fix and CI verification

- **Commits:** docs/re-open `883255d1` (`DEC-PF-22`, plan §6.1.2 amendment, records moved to `in_building`),
  red `f08191b3` (20-run loops in `krn_01`, `k12_t03_1`, `k12_t08_1`; deterministic `krn_02` lease expiry through the
  admin connection; new `krn_03_schedule_job_rejects_an_invalid_recurrence_as_invalid_argument`; `validate_recurrence`
  stub), green `d0d0c43c` (real `validate_recurrence` -> `KernelError::InvalidArgument`; `background_tx` doc fix;
  `tenants.rs` all-status rationale; comment-only fix of the unreleased `_platform/V202701011000` grants assertion).
  The three commits were rebased onto `origin/main` `593e5250` (parallel `PF-T18` acceptance) before the push; the
  SHAs above are the post-rebase ones (`883255d1`, `f08191b3`, `d0d0c43c`).
- **Commands run (local, at `d0d0c43c`):** `cargo fmt --all -- --check` exit 0;
  `cargo clippy -p ums-kernel -p ums-tenancy-api -p ums-db -p ums-migrate --all-targets -- -D warnings` exit 0;
  `cargo test -p ums-db --lib` 8 passed; `cargo test -p ums-migrate` 11 passed;
  `cargo xtask check-arch|check-sql|check-pools|check-runtime|check-secrets|check-contracts|check-legacy|check-doc|check-trace|migrate --root ..`
  all exit 0.
- **CI:** run `53174708305` at `d0d0c43c` — **completed success** (all stages, Stage 3 container tests included).
- **Not proven locally:** `cargo test -p ums-kernel --lib` and the container tests are BLOCKED on the Windows host
  (no Docker; the local zig/`ring` link fails with `LNK1143`, also affecting unchanged `ums-object-store`) — covered
  by CI run `53174708305`.
- **Disclosure:** the comment-only amendment of the unreleased `_platform/V202701011000` in `d0d0c43c` changes the
  migration checksum a second time (unreleased: fresh CI databases only, no shared environment); recorded in
  `EV-PF-T16-004`. `DEC-PF-22` is the next free decision ID because `DEC-PF-18..21` were already allocated on the
  parallel `pf-t17` line.
- **Evidence:** `EV-PF-T16-003` (red `f08191b3`) and `EV-PF-T16-004` (green `d0d0c43c`, CI `53174708305`) appended to
  `docs/where_we_are/others/engineering_records/phase-pf/pf-evidence.jsonl`.
- **Outcome:** `PASS` — findings 1..13 of the review triage resolved and verified; acceptance not yet re-issued.
- **Not proven by this round:** independent re-review of the fix range; final acceptance record; folder move.
- **Next action:** independent `ucs-code-reviewer` re-review of `a0f2bf12..HEAD`; on APPROVE, final acceptance
  record and `git mv` to `what_is_built`.

---

## 2027-01-01 — Independent re-review APPROVE and final acceptance

- **Commit at start:** `e76680bd` (branch `main`, tree clean except pre-existing untracked graphify files).
- **Independent re-review:** `ucs-code-reviewer` (read-only, separate session) on `3a7518bc..e76680bd` with the
  full range `a0f2bf12..e76680bd` re-checked for regressions -> **APPROVE**: all 13 prior findings `RESOLVED`,
  no Major/Minor regressions. Three Nits: (1) `validate_recurrence` bounds no count magnitude, so
  `"2147483648 days"` would pass Rust validation and fail in PostgreSQL as `interval out of range` (same class as
  finding 3 for an extreme magnitude) -> recorded as `ISSUE-KRN-08` (open, Low; the stated spec is met);
  (2) the plan §0.6 amendment row duplicated the `1.5` label -> corrected to `1.6`
  (`docs/what_to_build/Mini_plans/phase-pf-platform-foundations/plan.md`); (3) confirmation that the records
  honestly stated acceptance was not yet re-issued.
- **Reviewer's own checks:** `cargo check -p ums-kernel --all-targets` exit 0; `cargo fmt --all -- --check`
  exit 0; `cargo test -p ums-kernel --lib` 5 passed on the reviewer host (the test binary linked there, unlike the
  orchestrator host record); `docker version` -> daemon unavailable, container tests BLOCKED; CI runs
  `53174708305`/`53177025991` and the ten xtask gates not verifiable from its read-only position.
- **Acceptance:** final acceptance record written in `properties.md` (Status lane `what_is_built`, Status
  `accepted`), the first acceptance kept as the superseded subsection. Component folder moved with
  `git mv docs/where_we_are/in_building/ums-kernel docs/where_we_are/what_is_built/rising_up/phase-pf-platform-foundations/ums-kernel`;
  `in_building/` empty.
- **Evidence:** `EV-PF-T16-005` appended (re-review APPROVE + re-acceptance; code commit `d0d0c43c`, records
  `e76680bd`, acceptance docs commit recorded in `EV-PF-T16-005` notes as this commit).
- **Commands run:** `cargo xtask check-doc --root ..` and `check-trace --root ..` after the docs edits (see
  the acceptance commit); CI on the acceptance commit is checked after the push.
- **Outcome:** `ACCEPT` — `PF-T16` re-accepted at `d0d0c43c` (CI run `53174708305`) on 2027-01-01.
- **Not proven by this round:** container tests locally (no Docker; local `ring` `LNK1143`); the `PF-T19`
  role wiring; `ISSUE-KRN-02/03/06/07/08` remain open outside the accepted criteria.
- **Next action:** `PF-T17` (middleware and concurrency quota) per plan order (PF-T18 accepted in parallel).
