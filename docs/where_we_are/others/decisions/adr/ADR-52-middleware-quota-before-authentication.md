# ADR-52 — Middleware order: concurrency quota versus authentication

| Field | Value |
|---|---|
| ADR number | ADR-52 |
| Title | Placement of the concurrency quota relative to authentication |
| Status | Approved (owner decision `DEC-PF-16`, 2026-12-18; logged in `docs/where_we_are/others/decisions/pf-decisions-log.md`) |
| Gate | none |
| Date recorded | 2026-12-21 (ADR file written at `PF-T00`; the decision was taken 2026-12-18) |
| Owner | Product Owner |
| Supersedes / superseded by | none |
| SAD authority | `docs/what_to_build/SAD/SAD_v3.2.md` §26.1–§26.2; motivating sections §5.2 (step 3), §7.1 (quota row), §7.3 |

## Context

SAD §5.2 step 3 lists the Kernel order: verify token and DPoP, check revocation, identify tenant, decode
public identifier, rate limit, concurrency quota, then the module. SAD §7.1 fixes the quota values: **512
in-flight requests per `api` instance, 256 of them reserved for the "exam" group**, returning 503 with
`Retry-After` when full. SAD §7.3 lists the Kernel middleware (authentication, DPoP, tenant, rate limit,
quota). The SAD does not state whether the concurrency quota runs before or after authentication.
`PF-T17` (`KRN-04`, `KRN-06`) needs a strict order.

## Decision

From `DEC-PF-16` (owner decision, 2026-12-18; `pf-decisions-log.md`):

- The **concurrency quota runs before authentication** (load shedding before crypto cost).
- **512 in-flight, 256 reserved for the exam group** per SAD §7.1.

## Alternatives considered

Placing the quota after authentication was the implicit reading of the §5.2 step list; it is rejected because
it spends signature/DPoP verification effort before shedding excess load. The decision log records the
chosen order and the reasoning; no further alternatives are recorded.

## Consequences

- **Accepted:** `PF-T17` orders the `tower` layers with the quota before authentication; the exam-group
  classification comes from configuration and is independent of an authenticated identity at that point.
- **Accepted:** `KRN-04` and `KRN-06` assert the order and the 512/256 split; overflow returns 503 with
  `Retry-After`.
- **To watch:** the quota values are `Proposed, G-POOL` in SAD §7.1 and are tuned with `LT-01`, `LT-02`,
  `LT-06`; this ADR fixes the order, not the numeric tuning.
- **To watch:** panics inside a request are caught per request and counted as a metric (SAD §7.1), which must
  not be bypassed by the quota layer.

## Open items

- Quota tuning values: SAD §7.1 (`G-POOL`, `LT-01`/`LT-02`/`LT-06`); no change to the numbers is made here.
