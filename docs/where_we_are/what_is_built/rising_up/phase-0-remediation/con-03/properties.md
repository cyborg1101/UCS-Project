# CON-03 — Cross-language test vectors and the Rust runner

| Field | Value |
|---|---|
| Component ID | `CON-03` |
| Name | Cross-language test vectors and the Rust runner |
| Parent General plan | `what_to_build/General_plans/rising_up/MVP_Implementation_Plan.md` |
| Parent Mini plan | `what_to_build/Mini_plans/phase-0-remediation/plan.md` §7.3 (M5 task table), 8.1 (EC-19) |
| Status lane | `what_is_built` |
| Status | `accepted` |
| Owner | Contracts owner (M5) |

## Purpose

Pin cross-language data correctness (money, time, bigint, public id) with executable vectors and a Rust runner, so that "the same bytes mean the same thing in every language" is tested rather than asserted.

## Scope and boundaries

- **In scope:** `contracts/test-vectors/` for the implemented families, and `cargo xtask vectors` as the runner.
- **Out of scope:** The five declared-but-unimplemented vector families, and the TypeScript/Dart legs. Their status is declared, not implied by this acceptance.

## Dependencies

| Depends on | Kind | Evidence |
|---|---|---|
| `RST-09` | plan order | ``server/xtask/`` |
| `DEC-08` | governing decision | `public-id MAC parameters — still open, so no MAC is shipped` |

## Expected behaviour

`cargo xtask vectors` exits 0 when every implemented case matches, and fails a deliberate wrong vector with exit 50.

## Acceptance criteria

From the plan: «الصحيح ينجح والخاطئ يفشل» — the correct vector passes, a wrong one fails.

| # | Criterion | Evidence that settles it |
|---|---|---|
| AC-1 | Correct vectors match exactly | `cargo xtask vectors` → PASS, 4 implemented families, 41 cases, 0 failed (`f3abfbe`; observed in `m5-exit-audit.md` §6) |
| AC-2 | A deliberately wrong vector fails | `a_failed_case_breaks_the_run` test; exit 50 documented in `server/xtask/src/vectors.rs` |
| AC-3 | Unimplemented families are declared, not silently absent | `four_implemented_vector_families_and_five_declared` test in `contracts.rs` |

## Canonical plan link

- Plan: `what_to_build/Mini_plans/phase-0-remediation/plan.md` §7.3 (M5 task table), 8.1 (EC-19)
- Work record: `where_we_are/what_is_built/rising_up/phase-0-remediation/execution_log.md`
- Records: `execution_log.md`, `Issues.md`, `edit_log.md`
