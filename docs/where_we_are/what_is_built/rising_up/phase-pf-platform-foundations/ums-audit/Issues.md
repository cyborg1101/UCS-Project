# ums-audit — Issues

## Open

| ID | Title | Detail | Status | Next |
|---|---|---|---|---|
| ISSUE-AUDIT-01 | `ISSUE-005` legacy register not rewritten and legacy closure not claimed | `docs/where_we_are/remediation/legacy-issue-register.md` (BAS-05, 2026-12-04) classifies `ISSUE-005` as `جزئية` (partial: non-superuser trigger disable and no external anchoring). `AUD-08` verifies the owner cannot disable/drop the guard triggers and `AUD-07` verifies the Hourly WORM anchor through `ObjectStore`, but the BAS-05 register is a dated historical snapshot and is not rewritten; the production WORM storage product remains open under `SAD-OI-23`. | open (outside accepted criteria; classification recorded) | close `SAD-OI-23` WORM product and reconcile the legacy register in a dated record if the owner wants closure recorded |
| ISSUE-AUDIT-02 | `Chainer` 2 s loop and tenant enumeration are not wired into the scheduler yet | `Chainer::run_once`/`run_tenants`/`release_lease` exist with the `DEC-PF-12` epoch lease (`kernel.audit_chainer`), but the recurring 2 s scheduler loop and tenant enumeration are owned by `PF-T19` (plan §5.10; legacy `AuditChainService`). | open (outside accepted criteria) | wire in `PF-T19` |
| ISSUE-AUDIT-03 | Partition pre-creation executor role and schedule are not decided in PF-T11 | `audit.ensure_month_partition(timestamptz)` is granted to `migrator` only (revoked from PUBLIC; `V202612061020`); the scheduler-callable wrapper `ensure_partition` therefore requires a pool with that EXECUTE grant. Scheduling is `KRN-10` (`PF-T16`) and executor role selection belongs to `PF-T19`. | open (outside accepted criteria) | decide executor role/schedule in `PF-T16`/`PF-T19` |
| ISSUE-AUDIT-04 | Audit error codes are not in `contracts/errors/error-codes.json` | `AuditError::InvalidEntry` maps to 400, `Db` to retryable 503 with `Retry-After`, store errors delegate to `StoreError`; the registry holds only the `EXAM-012` exemplar and no audit codes. | open (outside accepted criteria; registry gap) | register audit/platform codes with the error-registry task (`PF-T17`/P1) and regenerate `contracts/generated/rust/error_codes.rs` |
| ISSUE-AUDIT-05 | `Anchorer` hourly schedule and production WORM retention are not wired | `Anchorer::anchor_tenant` writes one tenant anchor per call through `ObjectStore`; the hourly scheduler job and tenant enumeration are `PF-T19`; production WORM/retention product is `SAD-OI-23`. | open (outside accepted criteria) | wire hourly job in `PF-T19`; owner decision on `SAD-OI-23` |
| ISSUE-AUDIT-06 | Test-harness defects discovered in CI are disclosed | The red commit `c22e1c9d` CI run `51841713539` and the green commit `a6a30b28` CI run `51843273226` failed Stage 3 on harness defects (blocking `postgres::Client` calls inside the Tokio runtime; `postgres::Error` Display only `"db error"`), and `ec8f878c` (`51845211047`) failed on a `bool::bigint` cast in the `canonical()` probe. Fixed by test-only commits `ec8f878c`, `b92baed6`, `dd4b35fe`; no production code weakened. | open (disclosed) | none; keep sync admin clients outside `rt.block_on` in future tests |

## Closed

| ID | Title | Closed by | Evidence | Commit | Date |
|---|---|---|---|---|---|
| — | — | — | — | — | — |
