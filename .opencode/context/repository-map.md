# UCS Repository Map — Snapshot Navigation

This map describes the current repository snapshot, not a permanent architecture contract. Re-check the live tree before each task.

## Top-level areas

| Path | Current role |
|---|---|
| `apps/api/` | NestJS API application: bootstrap, request-context middleware, dev-auth guard, sample controller, config, idempotency adapter. Includes `.env.example`. |
| `apps/worker/` | Worker application: relay loop, consumer registry, audit-chain service, periodic loop and worker runtime. |
| `libs/kernel/` | Request context, authentication context and tenant transaction boundary. |
| `libs/platform/audit/` | Audit append and verification services. |
| `libs/platform/messaging/` | Outbox, relay, consumer and event-envelope logic. |
| `libs/modules/sample/` | Sample/demo business module used by Phase 0 tests; exposes `sample.public.ts`. |
| `libs/shared/` | Shared primitives: IDs, public IDs, Money, time, errors, i18n and logging. |
| `db/migrations/` | PostgreSQL schema, roles, grants, RLS and platform migrations. |
| `db/schemas-contract/` | Versioned JSON event schemas currently present in the snapshot. |
| `tests/integration/` | Real-PostgreSQL integration suites (12 files), including the HTTP idempotency suite and the K-12 timer suite. |
| `tests/unit/` | Unit suites for the generator, traceability/dev-auth checks and i18n. |
| `tools/ci/` | DB/security/contract checks plus `check-pools.ts`, `pool-topology.ts`, `check-traceability.ts` (with `traceability/required-ids.ts`), `check-dev-auth.ts`, and `check-agent-config.mjs`. |
| `tools/generators/module/` | Module generator (`generate.ts`). |
| `tools/demo/` | Phase 0 exit demo (`phase0.ts`). |
| `tools/db/` | Migration and test-database tooling. |
| `tools/contracts/` | Contract conversion and compatibility helpers. |
| `tools/eslint-rules/` | Local lint rules, including the money-number guard. |
| `docs/README.md` | Documentation navigation guide: directory ownership, source-by-question, document classes and naming rules. |
| `docs/traceability.json` | Phase 0 requirement-to-implementation-to-test traceability. |
| `docs/engineering/` | Engineering execution records: agent environment, evaluation, ADRs, verification/hardening reports and the documentation reorganization report. |
| `docs/BRD Document/` | Business requirements, the BRD writing guide and supporting source material. |
| `docs/SAD Document/HLD/` | Accepted SAD v2.1 architecture document; `Resource/` holds supporting material. |
| `docs/Implementation Plan/` | Accepted MVP and Phase 0 execution plans. |
| `docs/remediation/` | Central issue management: `MASTER_REMEDIATION_TRACKER.md`, `audits/` and `phase0/`. |
| `docs/remediation/audits/` | Dated independent audit and reconciliation reports. |
| `docs/remediation/phase0/` | Detailed Phase 0 technical issue specification (ISSUE-001..028). |
| `vitest.workspace.ts` | Defines the named `unit` and `integration` projects; both extend `vitest.config.ts`. |
| `.opencode/agents/` | One primary orchestrator and specialist subagents. |
| `.opencode/skills/` | Reusable engineering skills, loaded on demand. |
| `.opencode/commands/` | User-invoked task entry points. |
| `.opencode/workflows/` | Multi-step engineering procedures. |
| `.opencode/templates/` | Structured briefs, handoffs and reports. |
| `.opencode/context/` | Navigation and agent-operating context; not a source of product requirements. |

## Important implementation facts to re-check

The README snapshot dated 2026-11-18 reports Phase 0 as partially complete. In the current tree:

- `apps/api` and `apps/worker` source trees exist. Verify their entry points before claiming they are runnable or production-ready.
- `tools/ci/check-pools.ts`, `check-traceability.ts`, `check-dev-auth.ts`, the module generator and the Phase 0 demo exist. Verify each command before reporting PASS.
- `vitest.workspace.ts` defines named `unit` and `integration` projects. `vitest.config.ts` supplies shared settings and aliases.
- `.dependency-cruiser.cjs` still permits `libs/modules/*/src/index.ts` in its module import exception. This is weaker than the intended public-facade-only rule.
- The only business module currently present is `sample`; planned academic and other product modules must not be treated as implemented.
- `.github/workflows/ci.yml` runs the Phase 0 gates on Ubuntu with a PostgreSQL 17 service. The workflow definition exists; no CI run has been observed locally.
- `npm run check` chains typecheck, lint, boundaries, agent config, contracts, money, DB/security gates and both Vitest projects.
- `docs/kernel-guide.md` is not present.
- **K-12 kernel timers are implemented** (`db/migrations/0008_kernel_timers.sql`, `libs/kernel/src/timers/scheduler.ts`, `apps/worker/src/runtime/timer-loop.service.ts`). Recurrence semantics are `due_at + interval` (replay-all) and are pinned by tests; the coalesce decision is an open owner decision recorded in `docs/engineering/adr-0001-timer-recurrence-semantics.md`.
- K-11 client generation remains partial: event schemas and `check:contracts` exist; OpenAPI/TypeScript/Dart client generation does **not**. K-13 files-lite is deferred to Phase 2.
- **Idempotency is verified end to end over HTTP** (`tests/integration/k10-idempotency-http.int.spec.ts`). There is still **no production write route**, so no product endpoint is claimed idempotent; the suite drives a test-only Nest module.
- Nest DI in this repo is **explicit-token only**: `tsx`/esbuild does not emit `design:paramtypes`, so an implicit `constructor(private x: Type)` yields `undefined`. Guards: `apps/worker/src/worker.module.spec.ts`, `apps/api/src/dependency-injection.spec.ts`.
- Repository hygiene pass removed a committed chat transcript, a stale duplicate snapshot (`Ai/`), a prompt dump and `apps/.gitkeep`. Do not reintroduce transcripts or duplicate trees.
- Documentation reorganization (2026-11-19) moved `docs/issues/phase0/issues.md` to `docs/remediation/phase0/issues.md`, placed the audit under `docs/remediation/audits/`, and kept `MASTER_REMEDIATION_TRACKER.md` at `docs/remediation/`. Old `docs/issues/` and `docs/audits/` directories no longer exist. See `docs/engineering/documentation-reorganization-report.md`.

These are snapshot observations. If files or scripts have changed, update this map only after verifying the current tree and tests.

## Key implementation entry points

- API entry point: `apps/api/src/main.ts`
- API bootstrap module: `apps/api/src/app.module.ts`
- API config/env example: `apps/api/src/config.ts`, `apps/api/.env.example`
- API request context: `apps/api/src/context/request-context.middleware.ts`
- API dev auth: `apps/api/src/auth/dev-auth.ts`, `apps/api/src/auth/authn.guard.ts`
- API idempotency adapter: `apps/api/src/idempotency/idempotency.adapter.ts`
- API idempotency interceptor (global): `apps/api/src/idempotency/idempotency.interceptor.ts`
- Worker entry point: `apps/worker/src/main.ts`
- Worker module/config: `apps/worker/src/worker.module.ts`, `apps/worker/src/worker-config.service.ts`
- Worker runtime: `apps/worker/src/runtime/worker-runtime.service.ts`
- Request context: `libs/kernel/src/context/request-context.ts`
- Authentication context: `libs/kernel/src/context/authn.ts`
- Tenant DB boundary: `libs/kernel/src/db/tenant-database.ts`
- Idempotency: `libs/kernel/src/idempotency/`
- Audit: `libs/platform/audit/src/audit-service.ts`
- Messaging Outbox: `libs/platform/messaging/src/outbox.ts`
- Messaging Relay: `libs/platform/messaging/src/relay.ts`
- Messaging Consumer: `libs/platform/messaging/src/consumer.ts`
- Kernel timers: `libs/kernel/src/timers/scheduler.ts`, `db/migrations/0008_kernel_timers.sql`
- Timer loop: `apps/worker/src/runtime/timer-loop.service.ts`
- Worker startup ordering proof: `apps/worker/src/runtime/startup-order.spec.ts`
- HTTP idempotency suite: `tests/integration/k10-idempotency-http.int.spec.ts`, fixture in `tests/integration/support/`
- Timer recurrence ADR: `docs/engineering/adr-0001-timer-recurrence-semantics.md`
- RLS threat model: `docs/engineering/rls-threat-model.md`
- Phase 0 remediation report: `docs/engineering/phase0-hardening-and-repository-hygiene-report.md`
- Shared Money: `libs/shared/src/money.ts`
- Public IDs: `libs/shared/src/public-id.ts`
- Migrations: `db/migrations/`
- Integration tests: `tests/integration/`
- Unit tests: `tests/unit/`, `libs/**/*.spec.ts`, `apps/**/*.spec.ts`
- Migration runner: `tools/db/migrate.ts`
- Test DB helper: `tools/db/test-db.ts`
- Module generator: `tools/generators/module/generate.ts`
- Phase 0 demo: `tools/demo/phase0.ts`
- Traceability gate: `tools/ci/check-traceability.ts`, `docs/traceability.json`
- Pool topology gate: `tools/ci/check-pools.ts`, `tools/ci/pool-topology.ts`
- Dev-auth gate: `tools/ci/check-dev-auth.ts`
- Agent config gate: `tools/ci/check-agent-config.mjs`

Do not infer that an entry point is production-ready merely because it exists. Read its implementation and tests.
