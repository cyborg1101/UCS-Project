# ums-messaging — Issues

## Open

| ID | Title | Detail | Status | Next |
|---|---|---|---|---|
| ISSUE-MSG-01 | DLQ half of `MSG-T08` is deferred to `PF-T13` | The `dead_letter` table and `dlq_*()` functions are owned by `PF-T13` (§6.1.2), so `purge_retention` in `PF-T12` covers the sent-outbox (7 d), `event_dedup` (30 d) and `event_log` (90 d) windows; "never deletes unresolved DLQ rows" is verified when `dead_letter` exists. | open (outside PF-T12 criteria; PF-T13 dependency) | add the dead_letter window and unresolved-row assertion in `PF-T13` |
| ISSUE-MSG-02 | `aggregate_type` is NULL in outbox rows written by `outbox_write` | The Envelope excludes `aggregate_type` (`PF §11 D-04`, `CF-PF-11`); the module outbox template makes `aggregate_type` nullable and `outbox_write` writes NULL, so `messaging.event_log.aggregate_type` is NULL for relayed events. Legacy rows carried a value. | open (documented parity difference; D-04) | confirm with the consumer task (`PF-T13`) whether `aggregate_type` is needed for per-aggregate ordering (it uses `aggregate_id`/`aggregate_seq`) |
| ISSUE-MSG-03 | `outbox_sql(schema, app_role)` accepts `&str` and interpolates it into DDL | Security review (Low, 2026-12-29): `ums_messaging::outbox_sql` and `xtask::new_module::outbox_sql` do not validate the schema/role strings. Today only test literals and the module registry call it (`tenancy`, `app_tenancy`). | open (Low; no external input path today) | when `PF-T19` (`new-module` CLI) feeds it, take `&SchemaName` and validate `^app_[a-z][a-z0-9_]*$` (or `quote_ident`) |
| ISSUE-MSG-04 | `MsgError::Db` carries raw `DbError::to_string()` text | Security review (Low, 2026-12-29): `From<DbError>` for `MsgError` stores the DB error text, which may include constraint/table detail if later logged or returned; SAD §22 forbids leaking internal detail/PII. No logging of it exists yet. | open (Low; problem mapping not built yet) | when the HTTP problem mapping lands (`PF-T16`), map `MsgError::Db` to a stable code and log internally redacted |
| ISSUE-MSG-05 | Residual risk accepted by design: `app_relay` is a cross-tenant role and purge functions take `p_now` | Security review (Low, 2026-12-29): `outbox_fetch`/`outbox_ack` are EXECUTE-only SECURITY DEFINER functions that read/ack any tenant by id and `outbox_ack` has no epoch fence; `messaging.purge_*` and `{schema}.purge_outbox` delete rows older than the caller-supplied `p_now` (the injected clock is required by `MSG-T08`). Both follow SAD §12.2/§17.2/§12.5 (single cross-tenant relay, EXECUTE only, no table privilege). | open (accepted residual risk, documented) | optional hardening: epoch-fence `outbox_ack`; server-clock purge path for production callers |

## Closed

| ID | Title | Closed by | Evidence | Commit | Date |
|---|---|---|---|---|---|
| — | — | — | — | — | — |
