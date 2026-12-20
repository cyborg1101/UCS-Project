# DB-05 — Database parity report (classified diff, EC-16)

| Field | Value |
|---|---|
| Component ID | `DB-05` |
| Name | Database parity report (classified diff, EC-16) |
| Parent General plan | `what_to_build/General_plans/rising_up/MVP_Implementation_Plan.md` |
| Parent Mini plan | `what_to_build/Mini_plans/phase-0-remediation/plan.md` §7.3 (M4 task table), 8.1 (EC-16) |
| Status lane | `what_is_built` |
| Status | `accepted` |
| Owner | Database engineer (M4) |

## Purpose

Prove that the rebuilt migration chain differs from the previous-release snapshot only in ways that are intended and attributed, so that "parity" is a measured, classified diff rather than a claim.

## Scope and boundaries

- **In scope:** Catalogue comparison of the new chain against the frozen snapshot, with each difference attributed.
- **Out of scope:** Claiming identical output: the chain is a re-layout under ADR-38 + DEC-05 + DEC-10, so identical output was never the goal. Applying the chain to a *previous-release* database is DB-07 and has a recorded negative result.

## Dependencies

| Depends on | Kind | Evidence |
|---|---|---|
| `DB-03` | plan order | ``db/migrations/_platform/*`, `db/migrations/tenancy/*`` |
| `DB-04` | plan order | `DEC-13 working value; `search_path` corrections` |
| `BAS-04` | snapshot | ``where_we_are/evidence/phase-0/baseline/`` |

## Expected behaviour

A reader can see every difference between the new schema and the snapshot, and the decision that authorises it. Zero differences are left unexplained.

## Acceptance criteria

From the plan: «تقرير بلا اختلاف غير مفسَّر» — a report with no unexplained difference.

| # | Criterion | Evidence that settles it |
|---|---|---|
| AC-1 | Zero unexplained differences (EC-16 in the plan's precise sense) | `db/tests/parity-catalogue.sql` + `db-parity-report.md` — every difference listed and attributed; commit `67a7a27` |
| AC-2 | The comparison is reproducible | `db/tests/parity-catalogue.sql` produces `parity.catalogue` for `diff -u` |

## Canonical plan link

- Plan: `what_to_build/Mini_plans/phase-0-remediation/plan.md` §7.3 (M4 task table), 8.1 (EC-16)
- Work record: `where_we_are/what_is_built/rising_up/phase-0-remediation/execution_log.md`
- Records: `execution_log.md`, `Issues.md`, `edit_log.md`
