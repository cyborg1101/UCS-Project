# ENF-02 — Legacy isolation gate

| Field | Value |
|---|---|
| Component ID | `ENF-02` |
| Name | Legacy isolation — nothing in the new trees depends on `legacy/` |
| Parent General plan | `what_to_build/General_plans/rising_up/MVP_Implementation_Plan.md` |
| Parent Mini plan | `what_to_build/Mini_plans/phase-0-remediation/plan.md` §7.4 (ENF-02), §7 task table, §8.1 |
| Status lane | `what_is_built` |
| Status | `accepted` |
| Owner | Enforcement/platform owner (M7) |

## Purpose

Enforce that no tree outside `legacy/` depends on `legacy/` and that legacy does not enter new build
paths — inspected structurally in dependency-declaring configuration, with planted violations proving
the gate fails for the expected reason.

## Scope and boundaries

- **In scope:** `cargo xtask check-legacy` (exit 52), its proof fixtures and runner, `just legacy-check`,
  and its wiring into CI/nightly.
- **Out of scope:** runtime import analysis of legacy code (plan scopes dependency edges and build
  paths only); comments that cite `legacy/` as provenance are not dependencies.

## Dependencies

| Depends on | Kind | Evidence |
|---|---|---|
| `REP-01` | plan dependency (legacy quarantine) | `legacy/ts-kernel/` |
| `RST-01` | xtask gate framework | `server/xtask/src/check_legacy.rs` |

## Expected behaviour

`Just legacy-check` exits 0 on the clean tree; a planted dependency edge into `legacy/` in any of the
five inspected config formats fails with exit 52 and the matching rule id.

## Acceptance criteria

Quoted from the plan §7.4 task row `ENF-02`: no dependency from the new trees on `legacy/`, and legacy
does not enter new build paths — acceptance: "مرجع مزروع يفشل" (planted reference fails), with a
grep for legacy paths and a negative case.

| # | Criterion | Evidence that settles it |
|---|---|---|
| AC-1 | No dependency from new trees into `legacy/` | `just legacy-check` → `check-legacy: PASS (0 violations)`, exit 0 (`reports/enf-02.md` §3–§4) |
| AC-2 | A planted reference fails with the expected rule/exit code | `tools/dev/prove_gates.py` → 32/32 proofs, five ENF-02 negative cases exit 52 with rule ids + clean positive control (`reports/enf-02.md` §3) |
| AC-3 | Gate runs in CI and nightly | Green in CI `49903950133`, `49906124242` and Nightly `49907982584` (`reports/enf-02.md` header) |

## Acceptance record

| Field | Value |
|---|---|
| Component | `ENF-02` |
| Accepted by | Orchestrator agent, on the owner's explicit instruction of 2026-12-20 |
| Date | 2026-12-20 |
| Commit | `9f02095a` (starting HEAD; acceptance/move recorded in the 2026-12-20 commit) |
| Criteria accepted | AC-1, AC-2, AC-3 |
| Criteria **not** accepted | — |

## Canonical plan link

- Plan: `what_to_build/Mini_plans/phase-0-remediation/plan.md` §7.4 (ENF-02)
- Report: `reports/enf-02.md`
- Acceptance decision: `where_we_are/others/decisions/component-acceptance-2026-12-20.md`
- Records: `execution_log.md`, `Issues.md`, `edit_log.md`
