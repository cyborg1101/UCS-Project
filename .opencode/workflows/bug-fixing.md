# Workflow: Bug Fixing
1. Reproduce the reported behavior; record environment, input, expected and actual result.
2. Trace to requirement/AC and owning module.
3. Identify root cause; do not patch symptoms or broaden scope.
4. QA writes a regression test that fails for the observed bug.
5. Implement minimal fix using owning module's API and approved architecture.
6. Run regression, relevant tenant/security/integration tests and full checks as warranted.
7. Independent reviewer checks root-cause coverage and side effects.
8. Update docs/traceability only if behavior or requirement mapping changed.
9. Report reproduction, root cause, fix, test evidence and residual risk.

Never delete/skip a failing test, silently change expected behavior, or reset a database to make the bug disappear.
