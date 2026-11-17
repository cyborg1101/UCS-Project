# Workflow: Security Audit

1. Define review scope, trust boundaries, threat actors and explicit exclusions. Do not call a narrow diff review a full-system audit.
2. Read the relevant requirements/SAD and inspect actual code, migrations, roles/grants, configuration and tests.
3. Map client/API, identity, tenant context, module facade, DB role/RLS, event producer/consumer, file access and payment boundaries as relevant.
4. Review authentication and server-side action/object authorization.
5. Attempt cross-tenant read/write paths; verify public-ID handling and RLS using real PostgreSQL and real app roles where applicable.
6. Review grants, privileged roles, SECURITY DEFINER functions, PUBLIC EXECUTE, dynamic SQL identifiers, secrets/logging, replay/idempotency and race conditions.
7. Review audit/event tenant attribution, payload validation, retries, deduplication and sensitive-data exposure.
8. Run relevant existing security/integration checks only when available; record environment blockers.
9. Report severity, evidence, exploit preconditions, concrete scenario, impact, confidence, remediation and regression test.
10. Re-test fixes independently; record residual risks and what was not tested.

Do not edit files. Distinguish confirmed vulnerability from hypothesis and do not claim exhaustive coverage without evidence.
