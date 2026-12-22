---
name: postgres-integration-testing
description: Tests actual PostgreSQL tenant isolation, grants, transactions and messaging guarantees in UCS.
compatibility: opencode
metadata:
  project: UCS
  version: "2.0"
---

# PostgreSQL Integration Testing

Inspect `legacy/ts-kernel/vitest.config.ts`, `legacy/ts-kernel/vitest.workspace.ts`, `legacy/ts-kernel/tests/integration/`, `legacy/ts-kernel/tools/db/test-db.ts`, migration tooling and environment variables before running tests.

Use the repository's integration harness, template cloning and real application roles. Verify database names and connection URLs before running. Cover FORCE RLS, missing/empty tenant context, cross-tenant read/write denial, grants, transaction-local settings, rollback, connection reuse, Outbox/Inbox and failure windows as relevant.

Never run as superuser/table owner when asserting RLS. Never point tests at production or a shared user database. Never run `db:reset`, drop databases or destructive migrations without explicit approval and verified disposable target.

`legacy/ts-kernel/vitest.workspace.ts` defines named `unit` and `integration` projects, both extending `legacy/ts-kernel/vitest.config.ts`; `legacy/ts-kernel/package.json` exposes `test:unit` (`--project unit`) and `test:integration` (`--project integration`). Verify the live configuration before relying on them. If PostgreSQL or the required role/template setup is unavailable, report BLOCKED—not PASS—and state the exact prerequisite.
