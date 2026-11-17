# UMS — Phase 0 Kernel

Integrated University Management System. Phase 0 builds the kernel and platform
components every later module depends on: tenant isolation, transactions, audit,
messaging, idempotency, contracts, and the module generator.

This README is a **status and handoff document**, not a source of product scope.
For scope and design use the authoritative documents listed under
[Authoritative documents](#authoritative-documents).

---

## Current state (snapshot: 2026-11-17)

Phase 0 is **partially complete**. The kernel, API, worker, module generator and
Phase 0 demo now exist, and the local gates listed below pass. Client generation,
timers and CI wiring remain open. Do not claim READY.

| Component | State | Notes |
|---|---|---|
| K-01 Repo & tooling (strict TS, Vitest, ESLint money rule, dependency-cruiser) | **Done** | Lint, typecheck and boundaries are existing gates |
| K-02 DB roles, migrations, privilege model | **Done** | Roles are cluster-wide; `ucs_template` clone per test |
| K-03 Request context (ALS, correlation, context logger) | **Done** | |
| K-04 `withTenantTx` + P-05 transaction-boundary guard | **Done** | |
| K-05 Tenant isolation RLS (T01–T09, T12) | **Done (DB level)** | Cross-tenant module function returns 403 + audit; API sample controller now exists |
| K-06 `shared` (uuidv7, public ids + HMAC, Money, UTC, i18n errors) | **Done** | Includes ISSUE-013/014/015 hardening |
| K-07 Audit (per-tenant SHA-256 hash chain, partitions, append-only guards) | **Done** | Segment verification fixed (ISSUE-006) |
| K-08 Outbox + Relay (gap-free `log_seq`, fencing epoch, E-01/E-02) | **Done** | |
| K-09 Consumers (inbox, offset, DLQ, replay) | **Done** | Covered by the integration project |
| K-10 Idempotency (service + decorator + interceptor logic) | **Done (kernel)** | API adapter exists in `apps/api/src/idempotency/`; end-to-end HTTP path not re-verified here |
| K-11 Contract registry + client generation | **Partial** | 3 event schemas + `check:contracts`; OpenAPI/TS/Dart client generation remains the gap |
| K-12 Kernel timers (`job_schedule`, `job_due`) | **Not started** | |
| K-13 Files-lite | **Deferred** | Moved to Phase 2 by the approved plan |
| K-14 Module generator | **Done** | `tools/generators/module/generate.ts`; 25 generator unit tests pass |
| K-15 CI architecture gates | **Partial** | `pools`/`traceability`/`dev-auth`/`agent-config` exist and pass locally; `.github/workflows/ci.yml` runs the gates with PostgreSQL 17, and `npm run check` includes the DB/security gates. No CI run has been observed in this environment |
| `apps/api`, `apps/worker` | **Implemented** | Sources and `apps/api/.env.example` present; not smoke-run in this documentation pass |
| `npm run demo:phase0` | **Passing** | 9/9 criteria on real PostgreSQL, 2026-11-17 |
| `docs/kernel-guide.md` | **Missing** | Still absent |

**Verification counts (2026-11-17):** unit project **111 passing tests in 11 files**
(observed). Integration project: **123 passing tests in 10 files** (earlier
observation, not re-run in this pass). Phase 0 demo: **9/9**.

---

## Verification (observed, not assumed)

Observed on 2026-11-17 in this sandbox. This documentation pass re-ran only the
commands in this table; the remaining gates and the integration suite were not
re-run, so no result is claimed for them.

| Command | Result |
|---|---|
| `./node_modules/.bin/vitest run --project unit --reporter=dot` | **PASS — 111 tests, 11 files** |
| `node node_modules/tsx/dist/cli.mjs tools/demo/phase0.ts` | **PASS — 9/9**; throwaway DB created and dropped |
| `node node_modules/tsx/dist/cli.mjs tools/ci/check-pools.ts` | OK |
| `node node_modules/tsx/dist/cli.mjs tools/ci/check-traceability.ts` | OK — 30 required Phase 0 IDs, 6 documented exclusions; warns K-11/E-06/G2 partial |
| `node node_modules/tsx/dist/cli.mjs tools/ci/check-dev-auth.ts` | OK — 13 config/source files scanned |
| `node tools/ci/check-agent-config.mjs` | OK — 10 agents validated |
| `npm run test:integration` | **NOT RE-RUN** — earlier observation: 123 tests, 10 files |
| typecheck / lint / boundaries / DB gates (`rls`, `indexes`, `contracts`, `grants`) | **NOT RE-RUN** in this pass |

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

`vitest.workspace.ts` defines two named projects, both extending `vitest.config.ts`:

| Project | Tests | Covers |
|---|---|---|
| `unit` | **111 / 11 files** (verified 2026-11-17) | Shared/kernel context, API config/auth/request context/idempotency adapter, module generator, dev-auth and traceability checks, i18n, toolchain smoke |
| `integration` | **123 / 10 files** (earlier observation; not re-run in this pass) | K-02–K-10, K-15 and K-16 against real PostgreSQL |

Integration tests never mock the database. Each file clones `ucs_template` and
connects as the real application role (`app_sample`, `app_relay`,
`app_audit_chainer`, `reporting_reader`), so the guarantees under test are the
ones PostgreSQL actually enforces.

---

## Repository layout

```
apps/
  api/                    NestJS API: bootstrap, context, dev auth, sample route, idempotency adapter
  worker/                 Worker: relay loop, consumer registry, audit chain, runtime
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
  ci/                     checks: rls, indexes, contracts, grants, pools, traceability, dev-auth, agent-config
  contracts/              schema comparison and breaking-change helpers
  db/                     migrate.ts, test-db.ts
  demo/                   phase0.ts
  generators/module/      generate.ts
  eslint-rules/           no-number-money
tests/
  integration/            real-PostgreSQL suites
  unit/                   generator, check and i18n unit suites
docs/                     authoritative product/architecture documents + traceability.json
vitest.workspace.ts       named `unit` and `integration` projects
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

Termux has no `/usr/bin/env`, so the packaged `npm`/`npx` launchers fail with
`bad interpreter`. Working launchers are installed outside the repository; see
`docs/engineering/agent-environment.md`. Start PostgreSQL if needed, then either
use those wrappers or call the JS entrypoints directly:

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

Unit-only run without a database, using the named `unit` project:

```bash
node node_modules/vitest/vitest.mjs run --project unit
```

If the wrappers are not on `PATH`, the same commands work through
`node node_modules/tsx/dist/cli.mjs <script>`.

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

The supplied snapshot also includes the repository-local OpenCode environment. Agent permissions use the OpenCode **V1** schema; see `docs/engineering/agent-environment.md` and `.opencode/README.md`. Validate with `npm run check:agent-config`. Check `git status` before committing so that existing user changes are preserved.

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
| ISSUE-012 missing `*.public.ts` facades | **Partial** — `libs/modules/sample/src/sample.public.ts` exists; other module facades not verified |
| ISSUE-013/014 public-id HMAC/canonical base32 | Fixed in working tree (v2 codec) |
| ISSUE-015 Money edge cases | Fixed in working tree |
| ISSUE-016 idempotency HTTP adapter | **Partial** — `apps/api/src/idempotency/idempotency.adapter.ts` exists; end-to-end HTTP replay not re-verified |
| ISSUE-017/018 no API/worker app | **Implemented** — `apps/api` and `apps/worker` sources present; runtime not smoke-run in this pass |
| ISSUE-019 no module generator | **Implemented** — `tools/generators/module/generate.ts` + 25 unit tests |
| ISSUE-020 missing check scripts | **Implemented** — `pools`, `traceability`, `dev-auth` exist and pass locally |
| ISSUE-021 Vitest projects | **Fixed** — `vitest.workspace.ts` defines `unit` and `integration` |
| ISSUE-022 CI gates | **Fixed (definition)** — `.github/workflows/ci.yml` runs the gates with a PostgreSQL 17 service; `npm run check` includes the DB/security gates. CI execution not yet observed |
| ISSUE-023..027 docs/readiness | **Open** |

---

# Remaining work (verified gaps)

> **Status:** Phase 0 is still **partially complete**. The local gates and the
> Phase 0 demo pass, but the items below are not done. Do not claim READY.

1. **K-11 client generation.** Generate OpenAPI from the controllers, then the
   TypeScript web client and Dart Flutter client; add drift detection and a
   breaking-change scenario. Keep `check:contracts` green.
2. **K-12 kernel timers.** `kernel.job_schedule`, due-job publication through the
   kernel outbox, exactly-once even with two workers (`SKIP LOCKED`).
3. **K-13 files-lite.** Deferred to Phase 2 by the approved plan; do not
   implement it as part of Phase 0.
4. **CI execution.** The workflow and the full `check` chain now exist; run them
   on GitHub (or an equivalent Ubuntu + PostgreSQL 17 job) and record the result.
   Do not mark CI green until a real run is observed.
5. **Evidence gap: G2/E-06.** The full 500 ev/s soak is not present;
   `check:traceability` reports K-11/E-06/G2 as partial.
6. **`docs/kernel-guide.md`.** Still missing; create it only from verified
   behavior.
7. **Runtime smoke checks.** `npm run api` and `npm run worker` were not run in
   this pass; verify startup and configuration before calling them runnable.
8. **Remaining remediation issues.** Re-check `docs/issues/phase0/issues.md`
   against current code; do not rely on the status table above.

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
