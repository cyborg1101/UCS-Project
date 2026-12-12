# `General_plans/rising_up/` — accepted MVP scope, decisions and sequencing

| Document | Role |
|---|---|
| `MVP_Implementation_Plan.md` | The accepted MVP scope, the owner's decisions D-1..D-10, the delivery sequence and the amendment history. |
| `README.md` (this file) | Index and reading rules for the general plan. |

## Status (read from the document, not invented here)

- **Scope and D-1..D-10:** accepted by the Product Owner (Amendment 2) and unchanged. Amendment 3
  changed the *method of execution* (full-stack vertical slices) and the sequence, **not** the scope,
  at the owner's request.
- **Items marked `[مقترح]` (proposed) or `[مفتوح]` (open)** are **not** accepted. They do not
  authorise a new dependency or technology on their own.
- **Authority notice (BAS-03, 2026-12-04):** the document was written when it cited SAD v2.1 as
  binding. The binding architecture is now `../../SAD/SAD_v3.2.md`; v2.1 is historical. The banner
  states this and the content below it was left intact.
- Nothing in this plan is proof of implementation. A plan describes intended work.

## What this document is authoritative for

| Question | Answer source |
|---|---|
| Is this feature in the accepted MVP? | §3 (scope) and the §2 decision table |
| In what order is it delivered? | §5 (phases), §9 (timing) |
| What did the owner decide, and when? | §2 (D-1..D-10) and the amendment log at the top |
| What is still open / proposed? | Items tagged `[مفتوح]` / `[مقترح]`, §11 |

## What it is **not** authoritative for

- Overall remediation/migration execution detail → `../../Mini_plans/phase-0-remediation/plan.md`
- Phase 0 kernel task-level detail → `../../Mini_plans/phase-0-kernel/plan.md`
- Business behaviour and acceptance criteria → `../../BRD/BRD.md`
- Architecture shape → `../../SAD/SAD_v3.2.md`
- Whether a component is built → `../../../where_we_are/README.md`

## Relationship to the mini plans

```text
General_plans/rising_up/MVP_Implementation_Plan.md   # scope, decisions, phase sequence
        │
        ├── Mini_plans/phase-0-kernel/plan.md        # Phase 0 kernel, TDD, K-01..K-15
        └── Mini_plans/phase-0-remediation/plan.md   # Phase 0 migration/remediation, M0..M8
```

The two Phase 0 plans are companions, not duplicates: the kernel plan defines the kernel's test-first
acceptance detail; the remediation plan defines the migration of the repository onto SAD v3.2 and the
gates that enforce it. Each links to the other; neither is a copy.

## Changing this plan

An accepted-scope change is an owner act. Record the decision and its date in the document's own
amendment log, and note it in `../../../where_we_are/others/decisions/`. Do not shrink or expand scope by
editing a plan to match what was built.
