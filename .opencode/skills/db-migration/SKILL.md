---
name: db-migration
description: Add or review a SQL migration under db/migrations. Use for any table, index, function, role or grant change.
---


# Migrations
- File: `db/migrations/<schema>/V<YYYYMMDDhhmm>__expand_<what>.sql`. Never edit an applied one.
- Model: `db/migrations/kernel/V202612251000__expand_kernel_idempotency_key.sql`.
- Start with `SET LOCAL lock_timeout = '2s';`.
- Table: `tenant_id` first in keys/indexes, FORCE RLS (see `tenant-tx-rls`), owner `owner_<schema>`, `REVOKE ALL ... FROM PUBLIC`, explicit grants to `app_<schema>`.
- SECURITY DEFINER: `SET search_path = <schema>, public, pg_temp`, revoke from PUBLIC.
- No seed data (`db/seeds/`).
- Commit the failing RLS test (positive + negative) before the migration.

Check: `cargo xtask migrate` (validate only) · `cargo xtask check-sql`. `--apply` needs owner approval.
