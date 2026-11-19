# UCS Documentation Guide

This directory holds the project's requirements, architecture, plans, engineering evidence and remediation records. It is a navigation and governance aid. It does not replace the referenced documents, source code, migrations or tests.

## Directory layout

| Path | Role |
|---|---|
| `docs/BRD Document/` | Approved business requirements, user behavior and functional acceptance criteria. Contains `BRD.md`, the BRD writing guide and original resource material. |
| `docs/SAD Document/HLD/` | Approved target architecture (`SAD_v2-1.md`): module boundaries, contracts and architecture decisions. `docs/SAD Document/Resource/` keeps supporting architecture material. |
| `docs/Implementation Plan/` | Approved MVP scope/sequencing and Phase 0 execution plan. |
| `docs/engineering/` | Engineering execution records: environment guides, ADRs, technical verification/hardening reports and implementation evidence. |
| `docs/remediation/` | Project issue management: the central Master Remediation Tracker, independent audit reports and phase-specific technical specifications. |
| `docs/traceability.json` | Machine-readable requirement-to-implementation-to-test traceability, consumed by `check:traceability`. |

## Authoritative source by question

| Question | Source |
|---|---|
| What must the system do? | `docs/BRD Document/BRD.md` |
| How must the architecture be shaped? | `docs/SAD Document/HLD/SAD_v2-1.md` |
| What is in the accepted MVP, and in what order do we deliver it? | `docs/Implementation Plan/MVP_Implementation_Plan.md` |
| How is Phase 0 executed? | `docs/Implementation Plan/Phase0_Kernel_TDD_Plan.md` |
| What is the recorded status of a project issue? | `docs/remediation/MASTER_REMEDIATION_TRACKER.md` |
| What did an independent audit find, and when? | `docs/remediation/audits/` |
| What are the detailed Phase 0 technical issue specifications? | `docs/remediation/phase0/issues.md` |
| What actually happens in the implementation? | Source, migrations, tests and observed command output |
| What engineering work was performed and verified? | `docs/engineering/` |

The Master Remediation Tracker is the single central status record for project issues across all phases. It is not a Phase 0-only tracker and does not create a substitute for the BRD, SAD or implementation plans.

## Document classes

- **Authoritative requirements/architecture/scope:** BRD, SAD and implementation plans. Use them to decide what is required and what is in scope.
- **Execution plans:** accepted sequencing and test-first acceptance criteria. A plan describes intended work, not proof of delivery.
- **Engineering reports:** dated records of executed work, commands and observed results. They are evidence about a point in time, not a substitute for re-running checks.
- **Audit reports:** independent findings and recommendations. Preserve each audit as a dated historical record; do not rewrite it into a tracker.
- **Remediation records:** the Master Tracker plus phase-specific specifications. Tracker status is a recorded state, not automatic proof that a defect is fixed.
- **Historical/resource material:** supporting source material retained for provenance. It may reference superseded paths or decisions.

## Document status versus implementation status

A document, file or tracker row existing does not prove a feature is implemented or an issue is fixed. Keep these states separate:

- **Specified:** appears in an authoritative requirement, design or plan.
- **Implemented:** corresponding source/schema/config exists.
- **Tested:** a meaningful test exercises the behavior.
- **Verified:** the relevant check was run and its result observed.
- **Released:** deployment/release evidence exists.

Only source, migrations, tests and observed command output establish implementation evidence.

## Adding documents

1. Put each document in the directory that owns its purpose; do not duplicate the same reference in multiple places.
2. Do not create empty placeholder documents to make the tree look complete.
3. Add a new authoritative source only from an owner-approved decision; record the decision and its date.
4. Add a new issue to the existing Master Tracker, never to a new per-phase tracker.
5. Add an independent review under `docs/remediation/audits/` with its review date preserved.
6. Add a phase-specific technical specification under `docs/remediation/<phase>/` only when the phase needs detailed issue specifications.
7. Add engineering execution evidence under `docs/engineering/`.
8. Update `docs/traceability.json` only from verified requirement/test mappings, and update the relevant context maps when paths change.
9. Do not edit an applied migration, weaken a test or alter a historical audit to make status look better.

## Naming conventions

- Use lowercase `kebab-case` for new engineering/remediation filenames, except where an established domain name is already in use.
- Date-stamped reviews: `review-YYYY-MM-DD.md` or `<scope>-audit-YYYY-MM-DD.md`.
- ADRs: `adr-NNNN-<topic>.md`.
- Phase specifications: `docs/remediation/<phase>/issues.md` (or a clearly phase-scoped technical specification).
- Keep the existing names of authoritative documents (`BRD.md`, `SAD_v2-1.md`, `MVP_Implementation_Plan.md`, `Phase0_Kernel_TDD_Plan.md`).

## Plans, reports and audits are different

- An **implementation plan** states intended scope, sequence and acceptance criteria.
- An **engineering report** states what was executed, the exact commands and the observed results.
- An **audit report** states independent findings at a date and is preserved as history.
- A **remediation tracker** states the current recorded status of each issue and links to evidence; it does not replace any of the above.

## Conflict rule

If authoritative sources conflict on behavior, scope, security, data ownership or architecture, stop and request an owner decision. Do not resolve the conflict by shrinking or expanding MVP scope, and do not treat a newer report as authority over an approved requirement unless the owner has recorded that decision.
