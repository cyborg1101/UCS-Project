# phase-0-kernel — Phase 0 kernel plan — component status (K-01..K-15)

| Field | Value |
|---|---|
| Component ID | `phase-0-kernel` |
| Name | Phase 0 kernel plan — component status (K-01..K-15) |
| Parent General plan | `what_to_build/General_plans/rising_up/rising_up.md` |
| Parent Mini plan | `what_to_build/Mini_plans/phase-0-kernel/plan.md` §4 (K-01..K-15), 5 (deferrals) |
| Status lane | `what_is_built` |
| Status | `accepted` — accepted 2026-12-20 under the owner decision of that date; Phase 0 gate closure in `g0-exit-report.md` (2026-12-16) |
| Owner | Kernel component owners (plan owner: Product Owner) |

## Purpose

Track the kernel/platform components the Phase 0 plan defines, so that what is built and what is still open can be read in one place instead of inferred from a README snapshot.

## Scope and boundaries

- **In scope:** Status of `K-01..K-15` and the evidence that backs each one, transcribed from the plan, the quarantined TS kernel and the dated README snapshot.
- **Out of scope:** Re-deciding kernel behaviour, and claiming per-component acceptance: no component-level acceptance record exists at that granularity, so none is asserted here.

## Dependencies

| Depends on | Kind | Evidence |
|---|---|---|
| `rising_up` | plan parent | ``what_to_build/General_plans/rising_up/rising_up.md` §5` (updated 2026-12-24 from the superseded `MVP_Implementation_Plan`) |
| `phase-0-remediation` | sibling plan (gates/CI that verify the kernel) | ``what_to_build/Mini_plans/phase-0-remediation/plan.md`` |

## Expected behaviour

Each `K-xx` has a recorded state — done, partial, deferred, or open — with the file or test that supports it.

## Acceptance criteria

The plan's exit deliverable is the sample-module demo (plan §1). At the 2026-11-18 snapshot
Phase 0 was recorded as *partially complete — NOT READY*; the Phase 0 exit gate was subsequently
governed by the remediation plan EC matrix and opened 2026-12-16 in `g0-exit-report.md`.

| # | Criterion | Evidence that settles it |
|---|---|---|
| AC-1 | Phase 0 exit demo: single-transaction write + event + audit + idempotent replay | `npm run demo:phase0` → 9/9 on real PostgreSQL, observed 2026-11-18 (root README, dated snapshot); `legacy` job green in Nightly `49907982584` (`g0-exit-report.md` EC-06) |
| AC-2 | K-11 client generation (TS/Dart + drift) | **Superseded** by remediation plan §3.2: legacy K-11 maps to `CON-02` / `CON-04`. K11-T03/T04/T05 remain absent as recorded; SP-08 Dart generator leg remains recorded-unverified (g0-exit EC-20 carry-forward) |
| AC-3 | K-13 files-lite | **Deferred** to Phase 2 by the accepted plan — a scope statement, not a defect |

Reconciliation note (2026-12-16): the Phase 0 exit gate is governed by the remediation plan
EC matrix; see `../../../others/engineering_records/phase-0/g0-exit-report.md`. Plan §3.2
replaces legacy K-11 with CON-02/CON-04; SP-08's Dart generator leg remains recorded as not
verified while `mobile/` analysis itself now runs with pinned Flutter in Nightly.

## Acceptance record

| Field | Value |
|---|---|
| Component | `phase-0-kernel` |
| Accepted by | Orchestrator agent, on the owner's explicit instruction of 2026-12-20 |
| Date | 2026-12-20 |
| Commit | `9f02095a` (starting HEAD; acceptance/move recorded in the 2026-12-20 commit) |
| Criteria accepted | AC-1, AC-3; AC-2 recorded as superseded by remediation plan §3.2 (`CON-02`/`CON-04`) |
| Criteria **not** accepted | — (carried-forward gap: SP-08 Dart generator leg unverified, per `g0-exit-report.md`) |

## Canonical plan link

- Plan: `../../../../what_to_build/Mini_plans/phase-0-kernel/plan.md` §4 (K-01..K-15), 5 (deferrals)
- Work record: `../phase-0-remediation/execution_log.md`
- Acceptance decision: `../../../others/decisions/component-acceptance-2026-12-20.md`
- Records: `execution_log.md`, `Issues.md`, `edit_log.md`
