# ADR-44 — DPoP previous Nonce window

| Field | Value |
|---|---|
| ADR number | ADR-44 |
| Title | Whether to accept the previous Nonce window |
| Status | Approved (owner decision `DEC-PF-06`, 2026-12-18, option (a); logged in `docs/where_we_are/others/decisions/pf-decisions-log.md`) |
| Gate | none |
| Date recorded | 2026-12-21 (ADR file written at `PF-T00`; the decision was taken 2026-12-18) |
| Owner | Product Owner |
| Supersedes / superseded by | none |
| SAD authority | `docs/what_to_build/SAD/SAD_v3.2.md` §26.1–§26.2; motivating section §15.1 |

## Context

SAD §15.1 defines the DPoP Nonce as derived with HKDF from a startup secret and an HMAC over a **5-minute
window**, with `iat` accepted with ±300 seconds. A nonce that spans the boundary between two windows is
rejected unless the previous window is also accepted. The SAD states only the 5-minute window and does not
say whether the previous window is accepted. `PF-T14` (`ATH-06`) needs a deterministic rule, and the `S-07`
nonce-rollover test depends on it.

## Decision

From `DEC-PF-06` (owner decision, 2026-12-18, option (a); `pf-decisions-log.md`):

- **Current window only** — a proof carrying the previous window's nonce is rejected.

## Alternatives considered

Option (a) (current window only) was chosen; accepting the previous window as an overlap tolerance was the
other option noted in the plan. The plan does not record further analysis; none is invented here.

## Consequences

- **Accepted:** `ATH-06` is deterministic and tests the single-window boundary.
- **Accepted:** clients must fetch a fresh nonce (`DPoP-Nonce` header) when a window rolls over; the
  `S-07` nonce-rollover behaviour is tested against this rule (SAD §15.1).
- **To watch:** a clock skew at a window boundary yields a 401 with a fresh `DPoP-Nonce`; the error mapping
  uses `ums-problem` (PF-T03).
- **To watch:** if `S-07` (`ATH-12.*`) shows forced logouts from boundary rejections, that is evidence for a
  future decision — it is not a reason to change this rule silently.

## Open items

- None for PF. Any overlap tolerance would be a new owner decision.
