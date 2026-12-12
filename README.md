# UMS — Phase 0 Kernel

> **Authority notice (BAS-03, 2026-12-04):** The binding architecture source is
> `docs/what_to_build/SAD/SAD_v3.2.md` (SAD v3.2). SAD v2.1 and SAD v3 are superseded and must not be
> used as binding. The execution plan is `docs/what_to_build/Mini_plans/phase-0-remediation/plan.md`.
> Working authority values are recorded as `PENDING-CONFIRM` in `docs/where_we_are/others/decisions/phase0-decisions-log.md`.

Integrated University Management System. Phase 0 builds the kernel and platform
components every later module depends on: tenant isolation, transactions, audit,
messaging, idempotency, contracts, and the module generator.

This README is a **status and handoff document**, not a source of product scope.
For scope and design use the authoritative documents listed under
[Authoritative documents](#authoritative-documents).

---

## Current state (snapshot: 2026-11-18)

Phase 0 is **partially complete — NOT READY**. The kernel, API, worker, module
generator, kernel timers and the Phase 0 demo exist, and `npm run check` passes
locally. OpenAPI/client generation (K-11) remains open. One green `ci.yml` run has now
been observed (run `48109686742`); the nightly suite has never run, so EC-23 is
not met.
Do not claim READY.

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
| K-10 Idempotency (service + decorator + interceptor) | **Done (end-to-end)** | HTTP path verified: 9 integration tests over real HTTP + PostgreSQL (`legacy/ts-kernel/tests/integration/k10-idempotency-http.int.spec.ts`). Fixed a real latent defect: `IdempotencyInterceptor` used implicit injection, so `adapter` was `undefined` under `tsx` |
| K-11 Contract registry + client generation | **Partial (unchanged)** | Verified: K11-T01 (3 schemas, naming pattern, missing schema fails), K11-T02 (`check:contracts` breaking-change baseline vs `HEAD`), K11-T06 (i18n keys, AC-052). **Not implemented:** K11-T03 generated TS types, K11-T04 OpenAPI emission + drift, K11-T05 TS/Dart clients — no generator or OpenAPI dependency exists. `check:traceability` warns K-11/E-06/G2 partial; that warning is accurate and was deliberately not suppressed |
| K-12 Kernel timers (`job_schedule`, `job_due`) | **Done** | `legacy/ts-kernel/db/migrations/0008_kernel_timers.sql`; K12-T01…T08 pass. Recurrence semantics (replay-all) are documented in `docs/where_we_are/others/decisions/adr/adr-0001-timer-recurrence-semantics.md` and pinned by tests; the owner decision on coalescing is still open |
| K-13 Files-lite | **Deferred** | Moved to Phase 2 by the approved plan |
| K-14 Module generator | **Done** | `legacy/ts-kernel/tools/generators/module/generate.ts`; 25 generator unit tests pass |
| K-15 CI architecture gates | **Partial** | `npm run check` observed passing end-to-end locally (every gate OK, 379 tests). `.github/workflows/ci.yml` now covers SAD §23.1 stages 1–8 by affected path: Rust fmt/clippy, the `xtask` gates, vectors, web and mobile rules, and a real PostgreSQL 17 migration chain; the quarantined TS kernel keeps its own job until Phase 1. Two decision-blocked gates (`check-sql`/DEC-13, `check-trace`/DOC-05) are pinned to their baseline exit codes, not waived. **Observed run:** `CI` #17, run ID `48109686742` at `94e43e7` — 11/11 jobs and 114/114 steps `success` (2026-12-08). A green badge does **not** mean all gates pass: stage 7 lives in `nightly.yml` (zero runs), and `flutter analyze` is skipped. `check-doc` moved into `rust-check` on 2026-12-09 (DEC-15 approved: recorded allowlist), where it passes with 15 recorded SD-02 exceptions printed every run — "no unrecorded finding", **not** "the SAD is consistent". See `docs/where_we_are/what_is_built/rising_up/phase-0-remediation/ci-01/reports/ci-01.md` |
| `legacy/ts-kernel/apps/api`, `legacy/ts-kernel/apps/worker` | **Implemented** | Sources and `legacy/ts-kernel/apps/api/.env.example` present. Worker startup ordering is proven by `legacy/ts-kernel/apps/worker/src/runtime/startup-order.spec.ts`; neither process was run as a live server here |
| `npm run demo:phase0` | **Passing** | 9/9 criteria on real PostgreSQL, observed 2026-11-18 |
| `docs/kernel-guide.md` | **Missing** | Still absent |

**Verification counts (2026-11-18):** full suite **379 passing tests in 31 files**
(observed via `npx vitest run`). Phase 0 demo: **9/9** (observed).

---

## Verification (observed, not assumed)

Everything in this table was re-run on 2026-11-18 in this sandbox. Nothing here
is carried over from an earlier observation.

| Command | Result |
|---|---|
| `npm run check` (aggregate) | **PASS** — typecheck, lint, boundaries, agent-config, contracts, money, grants, rls, indexes, pools, traceability, dev-auth and the full test suite |
| `npx vitest run` | **PASS — 379 tests, 31 files** (unit + integration) |
| `npm run demo:phase0` | **PASS — 9/9**; throwaway DB created and dropped |
| `npm run check:grants` | OK |
| `npm run check:rls` | OK (sample, kernel, audit) |
| `npm run check:indexes` | OK (sample, kernel) |
| `npm run check:pools` | OK — every role within its pool budget |
| `npm run check:contracts` | OK (3 contracts) |
| `npm run check:traceability` | OK — 31 required Phase 0 IDs, 5 documented exclusions; **warns** K-11/E-06/G2 partial (accurate; not suppressed) |
| `npm run check:dev-auth` | OK — 14 config/source files scanned; production rejects `DEV_AUTH_BYPASS` |
| `npm run check:agent-config` | OK — OpenCode V1 permission maps validated for 10 agents |
| `npm run check:boundaries` | OK — 84 modules, 178 dependencies, no violations |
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
| `unit` | **159 / 18 files** (verified 2026-11-18) | Shared/kernel context, API config/auth/request context/idempotency adapter/**DI metadata**, worker config/**startup ordering**, consumer lifecycle, module generator, dev-auth and traceability checks, i18n, toolchain smoke |
| `integration` | **220 / 13 files** (verified 2026-11-18) | K-02–K-10 (incl. HTTP idempotency), K-12 timers, K-15 and K-16 against real PostgreSQL |

Integration tests never mock the database. Each file clones `ucs_template` and
connects as the real application role (`app_sample`, `app_relay`,
`app_audit_chainer`, `reporting_reader`), so the guarantees under test are the
ones PostgreSQL actually enforces.

---

## Repository layout

```
legacy/ts-kernel/        TypeScript oracle (read-only, MP-08). Everything below lives here:
  apps/
    api/                  NestJS API: bootstrap, context, dev auth, sample route, idempotency adapter
    worker/               Worker: relay loop, consumer registry, audit chain, runtime
  libs/
    kernel/               context, tenant transaction, idempotency
    platform/audit/       audit append + chain verification
    platform/messaging/   outbox, relay, consumer
    modules/sample/       demo module used by the Phase 0 exit criteria
    shared/               ids, public ids, Money, time, errors, i18n
  db/
    migrations/           0002..0009, cluster/ roles, superuser/ guards (baseline for DB-05)
    schemas-contract/     <module>.<event>.v<N>.json
  tools/
    ci/                   checks: rls, indexes, contracts, grants, pools, traceability, dev-auth, agent-config
    contracts/            schema comparison and breaking-change helpers
    db/                   migrate.ts, test-db.ts
    demo/                 phase0.ts
    generators/module/    generate.ts
    eslint-rules/         no-number-money
  tests/
    integration/          real-PostgreSQL suites
    unit/                 generator, check and i18n unit suites
  vitest.workspace.ts     named `unit` and `integration` projects
server/ web/ mobile/ contracts/ deploy/   target layout (SAD §10.2); see each folder's README for owner task
docs/                     authoritative product/architecture documents, engineering records, remediation records + traceability.json
```

---

## Authoritative documents

Documents were moved under `docs/`. Use these paths:

| Concern | Path |
|---|---|
| Documentation navigation | `docs/README.md` |
| Accepted MVP scope and sequencing | `docs/what_to_build/General_plans/rising_up/MVP_Implementation_Plan.md` |
| Functional/business requirements | `docs/what_to_build/BRD/BRD.md` |
| Target architecture (binding SAD v3.2) | `docs/what_to_build/SAD/SAD_v3.2.md` |
| Phase 0 execution detail | `docs/what_to_build/Mini_plans/phase-0-kernel/plan.md` |
| Central remediation status (all phases) | `docs/where_we_are/remediation/MASTER_REMEDIATION_TRACKER.md` |
| Technical remediation spec (ISSUE-001..028) | `docs/where_we_are/remediation/phase0/issues.md` |
| Historical audits | `docs/where_we_are/others/audits/` |
| Engineering execution evidence | `docs/where_we_are/others/engineering_records/` |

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
`docs/how_to_build/policies/agent-environment.md`. Start PostgreSQL if needed, then either
use those wrappers or call the JS entrypoints directly:

```bash
pg_ctl -D /data/data/com.termux/files/usr/var/lib/postgresql \
  -l /data/data/com.termux/files/usr/tmp/pg-ucs.log start
pg_isready -h 127.0.0.1 -p 5432

node node_modules/typescript/bin/tsc --noEmit
node node_modules/vitest/vitest.mjs run
node node_modules/eslint/bin/eslint.js . --rulesdir legacy/ts-kernel/tools/eslint-rules
node node_modules/dependency-cruiser/bin/dependency-cruise.mjs \
  --config .dependency-cruiser.cjs apps libs tools
node node_modules/tsx/dist/cli.mjs legacy/ts-kernel/tools/ci/check-rls.ts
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
- `SAD_v3.2.md` is the approved architecture; `SAD_v3.md` is not.

---

## Remediation batch (committed 2026-11-17)

The security/remediation batch is committed as **`9dc01ee`**. It contains:

- `legacy/ts-kernel/db/migrations/0007_security_hardening.sql`
- `legacy/ts-kernel/db/migrations/superuser/0002_revoke_public_execute.sql`
- `legacy/ts-kernel/tools/ci/check-grants.ts` (explicit ACL vs inherited membership; green, negative-tested)
- `legacy/ts-kernel/tests/integration/k15-security-definer.int.spec.ts`
- `legacy/ts-kernel/tests/integration/k16-audit-verify-segments.int.spec.ts`
- `legacy/ts-kernel/libs/shared/src/public-id.ts` + `money.ts` + `shared.spec.ts` (ISSUE-013/014/015)
- `legacy/ts-kernel/libs/modules/sample/src/items.ts` (minor cleanup)
- `.eslintrc.cjs` (lint override for the ESLint rule file)
- `docs/` document move (renames)
- `docs/where_we_are/remediation/phase0/issues.md` (remediation spec)

The supplied snapshot also includes the repository-local OpenCode environment. Agent permissions use the OpenCode **V1** schema; see `docs/how_to_build/policies/agent-environment.md` and `.opencode/README.md`. Validate with `npm run check:agent-config`. Check `git status` before committing so that existing user changes are preserved.

### Remediation status (from `docs/where_we_are/remediation/phase0/issues.md`)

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
| ISSUE-012 missing `*.public.ts` facades | **Partial** — `legacy/ts-kernel/libs/modules/sample/src/sample.public.ts` exists; other module facades not verified |
| ISSUE-013/014 public-id HMAC/canonical base32 | Fixed in working tree (v2 codec) |
| ISSUE-015 Money edge cases | Fixed in working tree |
| ISSUE-016 idempotency HTTP adapter | **Partial** — `legacy/ts-kernel/apps/api/src/idempotency/idempotency.adapter.ts` exists; end-to-end HTTP replay not re-verified |
| ISSUE-017/018 no API/worker app | **Implemented** — `legacy/ts-kernel/apps/api` and `legacy/ts-kernel/apps/worker` sources present; runtime not smoke-run in this pass |
| ISSUE-019 no module generator | **Implemented** — `legacy/ts-kernel/tools/generators/module/generate.ts` + 25 unit tests |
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
   breaking-change scenario. Keep `check:contracts` green. `K11-T01`, `K11-T02`
   and `K11-T06` are already satisfied; `T03`/`T04`/`T05` are the missing ones.
2. **K-12 recurrence owner decision.** Timers themselves are **implemented and
   tested** (`0008_kernel_timers.sql`, `K12-T01…T08`). What is still open is the
   *semantics* decision — today every missed occurrence is replayed; the owner
   must choose between replay-all, coalesce-to-next-occurrence, a per-job
   policy column (recommended) or a bounded cap. See
   `docs/where_we_are/others/decisions/adr/adr-0001-timer-recurrence-semantics.md`. Do not change the
   behaviour before that decision is recorded.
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
8. **Remaining remediation issues.** Re-check `docs/where_we_are/remediation/phase0/issues.md`
   against current code and consult `docs/where_we_are/remediation/MASTER_REMEDIATION_TRACKER.md`
   for recorded status; do not rely on the status table above.

### Phase 0 exit criteria (do not declare Phase 0 done without all of these)

1. `check:boundaries`, `check:rls`, `check:indexes`, `check:grants`,
   `check:pools`, `check:contracts`, `check:traceability`, `check:dev-auth` all
   green in CI.
2. Full test suite green against real PostgreSQL, including the AC-039 HTTP
   route and the all-routes sweep.
3. `legacy/ts-kernel/apps/api` + `legacy/ts-kernel/apps/worker` runnable, and `demo:phase0` demonstrates the
   single-transaction write + event + audit + idempotent replay end to end.
4. A second generated module passes all gates unchanged.
5. No known open P0/P1 remediation issue without a written, owner-approved
   deferral.

### Guardrails for the next agent

- Use `SAD_v3.2.md`, the accepted MVP plan, and the BRD; never `SAD_v3.md`.
- Do not weaken RLS, grants, tests, or architecture checks to get green.
- Do not use superuser/owner connections to prove application tenant isolation.
- Do not edit applied migrations; add corrective ones.
- Do not expand MVP scope from this README; read the source documents.
- Report failed/blocked/not-run items explicitly.
