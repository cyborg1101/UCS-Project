# ums-idempotency — Issues

## Open

| ID | Title | Detail | Status | Next |
|---|---|---|---|---|
| ISSUE-IDEM-01 | Idempotency error codes are not in `contracts/errors/error-codes.json` | `IdemError` uses the legacy oracle codes `IDEMPOTENCY_KEY_MISSING` (400) and `IDEMPOTENCY_KEY_REUSED` (422); the registry holds only the `EXAM-012` format exemplar and plan §5.9 marks the code registration `[TBC: added to error-codes.json per the oracle]`. | open (outside accepted criteria; registry gap) | register the platform/idempotency codes with the error-registry task (PF-T17/P1) and regenerate `contracts/generated/rust/error_codes.rs` |
| ISSUE-IDEM-02 | `new-module` generator does not assemble the idempotency template yet | `IDEMPOTENCY_SQL_TEMPLATE`/`idempotency_sql()` exist in `server/xtask/src/new_module.rs` with a unit test, but `new_module()` only prints the legacy migration skeleton; assembling the seven server-side templates into a module skeleton is owned by `PF-T19` (`SRV-08`, plan §6.1). | open (outside accepted criteria) | wire into `PF-T19`/`SRV-08` |
| ISSUE-IDEM-03 | Expiry is enforced by `purge_expired`, not inline at `claim` | The legacy service deletes an expired row at claim time; the plan §5.9 algorithm defines `claim` as `INSERT ... ON CONFLICT DO NOTHING` + `SELECT ... FOR UPDATE` and `purge_expired` as the TTL cleanup scheduled by PF-T16. `K10-T07.1` is recorded `DIFF-D` (D-03 TTL 24 h + purge-based expiry). | open (accepted difference documented) | revisit if an inline expiry check is required when `PF-T16` schedules purge |
| ISSUE-IDEM-04 | Red CI run not observed separately | The red commit `53c2820f` was pushed and the green commit `c128f560` followed before the red CI run completed; PFP-01 is evidenced by commit order (red adds tests + stubs only; no production SQL). | open (disclosed) | none; future tasks should wait for the red CI run before pushing green when possible |

## Closed

| ID | Title | Closed by | Evidence | Commit | Date |
|---|---|---|---|---|---|
| — | — | — | — | — | — |
