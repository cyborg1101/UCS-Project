# SAD v3.2 §0.8 — Implementation Status of the Repository (DOC-05)

- **Companion to:** `SAD_v3.2.md` §0.8 (the SAD itself is not edited; DEC-15 / C-05).
- **Source of the table shape:** `docs/what_to_build/SAD/SAD_v3.2.md` §0.8.
- **Filling rule (from §0.8):** for each component record *nonexistent*, *initial skeleton*,
  *partially implemented*, or *implemented and tested*, with a path in the repository and
  the evidence that supports the claim.
- **Observed on:** 2026-12-22, against the tree at commit `6ab7b14f`. Rows were refreshed only where
  verified after the 2026-12-16 snapshot; status is a snapshot and the linked run IDs and commands are
  the evidence, not this sentence.
- **Checked mechanically by:** `cargo xtask check-trace` (gate in `just rust-check`). A missing
  row, an `[To be completed]` cell, an empty evidence cell, or a path that does not exist fails
  the gate with `TRACE-MATRIX` / `TRACE-ROW` / `TRACE-PATH`.

## Filled §0.8 table

| Component | Actual status | Path | Evidence |
| --- | --- | --- | --- |
| Rust workspace and the sixteen modules | initial skeleton | `server/` | `server/Cargo.toml` workspace of 50 members (the sixteen `ums-{module}` implementation crates and sixteen `ums-{module}-api` interface crates remain one-file skeletons; the internal `ums-migrate` binary is included); `just rust-check` and `cargo test` green in CI run `51061931286` at `2d95b495` |
| Platform crates | partially implemented | `server/crates/platform/` | `ums-problem` (`PRB-01..PRB-05`), `ums-config` (`CFG-01..CFG-10`, `check-secrets` gate) and `ums-observability` (`OBS-01..OBS-04`) implemented and tested (`phase-pf/pf-t03-completion-2026-12-22.md`); `ums-test-kit` delivered (`phase-pf/pf-t02-completion-2026-12-22.md`); the other ten platform crates remain skeletons; `cargo xtask check-arch` PASS in CI run `51149847245` at `ac8d2e3c` |
| The two web apps | initial skeleton | `web/apps/` | `web/apps/admin` and `web/apps/proctor` plus `web/packages/*` skeletons; `just web-check` (lint, typecheck, build, tests, DR-W rules) green in CI run `49899521181` |
| Flutter app and ums_native | initial skeleton | `mobile/` | `mobile/app` and `mobile/packages/{ums_api,ums_core,ums_native}` skeletons; DR-M1..M3 checks and fixtures green (`just mobile-check`, CI run `49899521181`); `flutter analyze` is **unverified** — no Flutter/Dart SDK in the runner, `analyzed=false` |
| Migrations | partially implemented | `db/migrations/` | Eight migrations (`_platform/` seven, `tenancy/` one; `V202612061200` grants CONNECT to the sixteen `app_{schema}` roles) with `db/bootstrap/0001_roles.sql`, `db/hardening/`, `db/tests/`; stage 5 chain (bootstrap, apply, hardening, invariants, seeds, idempotent re-apply) green in CI run `51149847245` at `ac8d2e3c`; the other module schemas are not migrated yet |
| Contracts and vectors | partially implemented | `contracts/` | Envelope/error schemas, OpenAPI skeleton files, sync CDDL, realtime schemas, generated Rust from them, and nine test-vector suites; `check-contracts`, `vectors`, and `gen` green in CI run `49899521181`; feature contracts belong to later phases |
| Deployment | partially implemented | `deploy/` | `deploy/compose/compose.dev.yaml` (digest-pinned PostgreSQL 17 + PgBouncer 1.23.1 dev stack) and `tools/dev/bootstrap.sh` (ENV-01; verified Nightly run `49907982584` at `059a02b3`, `g0-exit-report.md`); production/runtime descriptors are not written yet |
| CI | partially implemented | `.github/workflows/` | `ci.yml` stages 1–8 run and are green in run `49899521181`; `nightly.yml` full suite + stage 7 supply chain exists and is dispatched; `release.yml`, `mobile-release.yml`, `load-tests.yml` are `workflow_dispatch`-only placeholders that fail with `NOT IMPLEMENTED (NI-15)` (runs `49884455963`, `49884512360`, `49884519718`) |

## §0.8 meta rows

| Item | Status |
| --- | --- |
| What the document describes | A target design. A component's appearance here does not mean it is implemented |
| Inspection of the current repository | Completed in this companion file (2026-12-16, commit `050bf7a6`). `SAD_v3.2.md` §0.8 keeps `[To be completed]` because the SAD is not edited (DEC-15 / C-05) |
| Filling rule | Each component row carries a status from the §0.8 vocabulary, a repository path, and evidence (command or run ID) |

## v2.1 archive verification (DEC-03 working value)

- The only SAD v2.1 copy is `docs/what_to_build/SAD/historical/SAD_v2-1.md`.
- `docs/what_to_build/SAD/README.md` labels it **Superseded / historical only** and states that
  v3.2 is the binding architecture; the v2.1 body is intentionally not edited.
- Authority notices in the active plans (`AGENTS.md`, reconciliation reports) name SAD v3.2 as
  binding and v2.1 as historical context only.
- DEC-03 is `APPROVED` (2026-12-04, `phase0-decisions-log.md`); the archive placement and authority
  notice are in place.
