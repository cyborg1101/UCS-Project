# `db/seeds/`

Seed data, deliberately **outside** the migration chain (SAD v3.2 §12.9, row "Seeds").
**Owner task:** DB-08 (M4). **Status:** `dev/` implemented, `load/` declared not implemented.

| Directory | Purpose | Status |
|---|---|---|
| `dev/` | at least two tenants so tenant isolation can be exercised end to end | **implemented** — `V202612061000__dev_tenants.sql` |
| `load/` | measurement dataset for LT-01..LT-10 | **NOT IMPLEMENTED** — NI-09 puts the load tests and the `G-*` gates outside Phase 0 |

## Why these are not in `db/migrations/`

The legacy chain inserted the AA/BB tenants inside `0003_tenants.sql`, so **every**
environment — production included — was born holding fixture rows. §12.9 forbids that:
*"no seeds in production other than the first tenant and the Owner account through the
creation tool (25.4)"*.

The chain now contains zero domain rows, and
`db/migrations/tenancy/V202612061035__expand_tenancy_tenant.sql` asserts the registry is
empty after migration — a leaked seed fails the migration instead of shipping quietly.

## Loading a development database

```bash
psql -v ON_ERROR_STOP=1 -d "$DB" -f db/seeds/dev/V202612061000__dev_tenants.sql
```

The file refuses to run when a tenant whose code is not `AA`/`BB` is already present, so
it cannot be used to pollute a production registry.

## Tenants

| id | code | name |
|---|---|---|
| `00000000-0000-7000-8000-0000000000aa` | `AA` | جامعة ألفا / Alpha University |
| `00000000-0000-7000-8000-0000000000bb` | `BB` | جامعة بيتا / Beta University |

Two, not one: a single tenant cannot distinguish "RLS works" from "RLS lets everything
through". `db/tests/invariants.sql` uses both to prove that a session bound to `AA`
cannot read `BB` rows.
