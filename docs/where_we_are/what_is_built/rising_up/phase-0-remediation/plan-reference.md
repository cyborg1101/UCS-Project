# Plan ↔ work record

The accepted Phase 0 migration/remediation plan and its execution record deliberately live in two
different domains:

| | Where | What it is |
|---|---|---|
| **Plan** | `docs/what_to_build/Mini_plans/phase-0-remediation/plan.md` | The accepted intent: milestones M0..M8, task tables, exit criteria EC-01..EC-26, principles MP-01..MP-10, decisions DEC-01..DEC-17, deferrals NI-01..NI-15 |
| **Work record** | this folder | What was executed and observed: `execution_log.md` (§1–§20), milestone state, open exit criteria |

This split is the *documentation* form of a rule the project already enforces in practice: a plan is
not proof of delivery. Mixing them in one file is how "planned" gets misread as "done".

## How to read them together

1. Start with the plan's task row (e.g. §7.4 `DB-05`) to see the acceptance criterion.
2. Find the matching round in `execution_log.md` (e.g. §13) for the command and observed result.
3. Open the task's own report for the full evidence: single-component task reports live under
   `<component>/reports/` inside this folder (e.g. `db-05/reports/db-parity-report.md`), and
   cross-component reports under `../../../remediation/reports/`.
4. Check `../../../remediation/MASTER_REMEDIATION_TRACKER.md` for issue-level status.

## Ownership split

- A **plan change** (new milestone, changed criterion, changed scope) is an owner act recorded in the
  plan, in its own amendment log.
- A **status change** (a task now verified, an exit criterion now met) is recorded here and in the
  task report, with the command and its output. It never edits the plan's criterion to match what was
  built.

## The one thing this record must never do

Claim `G0-EXIT` on its own. That is the owner's signed gate, and it requires the whole EC matrix with
evidence or an explicit "not verified — reason". It was signed and opened on 2026-12-16 in
`../../../others/engineering_records/phase-0/g0-exit-report.md`; this record cites that report and
does not substitute for it. The component was accepted and moved to `what_is_built/` on 2026-12-20
(`../../../others/decisions/component-acceptance-2026-12-20.md`).
