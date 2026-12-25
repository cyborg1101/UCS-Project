# UCS Source Map — Authority and Navigation

This file is a navigation aid. It does not replace the referenced documents and does not define product scope. Re-check the live repository before relying on any path.

## Authoritative source by task

| Task | Authoritative source | Then inspect |
|---|---|---|
| New product feature | `docs/what_to_build/General_plans/rising_up/rising_up.md` (MIP-BL v2.0, `SIG-MIP` signed 2026-12-24) | Exact BRD sections/FR/BR/AC in `docs/what_to_build/BRD/BRD.md`; relevant SAD sections in `docs/what_to_build/SAD/SAD_v3.2.md`; `MVP_Implementation_Plan.md` is superseded and not approved (historical only) |
| Requirement clarification | `docs/what_to_build/BRD/BRD.md` | Accepted general plan scope and phase assignment (§2 of `rising_up.md`); identify open issues and contradictions (`CF-01..CF-15`, §8) |
| Architecture/module boundary | `docs/what_to_build/SAD/SAD_v3.2.md` | `legacy/ts-kernel/.dependency-cruiser.cjs` (legacy oracle boundaries), the `server/crates/` module tree and the `server/xtask/src/` gates (`check-arch`, `check-pools`, `check-sql`, `check-runtime`), public entry points, tests |
| Phase 0 task | `docs/what_to_build/Mini_plans/phase-0-kernel/plan.md` | `docs/where_we_are/remediation/phase0/issues.md`, implementation, tests, `legacy/ts-kernel/package.json` scripts |
| PF phase task | `docs/what_to_build/Mini_plans/phase-pf-platform-foundations/plan.md` (v1.5, `SIG-EP-PF` signed 2026-12-19) | `docs/where_we_are/others/decisions/phase1-scope-decision-2026-12-19.md`, `docs/where_we_are/others/decisions/pf-decisions-log.md`, `docs/where_we_are/others/engineering_records/phase-pf/` (PF entry report, `pf-t02-completion-2026-12-22.md`, `pf-t03-completion-2026-12-22.md`, `pf-m2-completion-2026-12-24.md`, `secret-handling.md`, `pf-evidence.jsonl`, `parity-matrix.md`), `docs/where_we_are/others/engineering_records/spikes/`, `server/xtask/src/` |
| General remediation status (all phases) | `docs/where_we_are/remediation/MASTER_REMEDIATION_TRACKER.md` | Issue row, linked evidence, current code/tests |
| Security/database issue | `docs/where_we_are/remediation/phase0/issues.md` | Current migrations, DB tools, affected implementation and real-PostgreSQL tests |
| Historical audits and reconciliation findings | `docs/where_we_are/others/audits/` | Current code/tests; tracker status |
| Engineering execution evidence and environment guides | `docs/where_we_are/others/engineering_records/` (PF records: `phase-pf/`; spikes: `spikes/`) | Current source, build/script files and observed command output |
| ADR and decision lookup | `docs/where_we_are/others/decisions/adr/` (ADR files) plus `docs/where_we_are/others/decisions/` (`phase0-decisions-log.md`, `pf-decisions-log.md`, dated owner decisions) | The ADR's own status field; the decision logs; current source |
| API/event contract | Accepted SAD and relevant BRD requirements | `contracts/` (event schemas, OpenAPI snapshots, vectors), `legacy/ts-kernel/db/schemas-contract/`, `legacy/ts-kernel/tools/contracts/`, producer/consumer code and tests |
| API application | `legacy/ts-kernel/apps/api/src/main.ts`, `legacy/ts-kernel/apps/api/src/app.module.ts`, `legacy/ts-kernel/apps/api/.env.example` | Request-context middleware, auth guard, controller, idempotency adapter, tests |
| Worker application | `legacy/ts-kernel/apps/worker/src/main.ts`, `legacy/ts-kernel/apps/worker/src/worker.module.ts` | Runtime services, relay/consumer wiring, config, tests |
| Test/CI/release task | `legacy/ts-kernel/package.json`, `legacy/ts-kernel/vitest.workspace.ts`, `legacy/ts-kernel/vitest.config.ts`, `legacy/ts-kernel/.dependency-cruiser.cjs` | `legacy/ts-kernel/tools/ci/` scripts, `server/xtask/` gates, `justfile`, `server/.config/nextest.toml`, `docs/traceability.json`, actual CI files (`.github/workflows/ci.yml`, `.github/workflows/nightly.yml`; CI run `50929490606` at `7d6cea7b` observed green 2026-12-21; run `51061931286` at `2d95b495`, run `51117278097` at `8d38a2bb` and run `51149847245` at `ac8d2e3c` observed green 2026-12-22) |
| Module generation/demo | `legacy/ts-kernel/tools/generators/module/generate.ts`, `legacy/ts-kernel/tools/demo/phase0.ts` | `legacy/ts-kernel/tests/unit/module-generator.spec.ts`, `legacy/ts-kernel/tools/db/test-db.ts`, current module structure |
| OpenCode configuration | `opencode.json`, `.opencode/agents/`, `.opencode/commands/`, `.opencode/skills/`, `.opencode/workflows/`, `.opencode/templates/` | `.opencode/context/`, `.opencode/README.md`, `docs/how_to_build/policies/agent-environment.md` (canonical V2 guide), `docs/how_to_build/policies/agent-evaluation.md`, `legacy/ts-kernel/tools/ci/check-agent-config.mjs`, installed OpenCode version |
| Documentation navigation | `docs/README.md` | Directory ownership, document classes and naming rules |

## Authority rules

1. The accepted general plan (`docs/what_to_build/General_plans/rising_up/rising_up.md`, MIP-BL v2.0, `SIG-MIP` signed 2026-12-24) controls accepted scope, phase naming (`P0`, `PF`, `P1..P8`) and sequencing. Never shrink the owner's accepted scope based on an agent's preference. The older `MVP_Implementation_Plan.md` is superseded and not approved (owner decision 2026-12-24) — historical record only.
2. The BRD controls business behavior and acceptance criteria, subject to explicit later owner decisions recorded in the accepted plan or an approved change.
3. SAD v3.2 (`docs/what_to_build/SAD/SAD_v3.2.md`) is the binding architecture source (per SAD §0.1 Document Data, Status **Approved**; the SAD Approval section is signed 2026-12-12; DEC-02 `APPROVED` 2026-12-04 in `docs/where_we_are/others/decisions/phase0-decisions-log.md`). SAD v2.1 is historical context only.
4. The Phase 0 plan controls Phase 0 execution detail, not product scope outside its remit.
5. The remediation issue file is a diagnostic specification. Verify each issue against the current code before calling it open, fixed, or not applicable.
6. `docs/where_we_are/remediation/MASTER_REMEDIATION_TRACKER.md` is the single central status record for project issues across all phases. It is not a Phase 0-only tracker, never overrides code/test evidence, and never closes an item by itself.
7. `docs/where_we_are/others/audits/` holds dated independent reviews. Preserve their history; verify current code before treating a finding as open or closed.
8. `docs/where_we_are/others/engineering_records/` holds dated execution evidence and environment guides. ADRs live at `docs/where_we_are/others/decisions/adr/`; an ADR's own status controls whether its decision is accepted.
9. The README is a dated status/handoff snapshot. It is not a substitute for code/test evidence.
10. Do not create a per-phase tracker. New issues in any phase go into the existing Master Tracker with a unique ID.

## Conflict handling

When sources conflict on behavior, scope, security, data ownership or architecture, apply this order and stop for an owner decision if the conflict is material:

1. Verified implementation evidence (source, migrations, tests, observed output).
2. Explicit product-owner decisions recorded in the accepted general plan (`rising_up.md`), an accepted ADR, or a dated owner decision.
3. Approved BRD behavior and accepted SAD architecture.
4. Accepted implementation plans.
5. Master Remediation Tracker recorded status.
6. Dated audits and engineering reports.

Do not resolve a conflict by shrinking/expanding MVP scope or by reinterpreting a requirement; report the exact paths/sections and request an owner decision.

## Missing/obsolete source warning

The repository README says the old SAD v3 and the separate SSD file were removed. The superseded `MVP_Implementation_Plan.md` still contains historical references to SSD. Do not cite either deleted file as if it were present. Do not reconstruct missing SSD details from a similarly named resource or from memory. If a task depends on those details, report the missing source and request the original or an owner decision.

## Current implementation gaps (navigation only)

- **PF phase is in progress; `PF-M0`, `PF-M1`, `PF-M2` and `PF-M3` are delivered (verified 2026-12-25).** Delivered with records: `PF-T00` (`phase-pf/pf-entry-report.md`), `PF-T23`/`PF-T01` (`spikes/SP-01.md`, `spikes/SP-08.md`, `parity-matrix.md`, `legacy-test-count.txt`), `PF-T02` (`phase-pf/pf-t02-completion-2026-12-22.md`: `TK-01..TK-06` green in CI `51117278097`), `PF-T03`/`PF-M1` (`phase-pf/pf-t03-completion-2026-12-22.md`: `ums-problem`, `ums-config`, `ums-observability` green in CI `51149847245`; `CFG-01..CFG-10`, `OBS-01..OBS-04`, `check-secrets` gate exit 49, `secret-handling.md`), and `PF-T04`/`PF-T05`/`PF-M2` (`phase-pf/pf-m2-completion-2026-12-24.md`: `ums-crypto` and `ums-public-id` green in CI `51466146984` at `458de62a`; `CRY-01..CRY-05`/`CRY-07`, `PID-01..PID-05`, K-06 vectors 6 implemented families / 68 cases; owner-approved public-id wire format 2026-12-23), and `PF-T06`/`PF-T07`/`PF-T08` + `PF-T09` + `PF-T15` / `PF-M3` (`phase-pf/pf-m3-completion-2026-12-25.md`: `ums-db`, `ums-cache`, `ums-object-store` green in CI `51627993491` at `ba30e569` and `51829733611` at `15ce9f5e`; `DB-T01..T17`, `DBM-04`/`DBM-06`, K-04 parity all 31 rows `EQ`/`DIFF-D`, `CCH-01..07`/`CCH-09`, `OBJ-01..05`/`OBJ-07`; owner decision `DEC-PF-17` on presigned URLs vs DEK encryption). Component records accepted under `docs/where_we_are/what_is_built/rising_up/phase-pf-platform-foundations/`. **PF-M4 is in progress:** `PF-T10` `ums-idempotency` delivered and accepted 2026-12-25 (CI `51835925653` at `c128f560`: `IDM-01..06`, `DBM-04`, `IDM-03` 20/20, K-10 parity all 26 rows `EQ`/`DIFF-D`/`N/A`, migration `kernel.idempotency_key`; `EV-PF-T10-001..002`), and `PF-T11` `ums-audit` delivered and accepted 2026-12-25 (CI `51846429404` at `dd4b35fe`: `AUD-01..09`, 8 unit tests, K-07 parity all 17 rows `EQ`, `ISSUE-005` `BAS-05` classification partial/no legacy closure, no new migration; `EV-PF-T11-001..002`; additive `ums-db` text-bind helpers and `ucs_audit_partition_failures_total`). Next: remaining PF tasks per plan §9.3 dependency table (`PF-T12`..`PF-T14`, `PF-T16`..`PF-T22`, `PF-T24`+`SP-03`); `CRY-06` Dart parity stays with `SP-03`.
- K-11 contract registry/client generation: `contracts/events/` schemas, `contracts/openapi/{api,bff,sync}-v1.json` snapshots (generated by `cargo xtask gen`), the contract gates and `tools/codegen/gen-client.sh` exist as of 2026-12-21. SP-08 TypeScript leg recorded PASS; Dart leg not verified (PF-T23 fallback recorded 2026-12-21 in `spikes/SP-08.md`). Re-check `contracts/` before relying on the Phase 0 `K11-Txx` statements.
- K-12 kernel timers **are implemented** (`legacy/ts-kernel/db/migrations/0008_kernel_timers.sql` → `kernel.schedule_job` / `kernel.publish_due_jobs`, `legacy/ts-kernel/libs/kernel/src/timers/scheduler.ts`, `legacy/ts-kernel/apps/worker/src/runtime/timer-loop.service.ts`). Verified by `legacy/ts-kernel/tests/integration/k12-timers.int.spec.ts` (11 passing, incl. `K12-T06`–`T08`) and `legacy/ts-kernel/apps/worker/src/runtime/startup-order.spec.ts` (5 passing). Recurrence semantics are **replay-all** and pinned by those tests; the owner approved Option A (keep replay-all) on 2026-12-18 in `docs/where_we_are/others/decisions/adr/adr-0001-timer-recurrence-semantics.md` (status: approved).
- K-13 files-lite is deferred to Phase 2 by the approved plan.
- `.github/workflows/ci.yml` runs the gates with a PostgreSQL 17 service; `npm run check` includes the database/security gates. **Observed 2026-12-21:** CI run `50929490606` at `7d6cea7b` green for the Linux gates, Rust unit tests, web, mobile rules and docs jobs; run `50930429455` at `8648b825` green. The `database` and `legacy` CI jobs were skipped by the path filter on those docs/tools pushes. **Observed 2026-12-22:** CI runs `51054387756` (`b9c550c1`), `51060418936` (`8e350d7b`), `51061931286` (`2d95b495`), `51063284255` (`6ab7b14f`), `51117278097` (`8d38a2bb`, PF-T02 delivered) and `51149847245` (`ac8d2e3c`, PF-T03/PF-M1 delivered: Stage 1/2/3/5/8 success, `CFG-01..CFG-10`, `OBS-01..OBS-04`, `check-secrets`/ENF-01 39/39) all green. **Observed 2026-12-24:** CI run `51457156111` at `7cd5155c` failed Stage 2/4/6 (exit 50, vector gate before the `xtask vectors` cbor/cose evaluator landed); run `51460039925` at `cab822af` and run `51466146984` at `458de62a` (PF-M2 delivered: crypto 15 / public-id 9 / xtask 62 tests, 6 vector families / 68 cases, ENF-01 39/39) green.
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
