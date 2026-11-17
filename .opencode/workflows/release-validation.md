# Workflow: Release Validation

## Required evidence

1. Clean and understood Git diff; no unapproved temporary/generated files or secrets.
2. Requirement/AC traceability and documentation match verified behavior.
3. Run `npm run check` after inspecting the script and prerequisites. In this snapshot it includes typecheck, lint, dependency boundaries, the agent-configuration checker and Vitest tests.
4. Run relevant specialist checks only when their scripts exist in the current `package.json` and their target files/prerequisites exist. Current snapshot includes `check:grants`, `check:rls`, `check:indexes`, `check:money`, `check:contracts`, and `check:agent-config` after V2 is installed. Do not assume missing `check:pools`, `check:traceability`, or `check:dev-auth` targets exist.
5. Run migration validation on a disposable/test database where available; never target production or a shared database.
6. Obtain independent Code Review and Security review for applicable changes.
7. Run implementation verification against every in-scope acceptance criterion.

## Reporting

For every check, report exact command and PASS / FAIL / BLOCKED / NOT RUN with observed evidence. Do not treat a missing script, unavailable PostgreSQL instance, skipped test or unexecuted workflow as a pass. Do not deploy, push, reset/drop a database or perform production mutations.
