# phase-0-remediation — Phase 0 migration/remediation plan work record (M0..M8)

| Field | Value |
|---|---|
| Component ID | `phase-0-remediation` |
| Name | Phase 0 migration/remediation plan — work record |
| Parent General plan | `what_to_build/General_plans/rising_up/MVP_Implementation_Plan.md` |
| Parent Mini plan | `what_to_build/Mini_plans/phase-0-remediation/plan.md` §6 (M0..M8), §7 (task tables), §8 (EC matrix) |
| Status lane | `in_building` |
| Status | `active` — plan accepted, exit gate `G0-EXIT` not reported |
| Owner | Product Owner (plan execution protocol §0) |

## Purpose

Hold the **execution record** for the accepted Phase 0 migration/remediation plan: the dated
chronology, the milestone state and which exit criteria are settled. The plan itself stays in
`what_to_build/`; this record is the other half of the split that keeps "what we intend" separate from
"what we observed".

## Scope and boundaries

- **In scope:** the chronological execution log (§1–§20), and the milestone/exit-criteria state it
  records.
- **Out of scope:** restating the task reports that have their own file under
  `../../others/engineering_records/phase-0/`; the log links to them. It does not own the task text — the plan
  does. It does not own individual issue status — the Master Tracker does.

## Files

| File | Content |
|---|---|
| `execution_log.md` | The original Phase 0 execution log, **moved unchanged** from `docs/where_we_are/in_building/phase-0-remediation/execution_log.md` (1,189 lines, §1–§20). Chronology, commands and observed results are intact; only the path changed. |
| `Issues.md` | Deliberately empty of issue records — see the note in that file. Exit-criteria gaps are indexed in `../../remediation/Issues_tree.md`. |
| `edit_log.md` | Record creation, and the one relocation note. |
| `plan-reference.md` | Why the plan and its work record sit in different domains, and how to read them together. |

## Milestone state (transcribed from the log's own §12–§20, not re-verified on 2026-12-10)

| Milestone | Recorded state | Evidence in the log |
|---|---|---|
| M0 — governance and decision log | Decisions recorded with working value `PENDING-CONFIRM` | §1–§3 |
| M1 — current-state repair | BAS-01 root cause fixed (test defect, not consumer); BAS-03 authority banners | §1, §2 |
| M2 — legacy quarantine and root layout | REP-01..REP-04 executed; legacy moved to `legacy/ts-kernel/` | §7 |
| M3 — Rust workspace, gates, environment | RST-01..RST-08; ENF-01 negative proofs 32/32; `just dev-up` blocked (no docker) | §8–§11 |
| M4 — database re-establishment | DB-01..DB-08 executed; DB-05/06/07 in the supplementary round; DB-07 a documented negative | §12–§13 |
| M5 — contracts and vectors | CON-01..CON-04 executed; acceptance recorded in `../../what_is_built/` | `../../remediation/reports/m5-exit-audit.md` |
| M6 — web and mobile | WEB-01..WEB-03, MOB-01..MOB-03 executed; `flutter analyze` unverified (no SDK) | §14 |
| M7 — CI, docs and enforcement | CI-01 **accepted**; CI-02/CI-03 executed, **not accepted** (zero runs, proved by API); DOC-03/EC-24 **met**; DOC-05 open | §15–§20 |
| M8 — verification and gate | **Not started** — `G0-EXIT` not reported | §1, §11 |

## Exit criteria still open (from the plan's `EC-01..EC-26`)

| Criterion | State | Why |
|---|---|---|
| EC-23 — `ci.yml` **and** `nightly.yml` green with run ids | **Not met** | `ci.yml` green (`48109686742`); `nightly.yml` has zero runs, proved by API, not assumed |
| EC-25 — §0.8 table filled with a path and evidence per row, ADR index, runbook index | **Not met** | DOC-05 (`sad-0.8-status.md`) not delivered. The ADR index and runbook index *are* delivered (`how_to_build/policies/`) |
| EC-26 — clean-clone verification and the `G0-EXIT` report | **Not met** | M8 not started |
| EC-11 (`search_path` clause) | **Not met** | DEC-13 open; `check-sql` stays at exit 43 by design |
| EC-22 (mobile half) | **Partially verified** | `flutter analyze` never run — no Dart SDK |

## Acceptance criteria

The plan's exit gate is the whole `EC-01..EC-26` matrix, each with evidence or an explicit
«غير متحقَّق» and a reason. **Not met at the recorded date.** Milestones M4–M7 are accepted at task
level only, and M7 is explicitly recorded as *not accepted as a milestone* because EC-23 and EC-25
remain open.

## Canonical plan link

- Plan: `../../../what_to_build/Mini_plans/phase-0-remediation/plan.md`
- Decision ledger: `../../others/decisions/phase0-decisions-log.md`
- Sibling plan record: `../phase-0-kernel/properties.md`
