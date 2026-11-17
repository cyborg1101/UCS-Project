# Workflow: Release Validation

## Required evidence
- Clean diff; no unapproved generated/temporary files or secrets.
- Requirements/AC traceability updated.
- `npm run typecheck`
- `npm run lint`
- `npm run check:boundaries`
- `npm test` (or explicitly justified split unit/integration runs)
- Relevant DB checks: `check:grants`, `check:rls`, `check:indexes`, `check:pools`
- Relevant domain checks: `check:money`, `check:traceability`, `check:dev-auth`, `check:contracts`
- Migration validation on a disposable/test database where available.
- Independent security and code review.

The package's aggregate `npm run check` currently includes typecheck, lint, boundaries and tests only; it does not automatically prove every specialist check above ran. Run specialist checks explicitly when relevant. Do not claim a check passed unless executed. Never deploy or run destructive production operations without explicit owner approval.
