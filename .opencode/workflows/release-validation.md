# Workflow: Release Validation

Canonical references:

- `docs/how_to_build/standards/evidence-standard.md` - `PASS` / `FAIL` / `BLOCKED` / `NOT RUN`; an
  evidence line carries the command, the observed result, the date and the commit.
- `docs/how_to_build/policies/component-acceptance.md` - the acceptance gate for the components included
  in the release candidate.
- `docs/how_to_build/workflows/review-and-acceptance.md` - what "accepted" may claim.

## Required evidence

1. Clean and understood Git diff; no unapproved temporary/generated files or secrets.
2. Requirement/AC traceability and documentation match verified behavior.
3. Run `npm run check` in `legacy/ts-kernel/` after inspecting the script and prerequisites. In this snapshot it chains typecheck, lint, check:boundaries, check:agent-config, check:contracts, check:money, check:grants, check:rls, check:indexes, check:pools, check:traceability, check:dev-auth and test. These are legacy-oracle checks; they do not replace the Rust target gates.
4. Run the Rust target gates from `server/` (for example `cargo xtask check-arch`, `check-pools`, `check-sql`, `check-runtime`, `check-legacy`, `check-doc`, `check-trace`, `check-contracts`, `migrate`, `gen`, `vectors`), the `justfile` recipes where applicable, and the stages recorded in `.github/workflows/ci.yml`. Run a check only when its script/target and prerequisites exist; do not assume a missing script or target exists.
5. Run migration validation on a disposable/test database where available; never target production or a shared database.
6. Obtain independent Code Review and Security review for applicable changes.
7. Run implementation verification against every in-scope acceptance criterion.
8. Confirm each included component's records satisfy
   `docs/how_to_build/policies/component-acceptance.md` on the commit being validated, and that the lane
   is singular (`in_building` or `what_is_built`, never both).

## Reporting

For every check, report exact command and PASS / FAIL / BLOCKED / NOT RUN with observed evidence. Do not treat a missing script, unavailable PostgreSQL instance, skipped test or unexecuted workflow as a pass. Do not deploy, push, reset/drop a database or perform production mutations.
