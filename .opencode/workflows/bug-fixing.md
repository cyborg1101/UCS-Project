# Workflow: Bug Fixing

This workflow keeps the defect-fixing sequence. Registering, updating and closing issues follows the
canonical documents, not this file:

- `docs/how_to_build/workflows/issue-handling.md` - unique ID, Master Tracker row, component `Issues.md`,
  `Issues_tree.md` index, `DEFERRED` requirements.
- `docs/how_to_build/policies/issue-closure.md` - the checklist a Master Tracker row must satisfy before
  it may move to closed.
- `docs/how_to_build/policies/component-records.md` - how the fix is recorded in the four component
  records (`properties.md`, `execution_log.md`, `Issues.md`, `edit_log.md`).
- `docs/how_to_build/workflows/component-lifecycle.md` - lane and re-open rules.
- `docs/how_to_build/standards/evidence-standard.md` - `PASS` / `FAIL` / `BLOCKED` / `NOT RUN`.

## Sequence

1. Reproduce the reported behavior and record environment, input, expected result and actual result.
2. Inspect Git status/diff and trace the defect to its requirement/AC and owning module.
3. Identify the root cause and a concrete failure mechanism; do not patch symptoms or broaden scope.
4. Register or update the issue per `docs/how_to_build/workflows/issue-handling.md` (unique ID,
   Master Tracker row, component `Issues.md`, `Issues_tree.md` index when unresolved). Never create a
   per-phase tracker.
5. QA adds a regression test that fails for the observed reason before the fix.
6. Implement the smallest fix using the owning module's public API and accepted architecture.
7. Run the regression test, relevant tenant/security/integration tests and broader checks as warranted and available.
8. Obtain independent read-only Code Review; add Security review when a trust boundary is involved.
9. Run Implementation Verification against the intended behavior and adjacent acceptance criteria.
10. Record the fix in the component records per `docs/how_to_build/policies/component-records.md`: a dated
    `execution_log.md` entry with the evidence line (command, observed result, date, commit), an
    `edit_log.md` row when the component is in `what_is_built/`, and an update to the component's
    `Issues.md`. Close the Master Tracker row only when `docs/how_to_build/policies/issue-closure.md`
    holds on recorded evidence; otherwise the row stays `OPEN` with what remains stated.
11. Update docs/traceability only if verified behavior or requirement mapping changed.
12. Report reproduction, root cause, fix, files, exact legacy/ts-kernel/tests/checks, residual risk and blocked work using `.opencode/templates/task-handoff.md`.

Never delete, skip or weaken a failing test; silently change expected behavior; claim an unrun test passed; or reset/drop a database to make the bug disappear.
