# `db/` — schema migrations, bootstrap and seeds

Authority: **SAD v3.2 §12.9 (migration strategy), §12.2 (roles and permissions),
§10.2 (repository layout), §6.1 (module ↔ schema ownership)**. Where this file and
the SAD disagree, the SAD wins and this file is the defect.

## Layout

```
db/
├── migrations/          # ADR-38 chain, applied by `migrator`
│   ├── _platform/       # roles-independent platform objects: schemas, audit, messaging
│   ├── tenancy/         # one directory per SAD module (§6.1)
│   ├── identity/ academic/ cohort/ facilities/ attendance/ qbank/ exam/
│   ├── aigrading/ integrity/ payment/ conversation/ files/ notification/
│   ├── reporting/ kernel/
├── bootstrap/           # cluster-phase SQL (SUPERUSER): role creation
├── hardening/           # cluster-phase SQL (SUPERUSER): event triggers
├── seeds/
│   ├── dev/             # development seed data (≥ 2 tenants, §12.9)
│   └── load/            # load-test data — DECLARED NOT IMPLEMENTED (NI-09)
└── README.md
```

## The three executors

§12.9 orders the phases: *"a one-time migrate task with the migrator role **before the
roles are updated**"* — roles must therefore be born **before** the migrator runs, and
one class of object (an `EVENT TRIGGER`) can only be created **after** by a superuser.
Hence three executors, in this order:

| # | Phase | Directory | Executor | Why |
|---|---|---|---|---|
| 1 | bootstrap | `db/bootstrap/` | cluster **superuser** | `CREATE ROLE` needs `CREATEROLE`; `migrator` is deliberately `NOCREATEROLE` (§12.2) |
| 2 | migrate | `db/migrations/` | **`migrator`** | the supported application path (§12.9) |
| 3 | hardening | `db/hardening/` | cluster **superuser** | `CREATE EVENT TRIGGER` is superuser-only |

A fresh environment runs all three. `db/migrations/` alone is sufficient to rebuild the
application schema; the other two are cluster-scoped and idempotent.

## Naming rule (enforced, not advised)

Every file under `db/migrations/<schema>/` must match:

```
V{yyyymmddHHMM}__{expand|contract}_{description}.sql
```

* uppercase `V`, **12-digit** timestamp `yyyymmddHHMM`, **double** underscore;
* one of the two phase words, then a non-empty snake_case description;
* ordering is **global by timestamp across all folders**, not per folder.

`cargo xtask migrate` (exit code 44) refuses:

| Rule | Meaning |
|---|---|
| `MIGRATE-NAME` | the file does not follow the pattern above |
| `MIGRATE-DUPLICATE-TIMESTAMP` | two files share a `V{yyyymmddHHMM}` stamp |
| `MIGRATE-INSERTED-BEFORE-APPLIED` | an unapplied file sorts before an applied one |
| `MIGRATE-CHECKSUM-CHANGED` | a file recorded as applied now hashes differently |
| `MIGRATE-NO-LOCK-TIMEOUT` | a DDL statement runs without `lock_timeout` (§12.9) |
| `MIGRATE-EMPTY` | no migrations found |

### `lock_timeout`

Any file containing `CREATE`/`ALTER`/`DROP` must pin a lock timeout. Every migration in
this tree opens with:

```sql
SET LOCAL lock_timeout = '2s';
```

`SET LOCAL` (never a bare `SET`) because §13.2 forbids session-level `SET` under
transaction pooling. `migrate_apply` also sets `SET LOCAL lock_timeout` per transaction
from `MIGRATE_LOCK_TIMEOUT` (default `2s`, §13.3) as a belt-and-braces default.

### Expand / contract

| Phase | May contain | Merge rule |
|---|---|---|
| `expand` | nullable columns, columns with a default, new tables, new indexes | merged normally |
| `contract` | drops, `NOT NULL` on an existing column, renames, restriction | merged **only after** at least one release of the expand deployment, and after the code stops using the old shape |

A `contract` file must always follow an `expand` file of the same module.

## What a migration may and may not do

Uses §12.9 "Safety" plus the gates:

* **may**: create/alter tables, indexes, functions, policies, grants;
* **may not**: contain seed data (`insert into` for domain rows) — seeds live in
  `db/seeds/`; rely on a session `SET`; use `LISTEN`/`NOTIFY`; leave a new business
  table without `ENABLE` **and** `FORCE` ROW LEVEL SECURITY; leave a `SECURITY DEFINER`
  function without a pinned `search_path` and `REVOKE ... FROM PUBLIC`.

`cargo xtask check-sql` (exit code 43) enforces the last four.

### `SECURITY DEFINER` and `search_path` (DEC-13 — open)

SAD §12.2 says `SET search_path = pg_catalog, {schema}`. Applying that literally
re-opens the temp-table shadowing hole that `0009_public_schema_hardening.sql` in the
legacy chain closed (SD-01 in the plan): PostgreSQL searches `pg_temp` **first** when it
is absent from `search_path`, so one unqualified relation reference in a new definer
function silently resolves to an attacker's temp table.

Working value while DEC-13 is unresolved: **keep the hardened spelling**

```sql
SET search_path = {schema}, public, pg_temp     -- pg_temp LAST
```

`public` stays because `pgcrypto` (`sha256`, `gen_random_uuid`) lives there. This is the
knowledge-preserving option, recorded in `docs/where_we_are/others/decisions/phase0-decisions-log.md` as
`PENDING-CONFIRM`. Consequence: `cargo xtask check-sql` reports
`SQL-SECDEF-POLICY-UNDECIDED` for every definer function and **fails by design** — the
gate refuses to guess (see `server/xtask/sql-policy.toml`). The equivalent invariant is
proven by `db/tests/invariants.sql` instead, and the gate's other rules keep their own
negative proofs.

## Applying it

```bash
# 1. bootstrap (superuser) — creates the §12.2 roles
psql -v ON_ERROR_STOP=1 -d "$DB" -f db/bootstrap/0001_roles.sql

# 2. migrations (migrator) — the supported path
DATABASE_URL="postgres://migrator@localhost/ucs" cargo xtask migrate --apply

# 3. hardening (superuser) — event triggers
psql -v ON_ERROR_STOP=1 -d "$DB" -f db/hardening/0001_audit_event_trigger.sql

# 4. dev seeds (optional, never in production)
psql -v ON_ERROR_STOP=1 -d "$DB" -f db/seeds/dev/V202612061000__dev_tenants.sql
```

## Seeds

| Directory | Contents | Status |
|---|---|---|
| `db/seeds/dev/` | two tenants (AA, BB) so RLS can be exercised end to end | **implemented** |
| `db/seeds/load/` | load-test dataset for LT-01..LT-10 | **NOT IMPLEMENTED** — NI-09 declares the load tests out of Phase 0 |

§12.9: *"no seeds in production other than the first tenant and the Owner account
through the creation tool"*. The chain therefore contains **zero** domain rows;
`tenancy/V202612061035__expand_tenancy_tenant.sql` asserts the registry is empty after
migration and fails if a seed leaks into the chain.

## Verification

| Gate | What it proves | Exit |
|---|---|---|
| `cargo xtask migrate` | naming, ordering, checksums, `lock_timeout` | 44 |
| `cargo xtask check-sql` | SET/LISTEN, `SECURITY DEFINER`, FORCE RLS | 43 |
| `db/tests/invariants.sql` | RLS, append-only, REVOKE, `search_path`, with seeded negative cases | — |
| `docs/where_we_are/what_is_built/rising_up/phase-0-remediation/db-05/reports/db-parity-report.md` | catalogue diff against `docs/where_we_are/others/evidence/phase-0/baseline/` | — |
