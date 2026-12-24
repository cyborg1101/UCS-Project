# `docs/how_to_build/` — engineering method

> **Class:** Index (navigation, reference) · **Obligation:** Reference — this file defines no rules; it links to the
> canonical owner of each rule.

Everything here is **reusable across components**: procedure, templates, standards and policy. Nothing here defines
product scope and nothing here records status. If a document is only true of one component, it belongs in
`docs/where_we_are/`, not here.

## Canonical ownership

| Concern | Canonical owner | Rule |
|---|---|---|
| Global repository constraints, source precedence, architectural invariants, workflow and Definition of Done | `AGENTS.md` | Referenced here, never restated. |
| Engineering policies, standards, lifecycle procedures and reusable documentation templates | `docs/how_to_build/` (this tree) | The canonical home of "how we work the same way every time". |
| Agent roles, execution sequences, navigation/handoff context and operational artifacts | `.opencode/` — `agents/`, `commands/`, `skills/`, `workflows/`, `templates/`, `context/` | Reference `docs/how_to_build/`; they do not duplicate canonical rules. |
| Runtime configuration and its static validator | `opencode.json`, `legacy/ts-kernel/tools/ci/check-agent-config.mjs` | Validates the runtime environment and required canonical file presence only (`npm run check:agent-config` from `legacy/ts-kernel`). |
| Authoritative product requirements, architecture, scope decisions and plans | `docs/what_to_build/` | BRD, SAD, the accepted general plan (`rising_up.md`), mini plans. |
| Current status, evidence, audits, decisions and issue status | `docs/where_we_are/` | Lanes, component records, Master Tracker, audits, decision logs. |

## Mandatory vs recommended

Every document in this tree opens with a class block that makes obligation explicit:

| Class | Marker | Means |
|---|---|---|
| Workflow | `**Class:** Workflow (how-to)` | Mandatory sequence unless a step is marked *Recommended*. States **Inputs**, **Outputs**, **Done when** and **Canonical owner**. |
| Standard | `**Class:** Standard (reference)` | Mandatory (**MUST**). The one rule, not advice. |
| Policy | `**Class:** Policy (explanation + gate)` or `Policy (explanation)` | Mixed: **MUST** = mandatory, **SHOULD** = recommended. Explains the reasoning and/or is a gate. |
| Template | `**Class:** Template` | Guidance block is deleted when copied; the record structure is mandatory when the record is created. |

Throughout this tree **MUST** / **MUST NOT** are mandatory, **SHOULD** is recommended, and a checklist item in a gate
is a condition that must hold. No gate exists except the ones written here; a workflow that adds nothing to
`AGENTS.md` or the plans links to them instead of restating them.

## Diátaxis mapping

| Folder | Diátaxis | Holds | Obligation |
|---|---|---|---|
| `workflows/` | How-to guides | Repeatable multi-step sequences | Mandatory unless a step is marked *Recommended* |
| `templates/` | Reference (copyable blank structures) | Blank record structures to instantiate | Mandatory when creating that record |
| `standards/` | Reference (rules) | Enforceable project conventions | Mandatory (**MUST**) |
| `policies/` | Explanation + gates | Reasoning and acceptance/review gates | Mixed (**MUST** / **SHOULD**) |

## Terminology and lifecycle — one canonical place each

- **Vocabulary** — evidence labels (`PASS`, `FAIL`, `BLOCKED`, `NOT RUN`), capability states (`Specified` →
  `Released`), lifecycle lanes/states, issue states, decision states and severity labels: canonical in
  `docs/how_to_build/standards/terminology.md`.
- **Component records** — the four records (`properties.md`, `execution_log.md`, `Issues.md`, `edit_log.md`):
  canonical in `docs/how_to_build/policies/component-records.md`.
- **Component lifecycle** — lanes, evidence-based acceptance and the `git mv` move:
  `docs/how_to_build/workflows/component-lifecycle.md`, gate `docs/how_to_build/policies/component-acceptance.md`.
- **Issues** — registration `docs/how_to_build/workflows/issue-handling.md`, closure gate
  `docs/how_to_build/policies/issue-closure.md`.
- **Handoff** — canonical policy `docs/how_to_build/workflows/handoff.md`. `.opencode/context/handoff-protocol.md`
  is the agent-operational view that references it; `.opencode/templates/task-handoff.md` is the artifact template.
- **Evidence** — recording rules `docs/how_to_build/standards/evidence-standard.md`.
- **Agent environment** — OpenCode V2 configuration and operating policy `docs/how_to_build/policies/agent-environment.md`.

## Contents

### `workflows/`

| File | Sequence |
|---|---|
| `start-work.md` | Pick up a task/issue → confirm scope → claim the lane → record the starting state |
| `component-lifecycle.md` | `in_building` → evidence-based acceptance → `what_is_built` → `edit_log` / re-open |
| `review-and-acceptance.md` | Criteria, evidence review, what "accepted" may claim |
| `issue-handling.md` | New issue → unique ID → Master Tracker → component `Issues.md` → `Issues_tree.md` |
| `handoff.md` | Canonical handoff policy: required fields, sequence, quality and evidence rules |
| `documentation-change.md` | Adding, moving, merging or retiring a document in `docs/` |

### `templates/`

| File | Instantiate as |
|---|---|
| `component-properties.md` | `<component>/properties.md` |
| `component-execution-log.md` | `<component>/execution_log.md` |
| `component-issues.md` | `<component>/Issues.md` |
| `component-edit-log.md` | `<component>/edit_log.md` |
| `issues-tree.md` | `docs/where_we_are/remediation/Issues_tree.md` |
| `audit-report.md` | `docs/where_we_are/others/audits/<scope>-audit-YYYY-MM-DD.md` |
| `work-item.md` | A dated work record; place it in `docs/where_we_are/others/engineering_records/<class>/`, or the owning component's `reports/` |
| `adr-template.md` | An ADR file (SAD §26.2 structure) |
| `plan.md` | A mini plan under `docs/what_to_build/Mini_plans/<phase>/plan.md` |
| `migration-report.md` | A documented documentation/data migration |

The four `component-*.md` templates are the canonical four component records defined in
`docs/how_to_build/policies/component-records.md`. No other template creates a mandatory component record.

### `policies/`

Explanation, agreement and the acceptance/review gates:

| File | Explains / gates |
|---|---|
| `component-records.md` | The canonical definition of the four component records, their responsibilities and lane moves |
| `component-acceptance.md` | Gate: accepting a component into `what_is_built/` |
| `issue-closure.md` | Gate: closing a Master Tracker row |
| `documentation-review.md` | Gate: reviewing a documentation change |
| `documentation-handling.md` | Canonical-home rule, duplicate policy, historical-record labelling, no doc automation |
| `adr-process.md` | ADR index, numbering rules, consumed numbers (filename discrepancy resolved 2026-12-21) |
| `brd-authoring.md` | How a BRD is structured, and how this project's BRD was built (Arabic body; English metadata block) |
| `runbook-index.md` | The seven SAD-named operating guides and their true status (**0 of 7 written**) |
| `agent-environment.md` | How the repository-local OpenCode V2 environment is configured and operated |
| `agent-evaluation.md` | The manual, repeatable agent-quality evaluation suite |

### `standards/`

| File | Rule |
|---|---|
| `terminology.md` | Single canonical vocabulary: evidence labels, capability states, lanes/states, issue and decision states, severity |
| `evidence-standard.md` | How evidence is recorded (command + observed result + date + commit/tree), ENF-01, where evidence lives |
| `identifier-conventions.md` | Which prefix belongs to which plan, that IDs are never renumbered, and the recorded `CI-01` collision |
| `naming-conventions.md` | File naming for records, audits, ADRs, phase specs and the four component records |

## Why `policies/`

The former `guidelines/` and `checklists/` folders were merged into `policies/`. Both answered the same question —
*what is the agreed practice, and what must hold before we sign?* — and keeping them apart made a reader check two
indexes to find one rule. The documents themselves moved unchanged; only their folder changed.

## What is deliberately **not** here

- **No documentation-validation automation, CI check, script or link-checker.** This was an explicit constraint of
  the reorganization: the gates in `policies/` are applied manually, and the one documentation gate that does exist
  (`cargo xtask check-doc`) belongs to the SAD, not to this tree. Component acceptance is evidence-based and needs no
  owner signature per component (owner decision 2026-12-20,
  `docs/where_we_are/others/decisions/component-acceptance-2026-12-20.md`); see
  `docs/how_to_build/policies/component-acceptance.md`.
- **The OpenCode agent-config checker is not a documentation gate.** `legacy/ts-kernel/tools/ci/check-agent-config.mjs`
  (`npm run check:agent-config` from `legacy/ts-kernel`) is separate: it validates the agent runtime configuration,
  its references and required canonical file presence statically only. It does not validate document prose or links
  and does not prove model behaviour, runtime permission enforcement or application correctness.
- **No invented process gates.** These workflows describe practice that already exists in `AGENTS.md`, the plans'
  execution protocol and the policies in this tree. Where a workflow adds nothing to those sources it links to them
  instead of restating them.

## Changing this tree

Adding, moving, merging or retiring a document here follows
`docs/how_to_build/workflows/documentation-change.md`; the review gate is
`docs/how_to_build/policies/documentation-review.md` and the reasoning is
`docs/how_to_build/policies/documentation-handling.md`.
