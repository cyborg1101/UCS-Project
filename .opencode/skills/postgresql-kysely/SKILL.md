---
name: postgresql-kysely
description: UCS PostgreSQL schema, Kysely query, migration, RLS and index conventions.
compatibility: opencode
metadata:
  project: UCS
  version: "2.0"
---

# PostgreSQL and Kysely

- Inspect the current migration runner, DB types, role model, schema ownership, RLS policies and query patterns before changing anything.
- Keep schema ownership inside the owning module/platform component. Use explicit constraints for invariants and tenant-leading composite indexes where justified by access patterns.
- Use `timestamptz`/UTC. Money storage and arithmetic follow the repository's numeric/decimal policy; never use JS `number` for money.
- Use parameterized values. Dynamic identifiers cannot be parameterized; validate them against a trusted allowlist before interpolation.
- Consider transaction boundaries, lock duration, query plans, connection/pool behavior, backfill, compatibility and rollback limitations.
- Inspect `legacy/ts-kernel/package.json` before running specialist checks. Run only scripts that exist (such as grants/RLS/index/contract checks when present) and relevant real-PostgreSQL integration tests.
- Never run destructive migration/reset commands without explicit approval. Never edit an applied migration without authorization; prefer a corrective migration.
