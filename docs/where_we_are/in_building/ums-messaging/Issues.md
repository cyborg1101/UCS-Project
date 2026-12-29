# ums-messaging — Issues (PF-T13 part B)

## Open

| ID | Title | Detail | Status | Next |
|---|---|---|---|---|
| ISSUE-MSG-06 | `ISSUE-MSG-01` carried from part A: DLQ window of `MSG-T08` deferred to `PF-T13` | The `dead_letter` table and `dlq_*()` functions belong to `PF-T13`; `purge_retention` covers the DLQ retention window (resolved rows after 90 days, never unresolved) once the table exists. | open (target: this task) | add `{schema}.purge_dead_letter` + `messaging.purge_dead_letter` and the `msg_t08` DLQ assertions |
| ISSUE-MSG-07 | `ISSUE-MSG-02` carried from part A: `aggregate_type` is NULL in relayed events | The Envelope excludes `aggregate_type` (`D-04`, `CF-PF-11`); the consumer orders on `aggregate_id`/`aggregate_seq`, not `aggregate_type`. | open (documented parity difference; D-04) | confirm with the consumer implementation (done in `PF-T13`) and keep recorded in part A `Issues.md` |

## Closed

| ID | Title | Resolution |
|---|---|---|
| — | — | — |
