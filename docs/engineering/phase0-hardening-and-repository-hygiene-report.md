# Phase 0 Hardening & Repository Hygiene — Progress Report (partial)

**Date:** 2026-11-18
**Status:** IN PROGRESS — 3 of 10 engineering items completed; housekeeping not started.

## 1. Baseline (verified)

| Item | Value |
|---|---|
| Branch / HEAD | `main` @ `a8a0868` (up to date with `origin/main`) |
| Working tree at start | clean, no pre-existing user modifications |
| Tracked files | 276 |
| Toolchain | Node v22.23.4, npm 10.9.9, PostgreSQL 17.11 |
| Baseline gates | `typecheck` clean; **121 unit + 191 integration** tests passing |

Database prerequisites were absent at first: `npm run db:roles` had never been applied to
this PostgreSQL instance, so all 11 integration files failed with `role "app_kernel" does
not exist`. Fixed by running the project's own documented sequence:
`db:roles` → `db:migrate` → `db:template`. This is an environment bootstrap, **not** a code
defect, and the integration suite then passed 191/191.

## 2. Findings implemented

### 2.1 Worker database connection-role enforcement — CONFIRMED, FIXED

**Before:** `apps/worker/src/config.ts` validated only the URL scheme. Four
`DATABASE_URL_*` variables could be mixed up (relay URL in `DATABASE_URL_KERNEL`), point at
`postgres`, `migrator`, or an owner role, and the worker would start and run the loop under
that identity. `pg_hba`/`pgpass` mapping was never verified either.

**After:**
- `WORKER_ROLE_BY_VARIABLE` pins each variable to its documented role
  (`app_relay`, `app_sample`, `app_audit_chainer`, `app_kernel`), derived from
  `db/migrations/cluster/0001_roles.sql`, `cluster/0002_kernel_roles.sql` and SAD v2.1 §10.4.
- `FORBIDDEN_RUNTIME_ROLES` rejects `postgres`, `migrator`, `owner_*`, `*_reader` outright.
- Two variables may not reuse the same user@host/database triple (prevents one loop silently
  borrowing another's role).
- Errors name the variable, expected role and observed role — **never** the password or the
  rest of the connection string.
- New `apps/worker/src/runtime/role-preflight.ts` asks the server for the *effective*
  session before any loop starts: `current_user` must equal the expected role, the session
  must not be `rolsuper`, must not have `rolbypassrls`, and must not be a member of
  `postgres`/`migrator`/`owner_*`/`*_reader` (membership is the escalation route).
- `WorkerRuntimeService.onApplicationBootstrap` now awaits
  `verifyRuntimeRoles(...)` and **fails closed** before starting consumers, timer, relay or
  the audit chainer.

**Tests:** `apps/worker/src/config.spec.ts` — 18 tests (wrong-role per variable, forbidden
roles, non-Postgres scheme, missing username, no-password-leak assertion, bad schema names).

### 2.2 Public ID HMAC secret strength — CONFIRMED, FIXED

**Before:** `apps/api/src/config.ts` accepted `PUBLIC_ID_SECRET` as any non-empty string.

**After:** `MIN_PUBLIC_ID_SECRET_BYTES = 32`, measured with `Buffer.byteLength(value,'utf8')`
so multi-byte secrets are not miscounted. Placeholders (`REPLACE_WITH…`, `CHANGE_ME…`) are
rejected so a copied `.env.example` cannot start a production API. The secret value never
appears in an error message. No change was made to the public-id wire format, key
derivation, or `PublicIdCodec`, so existing identifiers keep verifying
(backward compatibility preserved by construction).

**Tests:** 7 new cases in `apps/api/src/config.spec.ts` (empty, too short, 31 vs 32 bytes,
multi-byte measurement, placeholders, no secret leakage).

### 2.3 ISSUE-003 background tenant authorization — CONFIRMED, FIXED

**Before:** `withTenantTx` treated `ctx.client === 'worker' || ctx.client === 'test'` as
proof of trust and then accepted **any** caller-supplied `tenantId`. A string label was the
whole authorization check, and the no-context path silently fabricated a
`client: 'worker'` context, so any code path without a bound context could pick any tenant.

**After:** authority is an explicit capability object
(`libs/kernel/src/context/background-authority.ts`):

- `grantBackgroundAuthority({ principal, source, tenants, operations })` mints a frozen,
  symbol-branded capability. `tenants` is an explicit list or `'any'`; `operations` is
  `tenant-scoped` and/or `global`.
- `isBackgroundAuthority()` brand-checks the object, so a plain object that imitates the
  shape is **not** a grant.
- `withTenantTx` now requires a real capability for background work; a granted principal may
  only act for tenants inside its grant, must name the tenant explicitly, and a tenant-less
  (global) scope needs a separate `global` grant.
- `RequestContext.authority` defaults to `null`, so every HTTP request carries no capability
  and keeps the strict interactive rules (tenant/user/correlation must match the
  authenticated context).
- The no-context path no longer fabricates trust: `TenantDatabase` must be constructed with
  `backgroundAuthority`, otherwise it throws `TENANT_AUTHORITY_MISSING`.
- Tests use `grantTestAuthority()`, which refuses to run when `NODE_ENV=production`,
  requires a `test:` principal prefix, and emits a clearly-marked `test:<suite>` grant — so
  there is **no production bypass for tests**.
- New `TenantAuthorityMissing` error with i18n key `errors.tenant_authority_missing`
  (Arabic + English), keeping AC-052 intact.

**Tests:** `tests/integration/k04-transactions.int.spec.ts` now covers: authority inside its
grant succeeds; **bare `client:'worker'` label selecting another tenant is rejected**;
forged plain-object authority is rejected; out-of-grant tenant is rejected; unnamed tenant is
rejected; no-context instance without a grant is rejected. The two former tests that
*asserted the insecure behaviour* were replaced.

## 3. Gate results (observed)

| Command | Result |
|---|---|
| `npx tsc --noEmit -p tsconfig.json` | **PASS** |
| `npx vitest run` (unit + integration) | **PASS — 341 tests, 27 files** |
| `npm run check:dev-auth` | **PASS** |
| `npm run db:roles` / `db:migrate` / `db:template` | **PASS** |

Baseline before changes was 121 unit + 191 integration = 312. After: **341**
(+18 worker config, +7 API secret, +6 ISSUE-003 replaced/added = net +29).

## 4. NOT DONE — honest status

The following items from the task specification were **not** started or completed. They are
**NOT RUN**, not PASS:

| Item | Status |
|---|---|
| 3.4 SECURITY DEFINER enumeration + `public` schema `CREATE` verification | **NOT RUN** |
| 3.5 RLS threat-model documentation + extra tests | **NOT RUN** |
| 3.6 Consumer interruptible backoff / fatal-error health | **NOT RUN** (code inspected: `consumer.ts` still sleeps up to 5 min via a plain `setTimeout`, and `ConsumerRegistryService` still swallows a fatal loop rejection into a log line) |
| 3.7 Timer recurrence semantics ADR (replay-all vs coalesce) | **PARTIAL** — startup-ordering guarantee was made real (`TimerLoopService.runFirstTick()` is awaited before the relay starts, replacing a comment that promised an ordering the code did not enforce). Recurrence semantic is still `due_at + interval` (replay-all burst) and **needs an owner ADR**. |
| 3.8 HTTP idempotency integration test | **NOT RUN** — no production write route exists; the interceptor/adapter have unit tests only |
| 3.9 K-11 contracts / traceability vs acceptance criteria | **NOT RUN** |
| 3.10 CI read-through | Inspected only; CI still has no `check:money` ordering issue found, but no changes made |
| 4.x Repository hygiene (`session-ses_e149.md`, `Ai/UCS-Project-main/`, `env-fix.md`, `apps/.gitkeep`, weird `Resource` filename) | **NOT STARTED** |
| 4.3 Documentation consistency (README status table, issues.md addendum, agent guides, context maps) | **NOT STARTED** |
| Phase 0 demo / API+worker runtime smoke | **NOT RUN** |
| `npm run check` (aggregate) | **NOT RUN** |

## 5. Readiness verdict

**NOT READY** — three high-priority security items are now fixed and test-backed, but the
remaining hardening items, the repository housekeeping, the documentation reconciliation and
the aggregate gate run are outstanding. No authoritative document, migration, fixture or test
was deleted, and no applied migration was edited.
