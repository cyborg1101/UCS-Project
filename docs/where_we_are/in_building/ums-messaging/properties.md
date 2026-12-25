# ums-messaging — Outbox, Envelope and Relay (part A)

| Field | Value |
|---|---|
| Component ID | `ums-messaging` |
| Name | `ums-messaging` — Envelope types, `outbox_write`, outbox SQL template fragment, `Relay`, `relay-harness`, `purge_retention` |
| Parent General plan | `what_to_build/General_plans/rising_up/rising_up.md` |
| Parent Mini plan | `what_to_build/Mini_plans/phase-pf-platform-foundations/plan.md` §5.11, §9.4 `PF-T12` |
| Status lane | `in_building` |
| Status | `active` |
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
| AC-1 | `MSG-T01` `outbox_write` in a rolled-back transaction leaves no row | pending |
| AC-2 | `MSG-T02` The written `Envelope` validates against `envelope.schema.json` (`DEC-09`; see `CF-PF-11` for the aggregate-ordering fields) | pending |
| AC-3 | `MSG-T03` `app_relay` holds no table privilege, only `EXECUTE` (SAD §12.2) | pending |
| AC-4 | `MSG-T06` A new `schema_version`: the consumer still reads the previous version (SAD §11.6) | pending |
| AC-5 | `MSG-T07` `outbox_lag` reflects the age of the oldest unsent row | pending |
| AC-6 | `MSG-T08` `purge_retention` applies the §5.11.2 step 4 windows with an injected clock and never deletes unsent outbox rows or unresolved DLQ rows | pending |
| AC-7 | `MSG-T09` Monthly partitions of `messaging.event_log` are pre-created; failure raises the alert metric (SAD §12.5) | pending |
| AC-8 | `MSG-E01` Relay crashes before appending: failpoint after `outbox_fetch`, before `relay_batch`; rows move in the next cycle without loss | pending |
| AC-9 | `MSG-E02` Crash after append, before commit: failpoint before commit, then connection killed; full rollback, re-transfer, zero duplicates in `event_log` | pending |
| AC-10 | `MSG-E03` Lease lost during the batch: a second instance steals the lease mid-batch; epoch rejection, rollback, new leader completes; 20/20 | pending |
| AC-11 | `MSG-E04` Frozen old leader (SIGSTOP/SIGCONT): a relay process frozen past lease expiry then resumed; all its writes rejected; runs against `relay-harness` in `ums-system-tests`; 20/20 | pending |
| AC-12 | `PF-T12` done-when: "tests green; `E-03` and `E-04` 20/20; `K-08` parity rows closed." | pending |

## Canonical plan link

- Plan: `what_to_build/Mini_plans/phase-pf-platform-foundations/plan.md` §5.11, §9.4 `PF-T12`
- Records: `execution_log.md`, `Issues.md`, `edit_log.md`
