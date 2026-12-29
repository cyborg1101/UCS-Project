# ums-messaging — Execution log

**Newest summary at the top; chronology underneath.** Earlier entries are not rewritten.

## Status summary

| Date | Summary | Evidence | Next action |
|---|---|---|---|
| 2026-12-29 | `PF-T12` `ums-messaging` **accepted** (`what_is_built`): `MSG-T01/T02/T03/T06/T07/T08/T09` and `MSG-E01..E04` green, `E-03`/`E-04` 20/20, K-08 parity 62 rows classified | CI run `52613235762` at `b0f266e5` **success** (Stage 1/2/4/5/6/8 + blocked gates; Stage 3 green); local `cargo test -p ums-messaging --lib --features failpoints` 17 passed; `cargo fmt --all -- --check` exit 0; `cargo clippy --workspace --all-targets -- -D warnings` exit 0 | moved to `what_is_built/rising_up/phase-pf-platform-foundations/ums-messaging`; next PF-M4 task `PF-T13` (consumer/DLQ, resolves ISSUE-MSG-01) |
| 2026-12-29 | Independent read-only code and security reviews returned CHANGES REQUESTED; all High/Medium findings and the test Low findings fixed in `b0f266e5` (outbox grants, producer/schema binding, `LeaseLost`, `msg_e04` connection limit, cross-tenant RLS negative test, dedup retention assert); deferred lows recorded as ISSUE-MSG-03/04, accepted residual risk ISSUE-MSG-05 | `cargo fmt --all -- --check` exit 0; `cargo clippy --workspace --all-targets -- -D warnings` exit 0; `cargo test -p ums-messaging --lib --features failpoints` 17 passed; `cargo test -p xtask` passed; new SQL assertions executed against embedded PostgreSQL 17 locally; CI run `52613235762` pending | await CI Stage 3; record acceptance and move the component to `what_is_built` |
| 2026-12-29 | CI Stage 3 failures from `52177660237`/`52610957433` fixed in `ea110807` (relay pool sized to `app_relay` `CONNECTION LIMIT 1`; `msg_e03` admin client calls kept out of the Tokio runtime) | CI run `52610957433` (head `ea110807`): `MSG-E01`, `MSG-E02`, `MSG-E03` passed; only `MSG-E04` failed (harness holds the single `app_relay` connection) | fix `msg_e04` connection limit |
| 2026-12-27 | `PF-T12` GREEN phase implemented: `outbox_write`, `outbox_lag`, `Relay::run_once`/`release` (lease, per-schema transaction, failpoints, `relay:wake`), `purge_retention`, `ensure_event_log_partitions` | `cargo test -p ums-messaging --lib --features failpoints` 14 passed; clippy exit 0; `cargo fmt --all -- --check` exit 0; `check-arch/check-sql/check-runtime/check-pools/check-contracts/gen/check-trace` 0 violations; container tests compile, BLOCKED locally (no Docker) | push red+green, verify CI Stage 3; classify K-08 parity rows; accept |
| 2026-12-26 | `PF-T12` RED phase committed: CF-PF-11 envelope contract + regenerated types, outbox SQL template, retention migration, `ums-messaging` stubs, `relay-harness`, `MSG-T01..T09`/`MSG-E01..E04` tests | unit tests 14 passed; `cargo xtask check-arch/check-sql/check-runtime/check-pools/check-contracts/gen/check-trace/check-doc` 0 violations; container tests compile, BLOCKED locally (no Docker) | push red, observe CI Stage 3 failure for intended reason; then green implementation |
| 2026-12-25 | Component claimed for `PF-M4` (`PF-T12`); exploration starts | starting commit `3f50d540` (branch `main`; untracked graphify files and modified `AGENTS.md` preserved) | red-first `MSG-T01/T02/T03/T06/T07/T08/T09`, `MSG-E01..E04`; K-08 parity rows |

---

## 2026-12-25 — Claim and start `PF-T12` `ums-messaging`

- **Commit at start:** `3f50d540` (branch `main`; pre-existing untracked `.graphifyignore`, `.opencode/plugins/`,
  `.opencode/skills/graphify/`, `graphify-out/` and modified `AGENTS.md` left untouched).
- **Goal:** implement `PF-T12` part A of `ums-messaging` per plan §5.11: Envelope types generated from
  `envelope.schema.json` with the `CF-PF-11` aggregate-ordering fields in a new `schema_version`; outbox SQL template
  fragment; Rust `outbox_write`; `Relay::run_once` per §5.11.2; failpoints (`DEC-PF-13`); publish `relay:wake`;
  `relay-harness` test binary; `purge_retention`; `MSG-T01/T02/T03/T06/T07/T08/T09`; `MSG-E01..E04`; `K-08` parity.
- **Commands run:** none yet.
- **Outcome:** `NOT RUN` — component claimed and exploration started.
- **Not proven by this round:** every acceptance criterion.
- **Files touched:** `docs/where_we_are/in_building/ums-messaging/*`.
- **Next action:** inspect existing `messaging.*`/`kernel.*` SQL, `contracts/events/envelope.schema.json`,
  `contracts/generated/rust/envelope.rs`, `xtask gen`/`contracts` paths, legacy K-08 oracle and parity rows; commit
  failing `MSG` tests.

---

## 2026-12-26 — `PF-T12` RED phase

- **Commit at start:** `6d233e65` (branch `main`, after `git pull` of the agent-env commits `a7bc7d7f`/`6d233e65`;
  the PF-T12 work was stashed/restored around the fast-forward). A parallel agent works on PF-T14 in a separate
  worktree; shared files (`source-map.md`, `parity-matrix.md`, `pf-evidence.jsonl`, `server/tests/Cargo.toml`) are
  not touched here beyond what PF-T12 needs.
- **Contract change (CF-PF-11):** `contracts/events/envelope.schema.json` adds nullable optional `aggregate_id`
  (uuid) and `aggregate_seq` (integer) with `x-envelope-version: 2`; the eight §17.3 fields stay required so old
  envelopes remain valid (`MSG-T06`). `server/xtask/src/contracts.rs` keeps `ENVELOPE_FIELDS` as the 8 required
  fields, adds `ENVELOPE_OPTIONAL_FIELDS`, validates the optional fields as nullable/non-required, generates
  `Option<Uuid>`/`Option<i64>` plus `ENVELOPE_OPTIONAL_FIELDS` and self-contained `Uuid`/`Timestamp` imports.
  `cargo xtask gen --write` regenerated `contracts/generated/rust/envelope.rs` and the three OpenAPI snapshots.
- **Outbox template:** `server/crates/platform/messaging/sql/outbox.sql` (table, FORCE RLS tenant policy, owner
  policy, `outbox_fetch`/`outbox_ack`/`purge_outbox` SECURITY DEFINER functions, `app_relay` EXECUTE only);
  rendered by `ums_messaging::outbox_sql` and `xtask new_module::outbox_sql` (single source, unit tests).
- **Retention migration:** `db/migrations/_platform/V202612261000__expand_messaging_retention.sql` adds
  `messaging.purge_event_dedup` (30 d), `messaging.purge_event_log` (90 d), `messaging.purge_outbox` (sent only,
  7 d, skips schemas without an outbox), SECURITY DEFINER with pinned `search_path`, EXECUTE to `app_relay`.
- **Metric:** `ucs_messaging_partition_failures_total` added to `ums-observability` (recorded in its `edit_log.md`).
- **Rust stubs (`ums-messaging`):** `envelope` (generated types), `error` (`MsgError`), `schema` (`SchemaName`,
  sixteen approved schemas, ISSUE-011 validation), `outbox` (`outbox_write`, `outbox_lag`), `relay` (`Relay`,
  `RelayConfig`, `RelayOutcome`), `purge` (`purge_retention`, `ensure_event_log_partitions`, `PurgeReport`),
  `wake` (`WakeNotifier`, `relay:wake`), `failpoints` (Cargo feature `failpoints`, `DEC-PF-13`). Stubs return
  `Err(MsgError::Db("... not implemented yet (PF-T12 red)"))`.
- **Tests:** `tests/msg_01_09.rs` (`MSG-T01`, `MSG-T03`, `MSG-T07`, `MSG-T08`, `MSG-T09`), `tests/msg_e01_e04.rs`
  (`MSG-E01`, `MSG-E02` gated by the `failpoints` feature, `MSG-E03` 20 iterations), `src/envelope.rs` unit tests
  (`MSG-T02`, `MSG-T06`), `src/schema.rs` (ISSUE-011 parity), `tests/msg_e04.rs` in `ums-system-tests` against
  `src/bin/relay-harness.rs` (`MSG-E04`, 20 iterations, Unix-only). `justfile rust-test` enables
  `--features ums-messaging/failpoints` (test builds only; CI release check unchanged).
- **Commands run:** `cargo fmt --all -- --check` exit 0; `cargo clippy -p ums-messaging -p ums-observability
  -p xtask -p ums-system-tests --all-targets --features ums-messaging/failpoints -- -D warnings` exit 0;
  `cargo test -p ums-messaging --lib --features failpoints` 14 passed; `cargo test -p ums-observability --lib
  --test obs_unit` 3 passed; `cargo test -p xtask` 69 passed; `cargo test -p ums-messaging --features failpoints
  --no-run` compiled all three test targets; `cargo test -p ums-system-tests --no-run` compiled the harness and
  `msg_e04`; `cargo xtask check-arch/check-sql/check-runtime/check-pools/check-contracts/gen/check-trace/check-doc`
  all 0 violations; `cargo xtask migrate --root ..` validation clean (new migration listed).
- **Outcome:** `RED` committed; unit tests for the contract pass, container tests compile and are BLOCKED locally
  (no Docker) — they must fail in Linux CI Stage 3 against the stubs.
- **Not proven by this round:** every container acceptance criterion; the green behaviour; K-08 parity rows.
- **Next action:** push the red commit, observe CI failure for the intended reason, then implement the green
  behaviour (`outbox_write`, `Relay::run_once`, `purge_retention`, `ensure_event_log_partitions`, failpoints).

---

## 2026-12-27 — `PF-T12` GREEN phase

- **Commit at start:** red commit `d91358f3` (branch `main`). A parallel agent works on PF-T14 in its own worktree.
- **`outbox_write`:** validates the envelope (tenant matches `tx.tenant_id()`, non-nil `event_id`, approved
  `producer`, `event_type` prefix equals producer, ULID `correlation_id`, `schema_version >= 1`, `aggregate_seq`
  requires `aggregate_id` and is >= 1) and inserts into `{schema}.outbox` inside the caller's `tenant_tx`
  (`aggregate_type`/`metadata`/`causation_id` are NULL/empty because the Envelope excludes them, D-04/CF-PF-11;
  `event_version` carries the envelope `schema_version`).
- **`outbox_lag`:** `EXTRACT(EPOCH FROM messaging.outbox_unpublished_age($1))::bigint` through the relay pool
  (`app_relay` EXECUTE only).
- **`Relay`:** acquires/renews `messaging.writer_lease` via `acquire_lease`/`renew_lease`/`release_lease`; per
  schema runs one Background transaction: `{schema}.outbox_fetch(batch)` (fetched + event list built in one SQL
  statement so the `FOR UPDATE SKIP LOCKED` locks belong to the transaction) → failpoint `AfterOutboxFetch` →
  `messaging.relay_batch(epoch, events)` → failpoint `BeforeCommit` → `{schema}.outbox_ack(ids)` → commit;
  `relay:wake` notified best effort (errors ignored, E-10); returns `NotLeader` when the lease cannot be acquired.
- **`purge_retention`:** one Background transaction: `messaging.purge_outbox(schema, now, batch)` for all sixteen
  approved schemas (the SQL skips schemas without an outbox table), `messaging.purge_event_dedup(now, batch)`,
  `messaging.purge_event_log(now, batch)`.
- **`ensure_event_log_partitions`:** resolves the month, checks `pg_class`, calls
  `messaging.ensure_month_partition(p_ts)`; increments `ucs_messaging_partition_failures_total` on failure.
- **Template change:** `sql/outbox.sql` makes `aggregate_type` nullable (the Envelope has no aggregate_type per
  D-04/CF-PF-11); the 7-day `purge_outbox` function is unchanged.
- **Commands run:** `cargo fmt --all -- --check` exit 0; `cargo clippy -p ums-messaging --all-targets --features
  ums-messaging/failpoints -- -D warnings` exit 0; `cargo test -p ums-messaging --lib --features failpoints`
  14 passed; `cargo test -p ums-messaging --features failpoints --no-run` and `cargo test -p ums-system-tests
  --no-run` compile; `cargo xtask check-arch/check-sql/check-runtime/check-pools/check-contracts/gen/check-trace`
  all 0 violations; `cargo xtask migrate --root ..` validation clean.
- **Outcome:** `GREEN` committed. Container tests (`MSG-T01`, `T03`, `T07`, `T08`, `T09`, `MSG-E01..E04`) are
  BLOCKED locally (no Docker) and must be verified in Linux CI Stage 3 (`DEC-17`).
- **Not proven by this round:** container acceptance criteria; E-03/E-04 20/20 in CI; K-08 parity classification.
- **Next action:** push the red and green commits; observe CI; classify K-08 parity rows; independent review; accept.

---

## 2026-12-29 — CI Stage 3 debugging and relay-pool fix (`ea110807`)

- **Commit at start:** `23318762` (branch `main`; commits `d91358f3` red, `db90fe48` green, `270e8122` K-08
  parity + envelope unit tests, `23318762` clippy gate). A parallel agent works on PF-T14 in its own worktree.
- **Observed failure:** CI run `52177660237` (head `23318762`): Stage 1/2/4/5/6/8 and the blocked gates succeeded;
  Stage 3 failed only in `server/crates/platform/messaging/tests/msg_e01_e04.rs` (`MSG-E01`, `MSG-E02` at pool
  acquire; `MSG-E03` nested-runtime panic from the blocking `postgres::Client` inside `rt.block_on`).
- **Root causes (reproduced on a local embedded PostgreSQL 17.12 rig, no Docker on the host):**
  1. `app_relay` is created with `CONNECTION LIMIT 1` (`db/bootstrap/0001_roles.sql`, SAD §13.4 pool_size = 1,
     `server/bin/ums-server/pools/relay.toml`, `server/xtask/limits-13.4.toml`), but the tests opened a size-2
     relay pool. sqlx returns a connection to the pool asynchronously, so the next `pool.begin()` raced to open a
     second backend and PostgreSQL refused it ("too many connections for role app_relay").
  2. `msg_e03` called the synchronous `postgres::Client` helpers (`expire_lease`, `seed_outbox`) inside
     `rt.block_on`, panicking on the nested runtime.
- **Fix `ea110807`:** `msg_e01_e04.rs` relay pool size 1 (with a comment citing the role limit); `msg_e03` runs each
  async step in its own `block_on` with admin calls in between and better error messages; `relay-harness.rs` and
  `tests/msg_e04.rs` pool size 1. No assertion was weakened.
- **Commands run:** `cargo fmt --all -- --check` exit 0; `cargo clippy --workspace --all-targets -- -D warnings`
  exit 0; `cargo test -p ums-messaging --lib --features failpoints` 16 passed; test targets compile; the three
  `msg_e01_e04` scenarios executed against the embedded PostgreSQL and passed locally.
- **Outcome:** CI run `52610957433` (head `ea110807`): `MSG-E01`, `MSG-E02`, `MSG-E03` PASS; the only failure is
  `msg_e04_frozen_old_leader_writes_rejected_20_times` at `relay_pool` connect — the SIGSTOPped `relay-harness`
  holds the role's single `app_relay` connection while the in-process leader connects.
- **Not proven by this round:** `MSG-E04` in CI (container test, BLOCKED locally without Docker).
- **Next action:** fix `msg_e04`; address the independent review findings; re-run CI.

---

## 2026-12-29 — Independent reviews and fixes (`b0f266e5`)

- **Commit at start:** `ea110807` (branch `main`).
- **Reviews (read-only subagents on `d91358f3^..ea110807`):** `ucs-code-reviewer` and `ucs-security-engineer`
  both returned CHANGES REQUESTED. Findings and resolution:
  - **High (code review)** `msg_e04` cannot connect a second `app_relay` session while the frozen harness holds
    the role's single connection → fixed: `ALTER ROLE app_relay CONNECTION LIMIT 4` in the throwaway test
    cluster before spawning the harness (`server/tests/tests/msg_e04.rs`).
  - **Medium (both)** `outbox_write` did not bind `ev.producer` to the target schema → `validate_envelope` now
    requires `ev.producer == schema`; unit cases added.
  - **Medium (security)** module role held `UPDATE, DELETE` on `{schema}.outbox` → template grants
    `SELECT, INSERT` only (a module can no longer mark rows published or delete them); unit assertions updated.
  - **Medium (security)** no cross-tenant negative test for the new outbox RLS → added
    `msg_t03b_outbox_rls_isolates_tenants_and_withholds_function_execute` (tenant A/B isolation, cross-tenant
    insert rejected by `WITH CHECK`, table privileges, no `EXECUTE` for `app_tenancy`/`PUBLIC` on `outbox_*`,
    `relay_batch` and the `purge_*` functions).
  - **Medium (code review)** `MsgError::LeaseLost` / `RelayOutcome::LeaseLost` never constructed → `From<DbError>`
    maps `DbError::LeaseLost`; after a failed schema step the relay rolls back, probes `renew_lease`, clears the
    stale epoch and returns `LeaseLost` when the lease is gone; unit test added.
  - **Low (code review)** `event_type` suffix must start `a-z` (schema pattern) and `occurred_at` is formatted
    with microsecond precision (schema allows at most 6 fraction digits); `MSG-T08` now asserts the recent
    `event_dedup` row survives.
  - **Deferred lows (recorded, not fixed):** ISSUE-MSG-03 (`outbox_sql` takes `&str`), ISSUE-MSG-04
    (`MsgError::Db` carries raw DB text). **Accepted residual risk:** ISSUE-MSG-05 (cross-tenant `app_relay`
    fetch/ack without epoch fence on ack; caller-supplied `p_now` in purge — both per SAD §12.2/§17.2/§12.5).
- **Commands run:** `cargo fmt --all -- --check` exit 0; `cargo clippy --workspace --all-targets -- -D warnings`
  exit 0; `cargo test -p ums-messaging --lib --features failpoints` 17 passed; `cargo test -p xtask` passed; test
  targets compile (`--no-run`); the new SQL/privilege assertions and the updated template executed against the
  embedded PostgreSQL 17 locally (all matched).
- **Outcome:** `b0f266e5` pushed; CI run `52613235762` triggered.
- **Not proven by this round:** container tests in CI (BLOCKED locally without Docker).
- **Next action:** await CI; on green record acceptance.

---

## 2026-12-29 — CI green and acceptance

- **Commit at start:** `b0f266e5` (branch `main`).
- **CI run:** `52613235762` at `b0f266e5` — **completed success**: Affected paths, Stage 1 Rust format + Clippy,
  Stage 2/4/6 arch/pools/contracts/vectors/gen/migrate, Stage 3 Rust unit tests, Stage 5 migrate/hardening/
  invariants/seeds, Blocked gates (pinned baseline check-sql/trace) and Stage 8 document consistency all green.
- **Commands run:** `cargo fmt --all -- --check` exit 0; `cargo clippy --workspace --all-targets -- -D warnings`
  exit 0; `cargo test -p ums-messaging --lib --features failpoints` 17 passed; `cargo test -p xtask` passed;
  `cargo test -p ums-messaging --features failpoints --no-run` and `cargo test -p ums-system-tests --no-run`
  compile; `cargo xtask check-arch/check-sql/check-runtime/check-pools/check-contracts/gen/check-trace/check-doc/
  check-legacy/migrate --root ..` all 0 violations / validation clean.
- **Acceptance:** evidence-based acceptance under `docs/how_to_build/policies/component-acceptance.md`; AC-1..AC-12
  recorded in `properties.md`; open follow-ups in `Issues.md` (ISSUE-MSG-01..05) are outside the accepted criteria;
  component folder moved to `docs/where_we_are/what_is_built/rising_up/phase-pf-platform-foundations/ums-messaging`
  with `git mv`; `EV-PF-T12-001`/`EV-PF-T12-002` appended to `pf-evidence.jsonl`.
- **Outcome:** `ACCEPT` — `PF-T12` part A accepted at `b0f266e5`.
- **Not proven by this round:** `PF-T13` (consumers, `dead_letter`, DLQ retention window — ISSUE-MSG-01).
- **Next action:** `PF-T13` `ums-messaging` part B (consumer/inbox/DLQ).
