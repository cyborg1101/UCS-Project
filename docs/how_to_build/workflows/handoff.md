# Workflow — handoff

The authoritative handoff contract is `.opencode/context/handoff-protocol.md` (repository root). This
file is the documentation-tree view of it: it points at where each required field is recorded here. It
does not replace that contract.

## Required handoff fields → where they live in `docs/`

| # | Field | Recorded in |
|---|---|---|
| 1 | Task and outcome | Component `execution_log.md` entry, or the work record |
| 2 | Source references (paths, BR/FR/AC, SAD sections) | The same entry, "Sources" |
| 3 | Scope state (in MVP / deferred / open / N/A, with evidence) | `properties.md` scope + the entry |
| 4 | Decisions (accepted / proposed / assumption / open question) | `where_we_are/others/decisions/` and the entry |
| 5 | Files inspected / changed / not changed | The entry, "Files" |
| 6 | Contracts/data (ownership, contracts, migrations, RLS, grants) | The entry + `Issues.md` if affected |
| 7 | Security/reliability (tenant, authz, PII, audit, idempotency) | The entry + `Issues.md` |
| 8 | Tests (command, pass/fail counts, skips, blockers) | The entry, evidence lines |
| 9 | Risks (severity, scenario, mitigation) | `Issues.md` or the entry |
| 10 | Next action | The entry, "Next action" |

## Sequence

`Requirements → Architecture → Test matrix → DB/API/event design → Implementation → Security review →
Code review → Verification → Traceability/docs`

Not every small task needs every stage; the orchestrator may omit one with a short reason. **Security
review is mandatory** for identity, permissions, tenant context, RLS, DB roles/grants, public ids,
files, money, attendance tokens, event trust or audit integrity.

## Handoff quality rules

- A subagent response is a **work product, not authority**. The receiver re-checks the referenced source.
- Label state `PASS`/`FAIL`/`BLOCKED`/`NOT RUN`; never infer `PASS` (`standards/evidence-standard.md`).
- Never assign two concurrent write tasks that overlap files, migrations, contracts or shared config.
- Disclose a failure or an unavailable delegation. Do not fabricate a handoff.
