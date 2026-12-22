# phase-0-remediation — Edit log

| Date | Change | Rationale | Behaviour affected | Verification | Commit / PR |
|---|---|---|---|---|---|
| 2026-12-10 | Record created; `docs/where_we_are/in_building/phase-0-remediation/execution_log.md` moved here unchanged as `execution_log.md` | The accepted plan needs a work record in `where_we_are/`, separate from the plan itself | None — documentation only, content byte-identical | `git diff -M --stat` shows a 100% rename; `wc -l` = 1189 before and after | this commit |
| 2026-12-10 | Added `properties.md`, `Issues.md`, `plan-reference.md` | Instantiate the four-file component record | None, documentation only | Files reviewed against `how_to_build/templates/component-*` | this commit |
| 2026-12-20 | Accepted and moved `in_building/phase-0-remediation/` → `what_is_built/rising_up/phase-0-remediation/`; lane `what_is_built`, status `accepted`; `Issues.md` updated to closed EC rows; relative links fixed | Owner decision 2026-12-20: all `in_building` records accepted and moved; per-component signature removed | None — documentation only | `git mv` renames; `git diff -M` shows execution_log content unchanged | this commit |
| 2026-12-22 | Corrected stale task-report path after the 2026-12-20 lane move in `plan-reference.md` and `properties.md` | Reports moved to component `reports/` and `remediation/reports/` on 2026-12-20 | None — documentation only | Target paths checked on disk; no gate re-run | uncommitted working tree |

## Notes

The execution log's **content was not edited**. Its internal references to old paths (e.g.
`docs/what_to_build/Mini_plans/phase-0-remediation/plan.md`) are historical: they record where things were
when each round was executed. They were deliberately left intact per the migration rule that a
historical record is not rewritten. The current path of each referenced file is in
`../../../others/engineering_records/reorganizations/docs-restructuring-2026-12-10.md`; the
2026-12-20 lane move is recorded in
`../../../others/engineering_records/reorganizations/docs-restructuring-2026-12-20.md`.
