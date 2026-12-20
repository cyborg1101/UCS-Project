# ADR-42 — Consumer backoff schedule

| Field | Value |
|---|---|
| ADR number | ADR-42 |
| Title | Consumer backoff schedule |
| Status | Approved (owner decision `DEC-PF-04`, 2026-12-18; logged in `docs/where_we_are/others/decisions/pf-decisions-log.md`) |
| Gate | none |
| Date recorded | 2026-12-21 (ADR file written at `PF-T00`; the decision was taken 2026-12-18) |
| Owner | Product Owner |
| Supersedes / superseded by | none |
| SAD authority | `docs/what_to_build/SAD/SAD_v3.2.md` §26.1–§26.2; motivating sections §17.5 (`E-11`), §17.4–§17.5 |

## Context

SAD §17.5 `E-11` requires a poison event to be moved to the DLQ after **10 attempts**, halting only the
Aggregate and allowing a successful retry after the fix. The SAD fixes the 10-attempt DLQ threshold but not
the delay between attempts (`CF-PF-04`). `PF-T13` (`ums-messaging` consumers, `MSG-E07`, `MSG-E11`) needs a
concrete schedule and a policy type to test.

## Decision

From `DEC-PF-04` (owner decision, 2026-12-18; `pf-decisions-log.md`):

- Base delay **1 s**, exponential **×2**, jitter **±30 %**, cap **5 min applied after jitter**.
- **DLQ after 10 attempts** (SAD §17.5 `E-11`).
- `BackoffPolicy` stays configurable.

## Alternatives considered

The SAD specifies only the 10-attempt DLQ threshold. The plan (`CF-PF-04`) records that the schedule was an
open gap and the owner chose the values above; other schedules are not recorded and are not invented here.

## Consequences

- **Accepted:** `PF-T13` implements `BackoffPolicy` with these defaults; `MSG-E07`, `MSG-E11` (and the
  deterministic `E-08` variant) assert them.
- **Accepted:** `BackoffPolicy` is configurable per consumer, so the cap and jitter remain tunable without a
  code change.
- **To watch:** jitter must be deterministic in tests through the injected clock/randomness of `ums-test-kit`
  (`PF-T02`); the schedule must not be duplicated in module code.
- **To watch:** the DLQ threshold remains an SAD requirement (10 attempts); this ADR changes nothing in the
  SAD.

## Open items

- None. The schedule is fixed for PF; any future change is a new decision, not a reinterpretation of this
  ADR.
