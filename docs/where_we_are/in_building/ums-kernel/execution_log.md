# ums-kernel — Execution log

**Newest summary at the top; chronology underneath.** Earlier entries are not rewritten.

## Status summary

| Date | Summary | Evidence | Next action |
|---|---|---|---|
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
