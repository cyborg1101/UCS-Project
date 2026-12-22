# Workflow — handoff

> **Class:** Workflow (how-to) · **Obligation:** Mandatory unless a step is marked *Recommended*.
> **Canonical owner:** `docs/how_to_build/workflows/handoff.md`. This file is the canonical handoff policy: the
> required fields, sequence, quality rules and evidence rules. `.opencode/context/handoff-protocol.md` is the
> agent-operational view of this policy and references it rather than defining its own rules; the operational
> artifact template is `.opencode/templates/task-handoff.md`. A handoff artifact is not a component record
> (`docs/how_to_build/policies/component-records.md`).

**Inputs:** the task and its outcome; the exact source references consulted (paths, BR/FR/AC, SAD sections);
commands run and observed results; the starting and ending commit/tree state.

**Outputs:** a structured handoff containing the ten required fields below; the evidence recorded per
`docs/how_to_build/standards/evidence-standard.md`; issue IDs/tracker rows for any defect or risk discovered; one
concrete next action.

**Done when:** all ten required fields are present, each state claim carries its evidence label
(`docs/how_to_build/standards/terminology.md`), the receiver knows which source to re-inspect, and the next action is
stated.

A subagent response is a **work product, not an authority source**. The receiving agent MUST inspect the referenced
source and relevant code independently; a handoff is an index, not proof.

## Required handoff fields

Every non-trivial specialist handoff MUST include these ten fields, and MUST name the sources actually used.

| # | Field | Required content | Recorded in `docs/` |
|---|---|---|---|
| 1 | Task and outcome | What was asked and what the handoff completed | Component `execution_log.md` entry, or the work record |
| 2 | Source references | Exact repository paths and BR/FR/AC or SAD sections consulted | The same entry, "Sources" |
| 3 | Scope state | In accepted MVP / deferred / open / not applicable, with evidence | `properties.md` scope + the entry |
| 4 | Decisions | Accepted decisions, proposals, assumptions and unresolved owner questions separated | `docs/where_we_are/others/decisions/` and the entry |
| 5 | Files | Inspected, changed, generated and deliberately not changed | The entry, "Files" |
| 6 | Contracts/data | Module ownership, public contract, API/event contracts, migrations, indexes, RLS, grants and compatibility impact | The entry + `Issues.md` if affected |
| 7 | Security/reliability | Tenant context, authorization, PII, audit, idempotency, retries, replay and failure windows as relevant | The entry + `Issues.md` |
| 8 | Tests | Test-first evidence, exact commands, pass/fail counts, skips, blockers and coverage gaps | The entry, evidence lines |
| 9 | Risks | Severity (`Critical`/`High`/`Medium`/`Low`), concrete failure scenario and mitigation | `Issues.md` or the entry |
| 10 | Next action | One concrete task for the next role, or explicit "ready for independent review" | The entry, "Next action" |

## Sequence

`Requirements → Architecture → Test matrix → DB/API/event design → Implementation → Security review → Code review →
Verification → Traceability/docs`

Not every small task needs every stage; the orchestrator may omit one with a short reason. **Security review is
mandatory** for identity, permissions, tenant context, RLS, DB roles/grants, public ids, files, money, attendance
tokens, event trust or audit integrity.

## Handoff quality rules

- A subagent response is a **work product, not authority**. The receiver MUST re-check the referenced source.
- Label state `PASS`/`FAIL`/`BLOCKED`/`NOT RUN`; MUST NOT infer `PASS`
  (`docs/how_to_build/standards/evidence-standard.md`, `docs/how_to_build/standards/terminology.md`).
- Never assign two concurrent write tasks that overlap files, migrations, contracts or shared config.
- Disclose a failure or an unavailable delegation. MUST NOT fabricate a handoff.

## Evidence rules in a handoff

- Every state claim MUST use the evidence labels and capability states in
  `docs/how_to_build/standards/terminology.md`; distinguish Specified / Implemented / Tested / Verified / Released and
  do not round up.
- Owner decisions MUST be recorded with source, date and exact scope. An open decision MUST appear as an open
  question and MUST NOT be implemented as if accepted.
- If authoritative sources conflict on behaviour, scope, security, data ownership or architecture, stop and escalate
  to the owner with exact paths/sections; do not resolve the conflict silently.
- Preserve historical audit content. A later reconciliation is a dated reconciliation record or a tracker update, never
  an edit to the original audit body (`docs/how_to_build/workflows/issue-handling.md`).
- A defect found during the task MUST be registered per `docs/how_to_build/workflows/issue-handling.md`, or the
  handoff MUST state that it was not raised and why.
- A tracker row may move to a closed state only on the evidence required by
  `docs/how_to_build/policies/issue-closure.md`; otherwise the row stays `OPEN`.

## Parallel work rules

- Parallel read-only analysis is encouraged when scopes are independent.
- You MUST NOT assign concurrent write tasks that overlap files, migrations, contracts, generated artifacts or shared
  configuration.
- Give each write task an explicit file/ownership boundary.
- Require the agent to report its starting Git status and final diff summary.
- Integrate one write task at a time; run checks after integration.
- If a task fails or delegation is unavailable, disclose it. Do not fabricate a handoff.
