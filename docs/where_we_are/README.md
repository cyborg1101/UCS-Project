# `where_we_are/` — current state and evidence

This domain answers **where are we, and what proves it**. It holds status, execution records, evidence,
audits and decision records — never definitions or plans.

## Status in one line

**Phase 0 is closed (`G0-EXIT` opened 2026-12-16); `PF` is approved and executing (`SIG-EP-PF` signed
2026-12-19).** Verified PF status as of 2026-12-22 (partial — `PF-M0`/`PF-M1` are **not** complete):
`PF-T00` record in `others/engineering_records/phase-pf/pf-entry-report.md`; `PF-T23`/`PF-T01` records
in `others/engineering_records/spikes/SP-01.md`, `spikes/SP-08.md`,
`others/engineering_records/phase-pf/parity-matrix.md` and `legacy-test-count.txt`; `PF-T02`
**partially delivered** — only `TK-05` injected clock in `ums-test-kit`, the shared `ums-migrate`,
nextest profiles, five test-group READMEs and arch rules (`TK-01..04`, `TK-06` not implemented;
`others/engineering_records/phase-pf/pf-t02-progress-2026-12-22.md`); `PF-T03`/`PF-M1` **partially
delivered** — `ums-problem` implemented and tested (`PRB-01..PRB-05`,
`others/engineering_records/phase-pf/pf-t03-progress-2026-12-20.md`), `ums-test-kit` partial,
`ums-config` and `ums-observability` remain 14-line skeletons. See
`others/engineering_records/phase-0/g0-exit-report.md`,
`what_is_built/rising_up/phase-0-remediation/properties.md`,
`../what_to_build/Mini_plans/phase-pf-platform-foundations/plan.md` v1.5 and
`others/decisions/phase1-scope-decision-2026-12-19.md`.

On 2026-12-20 the owner accepted all records that were still in `in_building/` and moved them to
`what_is_built/` (`others/decisions/component-acceptance-2026-12-20.md`). The `in_building/` directory
does not exist (removed after the 2026-12-20 acceptance/move; no active tracked component). New
tracked components follow `../how_to_build/workflows/component-lifecycle.md`.

## Layout

```text
where_we_are/
├── what_is_built/
│   └── rising_up/
│       ├── phase-0-kernel/                  # plan-level four-file record
│       │   └── {properties.md, execution_log.md, Issues.md, edit_log.md}
│       └── phase-0-remediation/             # plan-level record + completed component folders
│           ├── {properties.md, execution_log.md, Issues.md, edit_log.md, plan-reference.md}
│           ├── ci-01/{…, reports/}
│           ├── ci-02/{…, reports/}
│           ├── ci-03/{…, reports/}
│           ├── con-03/{…, reports/}
│           ├── con-04/{…, reports/}
│           ├── db-01/{…, reports/}
│           ├── db-05/{…, reports/}
│           └── enf-02/{…, reports/}
├── in_building/                             # absent — no active tracked component as of 2026-12-22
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
Completed Components chain: `rising_up` is the accepted general plan, `phase-0-remediation` /
`phase-0-kernel` are the mini plans, and the component folders are the completed units. The
mini-plan's own work record lives at the mini-plan folder root (`what_is_built/rising_up/
<mini-plan>/properties.md` etc.), beside its completed component folders.

## The two status lanes (exactly one per tracked component)

| Lane | Component | ID | Status | Record |
|---|---|---|---|---|
| `what_is_built/` | CI pipeline — stages 1–8 | `CI-01` | **accepted** (run `48109686742`) | `what_is_built/rising_up/phase-0-remediation/ci-01/` |
| `what_is_built/` | Nightly pipeline + stage 7 | `CI-02` | **accepted** (Nightly `49907982584`) | `what_is_built/rising_up/phase-0-remediation/ci-02/` |
| `what_is_built/` | Declared-not-implemented pipelines (NI-15) | `CI-03` | **accepted** (runs `49884455963`, `49884512360`, `49884519718`) | `what_is_built/rising_up/phase-0-remediation/ci-03/` |
| `what_is_built/` | Role/policy inventory vs SAD §12.2 | `DB-01` | **accepted** | `what_is_built/rising_up/phase-0-remediation/db-01/` |
| `what_is_built/` | Database parity report (EC-16) | `DB-05` | **accepted** | `what_is_built/rising_up/phase-0-remediation/db-05/` |
| `what_is_built/` | Cross-language test vectors + Rust runner | `CON-03` | **accepted** (Rust leg) | `what_is_built/rising_up/phase-0-remediation/con-03/` |
| `what_is_built/` | Generated snapshots + drift detection | `CON-04` | **accepted** | `what_is_built/rising_up/phase-0-remediation/con-04/` |
| `what_is_built/` | Legacy isolation gate | `ENF-02` | **accepted** (green in CI `49903950133`, `49906124242`, Nightly `49907982584`) | `what_is_built/rising_up/phase-0-remediation/enf-02/` |
| `what_is_built/` | Phase 0 kernel plan (K-01..K-15) | `phase-0-kernel` | **accepted** 2026-12-20 | `what_is_built/rising_up/phase-0-kernel/` |
| `what_is_built/` | Phase 0 migration/remediation (M0..M8) | `phase-0-remediation` | **accepted** 2026-12-20 (`G0-EXIT` opened 2026-12-16) | `what_is_built/rising_up/phase-0-remediation/` |

Unresolved issues, blockers first: **`remediation/Issues_tree.md`**.

### Acceptance basis

Owner decision `others/decisions/component-acceptance-2026-12-20.md` accepted all records that were
in `in_building/` and moved them to `what_is_built/`; Q1 (below) was resolved the same day. The
four-file records for `ci-02`, `ci-03` and `enf-02` were instantiated on 2026-12-20 from the
recorded reports (`reports/*.md`) and `g0-exit-report.md` — not from new claims; the reports are
preserved unchanged. Other plan tasks (DB-02/03/04/06/07/08, CON-01/02, DOC-01/02/03, ENF-01, WEB-*,
MOB-*) remain recorded in their task reports — component reports moved on 2026-12-20 to
`what_is_built/rising_up/phase-0-remediation/<component>/reports/`, `m5-exit-audit.md` is at
`remediation/reports/`, and `g0-exit-report.md` is under `others/engineering_records/phase-0/`; they
are covered by the `G0-EXIT` EC matrix and were not given separate component folders.

## Supporting state areas (not status lanes)

| Path | Holds |
|---|---|
| `remediation/MASTER_REMEDIATION_TRACKER.md` | The single central issue-status record: 48 review issues (`SEC/API/MSG/AUD/KRN/MIG/CI/REPO/TST`), all `OPEN` |
| `remediation/Issues_tree.md` | Index of unresolved issues, blockers first; links to the owning record. Not a second tracker |
| `remediation/phase0/issues.md` | Technical specifications `ISSUE-001..028` (detail, not status) |
| `remediation/legacy-issue-register.md` | Dated 2026-12-04 reconciliation of those 28 (history) |
| `remediation/reports/` | Cross-component review reports produced by a remediation step (currently `m5-exit-audit.md`, which spans `CON-01..CON-04`) |
| `others/audits/review-2026-11-18.md` | Independent review, preserved with its date |
| `others/audits/مراجعة-SSD.txt` | SSD review note preserved as received; provenance date not established (`others/audits/README.md`) |
| `others/decisions/phase0-decisions-log.md` | Governance ledger `DEC-01..DEC-17` all `APPROVED` (2026-12-04/16/18); none `PENDING-CONFIRM` |
| `others/decisions/pf-decisions-log.md` | PF owner decisions (`EN-02`/`EN-03`, `DEC-11`, `DEC-PF-01..16`, `CR-02`, …) |
| `others/decisions/phase1-scope-decision-2026-12-19.md` | Written Phase 1 scope decision (`AD-01`; `EN-04`) |
| `others/decisions/component-acceptance-2026-12-20.md` | Owner acceptance of all `in_building` records; per-component signature removed (Q1) |
| `others/decisions/adr/` | `adr-0001-timer-recurrence-semantics.md` (pre-existing engineering ADR, **approved 2026-12-18**, Option A replay-all) and 14 PF ADR files `ADR-39..ADR-52` (written 2026-12-21) |
| `others/engineering_records/phase-0/` | Only `g0-exit-report.md` and `phase0-hardening-and-repository-hygiene-report.md`; component reports moved on 2026-12-20 to `what_is_built/rising_up/phase-0-remediation/<component>/reports/` |
| `others/engineering_records/spikes/` | `SP-01.md` (PgBouncer per-user `pool_size`) and `SP-08.md` (OpenAPI client-generation spike) |
| `others/engineering_records/security/rls-threat-model.md` | RLS / tenant-context threat assessment |
| `others/engineering_records/agent-environment/` | Dated agent-environment change log |
| `others/engineering_records/reorganizations/` | Prior reorg reports, the 2026-12-10 and 2026-12-12 restructure reports, the 2026-12-20 lane move, and preserved legacy index READMEs |
| `others/evidence/phase-0/baseline/` | Frozen DB snapshot with `SHA256SUMS` (immutable) |
| `others/evidence/handoff/UCS_Project_Handoff_Brief.md` | Dated architecture handoff brief |

`others/` is a container, not a status lane: it groups the record families that are neither an accepted
component nor an active one (`audits/`, `decisions/`, `engineering_records/`, `evidence/`). Each child
keeps its own `README.md`.

## Reading rules

1. **A file existing is not a feature working.** Status is a label with evidence, per
   `../how_to_build/standards/evidence-standard.md`.
2. **Records are dated.** Re-run a check before relying on an old result. The 2026-12-20 move and
   acceptance did not re-execute any check.
3. **Audits are immutable.** Reconciliation goes in the tracker or a new dated record, never an edit to
   an audit's findings.
4. **Historical records keep old paths.** A record that says `../what_to_build/SAD` or
   `in_building/phase-0-remediation/` was true when it was written; the path history is in
   `others/engineering_records/reorganizations/` (`docs-restructuring-2026-12-10.md`,
   `docs-restructuring-2026-12-12.md` and `docs-restructuring-2026-12-20.md`).

## Ambiguities resolved in the 2026-12-12 restructure (history; see 2026-12-20 for later changes)

| # | Ambiguity | Resolution taken |
|---|---|---|
| A1 | The target shape shows `what_is_built/rising_up/[Mini Plan]/[Completed Components]/` but shows `in_building/[Active Components]/` **without** a `rising_up/` level | 2026-12-12: `what_is_built/` got the three-level chain; `in_building/` left flat. **2026-12-20:** `in_building/` does not exist (no active component); moved records went into the `what_is_built/rising_up/<mini-plan>/` chain |
| A2 | `in_building/[Active Components]/` implies a four-file record per active component, but the repository only had **plan-level** four-file records plus three component *reports* | 2026-12-12: plan-level records kept four files; `ci-02`, `ci-03`, `enf-02` had only `reports/` and no `properties.md` was fabricated. **2026-12-20:** four-file records were instantiated for them from the recorded reports at acceptance |
| A3 | `remediation/reports/` "organized by component" — but `m5-exit-audit.md` is the only report and it spans `CON-01..CON-04` | It stays once at `remediation/reports/m5-exit-audit.md` rather than being copied into four folders. Per-component reports live in `what_is_built/…/<component>/reports/` |
| A4 | `con-03` and `con-04` have four records but no standalone report file | `reports/README.md` was added to each stating that no separate report exists and pointing at `execution_log.md` and `remediation/reports/m5-exit-audit.md` — so an empty folder is never mistaken for a lost file |
| A5 | The shape asks to *eliminate* the old `General_plans` contents by moving them into `rising_up/` | Done: `General_plans/` now contains only `rising_up/`, which holds `MVP_Implementation_Plan.md` and the plan index. `Mini_plans/` stayed a sibling of `General_plans/` (kebab-case phase folders), matching the drawn shape. **2026-12-24:** the folder also holds the accepted general plan `rising_up.md` (MIP-BL v2.0, `SIG-MIP` signed 2026-12-24); `MVP_Implementation_Plan.md` is superseded and not approved (`others/decisions/sig-mip-and-general-plan-2026-12-24.md`) |

## Owner decisions still open

| # | Question | Where it bites |
|---|---|---|
| Q1 | ~~Is documentation-only acceptance enough for tasks with plan-level evidence … or does each need a separate acceptance decision?~~ | **Resolved 2026-12-20:** recorded criterion evidence is sufficient; per-component owner signature/acceptance decision is not required (`others/decisions/component-acceptance-2026-12-20.md`; `../how_to_build/policies/component-acceptance.md` amended) |
| Q2 | Does `remediation/legacy-issue-register.md` hold issue state/evidence not in the Master Tracker? | Whether it stays a historical snapshot or feeds tracker rows |
| Q3 | Which BRD resource variant is authoritative where MD/TXT differ? | `../what_to_build/BRD/README.md` provenance table |
| Q4 | Is `How to write BRD.txt` (now `how_to_build/policies/brd-authoring.md`) still a live standard? | Whether it stays guidance or becomes a historical record |
| Q5 | Is `Migration_Remediation_Plan_Phase0.md` a canonical mini plan or a work plan? (historical filename; the plan now lives at `../what_to_build/Mini_plans/phase-0-remediation/plan.md`) | **Resolved as a canonical mini plan**; its work record is separate. Confirm or reverse. |

## Related

- Ownership map and document classes: `../README.md`
- What must be built and in what order: `../what_to_build/README.md`
- How to do the work and record it: `../how_to_build/README.md`
- Path history for this tree: `others/engineering_records/reorganizations/docs-restructuring-2026-12-12.md`
  and `docs-restructuring-2026-12-20.md`
