# ums-kernel — Execution log

**Newest summary at the top; chronology underneath.** Earlier entries are not rewritten.

## Status summary

| Date | Summary | Evidence | Next action |
|---|---|---|---|
| 2027-01-01 | `PF-T16` RED phase: `KRN-01/02/03/09/10` + `K-12` container tests and compiling stubs committed; embedded-PG probe confirmed a cross-tenant `kernel.cancel_job` defect (tenant B cancelled tenant A's job) and the missing `app_kernel` EXECUTE grants for the maintenance functions | commit `red` (see below); `cargo clippy -p ums-kernel -p ums-tenancy-api --all-targets -- -D warnings` exit 0; `cargo xtask check-arch --root ..` PASS; container tests BLOCKED locally (no Docker) | green: implement `TimerLeader`, `schedule_job`/`cancel_job`, `PgTenantDirectory`, maintenance schedules + dispatcher, cancels/job grants migrations, `ums-migrate` DBM-06 tuple |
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
