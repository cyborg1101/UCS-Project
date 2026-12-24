# UCS Agent Handoff Protocol (agent-operational view)

> **Canonical handoff policy:** `docs/how_to_build/workflows/handoff.md` defines the required fields,
> handoff sequence, quality rules and parallel-work rules. This file is the agent-operational view: it
> says which repository sources an agent must read before a handoff and which operational artifacts
> to use. If this file and the canonical policy differ, the canonical policy governs.
>
> **Canonical issue policy:** registration in `docs/how_to_build/workflows/issue-handling.md`; closure
> gate in `docs/how_to_build/policies/issue-closure.md`.
> **Canonical evidence and terminology:** `docs/how_to_build/standards/evidence-standard.md` and
> `docs/how_to_build/standards/terminology.md`.
> **Canonical component records:** `docs/how_to_build/policies/component-records.md` (the four records
> `properties.md`, `execution_log.md`, `Issues.md`, `edit_log.md`).

A subagent response is a **work product, not an authority source**. The receiving agent MUST inspect
the referenced source and relevant code independently. A handoff is an index, not proof.

## Handoff artifact and checklist

Every non-trivial specialist handoff MUST use `.opencode/templates/task-handoff.md` (or provide its
equivalent sections) and satisfy the ten required fields in the canonical policy. The template is an
operational artifact: it does not create or replace a component record. Record durable evidence in the
owning component's four records per `docs/how_to_build/policies/component-records.md`.

## Reference files to read before handoff

Every non-trivial handoff MUST name the sources actually used:

- Requirements: exact sections/FR/BR/AC in `docs/what_to_build/BRD/BRD.md`.
- Scope/sequencing: the accepted general plan `docs/what_to_build/General_plans/rising_up/rising_up.md` (MIP-BL v2.0, `SIG-MIP` signed 2026-12-24) and explicit owner decisions. `MVP_Implementation_Plan.md` is superseded and not approved — historical context only.
- Architecture: accepted sections in `docs/what_to_build/SAD/SAD_v3.2.md` (the binding SAD; `docs/what_to_build/SAD/historical/SAD_v2-1.md` is superseded historical context only).
- Phase 0 execution: `docs/what_to_build/Mini_plans/phase-0-kernel/plan.md` (Phase 0 closed 2026-12-16).
- Current phase (PF) execution: `docs/what_to_build/Mini_plans/phase-pf-platform-foundations/plan.md` (v1.5, `SIG-EP-PF` signed 2026-12-19).
- Recorded issue status: `docs/where_we_are/remediation/MASTER_REMEDIATION_TRACKER.md`.
- Phase 0 issue detail (when relevant): `docs/where_we_are/remediation/phase0/issues.md`.
- Historical findings: the relevant dated file in `docs/where_we_are/others/audits/`.
- Execution evidence/environment: the relevant file in `docs/where_we_are/others/engineering_records/`; ADRs at `docs/where_we_are/others/decisions/adr/` and decision records at `docs/where_we_are/others/decisions/`.
- Navigation only: `docs/README.md`, `.opencode/context/source-map.md` and `.opencode/context/repository-map.md`.

## Issue and tracker operations

- Follow `docs/how_to_build/workflows/issue-handling.md` for registration (unique never-reused ID,
  Master Tracker row, component `Issues.md`, `Issues_tree.md` index when unresolved, no per-phase
  tracker).
- Preserve a finding discovered during an audit as a dated record under
  `docs/where_we_are/others/audits/`; add tracker rows separately rather than rewriting the audit.
- Close a tracker row only when `docs/how_to_build/policies/issue-closure.md` holds on recorded
  evidence. `DEFERRED` requires the approving owner, date, accepted risk and reopen condition.
- Record durable evidence in the component records; see
  `docs/how_to_build/policies/component-records.md` and
  `docs/how_to_build/workflows/component-lifecycle.md`.

## Evidence and owner decisions

- Follow `docs/how_to_build/standards/terminology.md` and
  `docs/how_to_build/standards/evidence-standard.md`; never infer `PASS`.
- Record owner decisions with the source, date and exact scope. An open decision must appear as an
  open question; do not implement it.
- If authoritative sources conflict on behaviour, scope, security, data ownership or architecture,
  stop and escalate to the owner with exact paths/sections.

## Parallel work

The canonical rules are in `docs/how_to_build/workflows/handoff.md` ("Parallel work rules").
Operationally: parallel read-only analysis is encouraged; concurrent writes MUST NOT overlap files,
migrations, contracts, generated artifacts or shared configuration; each write task gets an explicit
ownership boundary and reports its starting Git status and final diff summary; integrate one write
task at a time and run checks after integration. If a task fails or delegation is unavailable, disclose
it; do not fabricate a handoff.
