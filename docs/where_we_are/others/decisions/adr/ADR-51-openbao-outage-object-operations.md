# ADR-51 — OpenBao outage behaviour for object operations

| Field | Value |
|---|---|
| ADR number | ADR-51 |
| Title | Behaviour of object operations needing OpenBao Transit during an OpenBao outage |
| Status | Approved (owner decision `DEC-PF-15`, 2026-12-18; logged in `docs/where_we_are/others/decisions/pf-decisions-log.md`) |
| Gate | none |
| Date recorded | 2026-12-21 (ADR file written at `PF-T00`; the decision was taken 2026-12-18) |
| Owner | Product Owner |
| Supersedes / superseded by | none |
| SAD authority | `docs/what_to_build/SAD/SAD_v3.2.md` §26.1–§26.2; motivating sections §15.9, §15.4 |

## Context

SAD §15.9 guarantees token continuity during an OpenBao outage (keys are in memory; no forced logouts for 4
hours in `S-07`). SAD §15.4 places the object-encryption KEK in OpenBao Transit, so uploads/downloads that
need to wrap or unwrap a DEK cannot proceed while Transit is unavailable. The SAD does not define the
behaviour of those object operations; `OBJ-07` and `ATH-12.10` need a defined outcome.

## Decision

From `DEC-PF-15` (owner decision, 2026-12-18; `pf-decisions-log.md`):

- **Fail fast** with a classified error mapped to **503** with `Retry-After`.
- **No partial write.**
- **No effect on authentication or session paths.**

## Alternatives considered

The decision log records only the accepted fail-fast behaviour. Queuing or retry-in-background was not
recorded as an approved alternative and is not asserted here; no other alternative is invented.

## Consequences

- **Accepted:** `PF-T15` (`ums-object-store`) classifies the Transit failure and `ums-problem` maps it to 503
  with `Retry-After`; `OBJ-07` tests it; `ATH-12.10` verifies authentication is unaffected.
- **Accepted:** the object store must not leave a partially written object when the KEK is unavailable; the
  write path fails before writing.
- **Accepted:** authentication and session paths keep working because signing keys are held in memory
  (SAD §15.9).
- **To watch:** the `Retry-After` value is an operational parameter; the SAD does not fix it, so the value is
  chosen and tested in `PF-T15` rather than here.
- **To watch:** no OpenBao call happens after startup outside `ums-object-store` (design invariant).

## Open items

- None for PF. Availability targets for OpenBao are an environment/operations concern (SAD §15.9, `S-07`).
