# Acceptance Test Matrix: <feature/task>

> **Operational artifact.** This template supports test design and verification. It does not create a
> component record and does not replace the four mandatory component records defined in
> `docs/how_to_build/policies/component-records.md` (`properties.md`, `execution_log.md`, `Issues.md`,
> `edit_log.md`).
>
> Canonical rules: `docs/how_to_build/standards/evidence-standard.md` and
> `docs/how_to_build/standards/terminology.md`.

| AC / requirement ID | Scenario | Preconditions | Input/action | Expected observable result | Test layer | Test ID/file | Status |
|---|---|---|---|---|---|---|---|

## Required scenario classes

- Happy path:
- Validation / malformed input:
- Authentication and authorization denial:
- Cross-tenant read/write denial (where tenant-scoped):
- Boundary and state-transition cases:
- Duplicate / retry / idempotency:
- Concurrency / race / failure window:
- Audit / event / notification side effects:
- Backward compatibility / migration:

## Test design notes
- Which test must fail before implementation, and why?
- Which guarantees require real PostgreSQL and real application roles?
- Which behaviors are intentionally not tested here, and why?
- Environment prerequisites and cleanup safety:
