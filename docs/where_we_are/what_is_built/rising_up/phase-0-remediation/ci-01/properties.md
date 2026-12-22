# CI-01 — CI pipeline — stages 1–8 by affected path

| Field | Value |
|---|---|
| Component ID | `CI-01` |
| Name | CI pipeline — stages 1–8 by affected path |
| Parent General plan | `what_to_build/General_plans/rising_up/MVP_Implementation_Plan.md` |
| Parent Mini plan | `what_to_build/Mini_plans/phase-0-remediation/plan.md` §7.4 (M7 task table), 8.1 (EC-04, EC-23) |
| Status lane | `what_is_built` |
| Status | `accepted` |
| Owner | DevOps/documentation owner (M7) |

## Purpose

Replace the single `verify` job with the SAD §23.1 stages 1–8, selected by affected paths, so that every gate the plan requires actually runs on a change and a green badge means those stages passed — not that a subset passed.

## Scope and boundaries

- **In scope:** `.github/workflows/ci.yml`: Rust fmt/clippy, the `xtask` gates, vectors, contracts, web and mobile rule checks, the PostgreSQL 17 migration chain, and the quarantined TS kernel's own job.
- **Out of scope:** The nightly suite (CI-02), the release/mobile/load pipelines (CI-03), and stage 7. A green `ci.yml` says nothing about them — EC-23 stays open for that reason.

## Dependencies

| Depends on | Kind | Evidence |
|---|---|---|
| `DB-07` | plan dependency | ``where_we_are/what_is_built/rising_up/phase-0-remediation/db-05/reports/db-parity-report.md`` |
| `WEB-03` | plan dependency | ``web/package.json`, `just web-check`` |
| `MOB-02` | plan dependency | ``mobile/analysis_options.yaml`, `just mobile-check`` |
| `CON-04` | plan dependency | ``server/xtask/src/gen.rs`` |
| `ENF-01` | gate proof | ``tools/dev/prove_gates.py` → 32/32` |

## Expected behaviour

A push or pull request runs only the stages its changed paths require, each stage reports its own result, and two decision-blocked gates (`check-sql` → 43, `check-trace` → 46) are pinned to their documented exit codes instead of being waived.

## Acceptance criteria

From the plan's task row: «كل مرحلة خضراء بمعرّف تشغيل» — every stage green, with a run id.

| # | Criterion | Evidence that settles it |
|---|---|---|
| AC-1 | Stage 1–8 each green, with a run id (plan §7.4 CI-01; EC-04) | `CI` run `48109686742` at `94e43e7` — 11/11 jobs, 114/114 steps success |
| AC-2 | Blocked gates keep their pinned exit codes, not waived (CI-01 task note) | `just check-blocked` → PASS, `check-sql 43`, `check-trace 46` |
| AC-3 | A green badge does not claim stage 7 (nightly) | `ci.yml` has no stage-7 job; EC-23 recorded open |

## Canonical plan link

- Plan: `what_to_build/Mini_plans/phase-0-remediation/plan.md` §7.4 (M7 task table), 8.1 (EC-04, EC-23)
- Work record: `where_we_are/what_is_built/rising_up/phase-0-remediation/execution_log.md`
- Records: `execution_log.md`, `Issues.md`, `edit_log.md`
