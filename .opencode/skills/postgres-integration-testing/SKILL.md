---
name: postgres-integration-testing
description: Tests actual PostgreSQL security and transaction guarantees in UCS.
compatibility: opencode
metadata:
  project: UCS
  version: "1.0"
---

# PostgreSQL Integration Testing
Use the repository's integration harness, template cloning and real application roles. Verify environment variables and test DB names before running. Cover FORCE RLS, missing/empty tenant context, cross-tenant read/write denial, grants, transaction-local settings, rollback, connection reuse, Outbox/Inbox and failure windows as relevant. Never run as superuser/table owner when asserting RLS. Never run db:reset or drop databases without explicit approval. If PostgreSQL is unavailable, report BLOCKED—not PASS—and provide the exact prerequisite.
