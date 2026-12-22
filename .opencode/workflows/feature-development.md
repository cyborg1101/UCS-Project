# Workflow: Feature Development

This workflow is the agent operating sequence for feature work. The canonical rules live in
`docs/how_to_build/`; this file links to them and adds only the operating sequence and stop conditions.
If this file and a canonical document differ, the canonical document governs.

Canonical references:

- `docs/how_to_build/workflows/start-work.md` - fixing the starting state, confirming scope, claiming the lane.
- `docs/how_to_build/workflows/component-lifecycle.md` - `in_building` -> acceptance -> `what_is_built` -> `edit_log`.
- `docs/how_to_build/policies/component-records.md` - the four component records.
- `docs/how_to_build/policies/component-acceptance.md` - the acceptance gate.
- `docs/how_to_build/workflows/review-and-acceptance.md` - what "accepted" may claim, reviewer output.
- `docs/how_to_build/workflows/issue-handling.md` - raising and updating issues.
- `docs/how_to_build/workflows/handoff.md` - the handoff contract.
- `docs/how_to_build/standards/evidence-standard.md` - `PASS` / `FAIL` / `BLOCKED` / `NOT RUN`.
- `docs/how_to_build/standards/terminology.md` - lanes, statuses and issue states.

## Entry conditions

- `docs/how_to_build/workflows/start-work.md` has been followed: `git status --porcelain`, `git rev-parse HEAD`
  and the current branch are recorded, and no write task starts on unexplained uncommitted work.
- Scope is checked against the accepted MVP plan (`docs/what_to_build/General_plans/rising_up/MVP_Implementation_Plan.md`)
  and explicit owner decisions.
- The owning plan and component are identified.
- No destructive operation or unapproved scope/architecture decision is implied.

## Component records

- The tracked unit of work is a component folder in `docs/where_we_are/in_building/<component>/` with
  the four records: `properties.md`, `execution_log.md`, `Issues.md`, `edit_log.md`
  (`docs/how_to_build/policies/component-records.md`).
- Create or claim the folder from the canonical templates in `docs/how_to_build/templates/`
  (`component-properties.md`, `component-execution-log.md`, `component-issues.md`, `component-edit-log.md`).
  Record the start (starting commit and goal) in `execution_log.md`.
- Status inside `in_building/` is `active`, `blocked` or `awaiting-acceptance`; all three are the same
  lane (`docs/how_to_build/workflows/component-lifecycle.md`). There is no `blocked/` lane.
- A component already accepted in `what_is_built/` follows the re-open rules in
  `docs/how_to_build/workflows/component-lifecycle.md` before behaviour is changed.
- The feature brief, test matrix, task handoff and implementation verification report from
  `.opencode/templates/` are **operational artifacts**. They support the work and do not add or replace
  component records; the four records remain `properties.md`, `execution_log.md`, `Issues.md`,
  `edit_log.md`.

## Sequence

1. **Start** - Follow `docs/how_to_build/workflows/start-work.md`: fix the starting state, confirm scope,
   claim or create the component record in `docs/where_we_are/in_building/<component>/` from the four
   canonical templates, and record the start in `execution_log.md`.
2. **Context and scope** - Load `ucs-project-context`; Requirements Analyst maps exact BR/FR/AC IDs,
   scope state, actors, flows and open questions into `.opencode/templates/feature-brief.md`.
3. **Architecture** - Architect identifies owning module, public facade/event contracts, data ownership,
   dependencies, failure modes, migration impact and ADR need.
4. **Test design** - QA creates `.opencode/templates/test-matrix.md` before implementation, including
   negative/security/tenant/retry cases where relevant.
5. **Database and contracts** - Database Engineer reviews schema, migration, RLS, grants, indexes and
   API/event compatibility when affected.
6. **Plan and ownership** - Orchestrator creates bounded tasks, explicit file ownership, stop conditions
   and a handoff contract. Do not schedule overlapping writes.
7. **Implementation** - Backend/Frontend Engineer implements the smallest complete vertical slice using
   TDD and existing patterns.
8. **Verification** - Run targeted tests first; then typecheck, lint, dependency boundaries and relevant
   DB/security/contract checks that actually exist. Real PostgreSQL is required for DB guarantees. Record
   each result as `PASS`, `FAIL`, `BLOCKED` or `NOT RUN` (`docs/how_to_build/standards/evidence-standard.md`).
9. **Independent review** - Security Engineer and Code Reviewer inspect the actual diff read-only when
   applicable. Resolve Critical/High findings; owner must explicitly accept residual risks. Security
   review is mandatory for the security-sensitive boundaries listed in
   `docs/how_to_build/workflows/handoff.md`.
10. **Implementation verification** - Follow `.opencode/workflows/implementation-verification.md`; map
    every AC to implementation and test evidence. Acceptance itself follows
    `docs/how_to_build/workflows/review-and-acceptance.md` and
    `docs/how_to_build/policies/component-acceptance.md`.
11. **Issues** - Anything found broken is registered and updated per
    `docs/how_to_build/workflows/issue-handling.md` (component `Issues.md`, Master Tracker row,
    `Issues_tree.md` index).
12. **Traceability and docs** - DevOps/Documentation updates only existing, approved traceability/status
    artifacts and only to reflect verified behavior.
13. **Component records and final report** - Update `execution_log.md` (evidence lines with command,
    result, date, commit) and `Issues.md`; the lane moves only through
    `docs/how_to_build/policies/component-acceptance.md`. Complete the task handoff
    (`.opencode/templates/task-handoff.md`, contract in `docs/how_to_build/workflows/handoff.md`) and
    report exact files, commands/results, compatibility impact, blockers and remaining work.

## Stop conditions

- Conflicting/unclear requirements or unresolved owner decision affecting behavior/scope/security/data/architecture.
- Missing required source or unsupported assumptions about planned files/tools.
- Tests fail for unexplained reasons or mandatory environment is unavailable.
- Destructive DB operation, production mutation, deploy or push would be required without explicit authorization.
- Unresolved Critical/High security or correctness finding.
