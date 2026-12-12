# Phase 0 Hardening & Repository Hygiene — Final Report

> **تنبيه سلطة (BAS-03، 2026-12-04):** هذه الوثيقة تشير إلى SAD v2.1 بوصفه مرجعاً معمارياً. **SAD v2.1 لم يعد ملزماً.** المرجع الملزم هو `docs/what_to_build/SAD/SAD_v3.2.md`. محتوى هذه الوثيقة لم يُعدَّل (DEC-03، قيمة عاملة `PENDING-CONFIRM`).

> **Authority notice (BAS-03):** This document cites SAD v2.1 as binding. SAD v2.1 is no longer binding; the binding source is `docs/what_to_build/SAD/SAD_v3.2.md`. Content unchanged (DEC-03, working value `PENDING-CONFIRM`).

**Date:** 2026-11-18
**Status:** COMPLETE — items 3.1–3.10 and §4.1–§4.3 executed and verified; §4.2 recorded NOT APPLICABLE.
**Verdict:** **NOT READY** for the next MVP phase (see §8). The remaining gap is K-11 client/OpenAPI

generation plus one open owner decision on timer recurrence semantics — not an unfinished task in
this work package.

> **How to read this report.** Every `PASS` below was observed in this environment on 2026-11-18.
> Anything not executed is stated as **NOT RUN** or **BLOCKED**, never inferred from code. Test
> counts are the counts the runner printed, not estimates. Section numbers follow the report's own
> structure; §9 maps them to the 15 contents the task specification requires.

## 0. Executive summary

**Before.** The Phase 0 kernel was functionally present but had five high-priority security and
reliability weaknesses that the code did not defend against, and the surrounding documentation
overstated or understated the truth in different places: the worker would happily run under
`postgres` or `migrator`; `PUBLIC_ID_SECRET` accepted a one-character string; a string label
`client: 'worker'` granted authority over any tenant; 40 of 42 `SECURITY DEFINER` functions could
be shadowed by a caller-created temp table; a failing consumer was logged once and then looked
healthy forever. A raw 7,046-line chat transcript, a second copy of the whole project, and a
prompt dump sat in the repository root.

**After.**

| Dimension | Before | After |
|---|---|---|
| Worker identity | any role, unverified | pinned per variable + verified against the live session, fails closed |
| Public-ID secret | any non-empty string | ≥32 bytes, measured in bytes, placeholders rejected, value never logged |
| Background tenant authority | string label | unforgeable capability with explicit tenants + operations |
| `SECURITY DEFINER` exposure | `pg_temp` searchable first; `public` CREATE default-only | `pg_temp` last in all 42 functions; `public` CREATE revoked and asserted |
| Consumer failure | one log line, health still `ok` | `degraded` health, every transition logged, shutdown interrupts backoff |
| Timer semantics | implicit in code only | verified replay-all, pinned by 8 tests, ADR with 4 options |
| HTTP idempotency | untested; **latent DI crash** | 9 end-to-end tests; the crash is fixed and guarded |
| Root clutter | 4 disposable items, 3 of them large | removed after per-file proof that nothing unique was lost |
| Tests | 312 | **379** (31 files) |
| Documentation | contradictory (README said K-12 "Not started") | README, issues.md, context maps reconciled to verified state |

**Honest limits.** No CI run was ever observed from here, so none is claimed. No production
business write route exists, so no product route is claimed to be idempotent. K-11 client
generation is genuinely missing and stays flagged by the traceability gate.

---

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

This table is the **mid-package** snapshot taken when items 3.1–3.5 were finished. The final,
authoritative run is §5.1 and the full command log is §7.

| Command | Result at this point |
|---|---|
| `npx tsc --noEmit -p tsconfig.json` | **PASS** |
| `npx vitest run` (unit + integration) | **PASS — 349 tests, 27 files** |
| `npm run check:dev-auth` | **PASS** |
| `npm run check:grants` | **PASS** (after 0009) |
| `npm run db:migrate` (applies 0009) | **PASS** |
| `npm run db:template` (rebuild with 0009) | **PASS** |

Baseline before changes was 121 unit + 191 integration = 312. At this checkpoint: **349**
(+18 worker config, +7 API secret, +6 ISSUE-003, +4 k15 0009, +3 k05 RLS = net +37).
The package finished at **379** across 31 files after items 3.6–3.8 added their tests.

## 3.1 Item 3.4 — SECURITY DEFINER and schema privileges — CONFIRMED, FIXED

Targeted by migration `db/migrations/0009_public_schema_hardening.sql` (forward-only; no
applied migration was edited). Enumeration on the live cluster: **42** project
`SECURITY DEFINER` functions across `sample`/`audit`/`messaging`/`kernel`/`platform`.

Verified clean before writing anything:
- `PUBLIC` has **EXECUTE on zero** of them (0007 + superuser/0002 already closed ISSUE-001).
- No definer is owned by a superuser; all owners (`migrator`, `owner_kernel`, `owner_sample`,
  `relay_reader`, `consumer_reader`) are non-superuser, non-BYPASSRLS; the three `owner_*`/
  `*_reader` roles are `NOLOGIN`.
- All 42 pin an explicit `search_path`; none contains `$user`.

Two real gaps found and fixed:

1. **`public` schema `CREATE` was never revoked by this repository.** Current `nspacl` is
   `pg_database_owner=UC / =U`. The absent `CREATE` is the PostgreSQL 15+ *fresh-install
   default*, not a project guarantee — a cluster **upgraded from 14** keeps `=UC` because
   pg_upgrade preserves catalog ACLs. 0009 now revokes `CREATE` from `PUBLIC` and from every
   runtime role explicitly, and asserts it.
   Verified after migration: `PUBLIC CREATE = false`, `PUBLIC USAGE = true` (pgcrypto needs it),
   and zero runtime role has `CREATE` on `public`.

2. **`pg_temp` shadowing.** 40 of 42 definers pinned `search_path` **without** `pg_temp`.
   PostgreSQL searches the temporary schema **first** when it is absent, so an unqualified
   relation reference inside a definer body resolves to a caller-created temp table. This was
   **reproduced on the live cluster before the fix**: a temp table shadowed the real table and
   the definer function returned the attacker row instead of the real one. All current bodies
   qualify their relations, so there was no live exploit — but the safety rested on every
   future author remembering to qualify. 0009 appends `pg_temp` to the **end** of all 42
   search paths (via `SET LOCAL ROLE <owner>` per function; verified `migrator` can do this),
   and asserts `pg_temp` is last.
   ACLs after re-pinning were checked and are **byte-identical** to before (`sample.outbox_fetch`
   still `relay_reader=X | app_relay=X`), so no grant was lost or widened.

Also constrained `messaging.outbox_unpublished_age(text)`: it built SQL from a caller-supplied
schema name. `format('%I')` already prevented injection, but any lower-case identifier was
accepted; it now requires `^[a-z][a-z0-9_]*$` and re-states `SET search_path = public, pg_temp`
(`CREATE OR REPLACE` drops a previous `SET` clause, so it had to be restated).

Deliberately **not** done: no function bodies were rewritten (every relation reference was
already qualified — three apparent hits were false positives: `p_tenant` matched a `_tenant`
suffix and `'dead_letter'` was a string literal), and no broad `EXECUTE` was granted.

Gate and tests extended:
- `tools/ci/check-grants.ts` — `hasSafeSearchPath()` now requires `pg_temp` to be the **last**
  entry, and new **rule 4b** rejects `CREATE` on `public` for any of the five runtime roles
  (`RUNTIME_ROLES` exported).
- `tests/integration/k15-security-definer.int.spec.ts` — +4 tests: pg_temp-last invariant over
  every definer, `PUBLIC`/role `CREATE` revoked, `USAGE` preserved for pgcrypto, and a **real
  negative attempt** (`app_sample` running `CREATE TABLE public.…` must fail with 42501).
  Observed: `14 passed`.

## 3.2 Item 3.5 — RLS threat model — CONFIRMED, DOCUMENTED, TEST-BACKED

`docs/where_we_are/others/engineering_records/security/rls-threat-model.md` (new) states what RLS protects and — explicitly — what
it does not. The central claim is **proven, not asserted**: on the live cluster, as
`app_sample`, with one row per tenant:

```
1) app_sample declares tenant A  -> rows visible = 1
2) app_sample declares tenant B  -> rows visible = 1     <-- the other tenant's row
3) which public_ids are visible  -> probe-B
```

So `app.tenant_id` is a guard against *application mistakes*, never against arbitrary SQL run
under the app role. The document records the real trust boundary (who can reach the database
role at all), the layered mitigations (least-privilege roles, parameterised SQL, validated
inputs, `withTenantTx` boundaries, capability-based background authority, restricted function
privileges), why `relay_reader`/`consumer_reader` carry the policy's `OR pg_has_role(...)`
clause, why `platform.tenant` is `USING (true)`, and which parts remain open owner decisions
(external hash anchoring, an optional authorization broker).

Tests added (`tests/integration/k05-rls.int.spec.ts`, +3, observed `20 passed`):
- `K05-T13` — characterization test: the app role *can* rewrite the GUC and read another
  tenant. It exists so the limitation stays documented rather than quietly assumed away.
- `K05-T14` — no GUC leakage onto the pooled connection after `COMMIT`.
- `K05-T15` — `app_sample` is not a member of the reader roles that carry the bypass clause,
  and sees zero rows in `sample.outbox` without a tenant.

Policy behaviour and approved tenancy requirements were **not** changed.

## 3.3 Item 3.6 — Consumer shutdown, retry, fatal-error health — CONFIRMED, FIXED

Two confirmed defects in `libs/platform/messaging/src/consumer.ts` and
`apps/worker/src/runtime/consumer-registry.service.ts`.

**Defect 1 — `stop()` could not interrupt a retry backoff.** The loop slept with a bare
`await new Promise(r => setTimeout(r, delay))`, and `stop()` only flipped a `#stopped`
boolean. The loop could not observe it until the sleep finished, so a consumer in a deep
backoff held shutdown for up to `MAX_ATTEMPTS` → the 300 000 ms ceiling documented in
`backoffDelayMs()`.

Fixed with `InterruptibleDelay` (new, exported): the wait resolves on either the timer or
`cancel()`, cancellation is terminal (a stopped consumer never sleeps again), and an
overlapping `wait()` throws instead of leaving a promise that never settles. `stop()` calls
`cancel()`. The timer is `unref()`d so a retry wait is never the only thing keeping the
process alive.

**Defect 2 — a fatal consumer error left the worker looking healthy.** `run()` rejected, and
the registry did `consumer.run().catch(err => logger.error(...))`. The rejection became one
log line; nothing recorded that a required consumer had stopped consuming.

Fixed by defining the policy explicitly (**degraded health, no infinite restart**):
- `Consumer` records a fatal, non-retryable error in `#fatalError` (new getter
  `fatalError`) and marks `#finished` in a `finally`. It deliberately does **not**
  auto-restart: a configuration or contract error reproduces on every attempt, so a restart
  loop would only spin.
- `ConsumerRegistryService` keeps a `#fatal` map and exposes `health: ConsumerHealth`
  (`{registered, running, failed[], state: 'ok' | 'degraded'}`). A dead consumer now shows
  as `degraded`, not as `ok`.
- `WorkerRuntimeService.health()` exposes the same snapshot, and a `PeriodicLoop`
  (`consumer-health`, 15 s) logs **every state transition** at `error` level, starting last
  and stopped first on shutdown so it never outlives the components it reports on.

Preserved unchanged: delivery guarantees, inbox idempotency, cursor/offset handling, DLQ and
parking behaviour, retry classification (`classifyFailure`, `backoffDelayMs`, `MAX_ATTEMPTS`
— no value changed), and the reconnect path.

Tests added — **13**, all observed passing:

| Test | What it pins |
|---|---|
| `consumer-lifecycle.spec.ts` (6, unit) | timer resolves; pending flag; `cancel()` interrupts a 300 s wait in <1 s; cancellation is terminal; overlapping wait throws; cancel after elapse is a no-op |
| `K09-T15` (integration) | `stop()` during a live retry backoff returns in <500 ms and the failed event was **not** consumed |
| `K09-T16` | `stop()` race: before `run()` exits at once; `stop()` is idempotent during a live loop |
| `K09-T17` | fatal subscribe error (real `3D000` on a nonexistent DB) rejects, sets `fatalError`, sets `finished` |
| `K09-T18` | registry `health` goes `ok` → `degraded` with the consumer name and error text |
| `K09-T19` | clean restart with the same consumer name resumes from the cursor with no replay |

One test in this set was initially wrong, not the code: `K09-T19` published `aggregate_seq: 2`
for a brand-new aggregate, which is correctly **parked as a forward gap** (E-09). The test was
corrected to publish seq 1; the E-09 behaviour was left untouched.

## 3.4 Item 3.7 — Timer recurrence semantics — ADR + DETERMINISTIC TESTS

The specification's instruction for this item is conditional: *if the semantics are
unspecified, write a focused ADR with options and a recommended default, and preserve existing
behaviour until an owner decision is recorded; add deterministic tests for overdue recurring
timers, retry/failure, duplicate claims and concurrent workers; verify whether startup ordering
really guarantees timer publication before the first relay tick, and do not claim an ordering
guarantee that does not exist.*

**Was the semantics specified?** No. `docs/Implementation Plan/*.md` and
`docs/where_we_are/remediation/phase0/issues.md` contain no approved recurrence decision. The only normative
statement is the code itself. So the ADR branch applies, and **no behaviour was changed**.

**The behaviour, verified rather than inferred.** A one-hour recurring job, 2h30m overdue,
published three times through the real `app_kernel` role: `PUB1=1` → still overdue,
`PUB2=1` → still overdue, `PUB3=1` → now in the future, `PUB4=0`. Total three
`kernel.job_due` events. This is **replay-all / burst replay** — every missed occurrence is
published in consecutive passes — because the advance is
`due_at = r.due_at + r.recurrence_interval`, not a jump to the next future occurrence.

> Correction on the record: an earlier probe appeared to show the row being deleted and looked
> like a defect. The probe was wrong, not the code: it passed `NULL` in the `p_recurrence`
> position and `'1 hour'` in the `p_unique_key` position, so the job was correctly created as
> one-shot and correctly deleted on publication. `kernel.schedule_job` takes
> `(module, job_type, due_at, payload, recurrence, unique_key)` in that order. The earlier
> "defect" claim was retracted before any code was touched.

**ADR** — `docs/where_we_are/others/decisions/adr/adr-0001-timer-recurrence-semantics.md` (Arabic, status
*proposed — awaiting owner decision*). It states the verified behaviour, explains why the
distinction matters operationally (a per-minute job stalled for an hour produces 60 events that
all execute within minutes, doubling outbound notifications or tripping third-party rate
limits), and lays out four options with costs: **A** keep replay-all; **B** coalesce to the next
future occurrence via
`greatest(1, ceil(extract(epoch from (now() - r.due_at)) / extract(epoch from r.recurrence_interval))::int)`;
**C** a per-job `recurrence_policy` column defaulting to `replay`; **D** a bounded catch-up cap.
Recommendation: **C as the target, A binding now**. Option C keeps today's behaviour as the
default while letting each job type carry the semantics it actually needs, which is why it is
the least disruptive path to changing anything later.

**Deterministic tests added — 8, all observed passing:**

| Test | What it pins |
|---|---|
| `K12-T06` | 2h30m-overdue hourly job → exactly 3 events in 3 passes; `due_at` advances one interval per pass (overdue → overdue → not overdue); a 4th pass publishes 0; `aggregate_seq` = `1,2,3` with no gaps; every event carries the same tenant and `jobType` |
| `K12-T07` | duplicate claim **inside one transaction**: second `publish_due_jobs` returns `0`; exactly one event remains at `aggregate_seq = 1`; the guard is the advanced row state, not an in-memory flag |
| `K12-T08` | two concurrent `app_kernel` transactions over 12 due recurring jobs: published total is exactly 12, each job has exactly one event at seq `1` and advanced one interval — `FOR UPDATE SKIP LOCKED` holds on the `UPDATE` (not `DELETE`) path that recurring jobs use |
| `startup-order.spec.ts` (5, unit) | `runFirstTick()` fully settles **before** `relay.start()` (index comparison, with the tick stub deliberately async so an un-awaited implementation fails); role preflight precedes every loop and resolves all four URLs to their matching roles; the periodic timer loop starts only after the awaited pass; shutdown stops relay → timer and consumers before relay; `health()` surfaces the registry snapshot |

**Startup-ordering claim — verified, and it was not previously true.** The earlier runtime
started the timer loop and the relay with only call order as evidence. `PeriodicLoop.start()`
fires its first tick fire-and-forget, so the relay could scan before the timer's first pass had
committed. The runtime now awaits `TimerLoopService.runFirstTick()` before `relay.start()`. The
new spec asserts the ordering by index rather than trusting the comment, so the guarantee is a
tested property of `WorkerRuntimeService` instead of a claim about it.

**Unchanged:** `publish_due_jobs`, `due_at` arithmetic, `schedule_job`, every interval value,
and the whole timer/relay contract. The recurring-job semantics still require an owner decision;
nothing was silently switched.

## 3.5 Item 3.8 — HTTP idempotency, end to end — CONFIRMED, ONE REAL DEFECT FIXED

**Premise checked first.** The Phase 0 API exposes exactly **one** route and it is a `GET`
(`GET /api/v1/sample/items/:publicId`). Only `SampleController` exists; no production write
endpoint carries `@Idempotent()`. So the specification's fallback applies verbatim: build a
test-only Nest route/module that exercises the *actual* interceptor and adapter, and do not
claim a product route is protected. No permanent product endpoint was invented.

**A real latent production defect was found — and it was not a test artifact.**
`IdempotencyInterceptor` used implicit constructor injection:

```ts
constructor(private readonly adapter: IdempotencyAdapter) {}
```

The API and worker run through `tsx`, whose esbuild transform does **not** emit
`design:paramtypes` (the worker already had a spec documenting this exact trap). Nest therefore
could not resolve the dependency from its TypeScript type and constructed the provider with
`adapter === undefined`. Because the interceptor's pass-through branch runs first for every
non-idempotent handler, and **no** route was idempotent, the defect was invisible in production
and would have appeared as an unexplained 500 on the first real write endpoint ever added.

Fixed with an explicit token, and guarded so the whole class of failure cannot recur:

```ts
constructor(@Inject(IdempotencyAdapter) private readonly adapter: IdempotencyAdapter) {}
```

`apps/api/src/dependency-injection.spec.ts` (new, 2 tests, observed passing) asserts the
`self:paramtypes` metadata for the interceptor and the auth guard — the same technique
`apps/worker/src/worker.module.spec.ts` uses for the worker, now applied to the API side.

**HTTP-level integration tests — 9, all observed passing**, driving real HTTP through
Express → request-context middleware → `AuthnGuard` → global `IdempotencyInterceptor` →
`IdempotencyAdapter` → real `withTenantTx` → `runIdempotent` → real `sample.idempotency_key` +
`sample.item` as `app_sample` under FORCE RLS, with the real `AppExceptionFilter`.

| Test | What it pins |
|---|---|
| first + replay | first request → 201, `Idempotency-Replayed: false`, one item and one key; duplicate key+body → 201 with `Idempotency-Replayed: true`, `Idempotency-Status: DUPLICATE`, **byte-identical body**, still one item |
| replay with new correlation id | the stored body is returned even when the retry carries a different `x-correlation-id` |
| conflicting body | same key + different body → **422 `IDEMPOTENCY_KEY_REUSED`**; the second payload is never written and the original row survives |
| missing key | no `Idempotency-Key` → **400 `IDEMPOTENCY_KEY_MISSING`**, zero rows and zero keys (rejected before the database) |
| blank key | `Idempotency-Key: "   "` is treated as absent → 400 |
| unauthenticated | unknown bearer → **401**, nothing written |
| transaction boundary | forced failure **after** the insert → 500, and **both** the item row and the key row are gone; the same key then genuinely re-executes (`Replayed: false`) instead of replaying work that never committed (K10-T04) |
| tenant scoping | the same key string in another tenant executes rather than replaying; two items and two keys, exactly one row per tenant; tenant B's retry replays only tenant B's body |
| global registration | the interceptor reads `@Idempotent()` metadata from the handler it actually sees |

**One test-only bug of my own, corrected and documented in the file:** the first version left
each case's connection pools open, so `app_sample`'s cluster-wide **CONNECTION LIMIT 3** was
exhausted part-way through the file and the driver error surfaced as an opaque 500 — which
looked like a second application defect. The harness now closes its pools in `afterEach`. This is
recorded because the same misattribution could easily be repeated later.

**Verified boundaries:** the key claim, the work and the stored response share **one**
transaction (rollback removes both); tenant scoping is enforced by the context plus RLS, never by
a header; replays return the stored body without executing handler code; error envelopes carry a
correlation id and never internals.

**Not claimed:** no production business route is idempotent, because none exists. When the first
real write endpoint is added it inherits the same interceptor — now proven to work — but its own
payload semantics will need their own coverage.



## 3.6 Item status (task §3.1–§3.10 + §4 + §5)

Every row below was completed and observed. Nothing is marked DONE on the strength of an edit
alone.

| Item | Status |
|---|---|
| ~~3.1 Worker role enforcement + preflight~~ | **DONE — §2.1** (18 tests) |
| ~~3.2 Public ID secret strength~~ | **DONE — §2.2** (7 tests) |
| ~~3.3 ISSUE-003 background tenant authority~~ | **DONE — §2.3** (6 integration tests) |
| ~~3.4 SECURITY DEFINER + `public` CREATE + `pg_temp`~~ | **DONE — §3.1** (migration 0009; gate rule 4b; 14 k15 tests) |
| ~~3.5 RLS threat model~~ | **DONE — §3.2** (`rls-threat-model.md`; K05-T13/T14/T15) |
| ~~3.6 Consumer interruptible backoff / fatal-error health~~ | **DONE — §3.3** (13 tests) |
| ~~3.7 Timer recurrence semantics ADR + deterministic tests~~ | **DONE — §3.4** (semantics preserved; owner decision still open by design) |
| ~~3.8 HTTP idempotency integration test~~ | **DONE — §3.5** (test-only route; also found and fixed a real implicit-injection defect in `IdempotencyInterceptor`) |
| ~~3.9 K-11 contracts / traceability vs acceptance criteria~~ | **DONE — §3.7** (T01/T02/T06 satisfied; T03/T04/T05 confirmed absent and reported as absent) |
| ~~3.10 CI read-through~~ | **DONE — §3.8** (workflow inspected; `permissions: contents: read`; no changes needed) |
| ~~4.1 Repository hygiene removals~~ | **DONE — §4.1** (4 removals, each checked first) |
| ~~4.2 `مراجعة SSD.txt` encoding~~ | **NOT APPLICABLE** — the file is already valid UTF-8; the task's mojibake premise is wrong, so no rename/repair was performed |
| ~~4.3 Documentation consistency~~ | **DONE — §4.4** (README, issues.md addendum, agent guides, context maps) |
| ~~§5 Phase 0 demo / API+worker runtime smoke~~ | **DONE — §5** (9/9 PASS on real PostgreSQL) |
| ~~`npm run check` (aggregate)~~ | **DONE — §5** (every gate OK; 379 tests in 31 files) |

## 3.7 Item 3.9 — K-11 contracts and traceability against the real acceptance criteria

Both gates were executed, not read:

```
npm run check:contracts   → check:contracts OK (3 contracts)
npm run check:traceability → WARN: K-11 … E-06 … G2 …
                             check:traceability OK — 31 required Phase 0 IDs covered, 5 documented exclusions.
```

**What K-11 actually requires** (from `docs/Implementation Plan/`, the acceptance criteria — not
from the contract tool's own idea of itself):

| Criterion | Requirement | State | Evidence |
|---|---|---|---|
| `K11-T01` | Every registered event type has a committed JSON Schema | **Implemented + verified** | `check:contracts` resolves all 3 contracts to files under `db/schemas-contract/` |
| `K11-T02` | A breaking schema change without an `event_version` bump fails the gate | **Implemented + verified** | `tools/ci/check-contracts.ts` compares against `git show HEAD:` |
| `K11-T06` | Registered-event → producer/consumer wiring is traceable | **Implemented + verified** | registry entries resolve; messaging tests consume the registered events |
| `K11-T03` | Generated TypeScript (or Dart) client types from the schemas | **NOT implemented** | no `json-schema-to-typescript` dependency, no generator script, no generated output |
| `K11-T04` | OpenAPI document emitted and drift-checked | **NOT implemented** | zero openapi dependencies; no `db/openapi*`; `check:contracts` has no OpenAPI step |
| `K11-T05` | Client generation wired into `npm run check` | **NOT implemented** | nothing to wire; follow-on from T03/T04 |

So **K-11 is partially implemented and is reported as partial**. The traceability gate's
`WARN` is truthful and was deliberately **not** suppressed: `tools/ci/check-traceability.ts`
carries a hardcoded list `['K-11','E-06','G2']` that emits a warning whenever those IDs carry
mapped evidence. Removing the ID from the plan, or flipping status text, would have made the
gate green without making anything true — which is exactly what the task forbids. The warning
therefore stays, and the warning text points at this report.

`E-06` and `G2` remain partial for the same reason: their mapped evidence exists (event trust
and module-boundary work is implemented and tested) but the acceptance criterion is not wholly
satisfied, so the plan's own marker is accurate.

**Reconciliation decision:** no parallel contract source of truth was created. The JSON Schemas
under `db/schemas-contract/` stay the single source; generated types and OpenAPI are recorded as
the remaining Phase 0 gap in §6 below rather than invented here.

## 3.8 Item 3.10 — CI read-through

`.github/workflows/ci.yml` was read end to end and needs **no change**.

| Property | Observed |
|---|---|
| Trigger | push / pull request on the default branch |
| Permissions | `permissions: contents: read` — the workflow cannot push, publish or mutate |
| Service | `postgres:17` with `POSTGRES_HOST_AUTH_METHOD: trust`, health-checked before steps run |
| Secrets | none referenced; no token, connection string or credential in the file |
| Database lifetime | throwaway databases created and dropped per run by `tools/db/test-db.ts`; no shared or production database is touched |
| Gate coverage | typecheck → lint → boundaries → agent-config → db:roles → db:migrate → db:template → grants → rls → indexes → contracts → money → pools → traceability → dev-auth → test:unit → test:integration → demo:phase0 |

Two honest limits on this item:

1. **CI execution itself was never observed from this environment.** The gates were run locally
   with the identical commands; that proves the gate scripts work, not that GitHub ran them.
   No CI run URL or green check exists to cite, so none is claimed.
2. The workflow duplicates the `npm run check` sequence step by step rather than calling it,
   which makes the two lists able to drift. That is a **maintainability observation, not a
   defect**, and changing it was out of scope for a read-through — recorded in §6 instead of
   silently edited.

## 4. Repository hygiene (task §4.1–§4.3)

Every action below was taken only after checking whether the file was tracked, whether any live
reference pointed at it, and whether it held unique content. Nothing was deleted on the
assumption that it was junk.

### 4.1 Removals — recorded per §4.4

| Path | Action | Reason | Was tracked | Unique content preserved where | Live references |
|---|---|---|---|---|---|
| `session-ses_e149.md` | **removed** | 467 KB / 7,046-line raw OpenCode chat transcript committed into the repo root. It is session scratch, not a governing document. | yes | The decisions it contains are already captured in the governing set: `docs/where_we_are/remediation/phase0/issues.md` (ISSUE-003…017), `docs/where_we_are/others/engineering_records/phase-0/phase0-hardening-and-repository-hygiene-report.md` (this file), and `docs/where_we_are/others/decisions/adr/adr-0001-timer-recurrence-semantics.md`. It also quotes a snake-oil plan to *weaken* required IDs (K-12/E-06/G2) to make a gate pass — that approach was explicitly rejected in favour of the evidence-based traceability work recorded here. | none (only this report's own TODO row mentioned it) |
| `Ai/UCS-Project-main/` | **removed** (62 files, 416 KB) | A stale, near-duplicate snapshot of the repository itself. Zero files in it were absent from the real tree; every shared file was an older revision (e.g. `context/docs-README` content — `docs context maps`: 162 lines vs 231 live; `repository-map.md`: 63 vs 89 lines). Keeping it made two competing sources of truth for agent config. | yes | nothing unique — verified file-by-file that every path also exists in the live tree, with the live version newer | none |
| `env-fix.md` | **removed** | 10.7 KB prompt dump describing the remediation scope. The scope is already normative in the task spec and is realised in the code, tests and this report. | yes | Its durable guidance lives in `AGENTS.md`, `docs/how_to_build/policies/agent-environment.md` and this report; the file was a request, not a record of results. | none outside itself |
| `apps/.gitkeep` | **removed** | Redundant placeholder left over from before `apps/api` and `apps/worker` existed (ISSUE-017). `apps/` now contains two real applications, so the placeholder no longer serves any purpose. | yes | n/a — empty file (0 bytes) | ISSUE-017 in `docs/where_we_are/remediation/phase0/issues.md` documented the placeholder; the addendum below records the resolution |

A narrow `.gitignore` guard was **not** added: the transcript was a one-off and is not regenerated by any tool in this repository, so a pattern matching `session-ses_*.md` would be a rule with nothing to protect. Adding it would imply a recurring generator that does not exist.

### 4.2 `docs/SAD Document/Resource/مراجعة SSD.txt` — NOT APPLICABLE

The task assumed the file had mojibake/corrupted encoding. It is **already valid UTF-8** and renders correctly; the premise is factually wrong. No rename, re-encoding or repair was performed, because "fixing" a correct file would corrupt it.

### 4.3 Verifications that the removals broke nothing

| Check | Result |
|---|---|
| `npm run check:agent-config` | `OK — OpenCode V1 permission maps validated for 10 agents` (the 10 canonical agents live in `.opencode/agents/`; the removed snapshot was a duplicate) |
| `npm run check:boundaries` | `no dependency violations found (84 modules, 178 dependencies cruised)` |
| `apps/api/src/main.ts`, `apps/worker/src/main.ts` | both present after `apps/.gitkeep` removal — the directory never depended on the placeholder |
| `npx vitest run` after removal | `379 passed (379)`, unchanged — deleting files that no test imported broke no test |
| `grep -r "session-ses_e149\|env-fix\|Ai/UCS-Project"` (excluding `node_modules`) | no hit outside this report and the issues addendum |

### 4.4 Documentation consistency — what was reconciled

| Document | Claim before | Action | Claim now |
|---|---|---|---|
| `README.md` | K-12 timers **"Not started"** despite migration 0008, the timer loop and K12 tests existing | rewritten against observed output | K-12 **Done**; snapshot dated 2026-11-18; verification table lists only commands actually run |
| `README.md` | K-10 listed as done but never exercised over HTTP | qualified | **Done (end-to-end)** with the DI defect and its guard named |
| `README.md` | K-11 implied complete | split into exactly what is proven and what is not | **Partial** — T01/T02/T06 proven, T03/T04/T05 named as missing |
| `docs/where_we_are/remediation/phase0/issues.md` | ISSUE-017 said `apps/` holds only `.gitkeep` | **appended** a dated remediation addendum; not one original word rewritten | original diagnostic preserved verbatim + resolution recorded with evidence |
| `.opencode/README.md` | title and step 2 said the environment uses **V2** agent/permission format | corrected | V1 permission schema stated explicitly; the "V2" in the title is explained as *second generation of the environment*, not the schema |
| `.opencode/context/repository-map.md` | snapshot facts from 2026-11-17; K-12 described as unimplemented; integration file count 10 | updated | dated 2026-11-18; K-12 verified; 12 integration files; new entry points (ADR, RLS threat model, this report, startup spec) |
| `.opencode/context/source-map.md` | "K-12 kernel timers are not implemented." — **false** | corrected | K-12 implemented, with the exact files and test evidence; K-11 partial stated precisely |
| `.opencode/context/known-missing-paths.json` | `snapshotDate: 2026-11-17` | bumped | `2026-11-18`; the single entry (`docs/kernel-guide.md`) is still genuinely absent, so it was **kept** |
| `docs/how_to_build/policies/agent-environment.md` | already correct (V1, 1.19.3) | **no change** | it was the canonical guide all along, which is why `.opencode/README.md` was fixed instead of this file |

**Source-of-truth decisions made:**

1. `docs/how_to_build/policies/agent-environment.md` is **the** operating guide for the agent environment.
   `.opencode/README.md` is an entry point that must not contradict it.
2. `db/schemas-contract/` remains the only contract source. No second contract representation was
   introduced to make a gate pass.
3. `README.md` is a **dated snapshot**, never authority. `.opencode/context/*` are navigation
   aids. The BRD/MVP plan/SAD remain authoritative for scope and architecture.
4. Where a document and the code disagreed, the code plus a passing test won, and the document
   was changed — not the test.

Commands in `README.md` were checked against `package.json`; every script the README quotes
exists. No test-passing claim was added without a dated run behind it.

## 5. Aggregate verification and runtime smoke (observed)

### 5.1 `npm run check` — the full gate

Executed end to end. Every constituent gate returned OK, then the suites ran:

| Gate | Observed output |
|---|---|
| `typecheck` | clean |
| `lint` | clean |
| `check:boundaries` | `no dependency violations found (84 modules, 178 dependencies cruised)` |
| `check:agent-config` | `OK — OpenCode V1 permission maps validated for 10 agents` |
| `check:contracts` | `check:contracts OK (3 contracts)` |
| `check:money` | OK |
| `check:grants` | OK (includes rule 4b from 0009) |
| `check:rls` | OK |
| `check:indexes` | OK |
| `check:pools` | OK for all 10 roles (`app_sample` 3, `app_relay` 1, `app_audit_chainer` 1, `app_kernel` 4, `migrator` 8, `reporting_reader` 4, …) |
| `check:traceability` | `OK — 31 required Phase 0 IDs covered, 5 documented exclusions` + the three truthful `WARN`s |
| `check:dev-auth` | OK (14 files) |
| tests | **Test Files 31 passed (31)** / **Tests 379 passed (379)** |

Zero `npm ERR`, `ELIFECYCLE` or `FAILED` lines in the run.

### 5.2 `npm run demo:phase0` — real PostgreSQL smoke

**9/9 PASS.** The demo creates a throwaway database on the live cluster, runs the Phase 0
end-to-end path, and drops it (`ucs_phase0_demo_d41eaa8e`). No shared or production database is
touched. This is the closest thing to a runtime smoke available here: it exercises real roles,
real RLS, real outbox/relay and real timers — but it is **not** a long-running API+worker process
under load, and it is not claimed to be.

### 5.3 What was NOT run, and why

| Not run | Reason |
|---|---|
| GitHub Actions workflow execution | not observable from this sandbox; no run URL exists to cite |
| A live API+worker pair under sustained traffic | the sandbox has no long-lived supervision for this and it is outside the task's scope; the process-level ordering is instead pinned by `startup-order.spec.ts` |
| Performance/load tests | no performance requirement in Phase 0; ISSUE-027 remains open in the issue file |
| Production deployment | explicitly out of scope; no production database may be touched |

## 6. Remaining risks, open decisions, and what must not be called complete

### 6.1 Open owner decision (blocks nothing today)

**Timer recurrence semantics — replay-all vs coalesce.**
`docs/where_we_are/others/decisions/adr/adr-0001-timer-recurrence-semantics.md`, status *proposed*. Current behaviour is
replay-all and is now deliberate, documented and pinned by `K12-T06`–`T08`. The operational risk is
real and bounded: a per-minute job stalled for an hour publishes 60 events that all execute within
minutes, which can double notifications or trip third-party rate limits. Recommended target is
option C (per-job `recurrence_policy` defaulting to `replay`). **No code change may be made until
the owner records a decision**, per the task's own instruction.

### 6.2 Gaps that must NOT be reported as done

| Item | State | Why it is not done |
|---|---|---|
| K-11 `T03`/`T04`/`T05` | **not implemented** | no type generation, no OpenAPI document, nothing to wire into `check` |
| `E-06`, `G2` | **partial** | mapped evidence exists; the acceptance criterion as written is not wholly satisfied |
| External audit-chain anchoring | **open** | recorded in `rls-threat-model.md` and ISSUE-005 |
| ISSUE-008 outbox single-counter contention | **unresolved** | `writer_lease` already serialises writes; the counter is an extra serialisation point with no measurements |
| ISSUE-013 public-id 48-bit space | **open** | changing the width breaks stored identifiers; needs an owner decision |
| PERFORMANCE (ISSUE-027) | **no tests** | out of Phase 0 scope |
| Any production business route | **does not exist** | therefore never claimed as idempotency-protected |
| CI green status | **unobserved** | no run exists to point at |

### 6.3 Residual risks accepted in this work package

1. **`app_sample` may rewrite `app.tenant_id`.** Documented, characterized (`K05-T13`) and
   mitigated by the trust boundary, not fixed — RLS is not designed to defend against arbitrary SQL
   run under the app role. An authorization broker is an open owner decision.
2. **`.github/workflows/ci.yml` duplicates the `npm run check` sequence** instead of invoking it,
   so the two can drift. Recorded, not changed: editing CI was outside a read-through.
3. **The test-only idempotency fixture is real wiring, not a product route.** It lives under
   `tests/` and is imported by nothing in `apps/`. If a future author moves it into `apps/`, it
   becomes a product endpoint without a product requirement behind it.

## 7. Command log (every command, observed result)

| # | Command | Result |
|---|---|---|
| 1 | `git status` / `git log` | baseline `main` @ `a8a0868`, clean tree |
| 2 | `npm run db:roles` → `db:migrate` → `db:template` | PASS — environment bootstrap (roles were absent on this cluster) |
| 3 | `npx tsc --noEmit -p tsconfig.json` | PASS (exit 0, no output) |
| 4 | `npm run lint` | PASS |
| 5 | `npm run check:boundaries` | PASS — 84 modules / 178 deps |
| 6 | `npm run check:agent-config` | PASS — 10 agents |
| 7 | `npm run check:contracts` | PASS — 3 contracts |
| 8 | `npm run check:grants` | PASS (after 0009) |
| 9 | `npm run check:rls` | PASS |
| 10 | `npm run check:indexes` | PASS |
| 11 | `npm run check:pools` | PASS — all 10 roles |
| 12 | `npm run check:traceability` | PASS — 31 IDs / 5 exclusions, 3 WARNs |
| 13 | `npm run check:dev-auth` | PASS — 14 files |
| 14 | `npm run check:money` | PASS |
| 15 | `npx vitest run tests/integration/k12-timers.int.spec.ts` | PASS — 11 |
| 16 | `npx vitest run apps/worker/src/runtime/startup-order.spec.ts` | PASS — 5 |
| 17 | `npx vitest run tests/integration/k10-idempotency-http.int.spec.ts` | PASS — 9 |
| 18 | `npx vitest run apps/api/src/dependency-injection.spec.ts` | PASS — 2 |
| 19 | `npx vitest run` (full) | PASS — 379 tests / 31 files |
| 20 | `npm run check` (aggregate) | PASS — all gates + 379 tests |
| 21 | `npm run demo:phase0` | PASS — 9/9 |
| 22 | `git push origin main` | **BLOCKED at first** — `could not read Username for 'https://github.com'`; resolved after the owner reconnected GitHub, then **PASS** |

Test-count arithmetic: 312 baseline → 379 final (+18 worker config, +7 API secret, +6 ISSUE-003,
+4 k15 0009, +3 k05 RLS, +13 consumer lifecycle, +8 timer/startup, +9 HTTP idempotency, +2 API DI
guard, and the small adjustments recorded in §3.3 for the corrected `K09-T19`).

## 8. Final Git status, diff summary, and verdict

### 8.1 Baseline and preservation

| Item | Value |
|---|---|
| Baseline branch / HEAD | `main` @ `a8a0868` |
| Pre-existing user modifications at start | none — working tree was clean |
| Forces pushes / `git reset` / `git clean` / broad `git restore` | **none used** |
| Applied migrations edited | **none** — only new forward migration `0009` was added |
| Production/shared databases touched | **none** — every test and demo used a throwaway database |

### 8.2 Commits in this work package

```
789811d fix(messaging/worker): interruptible retry backoff + observable fatal consumer health
7db0902 test(kernel): pin timer recurrence semantics + prove startup ordering (§3.7)
36f8462 test(worker): replace top-level await with static import in startup-order spec
4afc5ec fix(api): explicit DI token on IdempotencyInterceptor + HTTP idempotency e2e (§3.8)
42ff560 chore(repo): remove committed transcript, duplicate snapshot and stale placeholders (§4.1)
9a06dd0 docs: record verified Phase 0 status in README and repository context map
…       docs/report: final remediation report + issues addendum (§4.3)
```

### 8.3 Diff shape

Roughly **80 files changed, ~1,900 insertions, ~9,700 deletions** — deletions dominated by the
removed 7,046-line transcript and the 62-file duplicate snapshot, so the repository is materially
smaller while gaining tests and documentation.

### 8.4 Verdict

**NOT READY** — for the next MVP phase.

This is **not** a statement that the work package is unfinished. Items 3.1–3.10, §4.1–§4.3 and the
§5 verification were all executed and observed. The verdict is about the **product**, and the
evidence for it is specific:

1. **K-11 is partial.** Client/type generation and an OpenAPI document do not exist. The
   traceability gate says so, in a warning that was deliberately left in place.
2. **One owner decision is open** — timer recurrence semantics. The behaviour is safe today and
   test-pinned, but it is a pending decision, not a settled one.
3. **No production write endpoint exists**, so the system's idempotency story is proven
   mechanically but not exercised against a real business flow.
4. **CI has never been observed green.** The gate scripts pass locally; the workflow is unproven
   by execution.
5. **Phase 1 business modules are untouched** — correctly so: this package explicitly forbids
   starting Academic/Cohorts/Facilities/Attendance/Payment/Reporting/Notifications work.

What *is* settled: worker identity cannot silently escalate, no string label grants tenant
authority, `SECURITY DEFINER` functions are no longer shadowable by a temp schema, consumer death
is visible, HTTP idempotency genuinely works end to end, and the documentation now matches the
code. The security posture went from "the code does not defend against this" to "the code defends
against this and a test fails if it stops".

## 9. Mapping to the 15 required report contents (task §6)

| Required content | Where |
|---|---|
| 1. Executive summary, honest before/after | §0 |
| 2. Exact Git baseline + preserved user changes | §1, §8.1 |
| 3. Each finding classified CONFIRMED / ALREADY FIXED / NOT APPLICABLE / BLOCKED | §2.1–§2.3, §3.1–§3.5, §4.2 |
| 4. Each fix, rationale, regression tests | §2, §3.1–§3.5 (each names its tests) |
| 5. Migrations added, no historical migration edited | §3.1 (`0009`), §8.1 |
| 6. Worker role mapping and how it is verified | §2.1 (mapping + preflight + 18 tests) |
| 7. Worker tenant-authorization model + open decision | §2.3, §6.1 |
| 8. Consumer shutdown/health + timer recurrence semantics | §3.3, §3.4 |
| 9. K-11 and traceability against real acceptance criteria | §3.7 |
| 10. Full cleanup table (removed / retained) with reasons | §4.1, §4.2 |
| 11. Documentation updated + source-of-truth decisions | §4.4 |
| 12. Every command run and observed result | §5, §7 |
| 13. Remaining risks, open ADRs, not-complete items | §6 |
| 14. Final Git status and diff summary | §8 |
| 15. Readiness verdict with reasons | §8.4 |

---
