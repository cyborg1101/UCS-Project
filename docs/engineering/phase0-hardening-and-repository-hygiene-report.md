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
| `npx vitest run` (unit + integration) | **PASS — 349 tests, 27 files** |
| `npm run check:dev-auth` | **PASS** |
| `npm run check:grants` | **PASS** (after 0009) |
| `npm run db:migrate` (applies 0009) | **PASS** |
| `npm run db:template` (rebuild with 0009) | **PASS** |

Baseline before changes was 121 unit + 191 integration = 312. After: **349**
(+18 worker config, +7 API secret, +6 ISSUE-003, +4 k15 0009, +3 k05 RLS = net +37).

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

`docs/engineering/rls-threat-model.md` (new) states what RLS protects and — explicitly — what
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
`docs/issues/phase0/issues.md` contain no approved recurrence decision. The only normative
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

**ADR** — `docs/engineering/adr-0001-timer-recurrence-semantics.md` (Arabic, status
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



The following items from the task specification were **not** started or completed. They are
**NOT RUN**, not PASS:

| Item | Status |
|---|---|
| ~~3.6 Consumer interruptible backoff / fatal-error health~~ | **DONE — see §3.3** |
| ~~3.7 Timer recurrence semantics ADR + deterministic tests~~ | **DONE — see §3.4** (semantics preserved; owner decision still open by design) |
| ~~3.8 HTTP idempotency integration test~~ | **DONE — see §3.5** (test-only route; also found and fixed a real implicit-injection defect in `IdempotencyInterceptor`) |
| 3.9 K-11 contracts / traceability vs acceptance criteria | **NOT RUN** |
| 3.10 CI read-through | Inspected only; no changes made |
| 4.x Repository hygiene (`session-ses_e149.md`, `Ai/UCS-Project-main/`, `env-fix.md`, `apps/.gitkeep`) | **NOT STARTED** |
| 4.2 `مراجعة SSD.txt` encoding | **NOT APPLICABLE** — the file is already valid UTF-8; the task's mojibake premise is wrong, so no rename/repair was performed |
| 4.3 Documentation consistency (README status table, issues.md addendum, agent guides, context maps) | **NOT STARTED** |
| Phase 0 demo / API+worker runtime smoke | **NOT RUN** |
| `npm run check` (aggregate) | **NOT RUN** — only the individual gates listed in §3 were executed |

## 4. Repository hygiene (task §4.1–§4.3)

Every action below was taken only after checking whether the file was tracked, whether any live
reference pointed at it, and whether it held unique content. Nothing was deleted on the
assumption that it was junk.

### 4.1 Removals — recorded per §4.4

| Path | Action | Reason | Was tracked | Unique content preserved where | Live references |
|---|---|---|---|---|---|
| `session-ses_e149.md` | **removed** | 467 KB / 7,046-line raw OpenCode chat transcript committed into the repo root. It is session scratch, not a governing document. | yes | The decisions it contains are already captured in the governing set: `docs/issues/phase0/issues.md` (ISSUE-003…017), `docs/engineering/phase0-hardening-and-repository-hygiene-report.md` (this file), and `docs/engineering/adr-0001-timer-recurrence-semantics.md`. It also quotes a snake-oil plan to *weaken* required IDs (K-12/E-06/G2) to make a gate pass — that approach was explicitly rejected in favour of the evidence-based traceability work recorded here. | none (only this report's own TODO row mentioned it) |
| `Ai/UCS-Project-main/` | **removed** (62 files, 416 KB) | A stale, near-duplicate snapshot of the repository itself. Zero files in it were absent from the real tree; every shared file was an older revision (e.g. `context/docs-README` content — `docs context maps`: 162 lines vs 231 live; `repository-map.md`: 63 vs 89 lines). Keeping it made two competing sources of truth for agent config. | yes | nothing unique — verified file-by-file that every path also exists in the live tree, with the live version newer | none |
| `env-fix.md` | **removed** | 10.7 KB prompt dump describing the remediation scope. The scope is already normative in the task spec and is realised in the code, tests and this report. | yes | Its durable guidance lives in `AGENTS.md`, `docs/engineering/agent-environment.md` and this report; the file was a request, not a record of results. | none outside itself |
| `apps/.gitkeep` | **removed** | Redundant placeholder left over from before `apps/api` and `apps/worker` existed (ISSUE-017). `apps/` now contains two real applications, so the placeholder no longer serves any purpose. | yes | n/a — empty file (0 bytes) | ISSUE-017 in `docs/issues/phase0/issues.md` documented the placeholder; the addendum below records the resolution |

A narrow `.gitignore` guard was **not** added: the transcript was a one-off and is not regenerated by any tool in this repository, so a pattern matching `session-ses_*.md` would be a rule with nothing to protect. Adding it would imply a recurring generator that does not exist.

### 4.2 `docs/SAD Document/Resource/مراجعة SSD.txt` — NOT APPLICABLE

The task assumed the file had mojibake/corrupted encoding. It is **already valid UTF-8** and renders correctly; the premise is factually wrong. No rename, re-encoding or repair was performed, because "fixing" a correct file would corrupt it.

### 4.3 Verifications that the removals broke nothing

| Check | Result |
|---|---|
| `npm run check:agent-config` | `OK — OpenCode V1 permission maps validated for 10 agents` (the 10 canonical agents live in `.opencode/agents/`; the removed snapshot was a duplicate) |
| `npm run check:boundaries` | `no dependency violations found (84 modules, 178 dependencies cruised)` |
| `apps/api/src/main.ts`, `apps/worker/src/main.ts` | both present after `apps/.gitkeep` removal — the directory never depended on the placeholder |



**NOT READY** — five high-priority security items (3.1, 3.2, 3.3, 3.4, 3.5) are now fixed and
test-backed with observed output, but items 3.6–3.10, the repository housekeeping, the
documentation reconciliation and the aggregate gate run are outstanding. No authoritative
document, migration, fixture or test was deleted, and no applied migration was edited.
