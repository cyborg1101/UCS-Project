# ums-messaging — Outbox, Envelope and Relay (part A)

| Field | Value |
|---|---|
| Component ID | `ums-messaging` |
| Name | `ums-messaging` — Envelope types, `outbox_write`, outbox SQL template fragment, `Relay`, `relay-harness`, `purge_retention` |
| Parent General plan | `what_to_build/General_plans/rising_up/rising_up.md` |
| Parent Mini plan | `what_to_build/Mini_plans/phase-pf-platform-foundations/plan.md` §5.11, §9.4 `PF-T12` |
| Status lane | `what_is_built` |
| Status | `accepted` |
| Owner | WS-3 / Messaging lead |

## Purpose

Provide the `PF-T12` (part A) `ums-messaging` capability of SAD v3.2 §17 / §5.11: Envelope types generated from
`envelope.schema.json` (`CON-04`, including the `CF-PF-11` aggregate-ordering fields in a new `schema_version`),
`outbox_write` in the producing module's `tenant_tx`, the outbox SQL template fragment for module schemas, the
`Relay` with a single writer and epoch-fenced lease (ADR-05), `relay-harness` for the frozen-leader test, and
`purge_retention` with the SAD §12.5 retention windows. Consumers and DLQ (`inbox`, `offset`, `dead_letter`,
`dlq_*`) are `PF-T13`.

## Scope and boundaries

- **In scope:** `PF-T12`: Envelope types generated from `envelope.schema.json` (`CON-04`); outbox SQL template
  fragment; Rust `outbox_write`; `Relay::run_once` per §5.11.2; failpoints (`DEC-PF-13`); publish `relay:wake`;
  `relay-harness` test binary in `ums-system-tests`; `purge_retention`; any **missing** `_platform` retention SQL
  (§6.1.2); `MSG-T01`, `T02`, `T03`, `T06`, `T07`, `T08`, `T09`; `MSG-E01..E04`; `K-08` parity rows.
- **Out of scope:** `kernel.outbox`, `outbox_fetch`, `outbox_ack`, `relay_batch`, lease functions, `event_log`
  partition function (already migrated, §6.1.1); consumers, `inbox`, `consumer_offset`, `dead_letter` and `dlq_*`
  (`PF-T13`); scheduling in the composition root (`PF-T16`/`PF-T19`); legacy oracle modification.

## Dependencies

| Depends on | Kind | Evidence |
|---|---|---|
| `PF-T08` | plan dependency (`T12 -> T08`) | `ums-db` accepted (`pf-m3-completion-2026-12-25.md`) |
| `PF-T09` | plan dependency (`T12 -> T09`, `relay:wake`) | `ums-cache` accepted (`pf-m3-completion-2026-12-25.md`) |
| `DEC-PF-13` | failpoint mechanism (Cargo feature `failpoints`, test builds only) | `pf-decisions-log.md`; plan §2.3 |
| `CF-PF-11` | Envelope aggregate-ordering fields | resolved 2026-12-18: nullable `aggregate_id`/`aggregate_seq` in a new `schema_version`; update `envelope.schema.json` through the contract path in `PF-T12` |
| SAD v3.2 §17, §11.6, §12.2, §12.5 | requirement | `docs/what_to_build/SAD/SAD_v3.2.md` |
| `kernel.outbox`, `messaging.event_log` and functions already migrated | existing objects | `db/migrations/_platform/V202612061030__expand_platform_messaging.sql`, `V202612061040__expand_platform_kernel.sql` |

## Expected behaviour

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

## Acceptance record

| Field | Value |
|---|---|
| Component | `ums-messaging` (`PF-T12` part A) |
| Accepted by | ucs-agent (Orchestrator), evidence-based acceptance under `docs/how_to_build/policies/component-acceptance.md` |
| Date | 2026-12-29 |
| Commit | `b0f266e5` (CI run `52613235762` success; red `d91358f3` precedes green `db90fe48`; K-08 parity `270e8122`; clippy gate `23318762`; relay-pool/runtime fix `ea110807`; review fixes `b0f266e5`) |
| Criteria accepted | AC-1..AC-12 |
| Criteria **not** accepted | — |

Disclosed: CI run `52177660237` (head `23318762`) failed Stage 3 only in `msg_e01_e04` on test-harness defects (relay pool size 2 against `app_relay` `CONNECTION LIMIT 1`; blocking `postgres::Client` inside the Tokio runtime), fixed in `ea110807`; CI run `52610957433` (head `ea110807`) passed `MSG-E01..E03` and failed only `MSG-E04` (the frozen harness held the role's single connection), fixed in `b0f266e5`. Independent read-only code and security reviews of `d91358f3^..ea110807` returned CHANGES REQUESTED; all High/Medium findings and the test Low findings were fixed in `b0f266e5` (outbox grants `SELECT, INSERT` only, `producer == schema` binding, `LeaseLost` mapping/probe, `msg_e04` connection limit, cross-tenant RLS negative test, recent dedup retention assert, `event_type` suffix and microsecond `occurred_at`); deferred lows are ISSUE-MSG-03/04 and the accepted residual risk is ISSUE-MSG-05. Container tests are BLOCKED on the Windows host (no Docker) and verified in Linux CI (`DEC-17`); the new SQL/privilege assertions were additionally executed against an embedded PostgreSQL 17 locally. Open follow-ups (`Issues.md`): ISSUE-MSG-01 (DLQ half of `MSG-T08` in `PF-T13`), ISSUE-MSG-02 (`aggregate_type` NULL per D-04), ISSUE-MSG-03/04/05. Nightly workflow failures (e.g. `52492983868`, `52269865861`) predate PF-T12 (failing since 2026-12-22) and are not part of this acceptance.

## Canonical plan link

- Plan: `what_to_build/Mini_plans/phase-pf-platform-foundations/plan.md` §5.11, §9.4 `PF-T12`
- Records: `execution_log.md`, `Issues.md`, `edit_log.md`
