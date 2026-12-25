# UCS Repository Map — Snapshot Navigation

This map describes the current repository snapshot, not a permanent architecture contract. Re-check the live tree before each task.

## Top-level areas

| Path | Current role |
|---|---|
| `legacy/ts-kernel/apps/api/` | NestJS API application: bootstrap, request-context middleware, dev-auth guard, sample controller, config, idempotency adapter. Includes `.env.example`. |
| `legacy/ts-kernel/apps/worker/` | Worker application: relay loop, consumer registry, audit-chain service, periodic loop and worker runtime. |
| `legacy/ts-kernel/libs/kernel/` | Request context, authentication context and tenant transaction boundary. |
| `legacy/ts-kernel/libs/platform/audit/` | Audit append and verification services. |
| `legacy/ts-kernel/libs/platform/messaging/` | Outbox, relay, consumer and event-envelope logic. |
| `legacy/ts-kernel/libs/modules/sample/` | Sample/demo business module used by Phase 0 tests; exposes `sample.public.ts`. |
| `legacy/ts-kernel/libs/shared/` | Shared primitives: IDs, public IDs, Money, time, errors, i18n and logging. |
| `legacy/ts-kernel/db/migrations/` | PostgreSQL schema, roles, grants, RLS and platform migrations. |
| `legacy/ts-kernel/db/schemas-contract/` | Versioned JSON event schemas currently present in the snapshot. |
| `legacy/ts-kernel/tests/integration/` | Real-PostgreSQL integration suites (13 files as of 2026-12-21), including the HTTP idempotency suite and the K-12 timer suite. |
| `legacy/ts-kernel/tests/unit/` | Unit suites for the generator, traceability/dev-auth checks and i18n. |
| `legacy/ts-kernel/tools/ci/` | DB/security/contract checks plus `check-pools.ts`, `pool-topology.ts`, `check-traceability.ts` (with `traceability/required-ids.ts`), `check-dev-auth.ts`, and `check-agent-config.mjs`. |
| `legacy/ts-kernel/tools/generators/module/` | Module generator (`generate.ts`). |
| `legacy/ts-kernel/tools/demo/` | Phase 0 exit demo (`phase0.ts`). |
| `legacy/ts-kernel/tools/db/` | Migration and test-database tooling. |
| `legacy/ts-kernel/tools/contracts/` | Contract conversion and compatibility helpers. |
| `legacy/ts-kernel/tools/eslint-rules/` | Local lint rules, including the money-number guard. |
| `server/` | Rust workspace: 50 crates (`xtask`, internal `ums-migrate`, 14 platform crates, 16×2 module crates, `ums-server`, tests) with enforcement gates; `server/.config/nextest.toml` has `default`/`ci`/`nightly` profiles and `server/tests/{integration,contract,events,security,vectors}/` hold test-group placeholders (2026-12-22). |
| `db/` | Re-established PostgreSQL migration chain (`_platform/`, `tenancy/`), seeds, and stage/SP-01 test scripts. |
| `contracts/` | JSON Schema event contracts, OpenAPI snapshot, and vectors (6 implemented families / 3 declared as of 2026-12-24: money, time, bigint, public-id, cbor-deterministic, cose-sign1). |
| `web/` | pnpm workspace: `apps/admin`, `apps/proctor`, shared `@ums/http`. |
| `mobile/` | Dart pub workspace analysed with pinned Flutter in Nightly. |
| `deploy/compose/` | `compose.dev.yaml` — digest-pinned Postgres 17 + PgBouncer 1.23.1 dev stack (ENV-01). |
| `tools/dev/` | Bootstrap, mobile rule checker, gate negative-proof fixtures and the PF parity count check (`bootstrap.sh`, `check-mobile.mjs`, `count-legacy-parity.mjs`, `prove_gates.py`, `make_gate_fixtures.py`, `README.md`). |
| `docs/README.md` | Documentation navigation guide: directory ownership, source-by-question, document classes and naming rules. |
| `docs/traceability.json` | Phase 0 requirement-to-implementation-to-test traceability. |
| `docs/where_we_are/others/engineering_records/` | Engineering execution records: `phase-0/`, `phase-pf/`, `spikes/`, `security/`, `agent-environment/` and `reorganizations/` (the documentation reorganization reports). ADRs live at `docs/where_we_are/others/decisions/adr/`. |
| `docs/where_we_are/others/engineering_records/phase-0/g0-exit-report.md` | G0-EXIT evidence matrix (VER-03), GAT-01 signed and G0-EXIT opened 2026-12-16; Phase 0 closed. |
| `docs/where_we_are/others/engineering_records/phase-pf/` | PF execution records as of 2026-12-25: `pf-entry-report.md` (PF-T00 entry report), `pf-plan-reconciliation-2026-12-17.md`, `pf-t02-completion-2026-12-22.md` (PF-T02 delivered), `pf-t03-completion-2026-12-22.md` (PF-T03/PF-M1 delivered), `pf-m2-completion-2026-12-24.md` (PF-T04/PF-T05/PF-M2 delivered), `pf-m3-completion-2026-12-25.md` (PF-T06/T07/T08 `ums-db`, PF-T09 `ums-cache`, PF-T15 `ums-object-store`; PF-M3 delivered), `secret-handling.md` (PF-T03/T04/T05/PF-T15 inventory + CFG-10 allowlist), earlier progress files `pf-t02-progress-2026-12-22.md`/`pf-t03-progress-2026-12-20.md`, `pf-evidence.jsonl` (`EV-PF` evidence records `EV-PF-T00/T01/T02/T03/T04/T05/T08/T09/T10/T15/T23`), `parity-matrix.md` + `legacy-test-count.txt` (PF-T01). |
| `docs/where_we_are/others/engineering_records/spikes/` | Spike reports `SP-01.md` (PgBouncer per-user `pool_size`) and `SP-08.md` (OpenAPI 3.1 client generators); PF-T23 closure sections added 2026-12-21 (`SP-08` Dart leg not verified, fallback recorded). |
| `docs/where_we_are/others/decisions/adr/` | ADR files: `ADR-39..ADR-52` (PF decisions, status Approved) plus the grandfathered `adr-0001-timer-recurrence-semantics.md`. |
| `docs/what_to_build/Mini_plans/phase-pf-platform-foundations/plan.md` | PF plan v1.5; `SIG-EP-PF` signed 2026-12-19. Written Phase 1 scope decision and `EN-04`/`EN-07` resolution: `docs/where_we_are/others/decisions/phase1-scope-decision-2026-12-19.md`, `pf-decisions-log.md`. |
| `docs/what_to_build/SAD/sad-0.8-status.md` | SAD §0.8 status matrix with path/evidence per row (DOC-05). |
| `docs/where_we_are/remediation/` | Remediation records: `MASTER_REMEDIATION_TRACKER.md`, `Issues_tree.md`, `legacy-issue-register.md`, `phase0/issues.md` and `reports/` (`m5-exit-audit.md`, `README.md`). |
| `docs/what_to_build/BRD/` | Business requirements, the BRD writing guide and supporting source material. |
| `docs/what_to_build/SAD/` | Binding architecture `SAD_v3.2.md`, status matrix `sad-0.8-status.md`, superseded `historical/SAD_v2-1.md`, and `resources/`. |
| `docs/what_to_build/General_plans/` | Accepted general plan `rising_up/rising_up.md` (MIP-BL v2.0, `SIG-MIP` signed 2026-12-24), the superseded/non-approved historical `rising_up/MVP_Implementation_Plan.md`, and `rising_up/README.md`. Inside `rising_up/` only. |
| `docs/where_we_are/others/audits/` | Dated independent audit and reconciliation reports. |
| `docs/where_we_are/remediation/phase0/` | Phase 0 technical issue detail spec `issues.md` (`ISSUE-001..028`). |
| `docs/where_we_are/what_is_built/rising_up/` | Accepted component records: Phase 0 mini-plan records (`phase-0-kernel`, `phase-0-remediation`) and components (`ci-01..03`, `con-03/04`, `db-01/05`, `enf-02`); accepted 2026-12-20; PF components `ums-problem`, `ums-config`, `ums-observability` (2026-12-22), `ums-crypto`, `ums-public-id` (2026-12-24), and `ums-db`, `ums-cache`, `ums-object-store` (2026-12-24/25), plus `ums-idempotency` and `ums-audit` (2026-12-25) under `phase-pf-platform-foundations/`. The `in_building/` directory is absent (no active tracked component after PF-T11 acceptance). Acceptance is evidence-based; no per-component owner signature (`docs/where_we_are/others/decisions/component-acceptance-2026-12-20.md`). |
| `legacy/ts-kernel/vitest.workspace.ts` | Defines the named `unit` and `integration` projects; both extend `legacy/ts-kernel/vitest.config.ts`. |
| `.opencode/agents/` | One primary orchestrator and specialist subagents. |
| `.opencode/skills/` | Reusable engineering skills, loaded on demand. |
| `.opencode/commands/` | User-invoked task entry points. |
| `.opencode/workflows/` | Multi-step engineering procedures. |
| `.opencode/templates/` | Structured briefs, handoffs and reports. |
| `.opencode/context/` | Navigation and agent-operating context; not a source of product requirements. |

## Important implementation facts to re-check

Phase 0 is closed: `GAT-01` signed and `G0-EXIT` opened 2026-12-16 (`docs/where_we_are/others/engineering_records/phase-0/g0-exit-report.md`). In the current tree:

- `legacy/ts-kernel/apps/api` and `legacy/ts-kernel/apps/worker` source trees exist. Verify their entry points before claiming they are runnable or production-ready.
- `legacy/ts-kernel/tools/ci/check-pools.ts`, `check-traceability.ts`, `check-dev-auth.ts`, the module generator and the Phase 0 demo exist. Verify each command before reporting PASS.
- `legacy/ts-kernel/vitest.workspace.ts` defines named `unit` and `integration` projects. `legacy/ts-kernel/vitest.config.ts` supplies shared settings and aliases.
- `legacy/ts-kernel/.dependency-cruiser.cjs` rule `no-module-to-module-except-public` sets `to.pathNot` to the same module (`^libs/modules/$1/`) and `\\.public\\.ts$`, so a module may consume another module only through its `*.public.ts` facade; `src/index.ts` is not an exception. The Rust target boundaries in `server/crates/` are enforced separately by `cargo xtask check-arch`.
- The only business module currently present is `sample`; planned academic and other product modules must not be treated as implemented.
- `.github/workflows/ci.yml` runs the Phase 0 gates on Ubuntu with a PostgreSQL 17 service. **Observed 2026-12-16:** CI run `49907983032` at `059a02b3` green; Nightly run `49907982584` at `059a02b3` green (Rust, Web, Mobile + `flutter analyze`, Database + stage-6 parity, Supply-chain, Legacy, SP-01, ENV-01). `release.yml`, `mobile-release.yml` and `load-tests.yml` are registered placeholders whose jobs fail with `NOT IMPLEMENTED (NI-15)` (CI-03 runs `49884455963`, `49884512360`, `49884519718`). **Observed 2026-12-21:** CI run `50929490606` at `7d6cea7b` and run `50930429455` at `8648b825` green (docs/tools pushes; `database` and `legacy` jobs skipped by the path filter). **Observed 2026-12-22:** CI run `51054387756` at `b9c550c1`, run `51060418936` at `8e350d7b`, run `51061931286` at `2d95b495`, run `51063284255` at `6ab7b14f`, run `51117278097` at `8d38a2bb` (PF-T02 delivered) and run `51149847245` at `ac8d2e3c` (PF-T03/PF-M1 delivered: `CFG-01..CFG-10`, `OBS-01..OBS-04`, `check-secrets`/ENF-01 39/39) green (Stage 5 database job ran and succeeded on `51060418936`/`51061931286`/`51117278097`/`51149847245`). **Observed 2026-12-24:** CI run `51457156111` at `7cd5155c` failed Stage 2/4/6 exit 50 (vector gate before the cbor/cose `xtask vectors` evaluator landed); run `51460039925` at `cab822af` and run `51466146984` at `458de62a` (PF-M2 delivered: crypto 15 / public-id 9 / xtask 62 tests, 6 implemented vector families / 68 cases, ENF-01 39/39) green.
- `npm run check` chains typecheck, lint, boundaries, agent config, contracts, money, DB/security gates and both Vitest projects.
- `docs/kernel-guide.md` is not present.
- **K-12 kernel timers are implemented** (`legacy/ts-kernel/db/migrations/0008_kernel_timers.sql`, `legacy/ts-kernel/libs/kernel/src/timers/scheduler.ts`, `legacy/ts-kernel/apps/worker/src/runtime/timer-loop.service.ts`). Recurrence semantics are `due_at + interval` (replay-all) and are pinned by tests; the owner approved Option A (keep replay-all) on 2026-12-18 in `docs/where_we_are/others/decisions/adr/adr-0001-timer-recurrence-semantics.md` (status: approved).
- K-11/CON-01 status: event contracts, OpenAPI snapshot and TypeScript client generation exist (SP-08 TypeScript PASS); Dart generator leg remains recorded as not verified. K-13 files-lite is deferred to Phase 2.
- TOOLS-DEV: `tools/dev/bootstrap.sh` + `deploy/compose/compose.dev.yaml` implement `just dev-up` (ENV-01, verified Nightly `49907982584`); `db/tests/sp-01-pgbouncer-users.sh` measures PgBouncer 1.23.1 per-user pool_size (SP-01, verified same run). `docs/where_we_are/others/engineering_records/spikes/SP-01.md` records the result; `g0-exit-report.md` holds the EC-01..EC-26 verification matrix; GAT-01 signed, G0-EXIT opened, and Phase 0 closed 2026-12-16.
- **Idempotency is verified end to end over HTTP** (`legacy/ts-kernel/tests/integration/k10-idempotency-http.int.spec.ts`). There is still **no production write route**, so no product endpoint is claimed idempotent; the suite drives a test-only Nest module.
- Nest DI in this repo is **explicit-token only**: `tsx`/esbuild does not emit `design:paramtypes`, so an implicit `constructor(private x: Type)` yields `undefined`. Guards: `legacy/ts-kernel/apps/worker/src/worker.module.spec.ts`, `legacy/ts-kernel/apps/api/src/dependency-injection.spec.ts`.
- Repository hygiene pass removed a committed chat transcript, a stale duplicate snapshot (`Ai/`), a prompt dump and `legacy/ts-kernel/apps/.gitkeep`. Do not reintroduce transcripts or duplicate trees.
- Documentation reorganizations (2026-11-19, 2026-12-10, 2026-12-12, 2026-12-20) placed the Phase 0 issue specification at `docs/where_we_are/remediation/phase0/issues.md`, the dated audit under `docs/where_we_are/others/audits/`, and kept `MASTER_REMEDIATION_TRACKER.md` at `docs/where_we_are/remediation/`. The 2026-12-20 pass moved every remaining `in_building/` record to `docs/where_we_are/what_is_built/rising_up/` (`docs-restructuring-2026-12-20.md`). The old `docs/issues/` and `docs/audits/` directories no longer exist. See `docs/where_we_are/others/engineering_records/reorganizations/`.

These are snapshot observations. If files or scripts have changed, update this map only after verifying the current tree and tests.

## Key implementation entry points

- API entry point: `legacy/ts-kernel/apps/api/src/main.ts`
- API bootstrap module: `legacy/ts-kernel/apps/api/src/app.module.ts`
- API config/env example: `legacy/ts-kernel/apps/api/src/config.ts`, `legacy/ts-kernel/apps/api/.env.example`
- API request context: `legacy/ts-kernel/apps/api/src/context/request-context.middleware.ts`
- API dev auth: `legacy/ts-kernel/apps/api/src/auth/dev-auth.ts`, `legacy/ts-kernel/apps/api/src/auth/authn.guard.ts`
- API idempotency adapter: `legacy/ts-kernel/apps/api/src/idempotency/idempotency.adapter.ts`
- API idempotency interceptor (global): `legacy/ts-kernel/apps/api/src/idempotency/idempotency.interceptor.ts`
- Worker entry point: `legacy/ts-kernel/apps/worker/src/main.ts`
- Worker module/config: `legacy/ts-kernel/apps/worker/src/worker.module.ts`, `legacy/ts-kernel/apps/worker/src/worker-config.service.ts`
- Worker runtime: `legacy/ts-kernel/apps/worker/src/runtime/worker-runtime.service.ts`
- Request context: `legacy/ts-kernel/libs/kernel/src/context/request-context.ts`
- Authentication context: `legacy/ts-kernel/libs/kernel/src/context/authn.ts`
- Tenant DB boundary: `legacy/ts-kernel/libs/kernel/src/db/tenant-database.ts`
- Idempotency: `legacy/ts-kernel/libs/kernel/src/idempotency/`
- Audit: `legacy/ts-kernel/libs/platform/audit/src/audit-service.ts`
- Messaging Outbox: `legacy/ts-kernel/libs/platform/messaging/src/outbox.ts`
- Messaging Relay: `legacy/ts-kernel/libs/platform/messaging/src/relay.ts`
- Messaging Consumer: `legacy/ts-kernel/libs/platform/messaging/src/consumer.ts`
- Kernel timers: `legacy/ts-kernel/libs/kernel/src/timers/scheduler.ts`, `legacy/ts-kernel/db/migrations/0008_kernel_timers.sql`
- Timer loop: `legacy/ts-kernel/apps/worker/src/runtime/timer-loop.service.ts`
- Worker startup ordering proof: `legacy/ts-kernel/apps/worker/src/runtime/startup-order.spec.ts`
- HTTP idempotency suite: `legacy/ts-kernel/tests/integration/k10-idempotency-http.int.spec.ts`, fixture in `legacy/ts-kernel/tests/integration/support/`
- Timer recurrence ADR: `docs/where_we_are/others/decisions/adr/adr-0001-timer-recurrence-semantics.md`
- RLS threat model: `docs/where_we_are/others/engineering_records/security/rls-threat-model.md`
- Phase 0 remediation report: `docs/where_we_are/others/engineering_records/phase-0/phase0-hardening-and-repository-hygiene-report.md`
- Shared Money: `legacy/ts-kernel/libs/shared/src/money.ts`
- Public IDs: `legacy/ts-kernel/libs/shared/src/public-id.ts`
- Migrations: `legacy/ts-kernel/db/migrations/`
- Integration tests: `legacy/ts-kernel/tests/integration/`
- Unit tests: `legacy/ts-kernel/tests/unit/`, `legacy/ts-kernel/libs/**/*.spec.ts`, `legacy/ts-kernel/apps/**/*.spec.ts`
- Migration runner: `legacy/ts-kernel/tools/db/migrate.ts`
- Test DB helper: `legacy/ts-kernel/tools/db/test-db.ts`
- Module generator: `legacy/ts-kernel/tools/generators/module/generate.ts`
- Phase 0 demo: `legacy/ts-kernel/tools/demo/phase0.ts`
- Traceability gate: `legacy/ts-kernel/tools/ci/check-traceability.ts`, `docs/traceability.json`
- Pool topology gate: `legacy/ts-kernel/tools/ci/check-pools.ts`, `legacy/ts-kernel/tools/ci/pool-topology.ts`
- Dev-auth gate: `legacy/ts-kernel/tools/ci/check-dev-auth.ts`
- Agent config gate: `legacy/ts-kernel/tools/ci/check-agent-config.mjs`

Do not infer that an entry point is production-ready merely because it exists. Read its implementation and tests.
