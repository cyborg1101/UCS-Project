# CI-02 — Nightly pipeline (full suite + stage 7 supply chain)

| Field | Value |
|---|---|
| Component ID | `CI-02` |
| Name | Nightly pipeline — full suite + stage 7 supply chain |
| Parent General plan | `what_to_build/General_plans/rising_up/MVP_Implementation_Plan.md` |
| Parent Mini plan | `what_to_build/Mini_plans/phase-0-remediation/plan.md` §7.4 (CI-02), §7.3 (stage 7), §8.1 (EC-23) |
| Status lane | `what_is_built` |
| Status | `accepted` |
| Owner | DevOps/documentation owner (M7) |

## Purpose

Run the full suite every night — unconditionally, including the cross-language vectors and the
stage-7 supply-chain gate that is deliberately not in the per-push path — so SAD §23.2 ("the full
suite runs nightly") is enforced rather than assumed.

## Scope and boundaries

- **In scope:** `.github/workflows/nightly.yml` and the scripts it invokes (shared DB chain, cargo-deny
  installer, supply-chain report, flutter analysis, SP-01, ENV-01 jobs).
- **Out of scope:** the per-push affected-path pipeline (CI-01), the declared-not-implemented release /
  mobile-release / load-tests pipelines (CI-03).

## Dependencies

| Depends on | Kind | Evidence |
|---|---|---|
| `CI-01` | plan dependency | `.github/workflows/ci.yml` |
| `ENF-02` | gate wired in nightly | `reports/ci-02.md`; `git grep legacy-check .github/` |
| `RST-01` (stage 7 / cargo-deny) | plan dependency | `.github/scripts/supply-chain-report.sh` |

## Expected behaviour

A manual or scheduled run executes every stage; any stage failure fails the verdict job; a skipped
`flutter analyze` reports `analyzed=false` rather than a pass.

## Acceptance criteria

Quoted from the plan §7.4 task row `CI-02`: manual monitored run (تشغيل يدوي مرصود) → green run with
an id (تشغيل ناجح بمعرّف) — SAD §23.1 stages 1–8 plus stage 7 supply chain.

| # | Criterion | Evidence that settles it |
|---|---|---|
| AC-1 | A monitored `workflow_dispatch` nightly run is green with a run id | Nightly `49907982584` at `059a02b3` SUCCESS (`g0-exit-report.md` EC-23); earlier green `49903950554` at `50e5fe4b`, `49906123819` at `5c2ec61c` |
| AC-2 | Stage 7 supply chain is a real gate, never waived | `reports/ci-02.md`: `supply-chain-report.sh` exits 78/79 on blocked/drift; stage 7 green in `49907982584` |

## Acceptance record

| Field | Value |
|---|---|
| Component | `CI-02` |
| Accepted by | Orchestrator agent, on the owner's explicit instruction of 2026-12-20 |
| Date | 2026-12-20 |
| Commit | `9f02095a` (starting HEAD; acceptance/move recorded in the 2026-12-20 commit) |
| Criteria accepted | AC-1, AC-2 (`reports/ci-02.md` header states ACCEPTED 2026-12-16) |
| Criteria **not** accepted | — |

## Canonical plan link

- Plan: `what_to_build/Mini_plans/phase-0-remediation/plan.md` §7.4 (CI-02), §7.3, §8.1
- Report: `reports/ci-02.md`
- Acceptance decision: `where_we_are/others/decisions/component-acceptance-2026-12-20.md`
- Records: `execution_log.md`, `Issues.md`, `edit_log.md`
