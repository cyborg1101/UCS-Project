# `what_to_build/` — Authoritative product definition and plans

This domain owns **what the system must do, how it must be shaped, and in what order it is built**.
Nothing here records whether work is done; that belongs in `../where_we_are/`.

| Path | Document | Document-level status |
|---|---|---|
| `BRD/BRD.md` | Business Requirements Document v1.0 | **Approved** (signed 2026-09-28) |
| `BRD/resources/` | Original MD/TXT requirement sources with provenance | Source material, not authority |
| `SAD/SAD_v3.2.md` | System Architecture Document v3.2 | **Approved** (SAD §0.1; owner commit `e9fd30d`, 2026-12-16) — binding target |
| `SAD/historical/SAD_v2-1.md` | SAD v2.1 | **Superseded / historical** |
| `SAD/resources/` | Function-layer classification and all-functions-by-module analysis | Supporting analysis |
| `General_plans/rising_up/rising_up.md` | General plan MIP-BL v2.0 (scope, phases `P0`/`PF`/`P1..P8`, sequencing, conflicts `CF-01..CF-15`) | **Approved** — `SIG-MIP` signed 2026-12-24 (owner signature at the end of the document) |
| `General_plans/rising_up/MVP_Implementation_Plan.md` | Older general plan (decisions D-1..D-10, amendment log) | **Superseded — not approved** (owner decision 2026-12-24); historical record only |
| `Mini_plans/phase-0-kernel/plan.md` | Phase 0 kernel TDD plan | Execution plan for Phase 0 (Phase 0 closed 2026-12-16; plan body not edited) |
| `Mini_plans/phase-0-remediation/plan.md` | Phase 0 migration/remediation plan v1.1 | **Accepted execution plan** (owner activation 2026-12-04) |
| `Mini_plans/phase-pf-platform-foundations/plan.md` | Platform Foundations (`PF`) execution plan + TDD technical plan (`EP-PF` / `TTP-PF` v1.5) | **Approved** — `SIG-EP-PF` signed 2026-12-19 (on the owner's behalf under explicit owner instruction); all entry conditions `EN-01..EN-07` met; `EN-04` written Phase 1 scope decision in `docs/where_we_are/others/decisions/phase1-scope-decision-2026-12-19.md` |

## Layout

```text
what_to_build/
├── BRD/                    # business requirements + source resources
├── SAD/                    # target architecture (+ historical/ + resources/)
├── General_plans/
│   └── rising_up/          # the accepted general plan rising_up.md (+ superseded MVP plan), and only here
└── Mini_plans/             # one folder per phase of the general plan
    ├── phase-0-kernel/plan.md
    ├── phase-0-remediation/plan.md
    └── phase-pf-platform-foundations/plan.md
```

`General_plans/` holds nothing except `rising_up/`. The plan files that used to sit directly under
`General_plans/` were moved into `rising_up/` without content change; the old names are gone from this
tree and are recorded in
`../where_we_are/others/engineering_records/reorganizations/docs-restructuring-2026-12-12.md`.

## The rule that governs this whole directory

> **Placement is not approval.** A document living in `what_to_build/` means only that it is a
> definition or a plan. Its approval state is read from the document's own control block, never from
> its folder.

Consequences, applied without exception in this reorganization:

- `SAD_v3.2.md` was *Draft for Approval* when this tree was reorganized (2026-12-10); moving it did not
  change that. The owner approved it on 2026-12-16 (commit `e9fd30d`; SAD §0.1 `Status: Approved`), and
  this index now says so. The statement above is kept as the record of the reorganization rule: a
  document's status comes from the document, never from its folder.
- `SAD_v2-1.md` keeps its full body and is labelled *historical/superseded* only by its location and
  `SAD/README.md`. Its content was not rewritten.
- `rising_up.md` carries the approved status and the owner's `SIG-MIP` signature of 2026-12-24 inside
  the document. `MVP_Implementation_Plan.md` is superseded and not approved (owner decision
  2026-12-24); it and both Phase 0 plans keep their own authority notices and status lines verbatim,
  including the BAS-03 banner that points at SAD v3.2.

## Two plan levels

| Level | ID scheme used | Documents |
|---|---|---|
| General plan | `MIP` (scope, phases, sequence) | `General_plans/rising_up/rising_up.md` |
| Mini plans | `P0-KERNEL`, `P0-REMED`, `PF` (`EP-PF`/`TTP-PF`) (phases of the general plan) | `Mini_plans/*/plan.md` |

Task/component identifiers are **inherited, never renumbered**: `K-01..K-15` belong to the kernel
plan; `DB-01..DB-08`, `CON-01..CON-04`, `CI-01..CI-03`, `DOC-01..DOC-05`, `ENF-01..ENF-02`,
`MP-01..MP-10`, `DEC-01..DEC-17`, `BAS-01..BAS-05`, `EC-01..EC-26`, `NI-01..NI-15` belong to the
remediation plan. `PF-T00..PF-T27`, `DEC-PF-01..DEC-PF-16`, `XC-PF-01..XC-PF-15`, `CF-PF-01..CF-PF-13`,
`PFP-01..PFP-09`, `IN-01..IN-22`, `OUT-01..OUT-11`, `EN-01..EN-07`, `R-PF-01..R-PF-15` belong to the PF
phase plan (consolidated in its Appendix C).

**Known identifier collision (recorded, not resolved here):** the Master Remediation Tracker also
uses `CI-01..CI-06` for *review issues* (e.g. "CI-01 — RLS gate does not cover every table"), which
are different units from the remediation-plan *tasks* `CI-01..CI-03` (pipelines). Both numbering
schemes are pre-existing and load-bearing, so neither was changed; the distinction is stated in
`../where_we_are/remediation/Issues_tree.md` and is an owner decision.

## What belongs here, and what does not

**Belongs:** requirements, architecture, scope decisions, plans, and supporting analysis that defines
or constrains the target system.

**Does not belong:** execution logs, task reports, audits, issue status, acceptance evidence
(→ `where_we_are/`); reusable procedure, templates, checklists (→ `how_to_build/`).

If a document is a *plan about how to fix the current state* it is still a plan and lives here, with
its execution record in `where_we_are/`.

## Related

- Ownership map and document classes: `../README.md`
- Current status, evidence and open issues: `../where_we_are/README.md`
- Method and templates for producing these documents: `../how_to_build/README.md` (workflows,
  templates, standards, policies)
- Machine-readable traceability (kept at its consumer path): `../traceability.json`
