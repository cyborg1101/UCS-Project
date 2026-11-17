# Workflow: Security Audit
1. Define scope and threat actors; do not call a narrow diff review a full-system audit.
2. Map trust boundaries: client/API, identity, tenant context, module facade, DB role/RLS, event producer/consumer, file store, payment workflow.
3. Review authentication and server-side authorization.
4. Attempt cross-tenant read/write paths; verify public ID checks and RLS with real app roles.
5. Review grants, privileged roles, SQL construction, secrets/logging, file access, replay/idempotency and race conditions.
6. Review audit trail and event tenant context.
7. Run relevant existing security/integration checks; note environment blockers.
8. Report severity, evidence, exploit scenario, impact and remediation; retest fixes independently.
