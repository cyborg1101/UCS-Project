# CI-03 — Declared-not-implemented pipelines (NI-15)

| Field | Value |
|---|---|
| Component ID | `CI-03` |
| Name | Declared-not-implemented pipelines — `release.yml`, `mobile-release.yml`, `load-tests.yml` (NI-15) |
| Parent General plan | `what_to_build/General_plans/rising_up/MVP_Implementation_Plan.md` |
| Parent Mini plan | `what_to_build/Mini_plans/phase-0-remediation/plan.md` §7.4 (CI-03), §495–§496, §4.5 (NI-15), §8.1 (EC-23) |
| Status lane | `what_is_built` |
| Status | `accepted` |
| Owner | DevOps/documentation owner (M7) |

## Purpose

Sheathe pipelines the MVP deliberately does not implement so that a green run can never claim a
release, mobile build or load-test result: `workflow_dispatch` only, `permissions: {}`, failing fast
with exactly `NOT IMPLEMENTED (NI-15)`, and recorded as *not implemented* in SAD §0.8 status.

## Scope and boundaries

- **In scope:** `.github/workflows/release.yml`, `.github/workflows/mobile-release.yml`,
  `.github/workflows/load-tests.yml`, and their §0.8 registration through DOC-05.
- **Out of scope:** implementing any release, signing, deployment, mobile packaging or load test
  (NI-07/NI-08/NI-09/NI-11/NI-15); those are later phases. `flutter analyze` lives in CI/nightly, not here.

## Dependencies

| Depends on | Kind | Evidence |
|---|---|---|
| `CI-01` | plan dependency | `.github/workflows/ci.yml` |
| `DOC-05` | §0.8 registration | `docs/what_to_build/SAD/sad-0.8-status.md` |

## Expected behaviour

Each workflow can only be started manually, holds no token permissions, fails with the exact NI-15
message, and is recorded as not implemented — never counted as evidence.

## Acceptance criteria

Quoted from the plan §7.4 task row `CI-03`: three `workflow_dispatch` files that fail fast with
`NOT IMPLEMENTED (NI-15)` and are recorded in §0.8 as "not implemented" — acceptance: "فشل برسالة صحيحة؛ مسجَّلة «غير منفَّذ»".

| # | Criterion | Evidence that settles it |
|---|---|---|
| AC-1 | Each of the three pipelines fails fast with the correct message | Runs `49884455963` (`release.yml`), `49884512360` (`mobile-release.yml`), `49884519718` (`load-tests.yml`) — FAIL with `NOT IMPLEMENTED (NI-15)` (`reports/ci-03.md`) |
| AC-2 | Recorded as *not implemented* in §0.8 and never counted as evidence | `docs/what_to_build/SAD/sad-0.8-status.md` (DOC-05) cites the three run IDs |

## Acceptance record

| Field | Value |
|---|---|
| Component | `CI-03` |
| Accepted by | Orchestrator agent, on the owner's explicit instruction of 2026-12-20 |
| Date | 2026-12-20 |
| Commit | `9f02095a` (starting HEAD; acceptance/move recorded in the 2026-12-20 commit) |
| Criteria accepted | AC-1, AC-2 (`reports/ci-03.md` header states ACCEPTED 2026-12-16) |
| Criteria **not** accepted | — |

## Canonical plan link

- Plan: `what_to_build/Mini_plans/phase-0-remediation/plan.md` §7.4 (CI-03), §4.5, §8.1
- Report: `reports/ci-03.md`
- Acceptance decision: `where_we_are/others/decisions/component-acceptance-2026-12-20.md`
- Records: `execution_log.md`, `Issues.md`, `edit_log.md`
