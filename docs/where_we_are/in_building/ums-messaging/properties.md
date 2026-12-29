# ums-messaging — Consumers, Inbox, DLQ and retention (part B)

| Field | Value |
|---|---|
| Component ID | `ums-messaging` |
| Name | `ums-messaging` — `Consumer`, consumer SQL template fragment (inbox, consumer_offset, dead_letter, parked_event, `dlq_*()`), kernel consumer migration, `BackoffPolicy`, consumer runner, `fx_m01..fx_m16` fixtures, DLQ retention window |
| Parent General plan | `what_to_build/General_plans/rising_up/rising_up.md` |
| Parent Mini plan | `what_to_build/Mini_plans/phase-pf-platform-foundations/plan.md` §5.11, §9.4 `PF-T13` |
| Status lane | `in_building` |
| Status | `active` |
| Owner | WS-3 / Messaging lead |

## Purpose

Provide the `PF-T13` `ums-messaging` part B capability of SAD v3.2 §17.4/§17.5 (§5.11.3): the `Consumer`
(`poll_once` transaction with `pg_try_advisory_xact_lock`, inbox, cursor, per-aggregate sequencing gaps and
`{schema}.dead_letter`), the consumer SQL template fragment (single source with `new-module`), the Kernel copies
of `inbox` / `consumer_offset` / `dead_letter` / `parked_event` and `dlq_*()` functions with `ops_operator`
grants, the configurable `BackoffPolicy` (`DEC-PF-04`), the consumer runner library (polling and optional
`relay:wake`; wired into the `jobs` role in `PF-T19`), the `{schema}.dead_letter` retention window
(SAD §12.5 / `MSG-T08` DLQ half, resolving `ISSUE-MSG-01`), and the `fx_m01..fx_m16` test fixtures in
`ums-test-kit`.

## Scope and boundaries

- **In scope:** `PF-T13`: `Consumer` (`§5.11.3`); consumer SQL template fragment; `inbox`, `consumer_offset`,
  `dead_letter` + `dlq_*()` migrations (§6.1.2 owner); `BackoffPolicy` (`DEC-PF-04`); runner with polling and
  optional `relay:wake`; `fx_m01..fx_m16` in `ums-test-kit` only; `MSG-T04`, `T05`, `E07`, `E08`, `E09`, `E11`;
  DLQ window of `MSG-T08`; `K-09` parity rows (including `K09-T04` and `D-01`).
- **Out of scope:** `kernel.outbox`, `messaging.event_log`, `event_dedup`, lease functions, `relay_batch`,
  `read_subscribed`, `subscribe`, `max_log_seq` (already migrated, §6.1.1); relay (`PF-T12`, accepted); scheduling
  and the `jobs` role wiring (`PF-T19`); consumer registry health (`PF-T19`); `MSG-E06` load test (nightly);
  `aggregate_type` in the Envelope (`D-04`, `ISSUE-MSG-02`); legacy oracle modification.

## Dependencies

| Depends on | Kind | Evidence |
|---|---|---|
| `PF-T12` | plan dependency (`T13 -> T12`) | `ums-messaging` part A accepted 2026-12-29 (`CI 52613235762` at `b0f266e5`) |
| `PF-T08` | `ums-db` pool, `Tx`, `tenant_tx` | `ums-db` accepted |
| `PF-T11` | `audit.append` for `dlq_skip` / `dlq_replay_aggregate` | `ums-audit` accepted |
| `DEC-PF-04` | backoff schedule: base 1 s, x2, jitter ±30 %, cap 5 min after jitter, DLQ after 10 attempts | `pf-decisions-log.md` |
| `DEC-PF-13` | failpoint mechanism (Cargo feature `failpoints`, test builds only) | `pf-decisions-log.md` |
| SAD v3.2 §17.4, §17.5, §12.2, §12.3, §12.5, §13.2 (`D-01`) | requirement | `docs/what_to_build/SAD/SAD_v3.2.md` |
| `messaging.read_subscribed` / `subscribe` / `max_log_seq`, `messaging.event_log` | existing objects | `db/migrations/_platform/V202612061030__expand_platform_messaging.sql` |

## Expected behaviour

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
  (`MESSAGING.DLQ_SKIP` / `MESSAGING.DLQ_REPLAY`).
- `purge_retention` deletes resolved `{schema}.dead_letter` rows after 90 days and never deletes unresolved rows
  (SAD §12.5, `MSG-T08`); grants: `app_relay` EXECUTE only, `PUBLIC` revoked, `search_path` pinned.

## Acceptance criteria

From plan §5.11 and task card `PF-T13` (quoted):

| # | Criterion (plan wording) | Evidence that settles it |
|---|---|---|
| AC-1 | `MSG-T04` The consumer sets the tenant context from the Envelope; a forged tenant header cannot write to another tenant | pending |
| AC-2 | `MSG-T05` Property (`proptest`): any sequence of events and injected crashes preserves `G1`, `G2`, `G3` | pending |
| AC-3 | `MSG-E07` Consumer crashes before commit: Failpoint after handler, before commit. Retry without double effect | pending |
| AC-4 | `MSG-E08` Two consumer instances: A held `pg_advisory_xact_lock` gives deterministic `LostLock`; a free race gives `{Processed, LostLock\|Idle}` with a single effect. 20 consecutive runs (`BAS-01` lesson) | pending |
| AC-5 | `MSG-E09` `aggregate_seq` ahead: Event 3 injected before 2. The aggregate halts, another aggregate advances; arrival of 2 releases both | pending |
| AC-6 | `MSG-E11` Poison event: Handler always fails for one event. DLQ after 10 attempts, that aggregate alone halts, successful reprocessing after the fix via `{schema}.dlq_*()` under `ops_operator` | pending |
| AC-7 | `PF-T13` done-when: "tests green; `E-08` 20/20 (including the deterministic variant); `K-09` parity rows closed (including `K09-T04` and `D-01`)." | pending |
| AC-8 | `PF-T13` deliverables: `Consumer`; consumer SQL template fragment (inbox, offset, `dead_letter`); `inbox`, `consumer_offset`, `dead_letter` migrations and `dlq_*()` (§6.1.2 owner); consumer runner library (wired into the `jobs` role in T19); `fx_m01..fx_m16` fixtures in test-kit | pending |
| AC-9 | `MSG-T08` (DLQ half, `ISSUE-MSG-01`): `{schema}.dead_letter` is not deleted before resolution, then 90 days (SAD §12.5); `purge_retention` never deletes unresolved DLQ rows | pending |

## Canonical plan link

- Plan: `what_to_build/Mini_plans/phase-pf-platform-foundations/plan.md` §5.11, §9.4 `PF-T13`
- Records: `execution_log.md`, `Issues.md`, `edit_log.md`
