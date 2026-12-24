# ums-db — Execution log

**Newest summary at the top; chronology underneath.** Earlier entries are not rewritten.

## Status summary

| Date | Summary | Evidence | Next action |
|---|---|---|---|
| 2026-12-24 | `PF-T08` delivered: `tenant_tx`, `DB-T01..T07`, `DB-T13..T15`, `kernel.leader_lease` migration + lease module, `DBM-04`, `DBM-06`, K-04 parity rows all `EQ`/`DIFF-D` confirmed | red `7143985a` → green `2a223a54` → fixes `b7cd1487` (CI `51606235222` success); `DBM-06` red `7813a967` → green `06f68295` (CI `51609939538` success); parity `14b47ca9` → fix `b0c1a444` (CI `51615146473` success); `prove_gates.py` 42/42 local | component acceptance review and move to `what_is_built`; `K04-T10.x` `DIFF-D` proposed to owner |
| 2026-12-24 | `PF-T06` + `PF-T07` delivered and green in CI run `51596048240` at `ee916324`; `PF-T08` remains | `cargo test -p ums-db --lib --test db_t16_pools --test compile_fail`; `prove_gates.py` 39/39; CI `51596048240` success | implement `PF-T08`: red `DB-T02` first, then `DB-T01..T07`, `DB-T13..T15`, `DBM-04`/`DBM-06`, `tenant_tx`, lease migration/module |
| 2026-12-24 | Component claimed for `PF-M3` (`PF-T06`, `PF-T07`, `PF-T08`); exploration starts | starting commit `9f5dcffc` (branch `main`, clean tree) | finish exploration, pin dependencies, red-first `DB-T11/12/16/17` (`PF-T06`) |

---

## 2026-12-24 — Claim and start `PF-M3` / `PF-T06`–`PF-T08` `ums-db`

- **Commit at start:** `9f5dcffc` (branch `main`, clean tree).
- **Goal:** implement `ums-db` parts A/B and P-05 guard/locks per plan §5.6 / `PF-T06`, `PF-T07`, `PF-T08`: pool registry and timeouts, transaction-local `tenant_tx()`, task-local P-05 guard, epoch leases and `kernel.leader_lease`, transaction lock helpers, with red-first tests `DB-T01..T17` and gates `check-pools`/`check-runtime`/`check-sql`.
- **Commands run:** none yet.
- **Outcome:** `NOT RUN` — component claimed and exploration started.
- **Not proven by this round:** every acceptance criterion.
- **Files touched:** `docs/where_we_are/in_building/ums-db/*`.
- **Next action:** finish live-repo exploration (pools, migrations, test-kit, gates), pin dependencies, and commit failing `PF-T06` tests.

---

## 2026-12-24 — `PF-T06` + `PF-T07` red/green, CI verification and `PF-T08` handoff

- **Starting commit:** `9f5dcffc` (branch `main`, clean). **Commits:** `0a8cf5d9` T06 red (stub API + `DB-T11/12/16/17`, sqlx/toml/tokio deps); `a5141d63`, `3bf56d5d`, `7ca480ec`, `2dd0e603`, `da7dad36`, `ee916324` T06 green/fixes; `1b042b61` T07 red; `1ac14b46` T07 green.
- **Goal:** implement `PF-T06` (`ModulePool`, `PoolSpec`, `PoolRegistry`, `TxProfile` SAD §13.3 timeouts, PgBouncer prepared statements) and `PF-T07` (task-local P-05 guard, `assert_outside_tx` panic/Record mode, raw-pool compile-fail) per plan §5.6 and task cards.
- **What landed:**
  - `server/crates/platform/db/src/{error,pool,guard,lib}.rs`: `DbError` classifications/status/Retry-After; `ModuleName` (all 19 pool keys incl. audit→`app_audit_chainer`, relay→`app_relay`, reporting→`app_reporting`); `TxProfile` Interactive (5s/10s/2s, 1s borrow) and Background (300s/60s/10s, 30s borrow); `PoolSpec`; `PoolRegistry::{load,parse,spec_for}` from `pools/{role}.toml`; `ModulePool` with private `sqlx::PgPool`, `begin(profile)` transaction-local `set_config` timeouts, borrow-time tracing event with `ucs_pool_borrow_duration_seconds`, `query_scalar_i64`; `Tx` helpers; P-05 task-local flag + `assert_outside_tx` (panic in Panic mode; `ucs_p05_violations_total` + `tracing::error!` in Record mode), `set_p05_mode`/`p05_mode`/`p05_metrics`.
  - `server/crates/platform/test-kit/src/db.rs`: `PgBouncerOptions` (default max_prepared_statements=200; configurable default_pool_size/app_kernel pool size for `DB-T02`), `TestDb::fresh_with_pgbouncer_options`; PgBouncer config includes `max_prepared_statements = 200` and `ignore_startup_parameters = extra_float_digits` (sqlx startup parameter; discovered by CI run `51592247728`). `deploy/compose/compose.dev.yaml` remains for `PF-T20` (Valkey/Compose extension); its PgBouncer `max_prepared_statements`/startup parameter should be aligned there.
  - `secret-handling.md`: allowlisted `server/crates/platform/db/src/pool.rs` for `DbSettings.password` .expose; recorded sqlx connect-option copy under `R-PF-15`.
  - Tests: `tests/db_t16_pools.rs` (2 unit tests), `tests/db_t11_t17_pools.rs` (DB-T11/12/17 container tests with assertion diagnostics), `src/guard.rs` unit tests (DB-T08 + Record mode), `tests/compile_fail.rs` + `tests/ui/{pass,fail}/{module_pool_api.rs,raw_pool.rs,raw_pool.stderr}` (DB-T10).
- **Red evidence:** T06 red `0a8cf5d9`: `db_t16_pools` failed `InvalidPoolsConfig("not implemented")` (both tests failed); T07 red `1b042b61`: `db_t08_assert_outside_tx...` "test did not panic as expected", Record-mode metric assertion failed, trybuild pass fixture failed (missing `assert_outside_tx`).
- **Green/final verification observed (on `ee916324`):**

  | Command | Exit | Observed |
  |---|---|---|
  | `cargo test -p ums-db --test db_t16_pools` | `0` | 2 passed (local) |
  | `cargo test -p ums-db --lib` | `0` | 3 passed (local; DB-T08 panic, outside no-panic, Record metric) |
  | `cargo test -p ums-db --test compile_fail` | `0` | 1 passed (trybuild: 1 pass + 1 compile-fail with `raw_pool.stderr`; local) |
  | `cargo test -p ums-db --test db_t11_t17_pools` | — | **BLOCKED locally** (no Docker); **PASS in CI** `51596048240`: DB-T11 StatementTimeout ~5 s, DB-T12 PoolTimeout 503+Retry-After ~1 s, DB-T17 500 distinct bigint prepared statements through PgBouncer |
  | `cargo fmt --all -- --check`; `cargo clippy -p ums-db -p ums-test-kit --all-targets -- -D warnings` | `0` | clean (local) |
  | `cargo xtask check-arch/check-pools/check-sql/check-runtime/check-secrets/migrate --root ..` | `0` | 0 violations; migrate validation clean (local) |
  | `python tools/dev/prove_gates.py` | `0` | `ENF-01: 39/39 proofs hold` (incl. runtime/dr-a7 DB-T09, runtime/dr-a6, secrets) |
  | GitHub Actions CI run `51596048240` at `ee916324` | `success` | live repo + docs prior state; Stage 1/2/3/5/8 all success; Stage 3 includes `db_t11/t12/t17/t16`, guard tests, trybuild; boot-time notice `TK_BOOT_TIME_MS=18226` |
  | Earlier CI iterations | failure | `51589741712` at `a5141d63` (connect failure: TLS/startup), `51592247728` at `3bf56d5d` (`unsupported startup parameter: extra_float_digits`), `51593338253` at `1ac14b46` (DB-T17 SQL `SELECT 1` decoded INT4 as i64), `51595037371` at `da7dad36` (diagnostic: INT4 vs INT8 mismatch); fixed through `ee916324` |

- **Outcome:** `PASS` for `PF-T06` and `PF-T07` (CI at `ee916324`); component remains `in_building`/`active` for `PF-T08` (not yet started).
- **Not proven by this round:** `PF-T08` (`tenant_tx`, `DB-T01..T07`, `DB-T13..T15`, `kernel.leader_lease` migration + `lease` module, `DBM-04`/`DBM-06`, K-04 parity rows); local container tests remain BLOCKED (no Docker); `PF-T09`/`PF-T15` not implemented yet.
- **Files touched:** `server/Cargo.toml`, `server/Cargo.lock`, `server/crates/platform/db/**`, `server/crates/platform/test-kit/src/db.rs`, `docs/where_we_are/others/engineering_records/phase-pf/secret-handling.md`.
- **Next action:** start `PF-T08` red-first with `DB-T02` (needs `PgBouncerOptions { default_pool_size: 1, app_kernel_pool_size: 1, .. }`), then `DB-T01`, `DB-T03..T07`, `DB-T13`, `DB-T14`, `DB-T15` Rust scan fixture, `DBM-04`/`DBM-06`; migration `db/migrations/kernel/V<stamp>__expand_leader_lease.sql` only after its `DBM-04` RLS test commit.

---

## 2026-12-24 — `PF-T08` `tenant_tx()`, leases, locks, `DBM-04`/`DBM-06` and K-04 parity

- **Starting commit:** `ee916324` (branch `main`, clean). **Commits:** `7143985a` T08 red (DB-T01..T14 tests, lease API stub, DBM-04 RLS test, DB-T15 Rust fixtures in `tools/dev/make_gate_fixtures.py` + `tools/dev/prove_gates.py`, fixture trees `tests/fixtures/gates/sql/{set-session-rust,listen-rust}`); `2a223a54` T08 green (`src/lease.rs`, `src/tx.rs`, `src/pool.rs`, `xtask/src/check_sql.rs`, migration `db/migrations/kernel/V202612241000__expand_kernel_leader_lease.sql`); `b7cd1487` fixes (DB-T03 uuid param bound as text cast; DBM-04 regprocedure literal); `7813a967` DBM-06 red; `06f68295` DBM-06 green (`ums-migrate::validate` duplicate-object scan `MIGRATE-DUPLICATE-OBJECT`); `14b47ca9` K-04 parity tests.
- **Goal:** implement `tenant_tx()` as the only transaction path (transaction-local `app.tenant_id`, `app.user_id`, `app.correlation_id`, timeouts, rollback on error/panic/cancellation, `TenantTx` with private internals), epoch-fenced `kernel.leader_lease` + lease module, transaction lock helpers, `DBM-04` RLS for `kernel.leader_lease`, `DBM-06` single-creation scan, and close all K-04 parity rows.
- **What landed:**
  - `server/crates/platform/db/src/{tx.rs,lease.rs,pool.rs,guard.rs}`: `TxContext`, `TenantTx`, `tenant_tx(pool, &TxContext, f)` returning `DbError::NestedTransaction` when called inside an active transaction (task-local `IN_TX`), rollback on error/panic/cancellation with the connection returning healthy; lease API (`Lease`, epoch fencing, stale-epoch writes rejected); transaction lock helpers over `pg_advisory_xact_lock`/`pg_try_advisory_xact_lock`.
  - `db/migrations/kernel/V202612241000__expand_kernel_leader_lease.sql`: `kernel.leader_lease` table with FORCE RLS, owner-only lease functions; preceded by its `DBM-04` test commit.
  - `server/crates/internal/migrate/src/lib.rs` (`ums-migrate`): `DBM-06` duplicate-object scan (`CREATE TABLE` / `CREATE [OR REPLACE] FUNCTION` identifiers; literal/comment stripping, double-quoted identifiers preserved) with the single documented exception list (only `audit.ensure_month_partition` redefinition, `V202612061020` → `V202612061100`).
  - Tests: `tests/db_t01_t07_tenant_tx.rs` (`db_t01`..`db_t07`, `DB-T02` first); `tests/db_t13_t14_locks_lease.rs` (`db_t13` 20 iterations, `db_t14` 20 rounds); `tests/dbm_04_leader_lease_rls.rs`; `tests/k04_parity_tenant_tx.rs` (`k04_t07`, `k04_t08_1`, `k04_t08_2`, `k04_t09_1`); `tests/compile_fail.rs` + `tests/ui/fail/tenant_tx_internals.rs` (`k04_t06_1`: `TenantTx` internals private, no `pool`, no `release`).
  - `tools/dev/prove_gates.py` + `tools/dev/make_gate_fixtures.py`: DB-T15 Rust fixtures (`set-session-rust`, `listen-rust`) added to `ENF-01`.
  - `docs/where_we_are/others/engineering_records/phase-pf/parity-matrix.md`: all 31 K-04 rows filled with Rust-Test-ID, `EQ`/`DIFF-D` and per-row decision; K-04 classification notes and the proposed `K04-T10.x` `DIFF-D` classification added in the header.
- **Red evidence:** T08 red `7143985a` failed for the intended reasons (stub `tenant_tx`/lease API unimplemented; DB-T02..T14 container tests not runnable locally — red seen in CI run `51604215810` which failed Stage 3); `DBM-06` red `7813a967` failed with duplicate-object scan missing. Intermediate green CI failure at `2a223a54` (run `51605173031`) was a real test defect fixed in `b7cd1487`.
- **Parity tests note:** `14b47ca9` added the four missing K-04 parity tests **after** the production implementation already existed; it changes no production code. K04-T07/T08/T09 rows move from `PENDING` to `EQ` only when the CI run for `14b47ca9` is green (container tests BLOCKED locally, no Docker).
- **Verification observed:**

  | Command | Exit | Observed |
  |---|---|---|
  | `cargo test -p ums-migrate` | `0` | 10 passed (local; DBM-06 scan tests) |
  | `cargo xtask migrate --root ..`; `cargo xtask check-sql --root ..` | `0` | migrate validation clean; 0 violations (local) |
  | `python tools/dev/prove_gates.py` | `0` | `ENF-01: 42/42 proofs hold` (local; was 39/39 before DB-T15 Rust fixtures) |
  | `cargo test -p ums-db --test compile_fail` | `0` | 2 tests passed (trybuild: `module_pool_api` pass, `raw_pool` compile-fail, `tenant_tx_internals` compile-fail; local) |
  | `cargo test -p ums-db --test k04_parity_tenant_tx --no-run` | `0` | compiles (local; execution BLOCKED without Docker) |
  | `cargo fmt -p ums-db -- --check`; `cargo clippy -p ums-db --all-targets -- -D warnings` | `0` | clean (local) |
  | `cargo test -p ums-db --test db_t01_t07_tenant_tx --test db_t13_t14_locks_lease --test dbm_04_leader_lease_rls` | — | **BLOCKED locally** (no Docker); **PASS in CI** `51606235222` (`b7cd1487`) and `51609939538` (`06f68295`): DB-T01..T07, DB-T13 (20/20), DB-T14 (20/20), DBM-04 |
  | `cargo test -p ums-db --test k04_parity_tenant_tx` | — | **BLOCKED locally**; CI run `51613760664` at `14b47ca9` **pending** at the time of this entry (Stage 1, Stage 2/4/6, Stage 5, Stage 8 already success; Stage 3 in progress) |
  | GitHub Actions CI run `51606235222` at `b7cd1487` | `success` | all jobs success (Stage 1, 2/4/6, 3, 5, 8) |
  | GitHub Actions CI run `51609939538` at `06f68295` | `success` | all jobs success (Stage 3 job `159519593630`, Stage 5 job `159519593676`); DBM-06 verified |
  | Earlier CI iterations | failure | `51604215810` at `7143985a` (expected red); `51605173031` at `2a223a54` (DB-T03 uuid bind / DBM-04 regprocedure parameter; fixed in `b7cd1487`) |

- **Outcome:** `PASS` for `PF-T08` code, container tests, DBM-04, DBM-06 and gates (CI `51606235222`/`51609939538`); K-04 parity rows all classified `EQ`/`DIFF-D`, with the four container parity tests in `14b47ca9` pending their CI run and the `K04-T10.x` `DIFF-D` classification **proposed** to the Product Owner.
- **Not proven by this round:** CI green for `14b47ca9`; owner confirmation of the `K04-T10.x` `DIFF-D` classification; `tools/dev/make_gate_fixtures.py` regeneration is not re-run in CI (the committed fixture tree is what `prove_gates.py` uses); local container tests remain BLOCKED (no Docker).
- **Files touched:** `server/crates/platform/db/**`, `server/crates/internal/migrate/src/lib.rs`, `db/migrations/kernel/V202612241000__expand_kernel_leader_lease.sql`, `server/xtask/src/check_sql.rs`, `tools/dev/prove_gates.py`, `tools/dev/make_gate_fixtures.py`, `tests/fixtures/gates/sql/{set-session-rust,listen-rust}/**`, `docs/where_we_are/others/engineering_records/phase-pf/parity-matrix.md`.
- **Next action:** confirm CI `51613760664` green for `14b47ca9`, update `parity-matrix.md` header to remove "pending CI", record `EV-PF-T08-*` evidence, run component acceptance review, then start `PF-T09` (`ums-cache`).

### Follow-up — CI `51613760664` at `14b47ca9` and fix `b0c1a444`

- CI run `51613760664` at `14b47ca9`: **failure** — Stage 1, Stage 2/4/6, Stage 5, Stage 8 success; Stage 3 failed only on `k04_t09_1_session_timeouts_are_untouched_after_a_transaction` (3 passed / 1 failed). Panic at `postgres-0.19.15/src/config.rs:465`: the test opened the blocking `db.client_as("app_kernel")` connection inside the Tokio runtime (`k04_t07`, `k04_t08_1`, `k04_t08_2` passed).
- Fix `b0c1a444` (`fix(pf-t08): k04_t09_1 checks session timeouts on the PgBouncer backend`): removed the blocking client; the test now uses a single-backend PgBouncer (`default_pool_size = 1`, `app_kernel_pool_size = 1`) and asserts through the pool that `statement_timeout`, `lock_timeout`, `idle_in_transaction_session_timeout` are the PostgreSQL default (0) before and after `tenant_tx` — a stronger, runtime-safe check on the shared backend.
- Local verification on `b0c1a444`: `cargo fmt -p ums-db -- --check` exit 0; `cargo clippy -p ums-db --all-targets -- -D warnings` exit 0; `cargo test -p ums-db --test k04_parity_tenant_tx --no-run` exit 0. Container execution remains BLOCKED locally.
- CI run `51615146473` at `b0c1a444`: **completed success** (Stage 3 included `k04_parity_tenant_tx`: `k04_t07`, `k04_t08_1`, `k04_t08_2`, `k04_t09_1` passed; `compile_fail` `k04_t06_1` passed). All 31 K-04 parity rows are therefore confirmed `EQ`/`DIFF-D`; `K04-T10.x` `DIFF-D` remains **proposed** for owner confirmation.

### Independent review and fixes `5d35fd0d`; confirmation CI `51627993491` at `ba30e569`

- **Independent review** (`ucs-code-reviewer`, 2026-12-24, diff `ee916324..b0c1a444`): no BLOCKER/HIGH. MEDIUM: M1 `make_gate_fixtures.py` omitted `migrate/duplicate-object` (regeneration would delete it); M2 `check_sql` Rust literal scan missed `SET SCHEMA` and later-line/`BEGIN SET` statements; M3 `tenant_tx` future was `!Send` (no `Send` bounds); LOW L1–L5. Done-when assessment: met (K04-T10.x owner confirmation + M fixes noted).
- **Fixes `5d35fd0d`:** M1 added the `duplicate-object` tree to `migrate_fixtures` in `tools/dev/make_gate_fixtures.py` (running the generator still rewrites other stale trees — recorded in ISSUE-DB-01; generated tree reverted); M2 `check_rust_sql_literal` is token-based across every statement segment, catches `SET SCHEMA`, later lines and `BEGIN SET`, allows `SET LOCAL` and DML `UPDATE ... SET`, new unit test `rust_scan_flags_set_schema_and_later_lines_in_a_literal`; M3 `tenant_tx` now bounds `F: Send` and `T: Send` with compile-time unit test `tenant_tx_future_is_send`; L4 fixed stale AC-10 text in `properties.md`.
- **Local verification on `5d35fd0d`:** `cargo test -p xtask check_sql` 10 passed; `cargo test -p ums-db --lib` 8 passed; `cargo test -p ums-db --no-run` exit 0; `cargo fmt -p xtask -p ums-db -- --check` exit 0; `cargo clippy -p xtask -p ums-db --all-targets -- -D warnings` exit 0; `cargo xtask check-sql --root ..` 0 violations; `python tools/dev/prove_gates.py` `ENF-01: 42/42 proofs hold`.
- **CI run `51627993491` at `ba30e569`** (includes `5d35fd0d` and all PF-T08 code): **completed success** — Stage 3 workspace tests (including `db_t01_t07`, `db_t13_t14`, `dbm_04`, `k04_parity_tenant_tx`, `compile_fail`), Stage 2/4/6 gates and `prove_gates` all green.
- **Accepted 2026-12-24** on commit `ba30e569` (CI `51627993491`) under `docs/how_to_build/policies/component-acceptance.md`; AC-1..AC-20 verified; folder moved to `docs/where_we_are/what_is_built/rising_up/phase-pf-platform-foundations/ums-db/`. Open follow-ups: ISSUE-DB-01 (tooling debt), ISSUE-DB-02 (disclosed parity timing), ISSUE-DB-03 (`K04-T10.x` proposed DIFF-D awaits owner), ISSUE-DB-05 (accepted LOW/INFO notes).
