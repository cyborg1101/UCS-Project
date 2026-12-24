# ums-db — module pools, tenant_tx, P-05 guard, leases and locks

| Field | Value |
|---|---|
| Component ID | `ums-db` |
| Name | `ums-db` — module pools, `tenant_tx()`, P-05 guard, leases and transaction locks |
| Parent General plan | `what_to_build/General_plans/rising_up/MVP_Implementation_Plan.md` |
| Parent Mini plan | `what_to_build/Mini_plans/phase-pf-platform-foundations/plan.md` §5.6, §9.4 `PF-T06`, `PF-T07`, `PF-T08` |
| Status lane | `what_is_built` |
| Status | `accepted` |
| Owner | WS-2 / Database lead |

## Purpose

Provide the database platform capability of SAD v3.2 §11.3, §12.3 and §13.1–13.3: one pool per module,
`tenant_tx()` as the only transaction path with transaction-local settings and timeouts, the P-05
outside-transaction guard, epoch-fenced leases, and transaction-level lock helpers.

## Scope and boundaries

- **In scope:** `PF-T06` (`ModulePool`, `PoolSpec`, pool registry from `pools/{role}.toml`, `TxProfile`
  timeouts, borrow-time metric, `DB-T11`, `DB-T12`, `DB-T16`, `DB-T17`); `PF-T07` (task-local P-05
  guard, `assert_outside_tx`, negative fixtures in `ENF-01`, `DB-T08`, `DB-T09`, `DB-T10`);
  `PF-T08` (`tenant_tx()`, `TxContext`, `TenantTx`, rollback on error/panic/cancellation, lease module
  and `kernel.leader_lease` migration, transaction lock helpers, `DB-T01..DB-T07`, `DB-T13`,
  `DB-T14`, `DB-T15`, `DBM-04` for `kernel.leader_lease`, `DBM-06`).
- **Out of scope:** business module pools/schemas and row policies outside `kernel.leader_lease`;
  `ums-idempotency` (`PF-T10`), `ums-audit`/`ums-messaging` (`PF-T11`–`PF-T13`), kernel timers
  (`PF-T16`), composition root wiring (`PF-T19`), PostgreSQL server/PgBouncer provisioning given by
  `PF-T02`.

## Dependencies

| Depends on | Kind | Evidence |
|---|---|---|
| `PF-T03` | plan dependency (`T06 -> T03`) | `pf-t03-completion-2026-12-22.md`; `ums-config`, `ums-observability` |
| `PF-T04` | plan dependency for P-05 `Dek`/types? (`T07` depends `T06`; `T15` depends `T04`/`T07`) | `pf-m2-completion-2026-12-24.md`; `ums-crypto` |
| `DEC-12` | approved gate (`check-runtime`, exit 53) | `pf-decisions-log.md`; `server/xtask/src/check_runtime.rs` |
| `DEC-13` | approved `search_path` policy | `sql-policy.toml`; `check-sql` |
| SAD v3.2 §11.3, §12.2–12.3, §13.1–13.3, §7.5 | requirement | `docs/what_to_build/SAD/SAD_v3.2.md` |

## Expected behaviour

- `ModulePool` wraps a private `sqlx::PgPool` (never exposed outside `ums-db`; DR-A6); pools exist only
  for modules listed in the role's `pools/{role}.toml` and have the SAD §13.1 budgets; requesting an
  unregistered pool fails with a classified error.
- `TxProfile::Interactive` applies transaction-local `statement_timeout = 5s` (raisable per query up
  to 30 s), `idle_in_transaction_session_timeout = 10s`, `lock_timeout = 2s`; `Background` applies
  `300s`, `60s`, `10s`; all settings are transaction-local (`set_config(..., true)`), never session
  `SET`.
- `tenant_tx()` sets `app.tenant_id`, `app.user_id`, `app.correlation_id` locally, rolls back on
  closure error, panic, or future cancellation, and returns a healthy connection to the pool.
- The P-05 task-local flag is raised on entry and lowered on exit (including panic/cancellation);
  `assert_outside_tx` panics in development/test and records a metric and alert in production.
- Locks use `pg_advisory_xact_lock` / `pg_try_advisory_xact_lock` only; leases are epoch-fenced:
  competing holders, expiry gives a higher epoch, stale-epoch writes are rejected; session locks and
  `LISTEN/NOTIFY` stay prohibited.
- PgBouncer transaction mode is used for integration tests; `sqlx` extended protocol with
  `max_prepared_statements = 200` works through PgBouncer (`DB-T17`).

## Acceptance criteria

From the plan §5.6 and task cards `PF-T06`, `PF-T07`, `PF-T08` (quoted):

| # | Criterion (plan wording) | Evidence that settles it |
|---|---|---|
| AC-1 | `PF-T06` red-first `DB-T11`, `DB-T12`, `DB-T16`, `DB-T17`; done-when "tests green through PgBouncer; `check-pools` green." | red `0a8cf5d9` → green/fixes through `ee916324`; CI run `51596048240` at `ee916324` **success**; `cargo xtask check-pools --root ..` PASS (0 violations); local DB-T16 unit PASS (2 tests) |
| AC-2 | `DB-T11` Interactive `statement_timeout`: a `pg_sleep` longer than 5 s is cancelled with a classified error | `cargo test -p ums-db --test db_t11_t17_pools db_t11_...` PASS in CI `51596048240` (local BLOCKED: no Docker on Windows host) |
| AC-3 | `DB-T12` Pool exhaustion: an excess request fails after 1,000 ms with an error mapped to 503 + `Retry-After` | `db_t12_...` PASS in CI `51596048240`: `DbError::PoolTimeout` 503 + `retry_after_seconds() == Some(1)` after ~1 s borrow timeout |
| AC-4 | `DB-T16` Pools exist only for modules in the role file; requesting an unregistered pool fails | `cargo test -p ums-db --test db_t16_pools` PASS local (2 tests: api 16 / jobs 15 / relay 1 / scheduler 2 modules, unknown/invalid role files rejected, `PoolNotConfigured` for unregistered); CI `51596048240` |
| AC-5 | `DB-T17` 500 distinct prepared statements through PgBouncer without "prepared statement does not exist" | `db_t17_...` PASS in CI `51596048240` (500 distinct bigint queries through PgBouncer with `max_prepared_statements = 200`); local BLOCKED (no Docker) |
| AC-6 | `PF-T07` red-first `DB-T08`, `DB-T09`, `DB-T10`; done-when "all three green; the violating fixture fails for the expected reason." | red `1b042b61` → green `1ac14b46`; CI run `51596048240` at `ee916324` **success**; `python tools/dev/prove_gates.py` local `ENF-01: 39/39 proofs hold` |
| AC-7 | `DB-T08` `assert_outside_tx` inside a transaction panics in test mode (P-05) | `cargo test -p ums-db --lib` PASS local (3 tests: panic inside marker, no panic outside, Record mode metric increment); CI `51596048240` |
| AC-8 | `DB-T09` `tokio::spawn` inside a transaction is rejected by the `DEC-12` mechanism (`check-runtime`, violating fixture) | inherited fixture `tests/fixtures/gates/runtime/dr-a7` rejected by `check-runtime` exit 53 / rule `DR-A7`; `prove_gates.py` 39/39 local + CI Stage 2 PASS |
| AC-9 | `DB-T10` `trybuild`: a module accessing a raw `PgPool` fails to compile (DR-A6) | `cargo test -p ums-db --test compile_fail` PASS local (`module_pool_api` pass, `raw_pool` compile-fail with recorded stderr) and CI `51596048240` |
| AC-10 | `PF-T08` red-first `DB-T01..T07`, `DB-T13`, `DB-T14`, `DB-T15`, `DBM-04` for `kernel.leader_lease`; `DB-T02` first; done-when "all tests green; concurrency tests 20/20; `K-04` parity rows are all `EQ` or `DIFF-D`; `DBM-06` shows `kernel.leader_lease` created once." | red `7143985a` → green `2a223a54` → fix `b7cd1487` (CI `51606235222` **success**); `DBM-06` red `7813a967` → green `06f68295` (CI `51609939538` **success**); `tools/dev/prove_gates.py` local `ENF-01: 42/42 proofs hold`; K-04 parity: all 31 rows `EQ`/`DIFF-D` in `parity-matrix.md`, 4 parity tests added in `14b47ca9` and fixed in `b0c1a444` (CI `51615146473` success: `k04_t06_1`, `k04_t07`, `k04_t08_1`, `k04_t08_2`, `k04_t09_1` green); `DBM-06` scan (`ums-migrate::validate`, `MIGRATE-DUPLICATE-OBJECT`) lists `kernel.leader_lease` created once |
| AC-11 | `DB-T01` `tenant_tx` sets the three settings, readable inside the transaction | `db_t01_tenant_tx_sets_tenant_user_and_correlation_inside_transaction` PASS in CI `51606235222`/`51609939538` (local BLOCKED: no Docker) |
| AC-12 | `DB-T02` Context leakage: two consecutive transactions for different tenants on one backend connection (PgBouncer `default_pool_size=1` to force sharing); the second does not see the first's `app.tenant_id`. First test written in PF | `db_t02_tenant_context_does_not_leak_between_transactions_on_one_backend` PASS in CI `51606235222`/`51609939538` (local BLOCKED) |
| AC-13 | `DB-T03` Without `app.tenant_id`, a FORCE RLS table returns zero rows and inserts are rejected (`NULLIF`) | `db_t03_without_tenant_setting_force_rls_returns_zero_rows_and_rejects_inserts` PASS in CI `51606235222`/`51609939538` (after fix `b7cd1487`: uuid param bound as text cast); local BLOCKED |
| AC-14 | `DB-T04` Tenant AA neither sees nor writes BB rows (`WITH CHECK`) | `db_t04_tenant_aa_neither_sees_nor_writes_tenant_bb_rows` PASS in CI `51606235222`/`51609939538`; local BLOCKED |
| AC-15 | `DB-T05` An error inside the closure rolls back | `db_t05_error_inside_closure_rolls_back` PASS in CI `51606235222`/`51609939538`; local BLOCKED |
| AC-16 | `DB-T06` Cancelling the future mid-transaction: no effect, connection returns healthy to the pool | `db_t06_cancelling_the_future_mid_transaction_rolls_back_and_returns_connection` PASS in CI `51606235222`/`51609939538`; local BLOCKED |
| AC-17 | `DB-T07` Panic inside the closure: rollback, task-local flag lowered | `db_t07_panic_inside_closure_rolls_back_and_lowers_the_task_local_flag` PASS in CI `51606235222`/`51609939538`; local BLOCKED |
| AC-18 | `DB-T13` `pg_advisory_xact_lock` is released on commit and on rollback | `db_t13_advisory_xact_lock_is_released_on_commit_and_on_rollback` (20 iterations) PASS in CI `51606235222`/`51609939538`; local BLOCKED |
| AC-19 | `DB-T14` Lease: two instances compete; one wins; the other obtains a higher epoch after expiry; a write with a stale epoch is rejected | `db_t14_lease_competition_expiry_and_stale_epoch_rejection` (20 rounds) PASS in CI `51606235222`/`51609939538`; migration `db/migrations/kernel/V202612241000__expand_kernel_leader_lease.sql`; local BLOCKED |
| AC-20 | `DB-T15` Session-level `SET` in any SQL or Rust file is caught by `check-sql` (inherited; Rust fixtures added) | Rust fixtures `tests/fixtures/gates/sql/{set-session-rust,listen-rust}` + `tools/dev/prove_gates.py` entries; `python tools/dev/prove_gates.py` local `ENF-01: 42/42 proofs hold` (was 39/39); `cargo xtask check-sql --root ..` 0 violations local; CI Stage 2/4/6 PASS (`51606235222`, `51609939538`) |

## Acceptance record

| Field | Value |
|---|---|
| Component | `ums-db` |
| Accepted by | ucs-agent (Orchestrator), evidence-based acceptance under `docs/how_to_build/policies/component-acceptance.md` |
| Date | 2026-12-24 |
| Commit | `ba30e569` (CI run `51627993491` success; DB code head `b0c1a444`/`5d35fd0d`; review fixes verified on `ba30e569`) |
| Criteria accepted | AC-1..AC-20 (`PF-T06`, `PF-T07`, `PF-T08`: `DB-T01..T17`, `DBM-04`, `DBM-06`, P-05, K-04 parity) |
| Criteria **not** accepted | — |

Open follow-ups (outside the accepted criteria, named in `Issues.md`): ISSUE-DB-01 fixture generator drift (M1
partially fixed; generator still stale for other trees), ISSUE-DB-02 parity tests added after
implementation, ISSUE-DB-03 `K04-T10.x` `DIFF-D` **proposed** for owner confirmation, ISSUE-DB-05 accepted
LOW/INFO review notes.

## Canonical plan link

- Plan: `what_to_build/Mini_plans/phase-pf-platform-foundations/plan.md` §5.6, §9.4 `PF-T06`, `PF-T07`, `PF-T08`
- Records: `execution_log.md`, `Issues.md`, `edit_log.md`
