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

## Parallel work rules

- Parallel read-only analysis is encouraged when scopes are independent.
- Never assign concurrent write tasks that overlap files, migrations, contracts, generated artifacts, or shared configuration.
- Give each write task an explicit file/ownership boundary.
- Require the agent to report its starting Git status and final diff summary.
- Integrate one write task at a time; run checks after integration.
- If a task fails or delegation is unavailable, disclose it. Do not fabricate a handoff.
