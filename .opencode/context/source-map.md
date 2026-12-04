# UCS Source Map — Authority and Navigation

This file is a navigation aid. It does not replace the referenced documents and does not define product scope.

## Read by task type

| Task | Read first | Then inspect |
|---|---|---|
| New product feature | `docs/Implementation Plan/MVP_Implementation_Plan.md` | Exact BRD sections/FR/BR/AC in `docs/BRD Document/BRD.md`; relevant SAD sections in `docs/architecture/SAD_v3.2.md` |
| Requirement clarification | `docs/BRD Document/BRD.md` | MVP plan scope/decision table; identify open issues and contradictions |
| Architecture/module boundary | `docs/architecture/SAD_v3.2.md` | `.dependency-cruiser.cjs`, current module tree, public entry points, tests |
| Phase 0 task | `docs/Implementation Plan/Phase0_Kernel_TDD_Plan.md` | `docs/issues/phase0/issues.md`, implementation, tests, package scripts |
| Security/database issue | `docs/issues/phase0/issues.md` | Current migrations, DB tools, affected implementation and real-PostgreSQL tests |
| API/event contract | Accepted SAD and relevant BRD requirements | `legacy/ts-kernel/db/schemas-contract/`, `legacy/ts-kernel/tools/contracts/`, producer/consumer code and tests |
| API application | `legacy/ts-kernel/apps/api/src/main.ts`, `legacy/ts-kernel/apps/api/src/app.module.ts`, `legacy/ts-kernel/apps/api/.env.example` | Request-context middleware, auth guard, controller, idempotency adapter, tests |
| Worker application | `legacy/ts-kernel/apps/worker/src/main.ts`, `legacy/ts-kernel/apps/worker/src/worker.module.ts` | Runtime services, relay/consumer wiring, config, tests |
| Test/CI/release task | `package.json`, `vitest.workspace.ts`, `vitest.config.ts`, `.dependency-cruiser.cjs` | `legacy/ts-kernel/tools/ci/` scripts, `docs/traceability.json`, actual CI files (see .github/workflows/ci.yml (CI exists; no observed run, see README)) |
| Module generation/demo | `legacy/ts-kernel/tools/generators/module/generate.ts`, `legacy/ts-kernel/tools/demo/phase0.ts` | `legacy/ts-kernel/tests/unit/module-generator.spec.ts`, `legacy/ts-kernel/tools/db/test-db.ts`, current module structure |
| OpenCode configuration | `opencode.json`, `.opencode/agents/`, `.opencode/commands/`, `.opencode/skills/`, `.opencode/workflows/` | `.opencode/context/`, `docs/engineering/agent-environment.md`, installed OpenCode version |

## Authority rules

1. The accepted MVP plan controls accepted MVP scope and sequencing. Never shrink the owner's accepted scope based on an agent's preference.
2. The BRD controls business behavior and acceptance criteria, subject to explicit later owner decisions recorded in the accepted plan or an approved change.
3. SAD v3.2 is the binding architecture source (working authority per Migration_Remediation_Plan_Phase0.md §0, DEC-02 PENDING-CONFIRM).
4. The Phase 0 plan controls Phase 0 execution detail, not product scope outside its remit.
5. The remediation issue file is a diagnostic specification. Verify each issue against the current code before calling it open, fixed, or not applicable.
6. README is a dated status/handoff snapshot. It is not a substitute for code/test evidence.

## Missing/obsolete source warning

The repository README says the old SAD v3 and the separate SSD file were removed. The MVP plan still contains historical references to SSD. Do not cite either deleted file as if it were present. Do not reconstruct missing SSD details from a similarly named resource or from memory. If a task depends on those details, report the missing source and request the original or an owner decision.

## Current implementation gaps (navigation only)

- K-11 contract registry/client generation is partial: event schemas and `check:contracts` exist; OpenAPI/TypeScript/Dart client generation does not. Verified 2026-11-18: `K11-T01`, `K11-T02`, `K11-T06` are satisfied; `K11-T03`, `K11-T04`, `K11-T05` are genuinely absent (no `json-schema-to-typescript`, no openapi dependency, no `db/openapi*`).
- K-12 kernel timers **are implemented** (`legacy/ts-kernel/db/migrations/0008_kernel_timers.sql` → `kernel.schedule_job` / `kernel.publish_due_jobs`, `legacy/ts-kernel/libs/kernel/src/timers/scheduler.ts`, `legacy/ts-kernel/apps/worker/src/runtime/timer-loop.ts`). Verified by `legacy/ts-kernel/tests/integration/k12-timers.int.spec.ts` (11 passing, incl. `K12-T06`–`T08`) and `legacy/ts-kernel/apps/worker/src/runtime/startup-order.spec.ts` (5 passing). Recurrence semantics are **replay-all** and pinned by those tests; the semantics decision remains open per `docs/engineering/adr-0001-timer-recurrence-semantics.md`.
- K-13 files-lite is deferred to Phase 2 by the approved plan.
- `.github/workflows/ci.yml` runs the gates with a PostgreSQL 17 service; `npm run check` includes the database/security gates. `npm run check` was executed and passed in this environment on 2026-11-18 (379 tests / 31 files). CI execution itself has **not** been observed.
- `docs/kernel-guide.md` is absent.
- `legacy/ts-kernel/libs/modules/` contains only the `sample` module.

Confirm each statement against the live tree before relying on it.

## Evidence rule

For any implementation-status statement, identify the exact source/migration/test/script and, where possible, run the relevant check. Keep these states separate:

- **Specified:** appears in an authoritative requirement/design.
- **Implemented:** corresponding code/schema exists.
- **Tested:** a meaningful test exercises it.
- **Verified:** the relevant test/check was run successfully in the current environment.
- **Released:** deployment/release evidence exists.

Do not collapse these into a single “done” label.
