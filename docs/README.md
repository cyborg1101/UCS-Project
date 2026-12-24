# UCS Documentation Guide

This directory holds the project's product definition, reusable engineering method, and current
state records. It is a navigation and governance aid. It does not replace the referenced
documents, source code, migrations or tests.

`docs/` contains **exactly three directories**, each owning one class of document:

| Directory | Owns | Answers |
|---|---|---|
| `docs/what_to_build/` | Authoritative product definition and plans | *What must the system do, how must it be shaped, and in what order do we build it?* |
| `docs/how_to_build/` | Reusable workflows, templates, standards and policies | *How do we do the work the same way every time?* |
| `docs/where_we_are/` | Accepted/built records, active work, evidence, audits and decisions | *Where are we actually, and what proves it?* |

Root-level files only: `docs/README.md` (this map) and `docs/traceability.json` (machine-readable,
see below). No fourth directory.

## Authoritative source by question

| Question | Source |
|---|---|
| What must the system do? | `docs/what_to_build/BRD/BRD.md` |
| How must the architecture be shaped? | `docs/what_to_build/SAD/SAD_v3.2.md` (status: Approved at document level, SAD §0.1; item-level tags such as `[P]` still read as written in the SAD) |
| What is the accepted scope, and in what order do we deliver it? | `docs/what_to_build/General_plans/rising_up/rising_up.md` (general plan MIP-BL v2.0, `SIG-MIP` signed 2026-12-24) |
| How is Phase 0 executed (kernel)? | `docs/what_to_build/Mini_plans/phase-0-kernel/plan.md` |
| How is Phase 0 executed (remediation/migration)? | `docs/what_to_build/Mini_plans/phase-0-remediation/plan.md` |
| How is the next phase (`PF`, Platform Foundations) planned? | `docs/what_to_build/Mini_plans/phase-pf-platform-foundations/plan.md` (v1.5; approved — `SIG-EP-PF` signed 2026-12-19) |
| What is the recorded status of a project issue? | `docs/where_we_are/remediation/MASTER_REMEDIATION_TRACKER.md` |
| Which issues are unresolved right now? | `docs/where_we_are/remediation/Issues_tree.md` |
| Which components are accepted as built? | `docs/where_we_are/what_is_built/` |
| What is actively underway? | `docs/where_we_are/in_building/` (lane policy exists; no active tracked component as of 2026-12-22, so the directory is currently absent — all 2026-12-20 records were accepted and moved to `what_is_built/rising_up/`) |
| What did an independent audit find, and when? | `docs/where_we_are/others/audits/` |
| What are the detailed Phase 0 technical issue specifications? | `docs/where_we_are/remediation/phase0/issues.md` |
| What engineering work was performed and verified? | `docs/where_we_are/others/engineering_records/` |
| What governance decisions were recorded? | `docs/where_we_are/others/decisions/` — `phase0-decisions-log.md`, `pf-decisions-log.md`, and the dated owner decisions |
| What architecture decision records exist? | `docs/where_we_are/others/decisions/adr/` + index in `how_to_build/policies/adr-process.md` |
| What actually happens in the implementation? | Source, migrations, tests and observed command output |
| How do I add a document / record / issue / ADR? | `docs/how_to_build/` |

## The three domains

### `what_to_build/` — definition and plans

- `BRD/BRD.md` — business requirements (status: Approved, signed 2026-09-28; `SAD-OI-13` closed 2026-12-18). `BRD/resources/` keeps the
  original MD/TXT source snapshots with their provenance; see `BRD/README.md`.
- `SAD/SAD_v3.2.md` — the binding target architecture (status: **Approved** per SAD §0.1 since owner
  commit `e9fd30d`, 2026-12-16; the earlier "Draft for Approval" wording here was stale. Item-level tags
  inside the SAD are unchanged — see `sad-0.8-status.md`). `SAD/historical/SAD_v2-1.md` is the explicit, labelled superseded version.
  `SAD/resources/` holds supporting function/module analysis.
- `General_plans/rising_up/rising_up.md` — the accepted general plan (MIP-BL v2.0, `SIG-MIP` signed
  2026-12-24, owner signature at the end of the document): scope, phase names (`P0`, `PF`, `P1..P8`),
  sequencing, gates and conflicts `CF-01..CF-15`.
- `General_plans/rising_up/MVP_Implementation_Plan.md` — superseded, not approved (owner decision
  2026-12-24); kept as a historical record (amendment log, decisions D-1..D-10 as written) with its
  authority notices intact. `General_plans/` contains nothing but `rising_up/`.
- `Mini_plans/phase-0-kernel/plan.md` — the Phase 0 kernel TDD plan (execution plan for Phase 0; Phase 0 closed 2026-12-16; plan body not edited).
- `Mini_plans/phase-0-remediation/plan.md` — the accepted Phase 0 migration/remediation execution
  plan (v1.1, activated by the owner on 2026-12-04). It is a distinct accepted plan, not a
  duplicate of the kernel plan; each links to the other.
- `Mini_plans/phase-pf-platform-foundations/plan.md` — the next phase's plan (`PF`, Platform
  Foundations: `EP-PF` + `TTP-PF` v1.5). **Approved** — `SIG-EP-PF` signed 2026-12-19 on the
  owner's behalf under explicit owner instruction; entry conditions `EN-01..EN-07` met; written
  Phase 1 scope decision at `where_we_are/others/decisions/phase1-scope-decision-2026-12-19.md`.
  It is a plan and not evidence of execution — execution starts with `PF-T00` (`rising_up` §0.5).

**Document status is a document-level state.** A file living in `what_to_build/` means "this is a
definition or plan", never "this is approved". Approval is read from the document itself.

### `how_to_build/` — reusable method

- `workflows/` - repeatable sequences (start work, component lifecycle, review/acceptance, issue
  handling, handoff, documentation change).
- `templates/` - the four component records, issue tree, plan/audit/work-item/ADR templates.
- `standards/` - enforceable project conventions (including canonical `terminology.md` and
  `evidence-standard.md`).
- `policies/` - recommended practice, explanation and the acceptance/review gates (component
  acceptance is evidence-based; no owner signature per component, owner decision 2026-12-20)
  (component records, component acceptance, issue closure, documentation handling/review, ADR process,
  BRD authoring, runbook index, OpenCode V2 agent environment, agent evaluation).

The four component records (`properties.md`, `execution_log.md`, `Issues.md`, `edit_log.md`) are
defined once in `docs/how_to_build/policies/component-records.md`; the lifecycle is
`docs/how_to_build/workflows/component-lifecycle.md`.

There is **no documentation-validation CI check** by design. The gates in `policies/` are operated by a
human; the OpenCode agent-config checker validates the runtime environment and required file presence
only, not document prose or links. The former `guidelines/` and `checklists/` folders were merged into
`policies/`.

### `where_we_are/` — current state and evidence

Two status lanes for tracked plan components, exactly one per component:

- `what_is_built/` — the component's acceptance criteria and evidence have been accepted. Nested
  `rising_up/<mini-plan>/<component>/` (general plan → mini plan → completed component).
- `in_building/` — actively underway, blocked, or awaiting acceptance. The directory is currently absent
  because no tracked component is active: all 2026-12-20 records were accepted and moved to
  `what_is_built/rising_up/`.

There is no third lane. "Blocked" / "on hold" is a metadata state inside the record, not a folder.

Each tracked component folder holds exactly four records:

| File | Holds |
|---|---|
| `properties.md` | Stable ID, parent plan, purpose, scope/boundaries, dependencies, expected behavior, acceptance criteria, owner, status, plan link |
| `execution_log.md` | Dated activity, commands/checks, observed outcomes, evidence links, next action (newest summary on top) |
| `Issues.md` | Component-specific issue records with IDs, severity, status, impact, evidence, resolution |
| `edit_log.md` | Meaningful changes after acceptance/baseline, rationale, verification, commit/PR |

`remediation/Issues_tree.md` is an **index** of unresolved issues (blockers first) that links to the
owning record. It is not a second tracker.

Supporting state areas, none of them a status lane:

| Path | Holds |
|---|---|
| `remediation/Issues_tree.md` | Index of unresolved issues, blockers first |
| `remediation/MASTER_REMEDIATION_TRACKER.md` | The single central issue-status record, all phases |
| `remediation/phase0/issues.md` | Phase 0 technical issue specifications (detail, not status) |
| `remediation/legacy-issue-register.md` | Dated BAS-05 reconciliation snapshot of ISSUE-001..028 |
| `remediation/reports/` | Cross-component review reports (currently the M5 exit audit spanning CON-01..CON-04) |
| `others/audits/` | Dated independent reviews and one SSD review note preserved as received (provenance date not established; see `others/audits/README.md`) |
| `others/decisions/phase0-decisions-log.md` | Phase 0 governance decision ledger (DEC-01..DEC-17) |
| `others/decisions/adr/` | Written Architecture Decision Records: `adr-0001-timer-recurrence-semantics.md` (grandfathered, approved 2026-12-18) and 14 PF ADRs `ADR-39..ADR-52` (written 2026-12-21); index in `how_to_build/policies/adr-process.md` |
| `others/engineering_records/` | Task reports, spikes, hardening reports, reorganizations, security assessment |
| `others/evidence/` | Immutable evidence: `phase-0/baseline/` (frozen snapshot + SHA-256) and `handoff/` |

`others/` is a container for record families that are neither an accepted component nor an active one.
It is not a third status lane.

## Document classes

- **Authoritative requirements/architecture/scope:** BRD, SAD and plans. They decide what is
  required and in scope.
- **Reusable method:** everything in `how_to_build/`. Follows the work; it does not define scope.
- **Execution records:** dated evidence of what was run and observed. Evidence about a point in
  time — re-run checks before relying on an old result.
- **Audits:** independent findings at a date. Preserved, never rewritten into a tracker.
- **Remediation records:** the Master Tracker plus phase specifications. Tracker status is a recorded
  state, not proof that a defect is fixed.
- **Historical records:** superseded documents, kept with an explicit label (e.g.
  `SAD/historical/SAD_v2-1.md`, `others/engineering_records/reorganizations/`). They may reference old
  paths and decisions; those references describe what was true then.

## Document status versus implementation status

A document, file or tracker row existing does not prove a feature is implemented or an issue is
fixed. Keep these states separate:

- **Specified:** appears in an authoritative requirement, design or plan.
- **Implemented:** corresponding source/schema/config exists.
- **Tested:** a meaningful test exercises the behavior.
- **Verified:** the relevant check was run and its result observed.
- **Released:** deployment/release evidence exists.

Only source, migrations, tests and observed command output establish implementation evidence.

## `docs/traceability.json`

Retained at this exact path in this pass. Two consumers resolve it by path and were deliberately not
changed:

- `legacy/ts-kernel/tools/ci/check-traceability.ts` — `npm run check:traceability`
- `legacy/ts-kernel/tools/ci/traceability/required-ids.ts`

It is linked from `what_to_build/` plans and from `where_we_are/`; relocating it needs its own
consumer audit and is out of scope for the documentation reorganization.

## Adding documents

1. Put each document in the directory that owns its purpose; never keep two canonical copies.
2. Do not create empty placeholder documents to make the tree look complete.
3. Add a new authoritative source only from an owner-approved decision; record the decision and date.
4. Add a new issue to the existing Master Tracker, never to a new per-phase tracker.
5. Add an independent review under `where_we_are/others/audits/` with its review date preserved.
6. Add a phase-specific technical specification under `where_we_are/remediation/<phase>/`.
7. Add engineering execution evidence under `where_we_are/others/engineering_records/`, or as a
   component `reports/` file under its mini plan when it belongs to one tracked component.
8. Add reusable method under `how_to_build/` and instantiate records from `how_to_build/templates/`.
9. Update `docs/traceability.json` only from verified requirement/test mappings.
10. Do not edit an applied migration, weaken a test, or alter a historical audit to make status look
    better.

## Naming conventions

- Use lowercase `kebab-case` for new engineering/remediation/record filenames, except where an
  established domain name is already in use.
- Date-stamped reviews: `review-YYYY-MM-DD.md` or `<scope>-audit-YYYY-MM-DD.md`.
- ADRs: follow SAD v3.2 §10.2 and the ADR template — `ADR-<NN>-<topic>.md` (uppercase `ADR-`,
  zero-padded two digits, kebab-case topic). The pre-existing engineering ADR
  `adr-0001-timer-recurrence-semantics.md` predates the SAD register and is kept under its own
  name as a grandfathered exception (it is referenced by tests, reports and the decisions logs).
  The earlier naming discrepancy recorded in `how_to_build/policies/adr-process.md` was resolved
  on 2026-12-21 in favour of SAD §10.2.
- Keep the existing names of authoritative documents (`BRD.md`, `SAD_v3.2.md`, `rising_up.md`,
  `MVP_Implementation_Plan.md`, `Phase0_Kernel_TDD_Plan.md` as `phase-0-kernel/plan.md`).

## Plans, reports and audits are different

- An **implementation plan** states intended scope, sequence and acceptance criteria.
- An **engineering report** states what was executed, the exact commands and the observed results.
- An **audit report** states independent findings at a date and is preserved as history.
- A **remediation tracker** states the current recorded status of each issue and links to evidence.
- A **component record** states the accepted/active status of one plan unit with its four files.

## Conflict rule

If authoritative sources conflict on behavior, scope, security, data ownership or architecture, stop
and request an owner decision. Do not resolve the conflict by shrinking or expanding MVP scope, and
do not treat a newer report as authority over an approved requirement unless the owner recorded that
decision.

## Where the prior layout went

This tree replaced `BRD Document/`, `SAD Document/`, `Implementation Plan/`, `architecture/`,
`engineering/`, `remediation/`, `adr/` and `runbooks/`. Every move, rename, merge and deletion is
recorded with path and SHA-256 in
`docs/where_we_are/others/engineering_records/reorganizations/docs-restructuring-2026-12-10.md`.

The 2026-12-12 pass that introduced the `rising_up/` plan nesting, `policies/`, `remediation/reports/`
and `others/` is recorded in the same folder as `docs-restructuring-2026-12-12.md`.
