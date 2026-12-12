# DB-05 — Database parity report (EC-16)

Status: **COMPLETE as a classified diff — zero unexplained differences.**
It is deliberately **not** a claim of full parity: the new chain is a
*re-layout* under ADR-38 + DEC-05 + DEC-10, so identical output was never the
goal. Every difference is listed and attributed below.

Date: 2026-12-06 · Milestone: M4 · Tasks: DB-05 (with DB-01, DB-03, DB-04)

---

## 1. What is compared

| Side | Source | How it was produced |
|---|---|---|
| Baseline | `docs/where_we_are/others/evidence/phase-0/baseline/schema.sql` (SHA-256 `6920b6f3…b67213`, frozen by EC-05) | `pg_dump --schema-only` of the legacy chain, 2026-12-04 |
| Rebuild | database `ucs_m4_final` | bootstrap → `cargo xtask migrate --apply` (7 files) → hardening ×2 |

Both sides are inventoried by the **same** query file, so the comparison cannot
drift with the object list:

```bash
psql -X -q -v ON_ERROR_STOP=1 -d ucs_baseline_a -f db/tests/parity-catalogue.sql > baseline.catalogue
psql -X -q -v ON_ERROR_STOP=1 -d ucs_m4_final    -f db/tests/parity-catalogue.sql > final.catalogue
diff -u baseline.catalogue final.catalogue
```

`db/tests/parity-catalogue.sql` normalises: schemas + ACL, relations + ACL,
partition bounds, columns, constraints, indexes, policies, function
signatures/definer flag/pinned `search_path`/ACL, triggers, event triggers,
extensions, database ACL, and the count of project functions executable by
`PUBLIC`.

Reproduce the rebuild itself:

```bash
createdb -O migrator ucs_m4_final
psql -v ON_ERROR_STOP=1 -d ucs_m4_final -f db/bootstrap/0001_roles.sql
DATABASE_URL=postgres://migrator@127.0.0.1:5432/ucs_m4_final cargo xtask migrate --apply
psql -v ON_ERROR_STOP=1 -d ucs_m4_final -f db/hardening/0001_audit_event_trigger.sql
psql -v ON_ERROR_STOP=1 -d ucs_m4_final -f db/hardening/0002_audit_guard_repair.sql
```

Result: **7/7 migrations + 2/2 hardening, exit 0, no error.**

## 2. Headline counts

| Kind | Baseline | Rebuild | Delta |
|---|---|---|---|
| schemas | 6 | 20 | +15 module schemas, −`sample` |
| tables (incl. partitions) | 24 | 16 | −`sample` (8), −`platform.tenant`, −`public.schema_migrations`, +`tenancy.tenant`, +`platform.schema_migration` |
| functions | 81 | 62 | −`sample` (19), +`audit.canonical`, `audit.canonical_entry`, `audit.forbid_mutation`, `audit.forbid_truncate`, `audit.repair_audit_guards` |
| policies | 13 | 7 | −9 `sample`, −`platform.tenant.tenant_read`, +3 `tenancy.tenant`, kernel/audit kept |
| triggers | 6 | 6 | same guards, +partition repair path |
| event triggers | 1 | 2 | +`audit_guard_repair` (defect D-1/D-2) |
| roles (cluster) | 11 | 41 | §12.2 table; see `db-01-role-inventory.md` |
| **project functions executable by `PUBLIC`** | **0** | **0** | **equal — invariant preserved** |

`PUBLIC_EXEC` reads `36` on **both** sides. Those 36 are the `pgcrypto`
functions in schema `public` (`digest`, `hmac`, `gen_random_uuid`, …), which
`audit.append()` needs; they are extension objects, not project code.
`has_function_privilege('public','audit.append(…)')` = `false` on both sides.

## 3. Classified differences

Every row is either **intended** (with the decision that requires it) or
**defect** (with the fix). Nothing is unexplained.

| # | Difference | Class | Basis |
|---|---|---|---|
| P-01 | `sample` schema and its 8 tables, 19 functions, 9 policies, 5 roles dropped | **intended** | DEC-10 — `sample` is not one of the sixteen SAD modules (§6.1) and stays in `legacy/ts-kernel/` under DEC-04. Finding F-01. |
| P-02 | `platform.tenant` → `tenancy.tenant` | **intended** | DEC-05 (PENDING-CONFIRM) — §6.1 gives the tenant registry to `tenancy`; `platform` is bookkeeping in §12.9. Finding F-02. |
| P-03 | `kernel.job_schedule.tenant_id` FK now references `tenancy.tenant(id)` | **intended** | Consequence of P-02. Resolved by ordering: stamp `1035` before `1040`. |
| P-04 | `platform.tenant` had `ENABLE` + `USING (true)` policy on every command; `tenancy.tenant` has `ENABLE` **and** `FORCE` and three command-specific policies | **intended + defect corrected** | §12.2 requires FORCE on business tables; `tenancy` is a business schema. Finding F-03: the legacy table was a real gap. Read stays permissive (`true`) because resolving a tenant precedes setting `app.tenant_id`; writes are `migrator`-only. Proven by `db/tests/invariants.sql` I-5/I-7. |
| P-05 | `tenancy.tenant` gains `tenant_status_known` CHECK | **intended** | New column `status` has a closed domain; a CHECK is the cheapest enforcement. |
| P-06 | `public.schema_migrations` → `platform.schema_migration` with `(key, stamp, phase, checksum, applied_at)` | **intended** | §12.9 requires a tracking table with checksum; the new one also carries phase and stamp so `MIGRATE-*` rules can be enforced. The legacy table never compared its checksum (RST-08 finding). |
| P-07 | kernel policies: `pg_has_role(…,'relay_reader',…)` → `'owner_kernel'` | **intended** | §12.2 gives `app_relay` EXECUTE and *no table rights*; the policy exemption belongs to the owning role. `relay_reader`/`consumer_reader` are not in §12.2 (DEC-10). |
| P-08 | `audit.audit_entry` keeps `ENABLE` **without** `FORCE` | **intended — documented exemption** | Finding F-04: the chain functions are SECURITY DEFINER owned by `migrator` and must read every tenant's unsealed rows. Tamper protection rests on the immutable + truncate + drop guards, which fire for the owner too. §12.2's FORCE rule targets tenant-scoped business tables; the audit log is cross-tenant by construction. |
| P-09 | `audit.append` granted to the sixteen `app_{schema}` roles | **intended** | §12.2 row for `app_{schema}`: "EXECUTE on audit.append() and messaging.read_subscribed()". The legacy chain granted it to `app_relay`/`app_sample` instead. |
| P-10 | `audit_reader` added to `audit.canonical`/`verify_chain`, `tenancy.tenant` SELECT, audit SELECT | **intended** | §12.2: `audit_reader` has SELECT on audit with an independent owner-chain policy. |
| P-11 | `audit.forbid_truncate` owner `postgres` → `migrator`; ACL `postgres=X/postgres` → `migrator=X/migrator` | **intended + defect corrected** | Finding F-05: the legacy superuser phase could not revoke PUBLIC from a `postgres`-owned function, so `su:0002_revoke_public_execute.sql` had to patch it afterwards. Owning it in the migration puts the revoke in reach. |
| P-12 | `audit.forbid_audit_drop` became SECURITY DEFINER with `search_path = audit, pg_temp` | **intended** | It was a plain function pinned by the legacy `0009` retrofit; declaring it up front is the same guarantee without the retrofit. |
| P-13 | 15 module schemas + 32 role pairs created | **intended** | §6.1/§12.2. NI-03: schemas and roles only, **no business tables**. |
| P-14 | `REVOKE CREATE ON SCHEMA public FROM PUBLIC` now inside `1010` | **intended** | The legacy `0009` did it as a retrofit; doing it at creation makes the guarantee independent of install history. |
| P-15 | DB ACL: legacy had implicit `=Tc/migrator`; rebuild grants CONNECT to exactly 7 service roles | **intended** | §12.2 first general rule (`REVOKE ALL … FROM PUBLIC`). |
| P-16 | Partition names/trigger `tgparentid` OIDs differ | **cosmetic** | Names derive from `now()`; OIDs are per-database. Bounds and guard coverage are equal (18 `PARTITION_SPEC` rows on both sides). |
| P-17 | `audit_entry_no_truncate` missing on runtime-created partitions | **defect — found and fixed in this milestone** | `db/tests/invariants.sql` I-3b. Fixed by `V202612061100` (helper installs the guard) + `db/hardening/0002` (repairs any other creation path). |
| P-18 | `migrator` could `ALTER TABLE … DISABLE TRIGGER` the append-only guard | **defect — found and fixed in this milestone** | `db/tests/invariants.sql` I-3c. Fixed by the `ddl_command_end` event trigger in `db/hardening/0002`. Residual: a superuser can still disable an *event* trigger; that is what the hourly WORM anchor (SAD §15.5) detects. ISSUE-005 stays open for the anchor. |
| P-19 | `sample.item` FK referenced `platform.tenant` | **removed with P-01** | No SAD object referenced it. |
| P-20 | `messaging.max_log_seq`/`subscribe`/`read_subscribed` grants moved from `app_sample` to the sixteen app roles | **intended** | §12.2. |

**Unexplained differences: 0.**

## 4. What this report does NOT claim

* Not "full parity". The chain reproduces the SAD §12.2/§12.9 contract, not the
  legacy layout; P-01/P-02/P-13 make the outputs intentionally different.
* Not a data migration. The chain is a rebuild for a fresh database
  (`DB-07` shows it does not apply on top of the legacy schema).
* Not DEC-13. `search_path` uses the hardened `{schema}, public, pg_temp`
  spelling, recorded `PENDING-CONFIRM`; `check-sql` reports
  `SQL-SECDEF-POLICY-UNDECIDED` **by design** while the decision is open.
* Not a claim that the audit log resists a superuser. See P-18.

## 5. Verification trail

| Evidence | Result |
|---|---|
| `cargo xtask migrate --apply` on a fresh database | 7/7 applied, exit 0 |
| `db/hardening/0001` + `0002` | both exit 0, assertions pass |
| `db/tests/invariants.sql` on the rebuilt database | exit 0 — I-1, I-2, I-3, I-3b, I-3c, I-4, I-5, I-6 |
| `cargo xtask migrate` (validation only) | exit 0 |
| `cargo xtask check-pools` | PASS |
| `cargo xtask check-sql` | exit 43, 22 × `SQL-SECDEF-POLICY-UNDECIDED` only — the designed outcome of open DEC-13 |
| `diff` of the two catalogues | every hunk mapped to P-01…P-20 |
