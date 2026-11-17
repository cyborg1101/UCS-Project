---
name: multi-tenancy-rls
description: Implements and reviews tenant isolation using the existing PostgreSQL RLS model.
compatibility: opencode
metadata:
  project: UCS
  version: "1.0"
---

# Multi-tenancy and RLS
- Treat DB as the final security boundary.
- Every tenant-scoped table must follow project-approved ENABLE + FORCE ROW LEVEL SECURITY and matching USING/WITH CHECK policies.
- Tenant context must be set transaction-locally through existing `withTenantTx`/tenant DB helper. Never use session-level SET or set_config(..., false).
- Follow tested NULLIF(current_setting(..., true), '') handling from project docs/code.
- No application role may have SUPERUSER or BYPASSRLS. Owner/migrator roles must not be used to validate app isolation.
- Cross-tenant negative tests must use real PostgreSQL and real app roles.
- Check indexes and queries for tenant scoping. Do not rely only on API filters.
- Public-ID handling and cross-tenant error behavior must follow the approved requirements and existing implementation; inspect the relevant source and tests before changing them.
