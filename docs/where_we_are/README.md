# `where_we_are/` — current state and evidence

This domain answers **where are we, and what proves it**. It holds status, execution records, evidence,
audits and decision records — never definitions or plans.

## Status in one line

**Phase 0 is partially complete — NOT READY.** `G0-EXIT` has not been reported. Kernel, API, worker,
module generator, kernel timers and the Phase 0 demo exist and `npm run check` has passed locally;
K-11 client generation is incomplete; one `ci.yml` run was observed green, the nightly suite never ran.
See `engineering_records/phase-0/` and `in_building/phase-0-remediation/properties.md` for what that
sentence rests on.

## The two status lanes (exactly one per tracked component)

| Lane | Component | ID | Status | Record |
|---|---|---|---|---|
| `what_is_built/` | CI pipeline — stages 1–8 | `CI-01` | **accepted** (run `48109686742`) | `what_is_built/ci-01/` |
| `what_is_built/` | Role/policy inventory vs SAD §12.2 | `DB-01` | **accepted** | `what_is_built/db-01/` |
| `what_is_built/` | Database parity report (EC-16) | `DB-05` | **accepted** | `what_is_built/db-05/` |
| `what_is_built/` | Cross-language test vectors + Rust runner | `CON-03` | **accepted** (Rust leg) | `what_is_built/con-03/` |
| `what_is_built/` | Generated snapshots + drift detection | `CON-04` | **accepted** | `what_is_built/con-04/` |
| `in_building/` | Phase 0 kernel plan (K-01..K-15) | `phase-0-kernel` | **active** — K-11/K-12 open | `in_building/phase-0-kernel/` |
| `in_building/` | Phase 0 migration/remediation (M0..M8) | `phase-0-remediation` | **active** — EC-23/25/26 open | `in_building/phase-0-remediation/` |

Unresolved issues, blockers first: **`in_building/Issues_tree.md`**.

### Why only seven records

The plan forbids creating empty folders for untracked components, and acceptance is only recorded where
evidence exists. Five components have plan-level acceptance on record; the two plans are active. Every
other plan task (DB-02/03/04/06/07/08, CON-01/02, CI-02/03, DOC-01/02/03, ENF-01/02, WEB-*, MOB-*) is
**executed and recorded in its own task report** under `engineering_records/phase-0/` but has **no
owner-accepted acceptance decision** on record, so it is not placed in `what_is_built/`.

That is a deliberate, declared gap — not an omission. Closing it is owner decision Q3 below.

## Supporting state areas (not status lanes)

| Path | Holds |
|---|---|
| `remediation/MASTER_REMEDIATION_TRACKER.md` | The single central issue-status record: 48 review issues (`SEC/API/MSG/AUD/KRN/MIG/CI/REPO/TST`), all `OPEN` |
| `remediation/phase0/issues.md` | Technical specifications `ISSUE-001..028` (detail, not status) |
| `remediation/legacy-issue-register.md` | Dated 2026-12-04 reconciliation of those 28 (history) |
| `audits/review-2026-11-18.md` | Independent review, preserved with its date |
| `audits/مراجعة-SSD.txt` | Dated SSD review note (8.9/10), preserved as received |
| `decisions/phase0-decisions-log.md` | Governance ledger `DEC-01..DEC-17`, working values `PENDING-CONFIRM` |
| `decisions/adr/adr-0001-timer-recurrence-semantics.md` | The only written ADR; status *proposed, awaiting owner* |
| `engineering_records/phase-0/` | Task reports: `ci-01/02/03`, `db-01`, `db-parity`, `enf-02`, `m5-exit-audit`, hardening report |
| `engineering_records/spikes/SP-08.md` | The OpenAPI client-generation spike |
| `engineering_records/security/rls-threat-model.md` | RLS / tenant-context threat assessment |
| `engineering_records/agent-environment/` | Dated agent-environment change log |
| `engineering_records/reorganizations/` | Prior reorg report + the 2026-12-10 restructuring report + preserved legacy index READMEs |
| `evidence/phase-0/baseline/` | Frozen DB snapshot with `SHA256SUMS` (immutable) |
| `evidence/handoff/UCS_Project_Handoff_Brief.md` | Dated architecture handoff brief |

## Reading rules

1. **A file existing is not a feature working.** Status is a label with evidence, per
   `../how_to_build/standards/evidence-standard.md`.
2. **Records are dated.** Re-run a check before relying on an old result. Nothing in this tree was
   re-executed on 2026-12-10; the restructuring moved files and transcribed state.
3. **Audits are immutable.** Reconciliation goes in the tracker or a new dated record, never an edit to
   an audit's findings.
4. **Historical records keep old paths.** A record that says `docs/architecture/...` was true when it
   was written; the current path is in
   `engineering_records/reorganizations/docs-restructuring-2026-12-10.md`.

## Owner decisions still open (they do not block any move)

| # | Question | Where it bites |
|---|---|---|
| Q1 | Is documentation-only acceptance enough for tasks with plan-level evidence (DB-02..08, CON-01/02, DOC-01/02/03, ENF-01/02, WEB-*, MOB-*), or does each need a separate acceptance decision? | Whether more records belong in `what_is_built/` |
| Q2 | Does `legacy-issue-register.md` hold issue state/evidence not in the Master Tracker? | Whether it stays a historical snapshot or feeds tracker rows |
| Q3 | Which BRD resource variant is authoritative where MD/TXT differ? | `../../what_to_build/BRD/README.md` provenance table |
| Q4 | Is `How to write BRD.txt` (now `how_to_build/guidelines/brd-authoring.md`) still a live standard? | Whether it stays guidance or becomes a historical record |
| Q5 | Is `Migration_Remediation_Plan_Phase0.md` a canonical mini plan or a work plan? | **Resolved by this restructuring as a canonical mini plan**; its work record is separate. Confirm or reverse. |

## Related

- Ownership map and document classes: `../README.md`
- What must be built and in what order: `../what_to_build/README.md`
- How to do the work and record it: `../how_to_build/README.md`
