---
name: postgresql-kysely
description: UCS PostgreSQL schema, Kysely query, migration and index conventions.
compatibility: opencode
metadata:
  project: UCS
  version: "1.0"
---

# PostgreSQL and Kysely
Inspect existing migration naming, DB type definitions and query patterns first. Keep schema ownership inside modules/platform. Use explicit constraints for invariants; tenant-leading composite indexes where required. Use timestamptz/UTC. Money storage uses numeric and decimal.js, never JS number. Use Kysely parameterized queries; no string-built SQL with untrusted values. Consider lock duration, query plans, transaction boundaries and rollback/backfill. Run relevant `check:grants`, `check:rls`, `check:indexes`, `check:pools` and integration tests. Do not run destructive migration/reset commands without approval.
