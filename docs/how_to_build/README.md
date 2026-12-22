# `how_to_build/` — reusable method

Everything here is **reusable across components**: procedure, templates, rules and policy. Nothing here
defines product scope and nothing here records status. If a document is only true of one component, it
belongs in `../where_we_are/`, not here.

| Folder | Holds | Use it when |
|---|---|---|
| `workflows/` | Repeatable multi-step sequences | You are starting, reviewing, accepting, handing off or closing work |
| `templates/` | Blank, copyable record structures | You are creating a record (component, issue, audit, plan, ADR) |
| `standards/` | Enforceable project conventions | You need the one rule, not advice |
| `policies/` | Recommended practice, explanation, and acceptance/review gates | You need the reasoning, or you are checking a gate |

## Contents

### `workflows/`

| File | Sequence |
|---|---|
| `start-work.md` | Pick an issue/component → confirm scope → claim the lane → record it |
| `component-lifecycle.md` | `in_building` → acceptance → `what_is_built` → `edit_log` |
| `review-and-acceptance.md` | Evidence review, acceptance criteria, what "accepted" may claim |
| `issue-handling.md` | New issue → ID → Master Tracker → component `Issues.md` → `Issues_tree.md` |
| `handoff.md` | The specialist handoff contract (mirrors `.opencode/context/handoff-protocol.md`) |
| `documentation-change.md` | Adding / moving / retiring a document in this tree |

### `templates/`

| File | Instantiate as |
|---|---|
| `component-properties.md` | `<component>/properties.md` |
| `component-execution-log.md` | `<component>/execution_log.md` |
| `component-issues.md` | `<component>/Issues.md` |
| `component-edit-log.md` | `<component>/edit_log.md` |
| `issues-tree.md` | `where_we_are/remediation/Issues_tree.md` |
| `audit-report.md` | `where_we_are/others/audits/<scope>-audit-YYYY-MM-DD.md` |
| `work-item.md` | A dated task report; place it in the owning component's `reports/` |
| `adr-template.md` | An ADR file (SAD §26.2 structure) |
| `plan.md` | A mini plan under `what_to_build/Mini_plans/<phase>/plan.md` |
| `migration-report.md` | A documented documentation/data migration |

### `policies/`

Recommended practice, explanation, and the acceptance/review gates:

| File | Explains / gates |
|---|---|
| `adr-process.md` | ADR index, numbering rules, consumed numbers (filename discrepancy resolved 2026-12-21) |
| `brd-authoring.md` | How a BRD is structured, and how this project's BRD was built |
| `documentation-handling.md` | Canonical-home rule, duplicate policy, historical-record labelling |
| `runbook-index.md` | The seven SAD-named operating guides and their true status (**0 of 7 written**) |
| `agent-environment.md` | How the repository-local OpenCode environment is configured and operated |
| `agent-evaluation.md` | The manual, repeatable agent-quality evaluation suite |
| `component-acceptance.md` | Gate: accepting a component into `what_is_built/` |
| `issue-closure.md` | Gate: closing a Master Tracker row |
| `documentation-review.md` | Gate: reviewing a documentation change |

### `standards/`

| File | Rule |
|---|---|
| `evidence-standard.md` | `PASS` / `FAIL` / `BLOCKED` / `NOT RUN`; specified vs implemented vs tested vs verified |
| `identifier-conventions.md` | Which prefix belongs to which plan, and that IDs are never renumbered |
| `naming-conventions.md` | File naming for records, audits, ADRs, phase specs |

## Why `policies/`

The former `guidelines/` and `checklists/` folders were merged into `policies/`. Both answered the same
question — *what is the agreed practice, and what must hold before we sign?* — and keeping them apart
made a reader check two indexes to find one rule. The documents themselves moved unchanged; only their
folder changed.

## What is deliberately **not** here

- **No documentation-validation automation, CI check, script or link-checker.** This was an explicit
  constraint of the reorganization: the gates in `policies/` are applied manually, and the one
  documentation gate that does exist (`cargo xtask check-doc`) belongs to the SAD, not to this tree.
  Component acceptance is evidence-based and needs no owner signature per component (owner decision
  2026-12-20); see `policies/component-acceptance.md`.
- **No invented process gates.** These workflows describe practice that already exists in `AGENTS.md`,
  `.opencode/context/handoff-protocol.md` and the remediation plan's execution protocol. Where a
  workflow adds nothing to those sources it links to them instead of restating them.
