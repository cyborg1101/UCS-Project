# phase-0-remediation — Phase 0 migration/remediation plan work record (M0..M8)

| Field | Value |
|---|---|
| Component ID | `phase-0-remediation` |
| Name | Phase 0 migration/remediation plan — work record |
| Parent General plan | `what_to_build/General_plans/rising_up/MVP_Implementation_Plan.md` |
| Parent Mini plan | `what_to_build/Mini_plans/phase-0-remediation/plan.md` §6 (M0..M8), §7 (task tables), §8 (EC matrix) |
| Status lane | `what_is_built` |
| Status | `accepted` — `G0-EXIT` opened 2026-12-16 (GAT-01 signed); DEC-07/08/09/10/12/13 approved; no `PENDING-CONFIRM` decisions remain; accepted and moved 2026-12-20 |
| Owner | Product Owner (plan execution protocol §0) |

## Purpose

Hold the **execution record** for the accepted Phase 0 migration/remediation plan: the dated
chronology, the milestone state and which exit criteria are settled. The plan itself stays in
`what_to_build/`; this record is the other half of the split that keeps "what we intend" separate from
"what we observed".

## Scope and boundaries

- **In scope:** the chronological execution log (§1–§22), and the milestone/exit-criteria state it
  records.
- **Out of scope:** restating the task reports that have their own file — single-component reports
  under `<component>/reports/` in this folder, cross-component reports under
  `../../../remediation/reports/`, and the `G0-EXIT` report at
  `../../../others/engineering_records/phase-0/g0-exit-report.md`; the log links to them. It does not
  own the task text — the plan does. It does not own individual issue status — the Master Tracker
  does.

## Files

| File | Content |
|---|---|
| `execution_log.md` | The original Phase 0 execution log, **moved unchanged** from `docs/where_we_are/in_building/phase-0-remediation/execution_log.md` (1,189 lines, §1–§20). Chronology, commands and observed results are intact; only the path changed. |
| `Issues.md` | Deliberately empty of issue records — see the note in that file. Exit-criteria state is indexed in `../../../remediation/Issues_tree.md`. |
| `edit_log.md` | Record creation, the relocation note, and the 2026-12-20 acceptance/move. |
| `plan-reference.md` | Why the plan and its work record sit in different domains, and how to read them together. |

## Milestone state (transcribed from the log's own §12–§20, updated 2026-12-16)

| Milestone | Recorded state | Evidence in the log |
|---|---|---|
| M0 — governance and decision log | Decisions DEC-07/08/09/10/12/13 `APPROVED` 2026-12-16; no `PENDING-CONFIRM` remains; approval signatures recorded | §1–§3, §22–§23 |
| M1 — current-state repair | BAS-01 root cause fixed (test defect, not consumer); BAS-03 authority banners | §1, §2 |
| M2 — legacy quarantine and root layout | REP-01..REP-04 executed; legacy moved to `legacy/ts-kernel/` | §7 |
| M3 — Rust workspace, gates, environment | RST-01..RST-11 delivered; `check-runtime` (DR-A6/A7) + negative proofs; SP-01 measured (PgBouncer 1.23.1 per-user pool_size enforced); `just dev-up` green on clean checkout (Nightly `49906123819`) | §8–§11, §21; `spikes/SP-01.md` |
| M4 — database re-establishment | DB-01..DB-08 executed; DB-05/06/07 in the supplementary round; DB-07 a documented negative | §12–§13 |
| M5 — contracts and vectors | CON-01..CON-04 executed; acceptance recorded in the component folders of this record | `../../../remediation/reports/m5-exit-audit.md` |
| M6 — web and mobile | WEB-01..WEB-03, MOB-01..MOB-03 executed; `flutter analyze` verified in Nightly `49907982584` (pinned Flutter 3.50.3) | §14, §21 |
| M7 — CI, docs and enforcement | CI-01/CI-02/CI-03 **accepted** with run IDs; ENF-02 wired; DOC-03/EC-24 **met**; DOC-05 delivered (EC-25 met) | §15–§20, §21 |
| M8 — verification and gate | `G0-EXIT` report signed (GAT-01) and opened (GAT-02) 2026-12-16; Phase 0 closed | §21–§23 |

## Exit criteria settled at G0-EXIT (from the plan's `EC-01..EC-26`)

| Criterion | State | Why |
|---|---|---|
| EC-23 — `ci.yml` **and** `nightly.yml` green with run ids | **Met** | CI `49903950133`, `49906124242`; Nightly `49903950554`, `49906123819` (both green) |
| EC-25 — §0.8 table filled with a path and evidence per row, ADR index, runbook index | **Met** | `docs/what_to_build/SAD/sad-0.8-status.md` delivered; ADR/runbook indexes in `how_to_build/policies/` |
| EC-26 — clean-clone verification and the `G0-EXIT` report | **Met — GAT-01 signed; G0-EXIT opened; Phase 0 closed** | `g0-exit-report.md` signed by Product Owner and Architect 2026-12-16; DEC-10 approved 2026-12-16 |
| EC-11 (`search_path` clause) | **Met — DEC-13 APPROVED** | `check-sql` green with `{schema}, public, pg_temp` + one exception; DEC-13 approved 2026-12-16 |
| EC-22 (mobile half) | **Met** | `flutter analyze` ran with pinned Flutter 3.50.3 and returned `No issues found!` (`analyzed=true`) in Nightly `49907982584` job `153813414255`; DR-M1..M3 4/4 fixtures green |

## Acceptance criteria

The plan's exit gate is the whole `EC-01..EC-26` matrix, each with evidence or an explicit
«غير متحقَّق» and a reason. **Execution evidence is complete as of 2026-12-16; GAT-01 is
signed and `G0-EXIT` is opened (GAT-02) in `g0-exit-report.md`. DEC-10 (`app_sample` roles)
was `APPROVED` 2026-12-16 and no `PENDING-CONFIRM` decisions remain; Phase 0 is fully
closed. Phase 1 starts only after a separate written owner scope decision (§11.4) —
recorded 2026-12-19 (`../../../others/decisions/phase1-scope-decision-2026-12-19.md`).

## Acceptance record

| Field | Value |
|---|---|
| Component | `phase-0-remediation` |
| Accepted by | Orchestrator agent, on the owner's explicit instruction of 2026-12-20 |
| Date | 2026-12-20 |
| Commit | `9f02095a` (starting HEAD; acceptance/move recorded in the 2026-12-20 commit) |
| Criteria accepted | `EC-01..EC-26` per `g0-exit-report.md`; all rows in the matrix above |
| Criteria **not** accepted | — (carried-forward gaps are recorded in `g0-exit-report.md`) |

## Canonical plan link

- Plan: `../../../../what_to_build/Mini_plans/phase-0-remediation/plan.md`
- Decision ledger: `../../../others/decisions/phase0-decisions-log.md`
- Acceptance decision: `../../../others/decisions/component-acceptance-2026-12-20.md`
- Sibling plan record: `../phase-0-kernel/properties.md`
