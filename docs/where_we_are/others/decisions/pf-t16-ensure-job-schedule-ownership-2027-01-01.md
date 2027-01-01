# PF-T16 ownership of `kernel.ensure_job_schedule` — owner decision of 2027-01-01

| Field | Value |
|---|---|
| Decision | `PF-T16` owns the new Kernel SQL function `kernel.ensure_job_schedule` and the corrective expand migrations for migrated Kernel objects it consumes; plan §6.1.2 is amended accordingly |
| Resolves | `ISSUE-KRN-01`; independent review of `PF-T16` (`CHANGES REQUESTED`, finding 1) |
| Date | 2027-01-01 |
| Approving authority | Product Owner — Ramez (`cyborg1101`) |
| Status | `APPROVED` |
| Decision ID | `DEC-PF-22` (`DEC-PF-18..21` were already allocated on the parallel `pf-t17` line when this decision was recorded, so it takes the next free ID) |
| Sources | PF plan §5.14, §6.1.1, §6.1.2, §9.5; SAD v3.2 §7.6, §12.2, §12.3; `db/migrations/kernel/V202701011020__expand_kernel_ensure_job_schedule.sql`; `docs/where_we_are/in_building/ums-kernel/Issues.md` |

## 1. Decision

1. **`kernel.ensure_job_schedule` is owned by `PF-T16`.** The new expand migration
   `db/migrations/kernel/V202701011020__expand_kernel_ensure_job_schedule.sql` creates
   `kernel.ensure_job_schedule(p_module text, p_job_type text, p_due_at timestamptz, p_payload jsonb,
   p_recurrence interval, p_unique_key text) RETURNS boolean` — insert-if-absent registration of a
   tenant's recurring job schedule, returning whether a new row was created. The maintenance
   scheduler (`KRN-09`) needs "already registered" without touching the table: `app_kernel` holds no
   table privilege on `kernel.job_schedule` (SAD §12.2 least privilege) and the migrated
   `kernel.schedule_job` always upserts `due_at`.
2. **Required properties of the function** (as implemented): `SECURITY DEFINER`, owned by
   `owner_kernel`, `search_path = kernel, public, pg_temp` (`DEC-13`), `EXECUTE` granted to
   `app_kernel` only with `PUBLIC` revoked, and the tenant taken from the transaction-local
   `app.tenant_id` GUC, never from a parameter.
3. **Plan ownership amendment.** §6.1.2 records `kernel.ensure_job_schedule` under `PF-T16`; the
   §6.1.2 paragraph now reads that `PF-T16` owns the scheduling code, the lease consumer, the
   `kernel.ensure_job_schedule` helper (`DEC-PF-22`) and the corrective expand migrations for the
   migrated objects it consumes (§6.1.1 rule: a defect fix is a new expand migration owned by the
   task named in the last column). No task card, criterion or product scope changed.
4. **Other `PF-T16` migrations stand as recorded.**
   `kernel/V202701011010__expand_kernel_cancel_job_tenant.sql` (tenant-scoped `kernel.cancel_job`,
   `DBM-06` documented redefinition pair in `ums-migrate`) and
   `_platform/V202701011000__expand_maintenance_scheduler_grants.sql` (least-privilege `app_kernel`
   EXECUTE grants for the maintenance functions and `USAGE` on schema `tenancy`; resolves the
   scheduling side of `ISSUE-AUDIT-03`/`ISSUE-AUDIT-12`) are within the same rule.
5. **`DBM-06` holds.** `kernel.ensure_job_schedule` is created by exactly one migration file;
   `kernel.cancel_job` remains the single documented redefinition pair.

## 2. Consequences

- `ISSUE-KRN-01` is closed in `ums-kernel/Issues.md`; the records cite this decision and the amended
  §6.1.2 row instead of the pre-amendment §6.1.2 wording.
- `ums-kernel` is re-opened to `in_building/` to resolve the remaining independent-review findings
  (`KRN-01` 20 consecutive runs per plan §7.5, invalid-recurrence classification, record corrections)
  and is re-accepted only on new evidence.
- No BRD or SAD text, ADR, contract or other component scope changed.

## 3. Approval

| Role | Name | Signature | Date |
|---|---|---|---|
| Product Owner | Ramez | cyborg1101 | 2027-01-01 |

Recorded from the owner's answer in the `PF-T16` review session of 2027-01-01 (option: adopt an
owner decision for the `kernel.ensure_job_schedule` ownership and re-open `ums-kernel` to resolve the
review findings). The Product Owner remains the approving authority.

## 4. References

- `docs/what_to_build/Mini_plans/phase-pf-platform-foundations/plan.md` §5.14, §6.1.2, §7.5, §9.5
- `docs/where_we_are/others/decisions/pf-decisions-log.md` (`DEC-PF-22`)
- `db/migrations/kernel/V202701011020__expand_kernel_ensure_job_schedule.sql`
- `docs/where_we_are/what_is_built/rising_up/phase-pf-platform-foundations/ums-audit/Issues.md`
  (`ISSUE-AUDIT-03`, `ISSUE-AUDIT-12`)
