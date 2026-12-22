# Workflow: Security Audit

Canonical references:

- `docs/how_to_build/workflows/issue-handling.md` - how a finding becomes an issue: unique ID, Master
  Tracker row, component `Issues.md`, `Issues_tree.md` index.
- `docs/how_to_build/templates/audit-report.md` - the audit report structure.
- `docs/how_to_build/standards/evidence-standard.md` - `PASS` / `FAIL` / `BLOCKED` / `NOT RUN`.
- `docs/how_to_build/policies/issue-closure.md` - the checklist a tracker row must satisfy before closure.

1. Define review scope, trust boundaries, threat actors and explicit exclusions. Do not call a narrow diff review a full-system audit.
2. Read the relevant requirements/SAD and inspect actual code, migrations, roles/grants, configuration and tests.
3. Map client/API, identity, tenant context, module facade, DB role/RLS, event producer/consumer, file access and payment boundaries as relevant.
4. Review authentication and server-side action/object authorization.
5. Attempt cross-tenant read/write paths; verify public-ID handling and RLS using real PostgreSQL and real app roles where applicable.
6. Review grants, privileged roles, SECURITY DEFINER functions, PUBLIC EXECUTE, dynamic SQL identifiers, secrets/logging, replay/idempotency and race conditions.
7. Review audit/event tenant attribution, payload validation, retries, deduplication and sensitive-data exposure.
8. Run relevant existing security/integration checks only when available; record environment blockers.
9. Report severity, evidence, exploit preconditions, concrete scenario, impact, confidence, remediation and regression test.
10. Record findings per `docs/how_to_build/workflows/issue-handling.md`. Preserve the audit as a dated
    record under `docs/where_we_are/others/audits/`; tracker rows are separate and the audit body is
    never edited to reflect a later state.
11. Re-test fixes independently; record residual risks and what was not tested.

Do not edit files. Distinguish confirmed vulnerability from hypothesis and do not claim exhaustive coverage without evidence.
