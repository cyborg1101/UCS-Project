# Workflow: Implementation Verification

## Purpose

Determine whether the delivered change satisfies the requested behavior and acceptance criteria. This is separate from Code Review: Code Review examines implementation quality and defects; Implementation Verification checks requirement completeness and observable behavior.

## Sequence

1. Identify the task, requirement IDs, accepted scope and exact source sections.
2. Inspect the base/head diff, changed files, callers, migrations, contracts and relevant tests. Do not rely on the implementer's summary.
3. Convert every acceptance criterion into an observable expected result using `.opencode/templates/test-matrix.md`.
4. For each criterion, map implementation evidence and a meaningful test. Mark missing mappings explicitly.
5. Inspect whether tests would fail if the behavior were absent or incorrect. Confirm Red evidence for TDD tasks where available.
6. Run targeted tests and relevant repository checks that exist and are safe. Use real PostgreSQL and real application roles for RLS/grant/transaction claims.
7. Check error, validation, authorization, cross-tenant, retry/idempotency, concurrency and failure behavior where applicable.
8. Check API/event/public-facade compatibility, migrations, generated artifacts and documentation.
9. Review Code Reviewer and Security Engineer findings where required; do not treat one review as a substitute for the other.
10. Complete `.opencode/templates/implementation-verification-report.md` and choose one outcome: ACCEPT, REJECT, ACCEPT WITH OWNER-ACCEPTED RISKS, or BLOCKED.

## Acceptance rules

- ACCEPT only when all in-scope criteria have implementation and adequate test evidence, applicable checks pass, and no unresolved Critical/High issue remains.
- REJECT when implementation demonstrably fails an acceptance criterion or introduces an unacceptable defect.
- ACCEPT WITH OWNER-ACCEPTED RISKS only when the owner has explicitly accepted each listed residual risk; agent acceptance is not enough.
- BLOCKED when required source, environment, credentials, DB, scripts or decisions are unavailable.
- A typecheck/build or line coverage alone never proves feature acceptance.

## Stop conditions

Stop and report BLOCKED for missing authoritative requirements, unresolved owner decisions, unavailable mandatory real-DB verification, destructive operations requiring approval, or inability to inspect the actual diff.
