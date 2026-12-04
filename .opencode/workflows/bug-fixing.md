# Workflow: Bug Fixing

1. Reproduce the reported behavior and record environment, input, expected result and actual result.
2. Inspect Git status/diff and trace the defect to its requirement/AC and owning module.
3. Identify the root cause and a concrete failure mechanism; do not patch symptoms or broaden scope.
4. QA adds a regression test that fails for the observed reason before the fix.
5. Implement the smallest fix using the owning module's public API and accepted architecture.
6. Run the regression test, relevant tenant/security/integration tests and broader checks as warranted and available.
7. Obtain independent read-only Code Review; add Security review when a trust boundary is involved.
8. Run Implementation Verification against the intended behavior and adjacent acceptance criteria.
9. Update docs/traceability only if verified behavior or requirement mapping changed.
10. Report reproduction, root cause, fix, files, exact legacy/ts-kernel/tests/checks, residual risk and blocked work using `.opencode/templates/task-handoff.md`.

Never delete, skip or weaken a failing test; silently change expected behavior; claim an unrun test passed; or reset/drop a database to make the bug disappear.
