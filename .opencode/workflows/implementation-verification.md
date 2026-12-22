# Workflow: Implementation Verification

## Purpose

Determine whether the delivered change satisfies the requested behavior and acceptance criteria. This is
separate from Code Review: Code Review examines implementation quality and defects; Implementation
Verification checks requirement completeness and observable behavior.

Canonical references:

- `docs/how_to_build/workflows/review-and-acceptance.md` - review sequence and what "accepted" may claim.
- `docs/how_to_build/policies/component-acceptance.md` - the acceptance gate for a component.
- `docs/how_to_build/standards/evidence-standard.md` - `PASS` / `FAIL` / `BLOCKED` / `NOT RUN`, and
  specified vs implemented vs tested vs verified.
- `docs/how_to_build/standards/terminology.md` - lanes, statuses and issue states.
- `docs/how_to_build/policies/component-records.md` - the four component records.

Where this workflow and a canonical document differ, the canonical document governs.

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
10. Record the verification evidence in the component records: add the evidence lines to
    `execution_log.md` (command, observed result, date, commit) and record any open issue in `Issues.md`
    per `docs/how_to_build/policies/component-records.md`. Move the component's lane only through
    `docs/how_to_build/policies/component-acceptance.md` (`in_building` -> `what_is_built`); the lane is
    never changed as a side effect of verification alone.
11. Complete `.opencode/templates/implementation-verification-report.md` and choose one outcome: ACCEPT, REJECT, ACCEPT WITH OWNER-ACCEPTED RISKS, or BLOCKED.

## Acceptance rules

- ACCEPT only when all in-scope criteria have implementation and adequate test evidence, applicable checks pass, and no unresolved Critical/High issue remains.
- REJECT when implementation demonstrably fails an acceptance criterion or introduces an unacceptable defect.
- ACCEPT WITH OWNER-ACCEPTED RISKS only when the owner has explicitly accepted each listed residual risk; agent acceptance is not enough.
- BLOCKED when required source, environment, credentials, DB, scripts or decisions are unavailable.
- A typecheck/build or line coverage alone never proves feature acceptance.
- Evidence labels follow `docs/how_to_build/standards/evidence-standard.md`: never infer `PASS`; an unrun check is `NOT RUN` or `BLOCKED` with its reason.
- Component acceptance additionally follows `docs/how_to_build/policies/component-acceptance.md`; an
  unverified criterion (`NOT RUN` / `BLOCKED`) still blocks acceptance.

## Stop conditions

Stop and report BLOCKED for missing authoritative requirements, unresolved owner decisions, unavailable mandatory real-DB verification, destructive operations requiring approval, or inability to inspect the actual diff.
