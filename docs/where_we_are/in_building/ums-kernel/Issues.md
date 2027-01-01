# ums-kernel — Issues

## Open

| ID | Title | Detail | Status | Next |
|---|---|---|---|---|
| ISSUE-KRN-01 | `kernel.ensure_job_schedule` is a new owner-rights function beyond the migrated set | `app_kernel` holds no table privilege on `kernel.job_schedule` (SAD §12.2 least privilege) and `kernel.schedule_job` always upserts `due_at`, so the scheduler cannot check "already registered" with the existing functions. `V202701011020` adds `kernel.ensure_job_schedule(...) RETURNS boolean` (SECURITY DEFINER, `owner_kernel`, pinned `search_path`, EXECUTE to `app_kernel` only, tenant from `app.tenant_id`). | open (recorded design addition; migration owned by PF-T16 per plan §6.1.2) | review; P1 Kernel module may fold it into the scheduling API |
| ISSUE-KRN-02 | Error codes of `KernelError` are not in the error registry | `contracts/errors/error-codes.json` still holds only the `EXAM-012` exemplar; `KernelError::code()` returns local strings (`kernel_invalid_argument`, `kernel_db`). | open (Low; registry gap shared with `ums-messaging`/`ums-audit`) | register the codes with the error-registry task (`PF-T17`) |
| ISSUE-KRN-03 | Jobs-role wiring and readiness are not implemented here | The timer and the `kernel_jobs` consumer are libraries; `ums-server` roles (`scheduler` loads timers, `jobs` loads the consumer runner), readiness and graceful shutdown belong to `PF-T19`. The tenant list comes from the PF `tenancy.tenant` reader (`DEC-05`) and is replaced by the real tenancy interface in P1. | open (out of accepted criteria; `PF-T19`) | wire in `PF-T19` |

## Closed

| ID | Title | Closed by | Evidence | Commit | Date |
|---|---|---|---|---|---|
| ISSUE-KRN-04 | `kernel.cancel_job(uuid)` deleted another tenant's pending job | Forward migration `kernel/V202701011010__expand_kernel_cancel_job_tenant.sql`: the function requires `app.tenant_id` and deletes only `tenant_id = v_tenant`; DBM-06 documented redefinition in `ums-migrate`; embedded PG 17.12 probe: tenant BB cancel → `false` (row kept), tenant AA cancel → `true`, no context → `42501` | `cargo xtask check-sql` PASS; embedded PG 17.12 (`ucs_t16v_*`); container test `ums-kernel::k12_t01_2_cancel_is_scoped_to_the_owning_tenant` | green commit | 2027-01-01 |
| ISSUE-KRN-05 | `app_kernel` (the only `jobs`-role platform pool, SAD §13.4) lacked EXECUTE on the maintenance functions (`audit.ensure_month_partition`, `messaging.ensure_month_partition`, the four messaging purge functions, `kernel.purge_dead_letter`) | Forward migration `_platform/V202701011000__expand_maintenance_scheduler_grants.sql` grants EXECUTE to `app_kernel` only (resolves the scheduling side of `ISSUE-AUDIT-03`/`ISSUE-AUDIT-12`); PUBLIC holds none | embedded PG 17.12 probe: grants + calls succeed as `app_kernel`; `app_kernel` still cannot `SELECT kernel.outbox`/`kernel.job_schedule`; `ums-kernel` `krn_09`/`krn_10` | green commit | 2027-01-01 |
