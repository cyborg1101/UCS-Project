# ums-messaging — Issues

## Open

| ID | Title | Detail | Status | Next |
|---|---|---|---|---|
| ISSUE-MSG-01 | DLQ half of `MSG-T08` is deferred to `PF-T13` | The `dead_letter` table and `dlq_*()` functions are owned by `PF-T13` (§6.1.2), so `purge_retention` in `PF-T12` covers the sent-outbox (7 d), `event_dedup` (30 d) and `event_log` (90 d) windows; "never deletes unresolved DLQ rows" is verified when `dead_letter` exists. | open (outside PF-T12 criteria; PF-T13 dependency) | add the dead_letter window and unresolved-row assertion in `PF-T13` |
| ISSUE-MSG-02 | `aggregate_type` is NULL in outbox rows written by `outbox_write` | The Envelope excludes `aggregate_type` (`PF §11 D-04`, `CF-PF-11`); the module outbox template makes `aggregate_type` nullable and `outbox_write` writes NULL, so `messaging.event_log.aggregate_type` is NULL for relayed events. Legacy rows carried a value. | open (documented parity difference; D-04) | confirm with the consumer task (`PF-T13`) whether `aggregate_type` is needed for per-aggregate ordering (it uses `aggregate_id`/`aggregate_seq`) |

## Closed

| ID | Title | Closed by | Evidence | Commit | Date |
|---|---|---|---|---|---|
| — | — | — | — | — | — |
