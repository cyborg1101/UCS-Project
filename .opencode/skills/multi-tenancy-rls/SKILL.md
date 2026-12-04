---
name: multi-tenancy-rls
description: Implements and reviews UCS tenant isolation using the existing PostgreSQL RLS and transaction-context model.
compatibility: opencode
metadata:
  project: UCS
  version: "2.0"
---

# Multi-tenancy and RLS

Treat PostgreSQL as the final data-isolation boundary. Inspect the current migration and tests before changing policies.

Useful starting points in the supplied snapshot:
- Tenant transaction helper: `legacy/ts-kernel/libs/kernel/src/db/tenant-database.ts`
- Context: `legacy/ts-kernel/libs/kernel/src/context/request-context.ts` and `legacy/ts-kernel/libs/kernel/src/context/authn.ts`
- Migrations: `legacy/ts-kernel/db/migrations/0002_platform_schemas.sql` through the current latest migration
- Integration tests: `legacy/ts-kernel/tests/integration/k04-transactions.int.spec.ts`, `k05-rls.int.spec.ts`, `k05-ac039-cross-tenant.int.spec.ts`, and security-definer tests

Rules:
- Every tenant-scoped table must follow the accepted ENABLE + FORCE ROW LEVEL SECURITY pattern and have correct USING/WITH CHECK policies.
- Tenant context must be set transaction-locally through the established tenant transaction helper. Never use session-level SET or `set_config(..., false)`.
- Preserve safe handling of absent/empty `current_setting` values as established by migrations/tests.
- No application role may have SUPERUSER or BYPASSRLS. Do not use owner/migrator roles to validate application isolation.
- Do not trust client-supplied tenant/user IDs. Establish their provenance from authenticated server-side context; worker/admin paths need explicit trusted authorization.
- Cross-tenant negative tests must use real PostgreSQL and real app roles.
- Check indexes and queries for tenant scoping. API filters alone are insufficient.
- Public-ID behavior and cross-tenant error responses must follow approved requirements and current tests.

A successful RLS unit test or a superuser query is not proof of isolation. Report the exact role and database path used by the test.
