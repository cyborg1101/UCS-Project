# ums-messaging — Execution log (PF-T13 part B)

**Newest summary at the top; chronology underneath.** Earlier entries are not rewritten.
Part A (`PF-T12`) is accepted under `docs/where_we_are/what_is_built/rising_up/phase-pf-platform-foundations/ums-messaging/`.

## Status summary

| Date | Summary | Evidence | Next action |
|---|---|---|---|
| 2026-12-30 | `PF-T13` RED phase committed: consumer SQL template (`inbox`, `consumer_offset`, `dead_letter`, `parked_event`, `consumer_*`, `dlq_*`, `purge_dead_letter`), kernel consumer migration, `messaging.purge_dead_letter` migration, `ums-messaging` stubs (`backoff`, `consumer`, `runner`), `fx_m01..fx_m16` fixtures, `MSG-T04/T05/E07/E08/E09/E11` tests, DLQ half of `MSG-T08` | `cargo test -p ums-messaging --lib --features failpoints` 24 passed / 2 failed (backoff stubs, intended red); `cargo clippy --workspace --all-targets -- -D warnings` exit 0; `cargo fmt --all -- --check` exit 0; test targets compile; xtask gates 0 violations (`check-arch/sql/runtime/pools/contracts/gen/trace/doc/legacy/migrate`); `cargo test -p xtask` and `cargo test -p ums-test-kit --lib` pass | push red, observe CI Stage 3 failure for the intended reason, then implement green |
| 2026-12-29 | Component claimed for `PF-T13` (`PF-M4`): consumers, inbox, DLQ, retention DLQ window, K-09 parity | starting commit `09b18c6f` (branch `main`; pre-existing untracked graphify files left untouched) | red-first `MSG-T04`, `T05`, `E07`, `E08`, `E09`, `E11`; consumer SQL template and migrations; K-09 parity rows |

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
