# ums-db — Execution log

**Newest summary at the top; chronology underneath.** Earlier entries are not rewritten.

## Status summary

| Date | Summary | Evidence | Next action |
|---|---|---|---|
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
