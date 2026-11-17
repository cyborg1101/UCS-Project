# Workflow: Feature Development

## Entry conditions

- The requested behavior and expected outcome are understood.
- Scope is checked against the accepted MVP plan and explicit owner decisions.
- The working tree, branch and existing changes are known.
- No destructive operation or unapproved scope/architecture decision is implied.

## Sequence

1. **Context and scope** — Load `ucs-project-context`; Requirements Analyst maps exact BR/FR/AC IDs, scope state, actors, flows and open questions.
2. **Architecture** — Architect identifies owning module, public facade/event contracts, data ownership, dependencies, failure modes, migration impact and ADR need.
3. **Test design** — QA creates `.opencode/templates/test-matrix.md` before implementation, including negative/security/tenant/retry cases where relevant.
4. **Database and contracts** — Database Engineer reviews schema, migration, RLS, grants, indexes and API/event compatibility when affected.
5. **Plan and ownership** — Orchestrator creates bounded tasks, explicit file ownership, stop conditions and a handoff contract. Do not schedule overlapping writes.
6. **Implementation** — Backend/Frontend Engineer implements the smallest complete vertical slice using TDD and existing patterns.
7. **Verification** — Run targeted tests first; then typecheck, lint, dependency boundaries and relevant DB/security/contract checks that actually exist. Real PostgreSQL is required for DB guarantees.
8. **Independent review** — Security Engineer and Code Reviewer inspect the actual diff read-only when applicable. Resolve Critical/High findings; owner must explicitly accept residual risks.
9. **Implementation verification** — Follow `.opencode/workflows/implementation-verification.md`; map every AC to implementation and test evidence.
10. **Traceability and docs** — DevOps/Documentation updates only existing, approved traceability/status artifacts and only to reflect verified behavior.
11. **Final report** — Complete task handoff and report exact files, commands/results, compatibility impact, blockers and remaining work.

## Stop conditions

- Conflicting/unclear requirements or unresolved owner decision affecting behavior/scope/security/data/architecture.
- Missing required source or unsupported assumptions about planned files/tools.
- Tests fail for unexplained reasons or mandatory environment is unavailable.
- Destructive DB operation, production mutation, deploy or push would be required without explicit authorization.
- Unresolved Critical/High security or correctness finding.
