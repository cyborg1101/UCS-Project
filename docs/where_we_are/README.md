# `where_we_are/` — current state and evidence

This domain answers **where are we, and what proves it**. It holds status, execution records, evidence,
audits and decision records — never definitions or plans.

## Status in one line

**Phase 0 is closed (`G0-EXIT` opened 2026-12-16); `PF` is approved to start (`SIG-EP-PF` signed
2026-12-19), with execution starting at `PF-T00`.** See
`others/engineering_records/phase-0/g0-exit-report.md`,
`in_building/phase-0-remediation/properties.md`,
`../what_to_build/Mini_plans/phase-pf-platform-foundations/plan.md` v1.5 and
`others/decisions/phase1-scope-decision-2026-12-19.md`. The layout and status-lane tables below were
written in the 2026-12-12 restructuring snapshot; where they still describe a Phase 0 component as
active or a gate as not reported, the dated records above and `g0-exit-report.md` supersede them.

## Layout

```text
where_we_are/
├── what_is_built/
│   └── rising_up/
│       └── phase-0-remediation/          # the mini plan that owns the completed components
│           ├── ci-01/{properties.md, execution_log.md, Issues.md, edit_log.md, reports/}
│           ├── db-01/{…}
│           ├── db-05/{…}
│           ├── con-03/{…}
│           └── con-04/{…}
├── in_building/
│   ├── phase-0-kernel/{properties.md, execution_log.md, Issues.md, edit_log.md}
│   ├── phase-0-remediation/{properties.md, execution_log.md, Issues.md, edit_log.md, plan-reference.md}
│   ├── ci-02/reports/ci-02.md
│   ├── ci-03/reports/ci-03.md
│   └── enf-02/reports/enf-02.md
├── remediation/
│   ├── Issues_tree.md
│   ├── reports/m5-exit-audit.md
│   ├── MASTER_REMEDIATION_TRACKER.md
│   ├── phase0/issues.md
│   └── legacy-issue-register.md
└── others/
    ├── audits/
    ├── decisions/
    ├── engineering_records/
    └── evidence/
```

The `what_is_built/rising_up/<mini-plan>/<component>/` nesting is the General Plan → Mini Plan →
Completed Components chain: `rising_up` is the accepted general plan, `phase-0-remediation` is the mini
plan beneath it, and the five component folders are the completed units. `in_building/` and
`remediation/` are flat by design — see "Ambiguities resolved" below.

## The two status lanes (exactly one per tracked component)

| Lane | Component | ID | Status | Record |
|---|---|---|---|---|
| `what_is_built/` | CI pipeline — stages 1–8 | `CI-01` | **accepted** (run `48109686742`) | `what_is_built/rising_up/phase-0-remediation/ci-01/` |
| `what_is_built/` | Role/policy inventory vs SAD §12.2 | `DB-01` | **accepted** | `what_is_built/rising_up/phase-0-remediation/db-01/` |
| `what_is_built/` | Database parity report (EC-16) | `DB-05` | **accepted** | `what_is_built/rising_up/phase-0-remediation/db-05/` |
| `what_is_built/` | Cross-language test vectors + Rust runner | `CON-03` | **accepted** (Rust leg) | `what_is_built/rising_up/phase-0-remediation/con-03/` |
| `what_is_built/` | Generated snapshots + drift detection | `CON-04` | **accepted** | `what_is_built/rising_up/phase-0-remediation/con-04/` |
| `in_building/` | Phase 0 kernel plan (K-01..K-15) | `phase-0-kernel` | **active** — K-11/K-12 open | `in_building/phase-0-kernel/` |
| `in_building/` | Phase 0 migration/remediation (M0..M8) | `phase-0-remediation` | **active** — EC-23/25/26 open | `in_building/phase-0-remediation/` |
| `in_building/` | CI workflow hardening (CI-02, CI-03) | `CI-02`, `CI-03` | **active** — report only, no acceptance decision | `in_building/ci-02/reports/ci-02.md`, `in_building/ci-03/reports/ci-03.md` |
| `in_building/` | Enforcement matrix / gates (ENF-02) | `ENF-02` | **active** — report only, no acceptance decision | `in_building/enf-02/reports/enf-02.md` |

Unresolved issues, blockers first: **`remediation/Issues_tree.md`**.

### Why five components in `what_is_built/` and nine rows above

The plan forbids creating empty folders for untracked components, and acceptance is only recorded where
evidence exists. Five components have an owner-accepted acceptance decision on record; the two plans are
active; `CI-02`, `CI-03` and `ENF-02` are executed and reported but have **no** owner-accepted
acceptance decision, so they sit in `in_building/` with their report and no four-file record.

Every other plan task (DB-02/03/04/06/07/08, CON-01/02, DOC-01/02/03, ENF-01, WEB-*, MOB-*) is
**executed and recorded in its own task report** under `others/engineering_records/phase-0/` (or is not
started at all) but has **no owner-accepted acceptance decision** on record, so it is not placed in
`what_is_built/`.

That is a deliberate, declared gap — not an omission. Closing it is owner decision Q1 below.

## Supporting state areas (not status lanes)

| Path | Holds |
|---|---|
| `remediation/MASTER_REMEDIATION_TRACKER.md` | The single central issue-status record: 48 review issues (`SEC/API/MSG/AUD/KRN/MIG/CI/REPO/TST`), all `OPEN` |
| `remediation/Issues_tree.md` | Index of unresolved issues, blockers first; links to the owning record. Not a second tracker |
| `remediation/phase0/issues.md` | Technical specifications `ISSUE-001..028` (detail, not status) |
| `remediation/legacy-issue-register.md` | Dated 2026-12-04 reconciliation of those 28 (history) |
| `remediation/reports/` | Cross-component review reports produced by a remediation step (currently `m5-exit-audit.md`, which spans `CON-01..CON-04`) |
| `others/audits/review-2026-11-18.md` | Independent review, preserved with its date |
| `others/audits/مراجعة-SSD.txt` | Dated SSD review note (8.9/10), preserved as received |
| `others/decisions/phase0-decisions-log.md` | Governance ledger `DEC-01..DEC-17`, working values `PENDING-CONFIRM` |
| `others/decisions/adr/adr-0001-timer-recurrence-semantics.md` | The only written ADR; status *proposed, awaiting owner* |
| `others/engineering_records/phase-0/` | Task reports that are **not** owned by a tracked component folder: `db-parity`, hardening report; plus the historical `ci-01/02/03`, `enf-02`, `m5-exit-audit` originals where superseded by a moved copy |
| `others/engineering_records/spikes/SP-08.md` | The OpenAPI client-generation spike |
| `others/engineering_records/security/rls-threat-model.md` | RLS / tenant-context threat assessment |
| `others/engineering_records/agent-environment/` | Dated agent-environment change log |
| `others/engineering_records/reorganizations/` | Prior reorg reports, the 2026-12-10 restructuring report, the 2026-12-12 restructure report and preserved legacy index READMEs |
| `others/evidence/phase-0/baseline/` | Frozen DB snapshot with `SHA256SUMS` (immutable) |
| `others/evidence/handoff/UCS_Project_Handoff_Brief.md` | Dated architecture handoff brief |

`others/` is a container, not a status lane: it groups the record families that are neither an accepted
component nor an active one (`audits/`, `decisions/`, `engineering_records/`, `evidence/`). Each child
keeps its own `README.md`.

## Reading rules

1. **A file existing is not a feature working.** Status is a label with evidence, per
   `../how_to_build/standards/evidence-standard.md`.
2. **Records are dated.** Re-run a check before relying on an old result. Nothing in this tree was
   re-executed on 2026-12-12; the restructuring moved files and transcribed state.
3. **Audits are immutable.** Reconciliation goes in the tracker or a new dated record, never an edit to
   an audit's findings.
4. **Historical records keep old paths.** A record that says `../what_to_build/SAD` was true when it
   was written; the path history is in
   `others/engineering_records/reorganizations/` (`docs-restructuring-2026-12-10.md` and the
   2026-12-12 restructure report).

## Ambiguities resolved in this restructure (flagged, not silently decided)

| # | Ambiguity | Resolution taken |
|---|---|---|
| A1 | The target shape shows `what_is_built/rising_up/[Mini Plan]/[Completed Components]/` but shows `in_building/[Active Components]/` **without** a `rising_up/` level | `what_is_built/` got the full three-level chain; `in_building/` was left flat, exactly as drawn. If the intent was symmetry, adding `in_building/rising_up/` is a one-command move — it was not invented here |
| A2 | `in_building/[Active Components]/` implies a four-file record per active component, but the repository only has **plan-level** four-file records plus three component *reports* | The two plan-level records (`phase-0-kernel`, `phase-0-remediation`) keep their four files at `in_building/<plan>/`. `ci-02`, `ci-03`, `enf-02` have only `reports/` because that is all that exists; no `properties.md` was fabricated for them |
| A3 | `remediation/reports/` "organized by component" — but `m5-exit-audit.md` is the only report and it spans `CON-01..CON-04` | It stays once at `remediation/reports/m5-exit-audit.md` rather than being copied into four folders. Per-component reports live in `what_is_built/…/<component>/reports/` |
| A4 | `con-03` and `con-04` have four records but no standalone report file | `reports/README.md` was added to each stating that no separate report exists and pointing at `execution_log.md` and `remediation/reports/m5-exit-audit.md` — so an empty folder is never mistaken for a lost file |
| A5 | The shape asks to *eliminate* the old `General_plans` contents by moving them into `rising_up/` | Done: `General_plans/` now contains only `rising_up/`, which holds `MVP_Implementation_Plan.md` and the plan index. `Mini_plans/` stayed a sibling of `General_plans/` (kebab-case phase folders), matching the drawn shape |

## Owner decisions still open (they do not block any move)

| # | Question | Where it bites |
|---|---|---|
| Q1 | Is documentation-only acceptance enough for tasks with plan-level evidence (DB-02..08, CON-01/02, DOC-01/02/03, ENF-01, WEB-*, MOB-*), or does each need a separate acceptance decision? | Whether more records belong in `what_is_built/` |
| Q2 | Does `remediation/legacy-issue-register.md` hold issue state/evidence not in the Master Tracker? | Whether it stays a historical snapshot or feeds tracker rows |
| Q3 | Which BRD resource variant is authoritative where MD/TXT differ? | `../what_to_build/BRD/README.md` provenance table |
| Q4 | Is `How to write BRD.txt` (now `how_to_build/policies/brd-authoring.md`) still a live standard? | Whether it stays guidance or becomes a historical record |
| Q5 | Is `Migration_Remediation_Plan_Phase0.md` a canonical mini plan or a work plan? | **Resolved as a canonical mini plan**; its work record is separate. Confirm or reverse. |

## Related

- Ownership map and document classes: `../README.md`
- What must be built and in what order: `../what_to_build/README.md`
- How to do the work and record it: `../how_to_build/README.md`
- Path history for this tree: `others/engineering_records/reorganizations/docs-restructuring-2026-12-12.md`
