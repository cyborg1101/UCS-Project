# phase-0-kernel — Phase 0 kernel plan — component status (K-01..K-15)

| Field | Value |
|---|---|
| Component ID | `phase-0-kernel` |
| Name | Phase 0 kernel plan — component status (K-01..K-15) |
| Parent General plan | `what_to_build/General_plans/rising_up/MVP_Implementation_Plan.md` |
| Parent Mini plan | `what_to_build/Mini_plans/phase-0-kernel/plan.md` §4 (K-01..K-15), 5 (deferrals) |
| Status lane | `in_building` |
| Status | `active` |
| Owner | Kernel component owners (plan owner: Product Owner) |

## Purpose

Track the kernel/platform components the Phase 0 plan defines, so that what is built and what is still open can be read in one place instead of inferred from a README snapshot.

## Scope and boundaries

- **In scope:** Status of `K-01..K-15` and the evidence that backs each one, transcribed from the plan, the quarantined TS kernel and the dated README snapshot.
- **Out of scope:** Re-deciding kernel behaviour, and claiming per-component acceptance: no component-level acceptance record exists at that granularity, so none is asserted here.

## Dependencies

| Depends on | Kind | Evidence |
|---|---|---|
| `MVP_Implementation_Plan` | plan parent | ``what_to_build/General_plans/rising_up/MVP_Implementation_Plan.md` §5` |
| `phase-0-remediation` | sibling plan (gates/CI that verify the kernel) | ``what_to_build/Mini_plans/phase-0-remediation/plan.md`` |

## Expected behaviour

Each `K-xx` has a recorded state — done, partial, deferred, or open — with the file or test that supports it.

## Acceptance criteria

The plan's exit deliverable is the sample-module demo (plan §1). It is **not** met as a project: Phase 0 is recorded as *partially complete — NOT READY*.

| # | Criterion | Evidence that settles it |
|---|---|---|
| AC-1 | Phase 0 exit demo: single-transaction write + event + audit + idempotent replay | `npm run demo:phase0` → 9/9 on real PostgreSQL, observed 2026-11-18 (root README, dated snapshot) |
| AC-2 | K-11 client generation (TS/Dart + drift) | **Not met** — K11-T03/T04/T05 absent; `check:traceability` reports K-11 partial |
| AC-3 | K-13 files-lite | **Deferred** to Phase 2 by the accepted plan — a scope statement, not a defect |

Reconciliation note (2026-12-16): the Phase 0 exit gate is governed by the remediation plan
EC matrix; see `../../others/engineering_records/phase-0/g0-exit-report.md`. Plan §3.2
replaces legacy K-11 with CON-02/CON-04; SP-08's Dart generator leg remains recorded as not
verified while `mobile/` analysis itself now runs with pinned Flutter in Nightly.

## Canonical plan link

- Plan: `what_to_build/Mini_plans/phase-0-kernel/plan.md` §4 (K-01..K-15), 5 (deferrals)
- Work record: `where_we_are/in_building/phase-0-remediation/execution_log.md`
- Records: `execution_log.md`, `Issues.md`, `edit_log.md`
