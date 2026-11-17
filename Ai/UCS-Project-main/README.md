# UMS — Phase 0 Kernel

Integrated University Management System. Phase 0 builds the kernel and platform
components every later module depends on: tenant isolation, transactions, audit,
messaging, idempotency, contracts, and the module generator.

This README is a **status and handoff document**, not a source of product scope.
For scope and design use the authoritative documents listed under
[Authoritative documents](#authoritative-documents).

---

## Current state (snapshot: 2026-11-17)

Phase 0 is **partially complete**. The kernel core is working and tested; the
application layer, remaining gates, and part of the security remediation are not.

| Component | State | Notes |
|---|---|---|
| K-01 Repo & tooling (strict TS, Vitest, ESLint money rule, dependency-cruiser) | **Done** | Lint, typecheck and boundaries pass |
| K-02 DB roles, migrations, privilege model | **Done** | Roles are cluster-wide; `ucs_template` clone per test |
| K-03 Request context (ALS, correlation, context logger) | **Done** | |
| K-04 `withTenantTx` + P-05 transaction-boundary guard | **Done** | |
| K-05 Tenant isolation RLS (T01–T09, T12) | **Done (DB level)** | Cross-tenant module function returns 403 + audit; no HTTP route yet |
| K-06 `shared` (uuidv7, public ids + HMAC, Money, UTC, i18n errors) | **Done** | Includes ISSUE-013/014/015 hardening (uncommitted) |
| K-07 Audit (per-tenant SHA-256 hash chain, partitions, append-only guards) | **Done** | Segment verification fixed (ISSUE-006) |
| K-08 Outbox + Relay (gap-free `log_seq`, fencing epoch, E-01/E-02) | **Done** | |
| K-09 Consumers (inbox, offset, DLQ, replay) | **Done** | 12 tests |
| K-10 Idempotency (service + decorator + interceptor logic) | **Done (kernel)** | `runIdempotent()` is framework-free; no Nest adapter yet |
| K-11 Contract registry + client generation | **Partial** | 3 event schemas + `check:contracts`; no OpenAPI/TS/Dart clients |
| K-12 Kernel timers (`job_schedule`, `job_due`) | **Not started** | |
| K-13 Files-lite | **Deferred** | Moved to Phase 2 by the approved plan |
| K-14 Module generator | **Not started** | `npm run g:module` points to a missing file |
| K-15 CI architecture gates | **Partial** | `rls`/`indexes`/`contracts`/`grants` pass; `pools`/`traceability`/`dev-auth` missing; no CI workflow |
| `apps/api`, `apps/worker` | **Not started** | `apps/` contains only `.gitkeep` |
| `npm run demo:phase0`, `docs/kernel-guide.md` | **Not started** | Target files do not exist |

Test count has grown from 117 to **177 passing tests in 13 files**.

---

## Verification (observed, not assumed)

Run on 2026-11-17 against PostgreSQL 17 in this sandbox:

| Command | Result |
|---|---|
| `tsc --noEmit` | passed (0 errors) |
| ESLint (money rule included) | passed |
| `check:boundaries` (dependency-cruiser) | passed — 41 modules, 62 dependencies |
| Full Vitest run | **177 tests, 13 files, all passing** |
| `check:rls` | OK (`sample`) |
| `check:indexes` | OK (`sample`) |
| `check:contracts` | OK (3 contracts) |
| `check:grants` | OK |
| `npm run check:agent-config` | PASS — validates 10 agents, 8 commands, 20 Skills and repository path references; warns about documented missing snapshot paths/scripts. |

### `check:grants` modelling note

An earlier version of the check reported 17 false positives: every function
owned by the NOLOGIN roles `relay_reader` / `consumer_reader` appeared to grant
EXECUTE to `migrator`. `migrator` is a member of those roles so it can create
functions owned by them, and `has_function_privilege()` reports that inherited
privilege as if it were a grant.

The check now does two separate things:

1. It reads **explicit** ACL entries with `aclexplode(proacl)` and compares them
   with the 0007 allowlist.
2. It asserts that only `migrator` may be a member of a function-owner role, so
   no runtime application role can inherit owner privileges.

Both negative cases were exercised before the fix was accepted:

```text
GRANT EXECUTE ... TO app_sample        -> FAILED (explicit grant outside allowlist)
GRANT relay_reader TO app_sample       -> FAILED (runtime role in owner role)
restore                                -> OK
```

Do not replace this with a blanket `migrator` allowlist; that would hide the
membership risk the second check exists to catch.

---

## Test suites

| File | Tests | Covers |
|---|---|---|
| `libs/shared/src/shared.spec.ts` | 34 | K-06 + ISSUE-013/014/015 (public id v2, canonical base32, Money) |
| `libs/kernel/src/context/context.spec.ts` | 18 | K-03 request context, correlation, logger |
| `tests/integration/k02-database.int.spec.ts` | 10 | K-02 roles, privileges, migration idempotency, template clone |
| `tests/integration/k04-transactions.int.spec.ts` | 15 | K-04 LOCAL settings, timeouts, nesting, P-05 |
| `tests/integration/k05-rls.int.spec.ts` | 16 | K-05 FORCE RLS, cross-tenant denial |
| `tests/integration/k05-ac039-cross-tenant.int.spec.ts` | 7 | AC-039 403 + `SECURITY.CROSS_TENANT_ACCESS` (module level) |
| `tests/integration/k07-audit.int.spec.ts` | 17 | K-07 hash chain, tamper detection |
| `tests/integration/k08-relay.int.spec.ts` | 18 | K-08 crash windows, fencing, dedup, G1 |
| `tests/integration/k09-consumer.int.spec.ts` | 12 | K-09/E-07/E-08/E-09/E-11/G4 inbox, offset, DLQ |
| `tests/integration/k10-idempotency.int.spec.ts` | 9 | K-10 claim-in-transaction, reuse, retention, concurrency |
| `tests/integration/k15-security-definer.int.spec.ts` | 9 | ISSUE-001/002/028 PUBLIC EXECUTE, role allowlist, `SECURITY DEFINER` |
| `tests/integration/k16-audit-verify-segments.int.spec.ts` | 10 | ISSUE-006 bounded-segment chain verification |
| `tests/smoke.spec.ts` | 2 | toolchain smoke |

Integration tests never mock the database. Each file clones `ucs_template` and
connects as the real application role (`app_sample`, `app_relay`,
`app_audit_chainer`, `reporting_reader`), so the guarantees under test are the
ones PostgreSQL actually enforces.

---

## Repository layout

```
apps/                     API and worker applications — NOT YET CREATED
libs/
  kernel/                 context, tenant transaction, idempotency
  platform/audit/         audit append + chain verification
  platform/messaging/     outbox, relay, consumer
  modules/sample/         demo module used by the Phase 0 exit criteria
  shared/                 ids, public ids, Money, time, errors, i18n
db/
  migrations/             0002..0007, cluster/ roles, superuser/ guards
  schemas-contract/       <module>.<event>.v<N>.json
tools/
  ci/                     check-rls, check-indexes, check-contracts, check-grants
  contracts/              schema comparison and breaking-change helpers
  db/                     migrate.ts, test-db.ts
  eslint-rules/           no-number-money
tests/integration/        real-PostgreSQL suites
docs/                     authoritative product/architecture documents
```

---

## Authoritative documents

Documents were moved under `docs/`. Use these paths:

| Concern | Path |
|---|---|
| Accepted MVP scope and sequencing | `docs/Implementation Plan/MVP_Implementation_Plan.md` |
| Functional/business requirements | `docs/BRD Document/BRD.md` |
| Target architecture (authoritative SAD) | `docs/SAD Document/HLD/SAD_v2-1.md` |
| Phase 0 execution detail | `docs/Implementation Plan/Phase0_Kernel_TDD_Plan.md` |
| Technical remediation spec (ISSUE-001..028) | `docs/issues/phase0/issues.md` |

`SAD_v3.md` and `SSD.md` were deleted by commit `0a89d0b` as superseded. Do not
reintroduce them as target sources.

> **Agent-environment note:** the repository-local OpenCode kit is maintained under `.opencode/`, with repository-wide rules in `AGENTS.md`. Its source paths must remain aligned with the `docs/` layout above. Run `npm run check:agent-config` after changing agents, Skills, commands, workflows, or their referenced paths.

---

## Requirements and local setup

- Node >= 22
- PostgreSQL >= 16 (17 in this sandbox)

```bash
npm install
# cluster roles + database + migrations + test template
npm run db:migrate -- --template
npm test
```

Environment variables (all optional; defaults target a local trust-auth cluster):

| Variable | Default |
|---|---|
| `PGHOST` | `127.0.0.1` |
| `PGPORT` | `5432` |
| `PGDATABASE` | `ucs` |
| `DATABASE_URL` | `postgres://migrator@127.0.0.1:5432/ucs` |
| `ADMIN_DATABASE_URL` | `postgres://postgres@127.0.0.1:5432/postgres` |

### Running in this Termux sandbox

`/usr/bin/env` is absent, so `npm`/`npx` fail with `bad interpreter`. Start
PostgreSQL if needed and call the JS entrypoints directly:

```bash
pg_ctl -D /data/data/com.termux/files/usr/var/lib/postgresql \
  -l /data/data/com.termux/files/usr/tmp/pg-ucs.log start
pg_isready -h 127.0.0.1 -p 5432

node node_modules/typescript/bin/tsc --noEmit
node node_modules/vitest/vitest.mjs run
node node_modules/eslint/bin/eslint.js . --rulesdir tools/eslint-rules
node node_modules/dependency-cruiser/bin/dependency-cruise.mjs \
  --config .dependency-cruiser.cjs apps libs tools
node node_modules/tsx/dist/cli.mjs tools/ci/check-rls.ts
```

Unit-only run without a database (the `--project` flags are broken, see
ISSUE-021):

```bash
node node_modules/vitest/vitest.mjs run libs tests/smoke.spec.ts
```

---

## Architecture invariants

- Modular monolith: `modules/*` may depend only on `kernel`, `platform`, and
  `shared`; `kernel` never depends on a module; a module is consumable only
  through its `*.public.ts` facade.
- Boundaries are enforced by `.dependency-cruiser.cjs`, not by convention.
- The database is the security boundary: `FORCE RLS` on every tenant-scoped
  table, `set_config(..., true)` inside each transaction, and no `BYPASSRLS`
  role anywhere.
- Money is `numeric`/decimal-string only; never JS `number` on a money path.
- Events go through the transactional outbox; consumers are at-least-once with
  inbox deduplication.
- `SAD_v2-1.md` is the approved architecture; `SAD_v3.md` is not.

---

## Remediation batch (committed 2026-11-17)

The security/remediation batch is committed as **`9dc01ee`**. It contains:

- `db/migrations/0007_security_hardening.sql`
- `db/migrations/superuser/0002_revoke_public_execute.sql`
- `tools/ci/check-grants.ts` (explicit ACL vs inherited membership; green, negative-tested)
- `tests/integration/k15-security-definer.int.spec.ts`
- `tests/integration/k16-audit-verify-segments.int.spec.ts`
- `libs/shared/src/public-id.ts` + `money.ts` + `shared.spec.ts` (ISSUE-013/014/015)
- `libs/modules/sample/src/items.ts` (minor cleanup)
- `.eslintrc.cjs` (lint override for the ESLint rule file)
- `docs/` document move (renames)
- `docs/issues/phase0/issues.md` (remediation spec)

The supplied snapshot also includes the repository-local OpenCode environment. The current V2 guide is `.opencode/README.md`; validate it with `npm run check:agent-config`. Check `git status` before committing so that existing user changes are preserved.

### Remediation status (from `docs/issues/phase0/issues.md`)

| Issue | Status |
|---|---|
| ISSUE-001 PUBLIC EXECUTE | Implemented and committed; `check:grants` green and negative-tested |
| ISSUE-002 `reporting_reader` INSERT | Implemented + tested (k15) |
| ISSUE-003 tenant-context override | **Open** — `withTenantTx` still accepts `options.tenantId` over an HTTP context |
| ISSUE-004 RLS threat model | **Open** — needs documented trust boundary |
| ISSUE-005 audit hash-chain anchoring | **Partial** — guards exist; no external anchor |
| ISSUE-006 segment verification | Fixed (0007 + k16) |
| ISSUE-007 outbox hardcodes `sample` | **Open** |
| ISSUE-008 global event counter | **Open** |
| ISSUE-009 backoff classification | **Partial** — `backoffDelayMs()` exists but is unused |
| ISSUE-010 consumer reconnect | **Open** |
| ISSUE-011 dynamic schema identifiers | **Open** |
| ISSUE-012 missing `*.public.ts` facades | **Open** |
| ISSUE-013/014 public-id HMAC/canonical base32 | Fixed in working tree (v2 codec) |
| ISSUE-015 Money edge cases | Fixed in working tree |
| ISSUE-016 idempotency HTTP adapter | **Open** |
| ISSUE-017/018 no API/worker app | **Open** |
| ISSUE-019 no module generator | **Open** |
| ISSUE-020 missing check scripts | **Open** (`pools`, `traceability`, `dev-auth`) |
| ISSUE-021 Vitest projects | **Open** |
| ISSUE-022 CI gates | **Open** — no `.github/` workflow and `npm run check` omits the gates |
| ISSUE-023..027 docs/readiness | **Open** |

---

# WHAT TO DO NEXT

> **Status at handoff:** the remediation batch is committed as `9dc01ee` and all
> available gates are green. Start with step 2.

Work in this order. Each step names its files and how to verify it.

### 1. Baseline: remediation batch (done, commit `9dc01ee`)

The following gate set is green on the committed tree. Re-run it after any
migration or privilege change:

```bash
node node_modules/typescript/bin/tsc --noEmit
node node_modules/eslint/bin/eslint.js . --rulesdir tools/eslint-rules
node node_modules/dependency-cruiser/bin/dependency-cruise.mjs \
  --config .dependency-cruiser.cjs apps libs tools
node node_modules/vitest/vitest.mjs run                       # 177 tests
node node_modules/tsx/dist/cli.mjs tools/ci/check-rls.ts
node node_modules/tsx/dist/cli.mjs tools/ci/check-indexes.ts
node node_modules/tsx/dist/cli.mjs tools/ci/check-contracts.ts
node node_modules/tsx/dist/cli.mjs tools/ci/check-grants.ts
```

Do not edit already-applied migrations; add corrective migrations instead.

### 2. Close Phase A security properly (next action)

- **ISSUE-003**: reject an `options.tenantId` on an HTTP request that differs
  from the authenticated context tenant; workers need an explicit authorized
  path. Add integration tests for allowed/denied worker and mismatched request.
- **ISSUE-004**: write the RLS threat model (what RLS protects against, what the
  application role can still do with arbitrary SQL) into the security docs.
- **ISSUE-005**: implement or explicitly schedule external hash anchoring for
  audit; document the residual superuser risk.
- Verify with real PostgreSQL roles, never as superuser.

### 3. Build `apps/api` and `apps/worker`

- `apps/api`: NestJS bootstrap, request context middleware, auth context
  interface, sample controller for `GET /api/v1/sample/items/:publicId`
  (AC-039 → 403 + audit), and the Nest adapter over `runIdempotent()`.
- `apps/worker`: relay loop, consumers, later timers.
- No business module may be imported except through `*.public.ts`; create the
  first real facades (ISSUE-012) as part of this step.
- Add the route sweep (K05-T11) over `SAMPLE_ROUTES`.
- Add `npm run demo:phase0` proving: write row + outbox + audit in one tenant
  transaction → relay → consumer applies exactly once → duplicate
  `Idempotency-Key` returns `DUPLICATE` with no second effect.

### 4. Finish K-11 (contracts → generated clients)

- Generate OpenAPI from the controllers added in step 3, then generate the
  TypeScript web client and Dart Flutter client in CI.
- Add drift detection: generated output must match committed output.
- Keep `check:contracts` green and add a breaking-change scenario.

### 5. Remaining Phase 0 components

- **K-12 timers**: `kernel.job_schedule`, due-job publication through the kernel
  outbox, exactly-once even with two workers (`SKIP LOCKED`).
- **K-14 generator**: emit module folders, `*.public.ts`, migration with RLS +
  outbox/inbox/offset/DLQ/idempotency tables, manifest, and tests; a generated
  module must pass every gate without manual edits.
- **K-15 remaining gates**: implement `check:pools`, `check:traceability`
  (against `docs/traceability.json`), `check:dev-auth`; add a CI workflow; make
  `npm run check` run all gates.
- **ISSUE-021**: define real Vitest `unit`/`integration` projects.
- **ISSUE-009/010/011**: use the backoff helper and classify errors; add
  reconnect/error handling to the consumer; validate/allowlist dynamic schema
  identifiers in relay/consumer.

### 6. Documentation and traceability

- Reconcile `AGENTS.md` with the `docs/` move.
- Create `docs/traceability.json` linking every Phase 0 AC/BR to test IDs.
- Refresh this README's status and test table after each milestone — never claim
  a command passed unless it was run.

### Phase 0 exit criteria (do not declare Phase 0 done without all of these)

1. `check:boundaries`, `check:rls`, `check:indexes`, `check:grants`,
   `check:pools`, `check:contracts`, `check:traceability`, `check:dev-auth` all
   green in CI.
2. Full test suite green against real PostgreSQL, including the AC-039 HTTP
   route and the all-routes sweep.
3. `apps/api` + `apps/worker` runnable, and `demo:phase0` demonstrates the
   single-transaction write + event + audit + idempotent replay end to end.
4. A second generated module passes all gates unchanged.
5. No known open P0/P1 remediation issue without a written, owner-approved
   deferral.

### Guardrails for the next agent

- Use `SAD_v2-1.md`, the accepted MVP plan, and the BRD; never `SAD_v3.md`.
- Do not weaken RLS, grants, tests, or architecture checks to get green.
- Do not use superuser/owner connections to prove application tenant isolation.
- Do not edit applied migrations; add corrective ones.
- Do not expand MVP scope from this README; read the source documents.
- Report failed/blocked/not-run items explicitly.
