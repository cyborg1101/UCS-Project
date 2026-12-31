# ums-messaging — Envelope, outbox, Relay and consumers/DLQ

| Field | Value |
|---|---|
| Component ID | `ums-messaging` |
| Name | `ums-messaging` — Envelope types, `outbox_write`, outbox SQL template fragment, `Relay`, `relay-harness`, `purge_retention`, `Consumer`, consumer SQL template (inbox, consumer_offset, dead_letter, parked_event, `dlq_*()`), kernel consumer migration, `BackoffPolicy`, consumer runner, `fx_m01..fx_m16` fixtures |
| Parent General plan | `what_to_build/General_plans/rising_up/rising_up.md` |
| Parent Mini plan | `what_to_build/Mini_plans/phase-pf-platform-foundations/plan.md` §5.11, §9.4 `PF-T12`, `PF-T13` |
| Status lane | `what_is_built` |
| Status | `accepted` |
| Owner | WS-3 / Messaging lead |

## Purpose

Part A (`PF-T12`, accepted 2026-12-29): provide the `PF-T12` `ums-messaging` capability of SAD v3.2 §17 / §5.11:
Envelope types generated from `envelope.schema.json` (`CON-04`, including the `CF-PF-11` aggregate-ordering fields
in a new `schema_version`), `outbox_write` in the producing module's `tenant_tx`, the outbox SQL template fragment
for module schemas, the `Relay` with a single writer and epoch-fenced lease (ADR-05), `relay-harness` for the
frozen-leader test, and `purge_retention` with the SAD §12.5 retention windows.

Part B (`PF-T13`, accepted 2027-01-01): provide the `PF-T13` `ums-messaging` capability of SAD v3.2 §17.4/§17.5
(§5.11.3): the `Consumer` (`poll_once` transaction with `pg_try_advisory_xact_lock`, inbox, cursor, per-aggregate
sequencing gaps and `{schema}.dead_letter`), the consumer SQL template fragment (single source with `new-module`),
the Kernel copies of `inbox` / `consumer_offset` / `dead_letter` / `parked_event` and `dlq_*()` functions with
`ops_operator` grants, the configurable `BackoffPolicy` (`DEC-PF-04`), the consumer runner library (polling and
optional `relay:wake`; wired into the `jobs` role in `PF-T19`), the `{schema}.dead_letter` retention window
(SAD §12.5 / `MSG-T08` DLQ half, resolving `ISSUE-MSG-01`), and the `fx_m01..fx_m16` test fixtures in
`ums-test-kit`.

## Scope and boundaries

- **In scope (PF-T12 part A):** `PF-T12`: Envelope types generated from `envelope.schema.json` (`CON-04`); outbox
  SQL template fragment; Rust `outbox_write`; `Relay::run_once` per §5.11.2; failpoints (`DEC-PF-13`); publish
  `relay:wake`; `relay-harness` test binary in `ums-system-tests`; `purge_retention`; any **missing** `_platform`
  retention SQL (§6.1.2); `MSG-T01`, `T02`, `T03`, `T06`, `T07`, `T08`, `T09`; `MSG-E01..E04`; `K-08` parity rows.
- **Out of scope (PF-T12 part A):** `kernel.outbox`, `outbox_fetch`, `outbox_ack`, `relay_batch`, lease functions,
  `event_log` partition function (already migrated, §6.1.1); scheduling in the composition root (`PF-T16`/`PF-T19`);
  legacy oracle modification. (Consumers, `inbox`, `consumer_offset`, `dead_letter` and `dlq_*` were out of part A
  and are delivered in part B below.)
- **In scope (PF-T13 part B):** `PF-T13`: `Consumer` (§5.11.3); consumer SQL template fragment; `inbox`,
  `consumer_offset`, `dead_letter` + `dlq_*()` migrations (§6.1.2 owner); `BackoffPolicy` (`DEC-PF-04`); runner with
  polling and optional `relay:wake`; `fx_m01..fx_m16` in `ums-test-kit` only; `MSG-T04`, `T05`, `E07`, `E08`, `E09`,
  `E11`; DLQ window of `MSG-T08`; `K-09` parity rows (including `K09-T04` and `D-01`).
- **Out of scope (PF-T13 part B):** `kernel.outbox`, `messaging.event_log`, `event_dedup`, lease functions,
  `relay_batch`, `read_subscribed`, `subscribe`, `max_log_seq` (already migrated, §6.1.1); relay (`PF-T12`,
  accepted); scheduling and the `jobs` role wiring (`PF-T19`); consumer registry health (`PF-T19`); `MSG-E06` load
  test (nightly); `aggregate_type` in the Envelope (`D-04`, `ISSUE-MSG-02`); legacy oracle modification.

## Dependencies

| Depends on | Kind | Evidence |
|---|---|---|
| `PF-T08` | plan dependency (`T12 -> T08`) | `ums-db` accepted (`pf-m3-completion-2026-12-25.md`) |
| `PF-T09` | plan dependency (`T12 -> T09`, `relay:wake`) | `ums-cache` accepted (`pf-m3-completion-2026-12-25.md`) |
| `DEC-PF-13` | failpoint mechanism (Cargo feature `failpoints`, test builds only) | `pf-decisions-log.md`; plan §2.3 |
| `CF-PF-11` | Envelope aggregate-ordering fields | resolved 2026-12-18: nullable `aggregate_id`/`aggregate_seq` in a new `schema_version`; update `envelope.schema.json` through the contract path in `PF-T12` |
| SAD v3.2 §17, §11.6, §12.2, §12.5 | requirement | `docs/what_to_build/SAD/SAD_v3.2.md` |
| `kernel.outbox`, `messaging.event_log` and functions already migrated | existing objects | `db/migrations/_platform/V202612061030__expand_platform_messaging.sql`, `V202612061040__expand_platform_kernel.sql` |
| `PF-T12` | plan dependency (`T13 -> T12`) | `ums-messaging` part A accepted 2026-12-29 (`CI 52613235762` at `b0f266e5`) |
| `PF-T08` | `ums-db` pool, `Tx`, `tenant_tx` | `ums-db` accepted |
| `PF-T11` | `audit.append` for `dlq_skip` / `dlq_replay_aggregate` | `ums-audit` accepted |
| `DEC-PF-04` | backoff schedule: base 1 s, x2, jitter ±30 %, cap 5 min after jitter, DLQ after 10 attempts | `pf-decisions-log.md` |
| `DEC-PF-13` | failpoint mechanism (Cargo feature `failpoints`, test builds only) | `pf-decisions-log.md` |
| SAD v3.2 §17.4, §17.5, §12.2, §12.3, §12.5, §13.2 (`D-01`) | requirement | `docs/what_to_build/SAD/SAD_v3.2.md` |
| `messaging.read_subscribed` / `subscribe` / `max_log_seq`, `messaging.event_log` | existing objects | `db/migrations/_platform/V202612061030__expand_platform_messaging.sql` |

## Expected behaviour

Part A (`PF-T12`):

- `outbox_write(tx, ev)` appends the Envelope to `{schema}.outbox` inside the producing module's `tenant_tx`;
  a rolled-back transaction leaves no row (`MSG-T01`). The written Envelope validates against
  `envelope.schema.json` (`MSG-T02`).
- `app_relay` holds no table privilege, only `EXECUTE` on the Relay functions (SAD §12.2, `MSG-T03`).
- A new `schema_version` does not break reading of the previous version (SAD §11.6, `MSG-T06`).
- `outbox_lag` reflects the age of the oldest unsent row (`MSG-T07`).
- `purge_retention` applies the §5.11.2 step 4 windows (outbox sent 7 d; `event_dedup` 30 d; `event_log` 90 d;
  `dead_letter` kept until resolved then 90 d) with an injected clock and never deletes unsent outbox rows or
  unresolved DLQ rows (`MSG-T08`).
- Monthly partitions of `messaging.event_log` are pre-created; failure raises the alert metric (SAD §12.5,
  `MSG-T09`).
- `Relay::run_once` acquires/renews the lease (ADR-05), fetches per schema, calls `messaging.relay_batch(epoch,
  events)` which rejects stale epochs, assigns `log_seq`, deduplicates via `event_dedup`, acks, commits, then
  optionally publishes `relay:wake` (a Valkey failure does not affect correctness, `E-10`).
- `MSG-E01..E04` hold: crash before append (failpoint after `outbox_fetch`, before `relay_batch`) loses nothing;
  crash after append before commit rolls back and re-transfers with zero duplicates; lease lost mid-batch is
  epoch-rejected and the new leader completes; a frozen old leader's writes are all rejected (`relay-harness`).

Part B (`PF-T13`):

- `Consumer::poll_once` runs one transaction on the consumer schema pool: `pg_try_advisory_xact_lock(hash(sub))`
  (transaction lock, `D-01`); failure → `LostLock`; read the offset, `messaging.read_subscribed(sub, after,
  batch)`; empty → `Idle`.
- Per event inside a `SAVEPOINT`: `INSERT inbox(event_id) ON CONFLICT DO NOTHING` (present → skip, `G2`); set
  `app.tenant_id` from `envelope.tenant_id` (SAD §12.3); check `aggregate_seq` (gap parks the event and halts
  that aggregate only, `E-09`); call the handler; on failure `ROLLBACK TO SAVEPOINT`, increment attempts, schedule
  the retry per `BackoffPolicy`; at attempt 10 the event moves to `{schema}.dead_letter` and that aggregate alone
  halts (`E-11`).
- The offset advances to the lowest unprocessed event among halted aggregates, then the transaction commits;
  `relay:wake` is optional (best effort).
- `dlq_list` / `dlq_skip` / `dlq_replay_aggregate` are EXECUTE-only for `ops_operator` (SAD §12.2);
  `dlq_skip` requires a textual reason and both mutating functions append an audit entry
  (`MESSAGING.DLQ_SKIP` / `MESSAGING.DLQ_REPLAY`). `dlq_list` is owned by the schema owner; `dlq_skip` and
  `dlq_replay_aggregate` stay owned by `migrator` (they append to the audit chain) and take the same consumer
  advisory lock as the poll batch.
- `purge_retention` deletes resolved `{schema}.dead_letter` rows after 90 days and never deletes unresolved rows
  (SAD §12.5, `MSG-T08`); grants: `app_relay` EXECUTE only, `PUBLIC` revoked, `search_path` pinned.

## Acceptance criteria

From plan §5.11 and task card `PF-T12` (quoted):

| # | Criterion (plan wording) | Evidence that settles it |
|---|---|---|
| AC-1 | `MSG-T01` `outbox_write` in a rolled-back transaction leaves no row | `msg_t01_outbox_write_in_a_rolled_back_transaction_leaves_no_row` (`tests/msg_01_09.rs`): rolled-back `tenant_tx` leaves no row, committed `outbox_write` persists exactly 1 row; red `d91358f3`, green `db90fe48`; **PASS** in CI run `52613235762` Stage 3 at `b0f266e5` |
| AC-2 | `MSG-T02` The written `Envelope` validates against `envelope.schema.json` (`DEC-09`; see `CF-PF-11` for the aggregate-ordering fields) | `envelope::tests::{envelope_schema_has_the_eight_required_and_two_optional_fields, written_envelope_serializes_to_the_schema_shape, old_eight_field_envelope_still_deserializes, new_envelope_with_aggregate_fields_round_trips}` and `outbox::tests::{accepts_a_well_formed_envelope, rejects_malformed_envelope_fields_before_any_sql}` (tenant match, `producer == schema`, approved producer, `event_type` prefix + `[a-z][a-z0-9_]*` suffix, ULID `correlation_id`, `aggregate_seq` requires `aggregate_id` and is >= 1); **PASS** locally (`cargo test -p ums-messaging --lib --features failpoints` 17 passed) and in CI run `52613235762` Stage 3 |
| AC-3 | `MSG-T03` `app_relay` holds no table privilege, only `EXECUTE` (SAD §12.2) | `msg_t03_app_relay_holds_no_table_privilege_only_execute` (no SELECT/INSERT/UPDATE/DELETE/TRUNCATE on outbox, event_log, event_dedup, writer_lease, log_counter; EXECUTE on the nine relay/retention functions) and `msg_t03b_outbox_rls_isolates_tenants_and_withholds_function_execute` (tenant A/B RLS isolation, cross-tenant insert rejected by `WITH CHECK`, module role has SELECT/INSERT only, no EXECUTE for `app_tenancy`/`PUBLIC` on `outbox_*`, `relay_batch`, `purge_*`); **PASS** in CI run `52613235762` Stage 3 |
| AC-4 | `MSG-T06` A new `schema_version`: the consumer still reads the previous version (SAD §11.6) | `envelope::tests::old_eight_field_envelope_still_deserializes` (an 8-field envelope without `aggregate_id`/`aggregate_seq` still deserializes) and `new_envelope_with_aggregate_fields_round_trips`; **PASS** locally and in CI run `52613235762` Stage 3 |
| AC-5 | `MSG-T07` `outbox_lag` reflects the age of the oldest unsent row | `msg_t07_outbox_lag_reflects_the_oldest_unsent_row` (oldest unsent 10 minutes, published row ignored, lag between 9 and 11 minutes); **PASS** in CI run `52613235762` Stage 3 |
| AC-6 | `MSG-T08` `purge_retention` applies the §5.11.2 step 4 windows with an injected clock and never deletes unsent outbox rows or unresolved DLQ rows | `msg_t08_purge_retention_applies_windows_with_injected_clock`: sent outbox row older than 7 d deleted, 6-day sent kept, unsent 100-day row kept, `event_dedup` 31-day deleted and 29-day kept, `event_log` 100-day deleted and 10-day kept; the `dead_letter` window and unresolved-row assertion are deferred to `PF-T13` when `dead_letter` exists (ISSUE-MSG-01); **PASS** in CI run `52613235762` Stage 3 |
| AC-7 | `MSG-T09` Monthly partitions of `messaging.event_log` are pre-created; failure raises the alert metric (SAD §12.5) | `msg_t09_event_log_partition_is_precreated_and_failure_raises_metric` (first call creates the partition, second reports `already_existed`, `app_relay` without EXECUTE returns `MsgError::Db` and `ucs_messaging_partition_failures_total` increments; Prometheus exposition contains the metric); **PASS** in CI run `52613235762` Stage 3 |
| AC-8 | `MSG-E01` Relay crashes before appending: failpoint after `outbox_fetch`, before `relay_batch`; rows move in the next cycle without loss | `msg_e01_relay_crash_before_appending_moves_rows_next_cycle` (failpoint `AfterOutboxFetch` returns `Err`, rollback, next cycle `Drained { fetched: 1, appended: 1, acked: 1 }`, one event in `event_log`); **PASS** in CI run `52613235762` Stage 3 |
| AC-9 | `MSG-E02` Crash after append, before commit: failpoint before commit, then connection killed; full rollback, re-transfer, zero duplicates in `event_log` | `msg_e02_crash_after_append_before_commit_rolls_back_and_retries_once` (failpoint `BeforeCommit` returns `Err`, rollback, next cycle re-transfers once, one `event_log` row, no duplicate); **PASS** in CI run `52613235762` Stage 3 |
| AC-10 | `MSG-E03` Lease lost during the batch: a second instance steals the lease mid-batch; epoch rejection, rollback, new leader completes; 20/20 | `msg_e03_lease_lost_during_batch_epoch_rejected_new_leader_completes_20_times` (20 iterations: lease expired, new leader bumps the epoch, stale leader rejected, direct `relay_batch` with the stale epoch fails, new leader drains the rest); **PASS** in CI run `52613235762` Stage 3 (20/20) |
| AC-11 | `MSG-E04` Frozen old leader (SIGSTOP/SIGCONT): a relay process frozen past lease expiry then resumed; all its writes rejected; runs against `relay-harness` in `ums-system-tests`; 20/20 | `msg_e04_frozen_old_leader_writes_rejected_20_times` (`ums-system-tests` against the `relay-harness` binary, SIGSTOP/SIGCONT, 20 iterations, no stale append); **PASS** in CI run `52613235762` Stage 3 (20/20, Linux) |
| AC-12 | `PF-T12` done-when: "tests green; `E-03` and `E-04` 20/20; `K-08` parity rows closed." | **PASS**: CI run `52613235762` at `b0f266e5` success (Stage 1/2/4/5/6/8 and blocked gates; Stage 3 green with `MSG-E01..E04` 20/20); all 62 K-08 rows classified `EQ`/`DIFF-D`/`N/A` in `parity-matrix.md` (commit `270e8122`) |

From plan §5.11.3 and task card `PF-T13` (quoted):

| # | Criterion (plan wording) | Evidence that settles it |
|---|---|---|
| AC-13 | `MSG-T04` The consumer sets the tenant context from the Envelope; a forged tenant header cannot write to another tenant | `msg_t04_consumer_sets_tenant_from_envelope_and_forged_tenant_is_rejected` (`tests/msg_e07_e11.rs`): the handler writes under the Envelope tenant and a forged cross-tenant insert is rejected by the RLS `WITH CHECK` (the event retries/dead-letters, never writes foreign data); red `1c427ff5`, green `8de728b3`; **PASS** in CI run `53047647268` Stage 3 at `5a549067` |
| AC-14 | `MSG-T05` Property (`proptest`): any sequence of events and injected crashes preserves `G1`, `G2`, `G3` | `msg_t05_property_any_sequence_of_events_and_crashes_preserves_g1_g2_g3` (proptest, 6 cases with the crash mask: one effect per event, cursor monotonic, nothing lost); **PASS** in CI run `53047647268` Stage 3 |
| AC-15 | `MSG-E07` Consumer crashes before commit: Failpoint after handler, before commit. Retry without double effect | `msg_e07_consumer_crash_before_commit_retries_without_double_effect` (failpoint `ConsumerAfterHandler` returns `Err`, the batch transaction rolls back, the next poll handles the event once with a single effect); **PASS** in CI run `53047647268` Stage 3 |
| AC-16 | `MSG-E08` Two consumer instances: A held `pg_advisory_xact_lock` gives deterministic `LostLock`; a free race gives `{Processed, LostLock\|Idle}` with a single effect. 20 consecutive runs (`BAS-01` lesson) | `msg_e08_two_consumer_instances_single_effect_20_times`: deterministic `LostLock` while a session holds `pg_try_advisory_xact_lock(hashtextextended('tenancy.consumer.{name}', 0))`, then 20 iterations through PgBouncer with outcomes in `{Processed, LostLock, Idle}` and exactly one effect; **PASS** in CI run `53047647268` Stage 3 (20/20) |
| AC-17 | `MSG-E09` `aggregate_seq` ahead: Event 3 injected before 2. The aggregate halts, another aggregate advances; arrival of 2 releases both | `msg_e09_aggregate_seq_ahead_halts_one_aggregate_and_later_releases_both`: event 3 parked with expected 2, another aggregate advances, arrival of 2 releases both (the released gap event applies without retry, no dead letter, `seqs == [1,2,3,4,5]`), stale parked aggregate reported after 360 s; **PASS** in CI run `53047647268` Stage 3 |
| AC-18 | `MSG-E11` Poison event: Handler always fails for one event. DLQ after 10 attempts, that aggregate alone halts, successful reprocessing after the fix via `{schema}.dlq_*()` under `ops_operator` | `msg_e11_poison_event_dead_letters_after_10_attempts_and_replay_releases_it`: attempts 1..9 retry (`attempts` recorded in `dead_letter`), attempt 10 dead-letters and halts that aggregate only, healthy aggregate continues, `dlq_list` consumer scoping + tenant isolation, `dlq_replay_aggregate` clears and reprocesses after the fix, `dlq_skip` requires a reason and audits `MESSAGING.DLQ_SKIP`; contract-violation immediate DLQ recorded at `attempts == 1` (`K09-T08c`) and stays dead after a cursor rewind; **PASS** in CI run `53047647268` Stage 3 |
| AC-19 | `PF-T13` done-when: "tests green; `E-08` 20/20 (including the deterministic variant); `K-09` parity rows closed (including `K09-T04` and `D-01`)." | **PASS**: CI run `53047647268` at `5a549067` success (Stage 1/2/4/5/6/8 and blocked gates; Stage 3 green with `MSG-E08` 20/20); all 28 K-09 rows classified in `parity-matrix.md` (commit `70a1d395`): 17 `EQ` (with `Rust-Test-ID`), 10 `DIFF-D`, 1 `N/A`, 0 `GAP` |
| AC-20 | `PF-T13` deliverables: `Consumer`; consumer SQL template fragment (inbox, offset, `dead_letter`); `inbox`, `consumer_offset`, `dead_letter` migrations and `dlq_*()` (§6.1.2 owner); consumer runner library (wired into the `jobs` role in T19); `fx_m01..fx_m16` fixtures in test-kit | `server/crates/platform/messaging/sql/consumer.sql` (single source shared with `xtask::new_module::CONSUMER_SQL_TEMPLATE`), `db/migrations/kernel/V202612291000__expand_kernel_consumer.sql`, `db/migrations/_platform/V202612291010__expand_messaging_consumer_retention.sql`, `Consumer`/`BackoffPolicy`/`Runner`/`StopFlag` in `server/crates/platform/messaging/src/{consumer,backoff,runner}.rs`, `fx_m01..fx_m16` in `server/crates/platform/test-kit/src/fixtures.rs`; `cargo test -p ums-messaging --lib --features failpoints` 27 passed, `cargo test -p ums-db --lib` 8 passed, `cargo test -p xtask` 71 passed; all ten xtask gates 0 violations at `5a549067` |
| AC-21 | `MSG-T08` (DLQ half, `ISSUE-MSG-01`): `{schema}.dead_letter` is not deleted before resolution, then 90 days (SAD §12.5); `purge_retention` never deletes unresolved DLQ rows | `msg_t08_purge_retention_applies_windows_with_injected_clock` (`tests/msg_01_09.rs`, extended): unresolved 100-day-old `dead_letter` row kept, resolved row older than 90 days deleted, resolved recent row kept; `purge_retention` calls `messaging.purge_dead_letter(schema, now, batch)` for all sixteen schemas (skips schemas without a `dead_letter` table); **PASS** in CI run `53047647268` Stage 3 |

## Acceptance record

### PF-T12 (part A)

| Field | Value |
|---|---|
| Component | `ums-messaging` (`PF-T12` part A) |
| Accepted by | ucs-agent (Orchestrator), evidence-based acceptance under `docs/how_to_build/policies/component-acceptance.md` |
| Date | 2026-12-29 |
| Commit | `b0f266e5` (CI run `52613235762` success; red `d91358f3` precedes green `db90fe48`; K-08 parity `270e8122`; clippy gate `23318762`; relay-pool/runtime fix `ea110807`; review fixes `b0f266e5`) |
| Criteria accepted | AC-1..AC-12 |
| Criteria **not** accepted | — |

Disclosed: CI run `52177660237` (head `23318762`) failed Stage 3 only in `msg_e01_e04` on test-harness defects (relay pool size 2 against `app_relay` `CONNECTION LIMIT 1`; blocking `postgres::Client` inside the Tokio runtime), fixed in `ea110807`; CI run `52610957433` (head `ea110807`) passed `MSG-E01..E03` and failed only `MSG-E04` (the frozen harness held the role's single connection), fixed in `b0f266e5`. Independent read-only code and security reviews of `d91358f3^..ea110807` returned CHANGES REQUESTED; all High/Medium findings and the test Low findings were fixed in `b0f266e5` (outbox grants `SELECT, INSERT` only, `producer == schema` binding, `LeaseLost` mapping/probe, `msg_e04` connection limit, cross-tenant RLS negative test, recent dedup retention assert, `event_type` suffix and microsecond `occurred_at`); deferred lows are ISSUE-MSG-03/04 and the accepted residual risk is ISSUE-MSG-05. Container tests are BLOCKED on the Windows host (no Docker) and verified in Linux CI (`DEC-17`); the new SQL/privilege assertions were additionally executed against an embedded PostgreSQL 17 locally. Open follow-ups (`Issues.md`): ISSUE-MSG-01 (DLQ half of `MSG-T08` in `PF-T13`), ISSUE-MSG-02 (`aggregate_type` NULL per D-04), ISSUE-MSG-03/04/05. Nightly workflow failures (e.g. `52492983868`, `52269865861`) predate PF-T12 (failing since 2026-12-22) and are not part of this acceptance.

### PF-T13 (part B)

| Field | Value |
|---|---|
| Component | `ums-messaging` (`PF-T13` part B) |
| Accepted by | ucs-agent (Orchestrator), evidence-based acceptance under `docs/how_to_build/policies/component-acceptance.md` |
| Date | 2027-01-01 |
| Commit | `5a549067` (CI run `53047647268` success; red `1c427ff5` precedes green `8de728b3`; E-09 assertion fix `757096b1`; K-09 parity + contract-failure test `70a1d395`; review fixes `5a549067`) |
| Criteria accepted | AC-13..AC-21 |
| Criteria **not** accepted | — |

Disclosed: CI run `52623157567` (red `1c427ff5`) failed as intended (stubs); CI run `52626577455` (green `8de728b3`) failed Stage 3 only on the `MSG-E09` assertion after a gap rewind (test expected `handled: 1` and a retry), fixed in `757096b1` (assert the released gap event applies without retry and `seqs == [1,2,3,4,5]`); CI run `52628622976` (head `757096b1`, contains K-09 parity `70a1d395`) success. Independent read-only code and security reviews of `1c427ff5^..757096b1` returned CHANGES REQUESTED; all Medium/High findings and the actionable Lows were fixed in `5a549067`: force-dead-lettered rows recorded `exhausted` so a rewind skips them instead of re-running the handler (`consumer_dead_letter` takes `p_exhausted`; `consumer_is_dead` honours it); `dlq_skip`/`dlq_replay_aggregate` take the same consumer advisory lock as the poll batch (`D-01`); replay rejects an aggregate spanning two tenants and filters `dead_letter`/`parked_event` by `tenant_id`; `dlq_list` owned by `{owner_schema}`; `StopFlag::wait_for` registers the waiter before re-checking the flag; savepoint names validated (`DbError::InvalidIdentifier`); `TenantTx::from_tx` requires the `InTxScope` token of `ums_db::in_tx_scope`; `consumer_sql` in `ums-messaging` and `xtask` validates schema and role; duplicated header in the kernel migration and the duplicate `max_log_seq` grant block re-rendered/removed. Residual accepted risks recorded as ISSUE-MSG-08 (consumer state functions trust `p_tenant_id` under the `owner_all` policy, cross-tenant cursor by design, SAD §12.3) and ISSUE-MSG-09 (container tests apply the template as `postgres`; the production `migrator` path relies on `owner_*` membership for `owner_all`). The kernel consumer migration and the platform retention migration were amended in place while unreleased (both introduced in red `1c427ff5`; CI applies fresh databases). Container tests are BLOCKED on the Windows host (no Docker) and verified in Linux CI (`DEC-17`); the changed SQL (kernel migration, platform migration, tenancy template) was additionally executed against an embedded PostgreSQL 17.12 (`ucs_t13f_*` scratch DB): 23/23 checks (ownership, grants, `exhausted` semantics, `dlq_skip` reason/audit, mixed-tenant replay rejection, replay clear/rewind). That check found a real defect the unit tests missed (`tenant_id` with `min(log_seq)` without `GROUP BY`), fixed in `5a549067`. Nightly workflow failures predate PF-T13 and are not part of this acceptance.

## Canonical plan link

- Plan: `what_to_build/Mini_plans/phase-pf-platform-foundations/plan.md` §5.11, §9.4 `PF-T12`, `PF-T13`
- Records: `execution_log.md`, `Issues.md`, `edit_log.md`
