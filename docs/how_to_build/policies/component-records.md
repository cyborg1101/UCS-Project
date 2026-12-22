# Component records

> **Class:** Policy (explanation + gate) · **Obligation:** Mixed — **MUST** = mandatory, **SHOULD** = recommended.
> **Canonical owner:** `docs/how_to_build/policies/component-records.md`. This file is the single canonical definition of
> the four component records. The templates in `docs/how_to_build/templates/component-*.md` MUST instantiate exactly
> these records, and `docs/where_we_are/` holds the instantiated folders.
> **Scope:** every tracked plan component with a record folder in `docs/where_we_are/in_building/` or
> `docs/where_we_are/what_is_built/`. It defines record structure and lane rules; it does not define product scope and
> does not record current status. Vocabulary is in `docs/how_to_build/standards/terminology.md`.

## The four records

A tracked component folder MUST contain exactly these four record files, under these exact names. Order below is
their reading order, not a rank.

| File | Responsibility (what it owns) | MUST contain |
|---|---|---|
| `properties.md` | Identity and acceptance criteria: the component's stable ID, where it sits in the plan, its current lane and state, scope, dependencies and criteria | Component ID; name; parent general plan; parent mini plan; status lane; status; owner; purpose; scope and boundaries; dependencies; expected behaviour; acceptance criteria quoted from the plan and each checkable with the evidence that settles it; canonical plan link |
| `execution_log.md` | Dated evidence of activity **before acceptance**: what was run, what was observed, what is proven and what is not | A newest-first status summary (date, summary, evidence, next action) and, underneath, one dated entry per working round: commit at start (branch, tree state), goal, commands run (command, exit, observed), outcome label, what is not proven, files touched, next action |
| `Issues.md` | **This component's** issue records: impact, evidence and status, with a reference to the Master Tracker row | For each issue: ID (never reused), severity, status, impact, evidence, root cause (only if evidenced), Master Tracker row, resolution, reopen condition; plus a closed table (ID, title, closed by, evidence, commit, date) |
| `edit_log.md` | Meaningful changes made **after acceptance** (or after the recorded baseline): intent, rationale and verification | One row per meaningful change: date, change, rationale (linked to an issue or decision), behaviour affected, verification, commit/PR |

A change made *before* acceptance belongs in `execution_log.md`, not in `edit_log.md`. The authoritative global issue
status is the Master Tracker (`docs/where_we_are/remediation/MASTER_REMEDIATION_TRACKER.md`); `Issues.md` holds the
component's records and references the tracker, and does not replace it.

## Rules for all four records

- **All four MUST exist** in every tracked component folder. A component with fewer than four records is incomplete
  and MUST NOT be accepted or moved to `what_is_built/`.
- The four **MUST NOT be merged** into one file, renamed, or replaced by another format. The folder name is the
  component ID; the file names are fixed (`docs/how_to_build/standards/naming-conventions.md`).
- Each record owns its own material: identity and criteria → `properties.md`; pre-acceptance activity and evidence →
  `execution_log.md`; issues → `Issues.md`; post-acceptance change → `edit_log.md`.
- `execution_log.md` is append-only in spirit: an earlier entry's observed result MUST NOT be rewritten. Correct it
  with a later entry that states what was wrong. `Issues.md` closed rows keep their evidence.
- Status labels, lane/state names, issue states and severity labels MUST use `docs/how_to_build/standards/terminology.md`.
  Evidence lines MUST meet `docs/how_to_build/standards/evidence-standard.md`.
- The `properties.md` lane field MUST match the folder that contains the record.

## Lifecycle: lanes, acceptance and moves

The operating procedure is `docs/how_to_build/workflows/component-lifecycle.md`; the gate is
`docs/how_to_build/policies/component-acceptance.md`.

- A component occupies **exactly one lane** at a time: `docs/where_we_are/in_building/<component>/` **or**
  `docs/where_we_are/what_is_built/<component>/`, never both. There is **no** `blocked/` lane — blocked is a state in
  `properties.md`.
- A component moves to `what_is_built/` only when every criterion in `docs/how_to_build/policies/component-acceptance.md`
  holds on recorded evidence. Acceptance is **evidence-based**: no owner signature per component is required (owner
  decision 2026-12-20,
  `docs/where_we_are/others/decisions/component-acceptance-2026-12-20.md`). Owner sign-off is still required for
  decisions that belong to the owner — product scope, architecture/ADR status, gates (`G0-EXIT`, `SIG-EP-*`) and
  decisions logs — and an unverified criterion (`NOT RUN` / `BLOCKED`) still blocks acceptance.
- The move MUST use `git mv` on the **whole folder** (the four records and any `reports/` subfolder) so that git
  history follows it. Copy-then-delete MUST NOT be used, and no copy may remain in the old lane.
- After acceptance, a change that breaks an acceptance criterion is a **re-open**: move the whole folder back to
  `in_building/` with `git mv`, record the issue in `Issues.md`, and open or update a Master Tracker row. A re-open is
  not an `edit_log.md` entry.
- Master Tracker rows that an acceptance closes MUST be closed **in the tracker**, with the same evidence
  (`docs/how_to_build/policies/issue-closure.md`).

## What is not a component record

The operational artifacts in `.opencode/templates/` — the feature brief (`feature-brief.md`), test matrix
(`test-matrix.md`), task handoff (`task-handoff.md`), implementation verification report
(`implementation-verification-report.md`) and agent evaluation record (`agent-evaluation-record.md`) — are agent
working artifacts. They **MUST NOT** create additional mandatory component records and MUST NOT be added to a
component folder as a fifth record. When relevant, cite them from `execution_log.md` or a dated report.

Dated work records instantiated from `docs/how_to_build/templates/work-item.md` live under
`docs/where_we_are/others/engineering_records/<class>/` or in a component's `reports/` subfolder. A report records
one task; it is not one of the four records and MUST NOT replace them. The handoff rules are canonical in
`docs/how_to_build/workflows/handoff.md`.

## Related

- `docs/how_to_build/templates/component-properties.md`
- `docs/how_to_build/templates/component-execution-log.md`
- `docs/how_to_build/templates/component-issues.md`
- `docs/how_to_build/templates/component-edit-log.md`
- `docs/how_to_build/workflows/component-lifecycle.md`
- `docs/how_to_build/policies/component-acceptance.md`
- `docs/how_to_build/workflows/issue-handling.md`
- `docs/how_to_build/policies/issue-closure.md`
- `docs/how_to_build/standards/terminology.md`
- `docs/how_to_build/standards/naming-conventions.md`
- `docs/how_to_build/policies/documentation-handling.md` — the status-lane rule in the documentation-handling policy.
