# DB-01 — Role and policy inventory (M4)

**Task:** DB-01 · **Date:** 2026-12-06 · **Authority:** SAD v3.2 §12.2, §12.3, §13.4, §14.5
**Compared against:** `docs/where_we_are/others/evidence/phase-0/baseline/` (frozen, BAS-04) and the live
catalogue of the legacy database `ucs`.

Every difference below is classified **intended** (with the decision that authorises it)
or **defect**. An unexplained difference is a DB-05 failure; there are none.

## 1. Roles

Legacy: 11 non-system roles. Baseline `roles.txt` and the live catalogue agree exactly
(verified: `login`/`bypassrls` identical for all 11, `NOSUPERUSER` everywhere).

| Role | class | Legacy | Now (§12.2) | Decision |
|---|---|---|---|---|
| `migrator` | actor | LOGIN, limit 8 | LOGIN, limit 8 | — |
| `app_relay` | actor | LOGIN, limit 1 | LOGIN, limit 1 | — |
| `app_audit_chainer` | actor | LOGIN, limit 1 | LOGIN, limit 1 | — |
| `reporting_reader` | actor | LOGIN, limit 4 | LOGIN, limit 3 | §13.4 pilot profile |
| `owner_*` ×16 | object owner | only `owner_sample`, `owner_kernel` | one per module, NOLOGIN | **GAP-15 closed** |
| `app_*` ×16 | module actor | only `app_sample`, `app_kernel` | one per module, LOGIN | **GAP-15 closed** |
| `app_platform` | actor | absent | LOGIN, limit 2 | §12.2 row added |
| `audit_reader` | actor | absent | LOGIN, limit 3 | §12.2 row added |
| `ops_operator` | actor | absent | LOGIN, limit 3 | §12.2 row added |
| `owner_sample`, `app_sample` | — | present | **not recreated** | **DEC-10** |
| `relay_reader`, `consumer_reader` | — | NOLOGIN owners | **not recreated** | **DEC-10** |

### F-01 — `sample` is not a SAD module (DEC-10, intended)

`sample` is a demonstration module from the TypeScript kernel: §6.1's sixteen modules do
not include it, and `check-sql`'s `BUSINESS_SCHEMAS` does not list it. Its four support
roles (`owner_sample`, `app_sample`, `relay_reader`, `consumer_reader`) existed only to
give it an owner and a consumer-state owner.

**Resolution:** not recreated. The schema stays quarantined in `legacy/ts-kernel/` under
DEC-04. Removing them changes no SAD object, because no SAD object ever referenced
`sample`. `relay_reader`'s function ownership moved to `owner_kernel`, which is what
§12.2 would require anyway (`app_relay` gets `EXECUTE`, never table rights).

### F-02 — the tenant registry moved to `tenancy` (DEC-05, intended)

`platform.tenant` → `tenancy.tenant`. §6.1 names `tenancy` as the owning module and
§12.9 uses `platform` for migration bookkeeping, not for domain data. The only
cross-reference was `kernel.job_schedule.tenant_id`, re-pointed in
`V202612061040__expand_platform_kernel.sql`.

## 2. RLS

Legacy state (baseline `rls.txt`), 12 tables:

| Table | Legacy `rls` / `force` | Now | Decision |
|---|---|---|---|
| `sample.*` ×8 | on / **true** | — (quarantined) | DEC-10 |
| `kernel.job_schedule`, `kernel.outbox`, `kernel.aggregate_sequence` | on / **true** | on / **true** | unchanged |
| `platform.tenant` | on / **false** | `tenancy.tenant` on / **true** | **F-03** |
| `audit.audit_entry` | on / **false** | on / **false** | **F-04** (kept) |
| `messaging.*` ×6 | no RLS | no RLS | `RLS_EXEMPT_SCHEMAS` |

### F-03 — `tenancy.tenant` needed FORCE (defect, corrected in DB-04)

The legacy table was `ENABLE`-only with a `USING (true)` policy on every command — i.e.
any role that reached it could write. `tenancy` **is** one of the sixteen business
schemas, so §12.2's "ENABLE together with FORCE" applies.

**Correction:** `ENABLE` + `FORCE`, with a deliberate split:

* `SELECT` stays permissive (`USING (true)`) — resolving a tenant code is a
  **precondition** of setting `app.tenant_id`, so a policy that depended on
  `app.tenant_id` would be circular and make the first lookup impossible for every role;
* `INSERT`/`UPDATE` require `pg_has_role(current_user, 'migrator', 'member')`, and
  `FORCE` makes that binding even against the table owner.

### F-04 — `audit.audit_entry` stays `ENABLE`-only (intended, justified)

This is the one place §12.2's FORCE rule is deliberately **not** applied. The chain
functions are `SECURITY DEFINER` owned by `migrator` and must read **every** tenant's
unsealed rows to seal them; FORCE would make the owner subject to a policy keyed on the
caller's `app.tenant_id`, so `chain_pending()` would see only one tenant's backlog and
silently stop sealing the rest.

Tamper protection does not rest on RLS at all — it rests on `audit_entry_immutable`
(UPDATE/DELETE) and `audit_entry_no_truncate` (TRUNCATE, installed on the parent **and**
every partition), both of which fire for owners and superusers. `db/tests/invariants.sql`
proves all three verbs are refused. Recorded as an explicit, reasoned exemption rather
than an omission.

## 3. `SECURITY DEFINER` and `search_path` (DEC-13 — open)

Legacy: 40 definer functions, all `search_path = {schema}, public, pg_temp` after
`0009_public_schema_hardening.sql`. Baseline `secdef.txt` records exactly that.

§12.2 says `search_path = pg_catalog, {schema}`. Applying it literally would re-open the
temp-table shadowing hole that 0009 closed (SD-01): PostgreSQL searches `pg_temp` **first**
when it is absent from the path, so one unqualified relation reference in a future
definer function resolves to an attacker's temp table.

**Working value (PENDING-CONFIRM): keep the hardened spelling**, `{schema}, public,
pg_temp`. `public` stays because `pgcrypto` lives there.

**Consequence, stated plainly:** `cargo xtask check-sql` reports
`SQL-SECDEF-POLICY-UNDECIDED` for all 21 definer functions and exits 43. That is the gate
**working as designed** — `server/xtask/sql-policy.toml` records `UNDECIDED` and the gate
refuses to guess a policy the owner has not chosen. The invariant is proven instead by
`db/tests/invariants.sql` (I-3, with a seeded negative), and the gate's other five rule
families keep their own negative proofs (26/26 from M3). EC-17 is therefore satisfied by
the test suite; EC-11's `search_path` clause stays **not verified** until DEC-13 is
decided.

## 4. Functions and privileges

| Property | Legacy | Now | Evidence |
|---|---|---|---|
| definer functions | 40 | 21 | `pg_proc.prosecdef` |
| executable by `PUBLIC` | 2 (the guard functions, patched by `superuser/0002`) | **0** | catalogue query returns 0 |
| guards owned by | `postgres` → needed a superuser patch | `migrator` | F-05 |

### F-05 — the guard functions are owned by `migrator` (defect, corrected)

In the legacy chain `audit.forbid_truncate()` and `audit.forbid_audit_drop()` were created
by `postgres`, so `migrator` could not revoke their implicit `PUBLIC` `EXECUTE` and an
extra out-of-band migration had to patch it. Creating them as `migrator` keeps their ACL
inside the migration's own reach; the `REVOKE` simply works and no superuser patch is
needed for the ACL.

## 5. Executors (new, required by the above)

| Phase | Directory | Executor | Why |
|---|---|---|---|
| bootstrap | `db/bootstrap/` | superuser | `CREATE ROLE` needs `CREATEROLE`; `migrator` is `NOCREATEROLE` |
| migrate | `db/migrations/` | `migrator` | §12.9's supported path |
| hardening | `db/hardening/` | superuser | `CREATE EVENT TRIGGER` is superuser-only |

§12.9 already orders role creation *before* the migrator task; the third phase exists
because PostgreSQL forbids a non-superuser from creating an event trigger.

## 6. Residual differences (expected, not defects)

| Difference | Reason |
|---|---|
| partition names `audit_entry_202612/202701` vs baseline `202611/202612` | partitions are created from `now()`; names follow the clock |
| `reporting_reader` limit 3 vs 4 | §13.4 pilot profile (`limits-13.4.toml`) |
| `tenancy.tenant` has `tenant_status_known` CHECK | status is now constrained to the three values the SAD names |
