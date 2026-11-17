# Workflow: Feature Development

## Entry conditions
- Feature request is explicit and within accepted MVP scope (unless owner explicitly expands scope).
- Working tree and current branch are known; no destructive action is implied.

## Sequence
1. **Context & scope** — Orchestrator loads `ucs-project-context`; Requirements Analyst maps FR/BR/AC and identifies deferred/open items.
2. **Architecture** — Architect identifies owning module, facade/event contract, data ownership, dependencies, migration impact and ADR need. Stop on unresolved scope/architecture decisions.
3. **Test design** — QA creates acceptance matrix and test-first plan, including negative/security/tenant/retry scenarios where applicable.
4. **Database design** — Database Engineer reviews schema/migration/RLS/grants/index impact. Approval before migration edits.
5. **Implementation** — Backend or Frontend Engineer implements the smallest vertical slice. Do not allow concurrent writes to overlapping files.
6. **Verification** — Run targeted tests first; then typecheck/lint/boundary and relevant DB/security/contract checks. Real PostgreSQL for DB guarantees.
7. **Independent review** — Security Engineer and Code Reviewer inspect diff read-only. Resolve all Critical/High findings; document accepted lower-severity risks.
8. **Traceability/docs** — Update traceability and docs to match verified behavior only.
9. **Final gate** — Orchestrator reports AC coverage, files, commands/results, migration/event/API impact, risks and remaining work.

## Stop conditions
- Conflicting or unclear requirements; proposed/open architecture decisions affecting behavior; missing required environment; destructive DB operation; tests fail for unexplained reasons; reviewer finds unresolved Critical/High issue.
