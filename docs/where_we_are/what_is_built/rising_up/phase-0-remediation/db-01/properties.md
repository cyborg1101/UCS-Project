# DB-01 — Role and policy inventory against SAD §12.2

| Field | Value |
|---|---|
| Component ID | `DB-01` |
| Name | Role and policy inventory against SAD §12.2 |
| Parent General plan | `what_to_build/General_plans/rising_up/MVP_Implementation_Plan.md` |
| Parent Mini plan | `what_to_build/Mini_plans/phase-0-remediation/plan.md` §7.3 (M4 task table), 8.1 (EC-16) |
| Status lane | `what_is_built` |
| Status | `accepted` |
| Owner | Database engineer (M4) |

## Purpose

Establish what the legacy database actually contained — roles, policies, grants — and classify every difference against SAD §12.2 as intended (with the decision that authorises it) or as a defect, so that DB-03 could rebuild the chain on a proven basis instead of on an assumption.

## Scope and boundaries

- **In scope:** Classification of every role/policy/grant difference between the frozen baseline and the live legacy catalogue.
- **Out of scope:** Deciding which differences to keep — that is DB-03/DB-04 under DEC-05/DEC-10/DEC-13. Bulk catalogue comparison of the *new* chain is DB-05.

## Dependencies

| Depends on | Kind | Evidence |
|---|---|---|
| `BAS-04` | frozen baseline | ``where_we_are/evidence/phase-0/baseline/` (roles.txt, rls.txt, secdef.txt, schema.sql, SHA256SUMS)` |
| `DEC-10` | governing decision | ``where_we_are/others/decisions/phase0-decisions-log.md` DEC-10` |

## Expected behaviour

Every difference in the rebuilt chain can be pointed at a decision or a recorded defect. An unexplained difference is a DB-05 failure; the recorded result is that there are none.

## Acceptance criteria

From the plan's task row: «كل دور مصنَّف: يُنقل/يُعاد تسميته/يُحذف بقرار».

| # | Criterion | Evidence that settles it |
|---|---|---|
| AC-1 | Every role is classified (moved / renamed / dropped) with a decision | `where_we_are/what_is_built/rising_up/phase-0-remediation/db-01/reports/db-01-role-inventory.md` — 11 non-system roles, all classified; differences F-01..F-05 recorded |
| AC-2 | Every policy/grant difference is intended-or-defect | Same record §1–§3; «there are none [unexplained]» |

## Canonical plan link

- Plan: `what_to_build/Mini_plans/phase-0-remediation/plan.md` §7.3 (M4 task table), 8.1 (EC-16)
- Work record: `where_we_are/what_is_built/rising_up/phase-0-remediation/execution_log.md`
- Records: `execution_log.md`, `Issues.md`, `edit_log.md`
