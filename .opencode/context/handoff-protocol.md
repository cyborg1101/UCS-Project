# UCS Agent Handoff Protocol

A subagent response is a work product, not an authority source. The receiving agent must inspect the referenced source and relevant code independently.

## Required handoff fields

Every non-trivial specialist handoff must include:

1. **Task and outcome:** what was asked and what this agent completed.
2. **Source references:** exact repository paths and BR/FR/AC or SAD sections consulted.
3. **Scope state:** in accepted MVP / deferred / open / not applicable, with evidence.
4. **Decisions:** accepted decisions, proposals, assumptions, and unresolved owner questions separated.
5. **Files:** inspected, changed, generated, and deliberately not changed.
6. **Contracts/data:** module ownership, public facade, API/event contracts, migrations, indexes, RLS, grants and compatibility impact.
7. **Security/reliability:** tenant context, authorization, PII, audit, idempotency, retries, replay and failure windows as relevant.
8. **Tests:** test-first evidence, exact commands, pass/fail counts, skips, blockers, and coverage gaps.
9. **Risks:** severity, concrete failure scenario, and mitigation.
10. **Next action:** one concrete task for the next role, or explicit “ready for independent review”.

## Handoff sequence

`Requirements brief → Architecture decision/impact → Test matrix → Database/API/event design → Implementation → Security review → Code review → Implementation verification → Traceability/documentation`

Not every small task needs every specialist. The Orchestrator may omit a stage only with a short reason. Security review is mandatory for changes affecting identity, permissions, tenant context, RLS, database roles/grants, public IDs, files, money, attendance tokens, event trust, or audit integrity.

## Reference files to read before handoff

Every non-trivial handoff must name the sources actually used:

- Requirements: exact sections/FR/BR/AC in `docs/what_to_build/BRD/BRD.md`.
- Scope/sequencing: accepted decisions in `docs/what_to_build/General_plans/rising_up/MVP_Implementation_Plan.md`.
- Architecture: accepted sections in `docs/what_to_build/SAD/SAD_v3.2.md` (the binding SAD; `docs/what_to_build/SAD/historical/SAD_v2-1.md` is superseded historical context only).
- Phase 0 execution: `docs/what_to_build/Mini_plans/phase-0-kernel/plan.md` (Phase 0 closed 2026-12-16).
- Current phase (PF) execution: `docs/what_to_build/Mini_plans/phase-pf-platform-foundations/plan.md` (v1.5, `SIG-EP-PF` signed 2026-12-19).
- Recorded issue status: `docs/where_we_are/remediation/MASTER_REMEDIATION_TRACKER.md`.
- Phase 0 issue detail (when relevant): `docs/where_we_are/remediation/phase0/issues.md`.
- Historical findings: the relevant dated file in `docs/where_we_are/others/audits/`.
- Execution evidence/environment: the relevant file in `docs/where_we_are/others/engineering_records/`; ADRs at `docs/where_we_are/others/decisions/adr/` and decision records at `docs/where_we_are/others/decisions/`.
- Navigation only: `docs/README.md` and `.opencode/context/`.

## Recording new issues

- Give every new issue a unique ID that has never been used before. Never reuse an ID.
- Add the issue to `docs/where_we_are/remediation/MASTER_REMEDIATION_TRACKER.md`; do not create a per-phase tracker.
- If the phase needs a detailed technical specification, put it under `docs/where_we_are/remediation/<phase>/` and link it from the tracker row.
- Record severity, current status (`OPEN` until evidence exists), actual cause, affected files and the verification required.
- If the issue is discovered during an audit, preserve the audit under `docs/where_we_are/others/audits/` and update the tracker separately. Do not rewrite the audit into the tracker.

## Updating the Master Tracker

A tracker row may move to a closed state only when the handoff supplies:

- the actual fix and affected files;
- the test/check name and exact command executed;
- the observed result, including failures or skips;
- the commit hash;
- the date and verifier.

If any item is missing, the row stays `OPEN` and the handoff states what remains. `DEFERRED` requires explicit owner approval, accepted risk and a reopening condition.

## Evidence and owner decisions

- Label every statement `PASS`, `FAIL`, `BLOCKED` or `NOT RUN`. Never infer `PASS` from a document or from code inspection alone.
- Distinguish specified, implemented, tested and verified.
- Record owner decisions with the source, date and exact scope. An open decision must appear as an open question; do not implement it.
- If authoritative sources conflict on behavior, scope, security, data ownership or architecture, stop and escalate to the owner with exact paths/sections.
- Preserve historical audit content. If a later reconciliation changes status, add a dated reconciliation record or update the tracker, not the original audit body.

## Parallel work rules

- Parallel read-only analysis is encouraged when scopes are independent.
- Never assign concurrent write tasks that overlap files, migrations, contracts, generated artifacts, or shared configuration.
- Give each write task an explicit file/ownership boundary.
- Require the agent to report its starting Git status and final diff summary.
- Integrate one write task at a time; run checks after integration.
- If a task fails or delegation is unavailable, disclose it. Do not fabricate a handoff.
