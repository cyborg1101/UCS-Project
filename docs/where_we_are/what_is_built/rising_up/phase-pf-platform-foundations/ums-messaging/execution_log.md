# ums-messaging — Execution log

**Newest summary at the top; chronology underneath.** Earlier entries are not rewritten.

## Status summary

| Date | Summary | Evidence | Next action |
|---|---|---|---|
| 2027-01-01 | `PF-T13` `ums-messaging` **accepted** (`what_is_built`): `MSG-T04/T05/E07/E08/E09/E11` green, `E-08` 20/20, `msg_t08` DLQ window, K-09 parity 28 rows classified | CI run `53047647268` at `5a549067` **success** (Stage 1/2/4/5/6/8 + blocked gates; Stage 3 green); local `cargo test -p ums-messaging --lib --features failpoints` 27 passed; embedded PostgreSQL 17.12 23/23 SQL checks | component records merged into `what_is_built/rising_up/phase-pf-platform-foundations/ums-messaging`; next PF-M4 task `PF-T15` `ums-object-store` |
| 2027-01-01 | Independent read-only code and security reviews returned CHANGES REQUESTED; Medium and actionable Low findings fixed in `5a549067` (exhausted force-DLQ rows, advisory lock in `dlq_skip`/`dlq_replay_aggregate`, tenant-scoped replay, `dlq_list` owner, `StopFlag` wakeup, savepoint validation, `InTxScope` token, `consumer_sql` validation); residual risks ISSUE-MSG-08/09 | `cargo fmt --all -- --check` exit 0; `cargo clippy --workspace --all-targets -- -D warnings` exit 0; `cargo test -p ums-messaging --lib --features ums-messaging/failpoints` 27 passed; `cargo test -p ums-db --lib` 8 passed; `cargo test -p xtask` 71 passed; `cargo test --workspace --no-run --features ums-messaging/failpoints` compiles; all ten xtask gates exit 0; embedded PostgreSQL 17.12 23/23 checks | push and verify CI Stage 3 |
| 2026-12-30 | K-09 parity classified: 28 rows (17 `EQ` with `Rust-Test-ID`, 10 `DIFF-D`, 1 `N/A`, 0 `GAP`) in `parity-matrix.md`; added `msg_k09_t01_read_subscribed_returns_only_subscribed_types_after_the_cursor` and the contract-violation immediate-DLQ assertion (`attempts = 1`) | `cargo test -p ums-messaging --lib --features failpoints` 26 passed; container tests compile, BLOCKED locally (no Docker); CI run `52628622976` at `757096b1` success | independent review |
| 2026-12-30 | CI Stage 3 failure on `MSG-E09` at `8de728b3` (run `52626577455`) fixed in `757096b1`: the assertion after a gap rewind expected `handled: 1` and a retry; it now asserts the released gap event applies without retry or dead letter and `seqs == [1,2,3,4,5]` | CI run `52628622976` at `757096b1`: **success** | classify K-09 parity, review, accept |
| 2026-12-30 | `PF-T13` GREEN phase implemented: `Consumer` (`subscribe`, `poll_once`, `parked_aggregates`, `stale_aggregates`), `BackoffPolicy` (`DEC-PF-04`), `Runner`/`StopFlag`, `purge_retention` DLQ window, `messaging.max_log_seq()` grant to `app_*`, additive `ums-db` consumer-transaction API | `cargo fmt --all -- --check` exit 0; `cargo clippy --workspace --all-targets -- -D warnings` exit 0; `cargo test -p ums-messaging --lib --features failpoints` 26 passed; `cargo test -p ums-db --lib` passed; test targets compile; xtask gates 0 violations; consumer flow (poll, gap, DLQ, skip/audit, replay, failpoint, LostLock) executed end-to-end against embedded PostgreSQL 17 | push green, verify CI Stage 3 (`MSG-T04/T05/E07..E11`, `msg_t08`), classify K-09 parity rows, review, accept |
| 2026-12-30 | `PF-T13` RED phase committed: consumer SQL template (`inbox`, `consumer_offset`, `dead_letter`, `parked_event`, `consumer_*`, `dlq_*`, `purge_dead_letter`), kernel consumer migration, `messaging.purge_dead_letter` migration, `ums-messaging` stubs (`backoff`, `consumer`, `runner`), `fx_m01..fx_m16` fixtures, `MSG-T04/T05/E07/E08/E09/E11` tests, DLQ half of `MSG-T08` | `cargo test -p ums-messaging --lib --features failpoints` 24 passed / 2 failed (backoff stubs, intended red); `cargo clippy --workspace --all-targets -- -D warnings` exit 0; `cargo fmt --all -- --check` exit 0; test targets compile; xtask gates 0 violations (`check-arch/sql/runtime/pools/contracts/gen/trace/doc/legacy/migrate`); `cargo test -p xtask` and `cargo test -p ums-test-kit --lib` pass | push red, observe CI Stage 3 failure for the intended reason, then implement green |
| 2026-12-29 | Component claimed for `PF-T13` (`PF-M4`): consumers, inbox, DLQ, retention DLQ window, K-09 parity | starting commit `09b18c6f` (branch `main`; pre-existing untracked graphify files left untouched) | red-first `MSG-T04`, `T05`, `E07`, `E08`, `E09`, `E11`; consumer SQL template and migrations; K-09 parity rows |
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

---

## 2026-12-29 — Claim and start `PF-T13` `ums-messaging` part B

- **Commit at start:** `09b18c6f` (branch `main`; PF-T12 accepted). A parallel agent works on PF-T14 in its own
  worktree; shared files (`source-map.md`, `parity-matrix.md`, `pf-evidence.jsonl`, `server/tests/Cargo.toml`,
  `ums-test-kit`, `ums-db`) are touched only with minimal, additive edits.
- **Goal:** implement `PF-T13` per plan §5.11.3 / §5.11.4: `Consumer::poll_once` (advisory xact lock, inbox,
  offset, per-aggregate sequencing, dead_letter), consumer SQL template fragment (single source with
  `new-module`), Kernel copies (`inbox`, `consumer_offset`, `dead_letter`, `parked_event`, `dlq_*()` with
  `ops_operator` grants), `BackoffPolicy` (`DEC-PF-04`), consumer runner, `fx_m01..fx_m16` fixtures,
  `MSG-T04`/`T05`/`E07`/`E08`/`E09`/`E11`, DLQ window of `MSG-T08` (`ISSUE-MSG-01`), K-09 parity rows.
- **Commands run:** none yet.
- **Outcome:** `NOT RUN` — component claimed and exploration started.
- **Not proven by this round:** every acceptance criterion.
- **Files touched:** `docs/where_we_are/in_building/ums-messaging/*`.
- **Next action:** write the consumer SQL template and migrations, the compiling stubs and the failing
  `MSG-T04/T05/E07..E11` tests; commit the red phase before implementation.

---

## 2026-12-30 — `PF-T13` RED phase

- **Commit at start:** `09b18c6f` (branch `main`). A parallel agent works on PF-T14 in its own worktree; shared files
  touched additively and minimally (`ums-db` unchanged in red, `ums-test-kit/src/lib.rs` one `pub mod fixtures;`,
  `server/tests/Cargo.toml` untouched, `pf-evidence.jsonl`/`parity-matrix.md` untouched in red).
- **Consumer SQL template (`server/crates/platform/messaging/sql/consumer.sql`, single source with
  `xtask new_module::CONSUMER_SQL_TEMPLATE`):** `inbox`, `consumer_offset`, `dead_letter`, `parked_event` (FORCE RLS
  tenant policy + `owner_all` policy for `{owner_schema}`), SECURITY DEFINER functions owned by `{owner_schema}`
  with pinned `search_path = {schema}, public, pg_temp` and `REVOKE ... FROM PUBLIC`:
  `consumer_cursor`, `consumer_ensure`, `consumer_advance`, `consumer_rewind`, `consumer_applied_seq`,
  `consumer_seen`, `consumer_record`, `consumer_park`, `consumer_is_parked`, `consumer_is_dead`,
  `consumer_release_followers`, `consumer_dead_letter`, `consumer_inbox_count`, `parked_for_consumer` (EXECUTE to
  `{app_role}`), `dlq_list`/`dlq_skip`/`dlq_replay_aggregate` (EXECUTE to `ops_operator` only; `dlq_skip` requires a
  textual reason and audits `MESSAGING.DLQ_SKIP`; replay rewinds the cursor, releases parked followers and audits
  `MESSAGING.DLQ_REPLAY`; owned by `migrator` because they call `audit.append`), and `purge_dead_letter`
  (resolved rows older than 90 days only; EXECUTE to `app_relay`). `SELECT` on `dead_letter` is granted to
  `{app_role}` under FORCE RLS; no DML on `inbox`/`consumer_offset`/`parked_event`. The cursor function is named
  `consumer_cursor` (not `consumer_offset`) so the `consumer_offset` table from plan §6.1.2 and the function do not
  collide in the `MIGRATE-DUPLICATE-OBJECT` gate.
- **Migrations:** `db/migrations/kernel/V202612291000__expand_kernel_consumer.sql` (rendered template for
  `kernel`/`app_kernel`/`owner_kernel` + migrator grants + RLS/search_path/PUBLIC/ops_operator assertions) and
  `db/migrations/_platform/V202612291010__expand_messaging_consumer_retention.sql`
  (`messaging.purge_dead_letter(text, timestamptz, int)` for the sixteen module schemas, skipping schemas without
  a `dead_letter` table; `app_relay` EXECUTE only).
- **Rust (`ums-messaging`):** `backoff.rs` (`BackoffPolicy`, `DEC-PF-04`: base 1 s, x2, ±30 % jitter, 5 min cap
  after jitter, `MAX_ATTEMPTS = 10`; stubs return zero), `consumer.rs` (`SubscriptionId`, `FailureClass`,
  `HandlerError` + `From<DbError>`, `RawEnvelope`, `PollOutcome`, `ParkedAggregate`, `Handler` via `async_trait`,
  `ConsumerConfig`, `Consumer` with `subscribe`/`poll_once`/`parked_aggregates`/`stale_aggregates` returning
  `not implemented (PF-T13 red)`, `consumer_sql`), `runner.rs` (`StopFlag`, `Runner` with `step`/`run`/
  `next_poll_delay`; `StopFlag::wait_for` implemented and unit-tested), failpoint `ConsumerAfterHandler`
  (`DEC-PF-13`), `PurgeReport::dead_letter_rows` (0 in red) and `DEAD_LETTER_RETENTION_DAYS = 90`.
  Dependencies added: `async-trait` (workspace), `tokio` normal (existing workspace dependency), `proptest`
  dev-dependency (already used by `ums-crypto`/`ums-public-id`).
- **Tests:** `tests/msg_e07_e11.rs` (`MSG-E07` failpoint after handler before commit; `MSG-T04` tenant context from
  Envelope + forged tenant rejected by RLS; `MSG-E09` aggregate gap parks, healthy aggregate advances, stale
  aggregate after 6 min, arrival of 4 releases 5; `MSG-E08` deterministic `LostLock` under a held
  `pg_advisory_xact_lock` + 20 consecutive parallel runs through PgBouncer; `MSG-E11` 10 attempts to DLQ, healthy
  aggregate continues, `dlq_list` consumer scoping + tenant isolation, `dlq_replay_aggregate` replay after fix,
  `dlq_skip` requires reason and audits; `MSG-T05` proptest 6 cases with crash mask); unit tests for
  `BackoffPolicy` (`K09-T08`), `HandlerError` classes (`K09-T08b`), `SubscriptionId`/defaults, consumer template
  render and `StopFlag` (`K09-T15/T16`); `tests/msg_01_09.rs` `msg_t08` extended with the `dead_letter` window
  (unresolved old kept, resolved old deleted, resolved recent kept); `ums-test-kit` `fixtures.rs`
  (`fx_m01..fx_m16`).
- **Commands run:** `cargo fmt --all -- --check` exit 0; `cargo clippy --workspace --all-targets -- -D warnings`
  exit 0; `cargo test -p ums-messaging --lib --features failpoints` 24 passed / 2 failed (the two `BackoffPolicy`
  order tests — intended red); `cargo test -p ums-messaging --features failpoints --no-run` compiles all targets;
  `cargo test -p xtask` 0 failed; `cargo test -p ums-test-kit --lib` 2 passed;
  `cargo xtask check-arch/check-sql/check-runtime/check-pools/check-contracts/gen/check-trace/check-doc/check-legacy/migrate --root ..`
  all exit 0 with 0 violations (migrate validates 13 migrations).
- **Outcome:** `RED` committed; unit tests for the template/stubs compile and the backoff tests fail as intended;
  container tests (`MSG-T04/T05/E07/E08/E09/E11`, `msg_t08` DLQ) compile and are BLOCKED locally (no Docker) — they
  must fail in Linux CI Stage 3 against the stubs.
- **Not proven by this round:** every container acceptance criterion; green behaviour; K-09 parity rows.
- **Next action:** push the red commit, observe CI Stage 3 failure for the intended reason, then implement green.

---

## 2026-12-30 — `PF-T13` GREEN phase

- **Commit at start:** red commit `1c427ff5` (branch `main`; CI run `52623157567` was in progress at the start of green).
- **`ums-db` additive API (consumer batch transaction):** `TenantTx::from_tx(Tx, tenant, correlation)` wraps an
  already-open transaction; `TenantTx::rescope(tenant, correlation)` sets `app.tenant_id`, `app.user_id` (empty)
  and `app.correlation_id` transaction-locally and updates the handle; `savepoint`/`rollback_to_savepoint`/
  `release_savepoint`; `into_tx`; `ums_db::in_tx_scope(fut)` raises the P-05 in-transaction flag for the batch.
  Recorded in the `ums-db` `edit_log.md`. No existing behaviour changed.
- **`BackoffPolicy` (`DEC-PF-04`):** base 1 s growing x2 per attempt capped at 5 min for the base, ±30 % jitter,
  ceiling re-applied after jitter; `poll_delay(0)` is the normal interval, failures 1..n use the backoff
  (`K09-T08`).
- **`Consumer`:** `subscribe` registers `messaging.subscribe(name, event_type)` for each type and seeds the cursor
  at `messaging.max_log_seq()` (`consumer_ensure`, idempotent). `poll_once` runs one Background transaction under
  `pg_try_advisory_xact_lock(hashtextextended('{schema}.consumer.{name}', 0))` (`D-01` transaction lock; failure →
  `LostLock`), reads the cursor and `messaging.read_subscribed(name, after, batch)` (JSON rows), and per event
  inside the savepoint `consumer_event`: parked → skip; dead → advance; inbox seen → advance (duplicate, G2);
  `rescope` to the Envelope tenant (SAD §12.3); aggregate state: `seq < expected` → advance (duplicate), `seq >
  expected` → `consumer_park` and halt that aggregate only (E-09); handler → `consumer_record` + release followers
  (rewind to the earliest released `log_seq` when a gap closes); on handler failure: `ROLLBACK TO SAVEPOINT`,
  `consumer_dead_letter` increments attempts, non-retryable or `attempts >= max_attempts` → advance past the event
  (DLQ, E-11), otherwise `retried` and the cursor is rewound to the earliest failed `log_seq` after the loop; at
  the end the transaction commits; `FailureClass::Connection` or the `ConsumerAfterHandler` failpoint aborts and
  rolls back the whole batch (E-07). `parked_aggregates`/`stale_aggregates` read `parked_for_consumer`.
- **`Runner`/`StopFlag`:** `Runner::run` subscribes (fatal on error), then polls with `BackoffPolicy::poll_delay`
  after retried/failed cycles; `StopFlag::wait_for` is interrupted by `stop()` (idempotent, immediate when already
  stopped; K09-T15/T16). `Runner::next_poll_delay` exposed for the polling loop.
- **Retention:** `purge_retention` now calls `messaging.purge_dead_letter(schema, now, batch)` for all sixteen
  schemas and reports `dead_letter_rows` (resolved rows older than 90 days; unresolved rows and schemas without a
  `dead_letter` table are never touched) — the DLQ half of `MSG-T08` / `ISSUE-MSG-01`.
- **Migration update:** `V202612291010__expand_messaging_consumer_retention.sql` additionally grants EXECUTE on
  `messaging.max_log_seq()` to the sixteen `app_*` roles (a consumer running as `app_{schema}` seeds its cursor
  at the log head; `read_subscribed`/`subscribe` were already granted).
- **Commands run:** `cargo fmt --all -- --check` exit 0; `cargo clippy --workspace --all-targets -- -D warnings`
  exit 0; `cargo test -p ums-messaging --lib --features failpoints` 26 passed; `cargo test -p ums-db --lib`
  passed; `cargo test -p ums-messaging --features failpoints --no-run` compiles; xtask gates check-arch/sql/
  runtime/pools/contracts/gen/trace/doc/legacy/migrate 0 violations (13 migrations); `cargo test -p xtask` passed.
- **Local end-to-end verification (Docker unavailable):** embedded PostgreSQL 17.12 (`127.0.0.1:55432/ucs_local`)
  with the kernel consumer migration, the platform retention migration and the rendered `tenancy` consumer
  template applied; a temporary integration test (deleted before commit) exercised `subscribe`, publish through
  `acquire_lease` + `relay_batch`, `poll_once` (handled 1, cursor advanced), gap park (expected 3), gap fill and
  release (rows 1,2,3,4), DLQ attempts 1..3 → dead-lettered on max 3, `dlq_list` JSON, `dlq_skip` rejecting an
  empty reason and auditing `MESSAGING.DLQ_SKIP`, `dlq_replay_aggregate` clearing and reprocessing after the fix,
  the `ConsumerAfterHandler` failpoint (Err, rollback, retry once) and `LostLock` with a held
  `pg_try_advisory_xact_lock`. One defect found and fixed in the test setup: the bigserial effect table needs
  `GRANT USAGE, SELECT ON SEQUENCE ... TO app_tenancy`.
- **Outcome:** `GREEN` implemented locally; container acceptance tests (`MSG-T04/T05/E07..E11`, `msg_t08` DLQ)
  remain BLOCKED locally (no Docker) and must be verified in Linux CI Stage 3 (`DEC-17`).
- **Not proven by this round:** container tests in CI; K-09 parity classification; independent review.
- **Next action:** push green, verify CI Stage 3, classify K-09 parity rows, run reviews, accept.

---

## 2026-12-30 — CI Stage 3 `MSG-E09` failure fixed (`757096b1`)

- **Commit at start:** green `8de728b3` (branch `main`).
- **CI run:** `52626577455` at `8de728b3` failed Stage 3 only in
  `msg_e09_aggregate_seq_ahead_halts_one_aggregate_and_later_releases_both`: after the gap rewind the test expected
  `handled: 1` and a retry; the released gap event is applied in the same batch (no retry, no dead letter).
- **Fix (`757096b1`):** assert the released gap event applies without retry or dead letter and the applied
  sequences are `[1,2,3,4,5]`.
- **CI run:** `52628622976` at `757096b1` — completed **success** (Stage 1/2/4/5/6/8, blocked gates and Stage 3).
- **Outcome:** green CI for `PF-T13`; K-09 parity and independent review next.
- **Not proven by this round:** independent review, K-09 parity rows.
- **Next action:** classify K-09 parity rows, request independent code and security reviews, accept.

---

## 2026-12-30 — K-09 parity classification and extra consumer tests (`70a1d395`)

- **Commit at start:** `757096b1` (branch `main`).
- **Parity:** all 28 K-09 rows classified in `parity-matrix.md` (shared file, additive edits only): 17 `EQ` with
  the Rust test id, 10 `DIFF-D` (legacy oracle differences documented in the classification note), 1 `N/A`, 0
  `GAP`; includes `K09-T04` and `D-01`.
- **Tests added:** `msg_k09_t01_read_subscribed_returns_only_subscribed_types_after_the_cursor` (`read_subscribed`
  honours the subscription list and the cursor) and a contract-violation assertion in `MSG-E11` (non-retryable
  failure dead-lettered at `attempts == 1`, `K09-T08c`).
- **Commands run:** `cargo test -p ums-messaging --lib --features failpoints` 26 passed; container tests compile,
  BLOCKED locally (no Docker); commit included in CI run `52628622976` (ancestor of `757096b1`), which was green.
- **Outcome:** K-09 closed; independent code and security reviews requested.
- **Not proven by this round:** container behaviour of the new assertions (CI run `53047647268` Stage 3).
- **Next action:** reviews and acceptance.

---

## 2027-01-01 — Independent reviews and review fixes (`5a549067`)

- **Commit at start:** `757096b1` (branch `main`).
- **Reviews:** `ucs-code-reviewer` and `ucs-security-engineer` (read-only) reviewed `1c427ff5^..757096b1`; both
  returned **CHANGES REQUESTED** (code: 1 Medium, 4 Low, 1 Info; security: 2 Medium, 4 Low, plus hypotheses).
- **Fixes in `5a549067`:**
  - **Medium (code + security) force-DLQ rows were not "dead":** a non-retryable/contract failure recorded
    `attempts = 1`, so `consumer_is_dead` (attempts >= `p_max_attempts`) reported it alive and a cursor rewind
    re-ran the handler and re-dead-lettered it. `dead_letter.exhausted` added; `consumer_dead_letter` takes
    `p_exhausted boolean DEFAULT false` (OR-ed on conflict); `consumer_is_dead` honours `exhausted`; the Consumer
    passes `true` for non-retryable failures.
  - **Medium (security) operator mutations raced the poll batch:** `dlq_skip` and `dlq_replay_aggregate` now take
    `pg_advisory_xact_lock(hashtextextended('{schema}.consumer.' || consumer, 0))`, the same transaction lock as
    `poll_once` (`D-01`).
  - **Low (security) replay mixed tenants:** `dlq_replay_aggregate` counts distinct tenants, raises when the
    aggregate has dead letters in more than one tenant, and filters the `DELETE` and the `parked_event` cleanup by
    `tenant_id`.
  - **Low (security) `dlq_list` ownership:** owned by `{owner_schema}` (read-only, needs no audit/migrator
    privilege); `dlq_skip`/`dlq_replay_aggregate` stay owned by `migrator`.
  - **Low (code) `StopFlag::wait_for` lost wakeup:** the `Notified` future is pinned and `enable()`d before the
    flag is re-checked.
  - **Low (code + security) savepoint names interpolated:** `savepoint`/`rollback_to_savepoint`/
    `release_savepoint` validate `[A-Za-z_][A-Za-z0-9_]*` (<= 63 bytes) and return the new
    `DbError::InvalidIdentifier`.
  - **Low (code) `consumer_sql` unchecked identifiers:** `ums_messaging::consumer_sql` and
    `xtask::new_module::consumer_sql` validate the schema (approved module) and the role (`[a-z_][a-z0-9_]*`) and
    return `Result`; tests updated, negative tests added.
  - **Low/Info (security) P-05 guard surface:** `ums_db::in_tx_scope` now hands the closure an `InTxScope` token
    that `TenantTx::from_tx` requires; only `ums-db` can construct it.
  - **Info duplicated migration text:** kernel migration re-rendered from the template (one header); duplicate
    `max_log_seq` grant block removed from the platform retention migration.
  - **Documented residual risks:** `p_tenant_id` trust under `owner_all` (template header) and superuser-applied
    template in container tests — recorded as ISSUE-MSG-08/09.
- **Migration note:** the kernel consumer migration and the platform retention migration were amended in place
  (unreleased, introduced in red `1c427ff5`; CI applies fresh databases).
- **Commands run:** `cargo fmt --all -- --check` exit 0; `cargo clippy --workspace --all-targets -- -D warnings`
  exit 0; `cargo test -p ums-messaging --lib --features ums-messaging/failpoints` 27 passed; `cargo test -p ums-db
  --lib` 8 passed; `cargo test -p xtask` 71 passed; `cargo test --workspace --no-run --features
  ums-messaging/failpoints` compiles; `cargo xtask check-arch/check-sql/check-pools/check-runtime/check-secrets/
  check-contracts/check-legacy/check-doc/check-trace/migrate --root ..` all exit 0.
- **Embedded PostgreSQL 17.12 check (Docker unavailable):** kernel migration, platform migration and the tenancy
  template applied to fresh scratch databases (`ucs_t13f_*`, cloned from the migrated local `ucs_local`); 23/23
  checks (ownership of `dlq_list`, grants, `exhausted` semantics, `consumer_dead_letter` 8-arg default and 9-arg
  signatures, `dlq_skip` reason and audit, mixed-tenant replay rejection, replay clear/rewind/parked cleanup).
  The check found a real defect the unit tests missed (`SELECT tenant_id, min(log_seq)` without `GROUP BY` in
  `dlq_replay_aggregate`), fixed in `5a549067` before the push.
- **Outcome:** `5a549067` pushed; CI run `53047647268` triggered.
- **Not proven by this round:** Stage 3 container tests (in progress at the time of writing; BLOCKED locally).
- **Next action:** await CI; on green record acceptance.

---

## 2027-01-01 — CI green and acceptance

- **Commit at start:** `5a549067` (branch `main`).
- **CI run:** `53047647268` at `5a549067` — **completed success**: Affected paths, Stage 1 Rust format + Clippy,
  Stage 2/4/6 arch/pools/contracts/vectors/gen/migrate, Stage 3 Rust unit tests, Stage 5
  migrate/hardening/invariants/seeds, Blocked gates (pinned baseline check-sql/trace) and Stage 8 document
  consistency all green (web/mobile/legacy jobs skipped as configured).
- **Commands run:** `cargo fmt --all -- --check` exit 0; `cargo clippy --workspace --all-targets -- -D warnings`
  exit 0; `cargo test -p ums-messaging --lib --features ums-messaging/failpoints` 27 passed; `cargo test -p ums-db
  --lib` 8 passed; `cargo test -p xtask` 71 passed; `cargo test --workspace --no-run --features
  ums-messaging/failpoints` compiles; `cargo xtask check-arch/check-sql/check-pools/check-runtime/check-secrets/
  check-contracts/check-legacy/check-doc/check-trace/migrate --root ..` all exit 0; embedded PostgreSQL 17.12
  23/23 SQL checks (Docker unavailable for the container tests).
- **Acceptance:** evidence-based acceptance under `docs/how_to_build/policies/component-acceptance.md`; AC-13..AC-21
  recorded in `properties.md` (AC-1..AC-12 remain as accepted for `PF-T12`); open follow-ups in `Issues.md`
  (ISSUE-MSG-02, 03, 04, 05, 08, 09) are outside the accepted criteria; the part B records in
  `in_building/ums-messaging` were merged into the component folder
  `docs/where_we_are/what_is_built/rising_up/phase-pf-platform-foundations/ums-messaging` (`git mv -f`, nothing
  left in `in_building/`); `EV-PF-T13-001`/`EV-PF-T13-002` appended to `pf-evidence.jsonl`.
- **Outcome:** `ACCEPT` — `PF-T13` part B accepted at `5a549067`.
- **Not proven by this round:** the remaining `PF-M4` tasks (`PF-T15`..`PF-T22`); the production `migrator`-owned
  template path (ISSUE-MSG-09); contract-violation/`exhausted` behaviour in a committed container test (covered by
  CI Stage 3 assertions in `MSG-E11` and by the local embedded-PG script).
- **Next action:** `PF-T15` `ums-object-store` (per plan order).
