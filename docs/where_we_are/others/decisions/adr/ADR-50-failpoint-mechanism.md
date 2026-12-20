# ADR-50 — Failpoint mechanism

| Field | Value |
|---|---|
| ADR number | ADR-50 |
| Title | Failpoint mechanism for `E-01`, `E-02`, `E-07` |
| Status | Approved (owner decision `DEC-PF-13`, 2026-12-18; logged in `docs/where_we_are/others/decisions/pf-decisions-log.md`) |
| Gate | none |
| Date recorded | 2026-12-21 (ADR file written at `PF-T00`; the decision was taken 2026-12-18) |
| Owner | Product Owner |
| Supersedes / superseded by | none |
| SAD authority | `docs/what_to_build/SAD/SAD_v3.2.md` §26.1–§26.2; motivating sections §17.5 (`E-01`, `E-02`, `E-07`), §7.2 |

## Context

SAD §17.5 requires proof of crash semantics: `E-01` (Relay crashes before appending), `E-02` (crash after
appending and before committing, full rollback and zero duplication) and `E-07` (consumer crashes before
committing, retry without a double effect). These tests need a deterministic way to stop execution at a
defined point; the SAD does not name a mechanism. `PF-T02`, `PF-T12` and `PF-T13` must not test crash
semantics with process kills alone, which are non-deterministic in CI.

## Decision

From `DEC-PF-13` (owner decision, 2026-12-18; `pf-decisions-log.md`):

- Use a **Cargo feature flag named `failpoints`**, **enabled in test builds only**.
- **No external library.**
- CI checks that the **release build does not include the feature**.

## Alternatives considered

The decision log records "no external library" as part of the accepted mechanism; an external failpoint
library is therefore not chosen. No further alternatives are recorded and none are invented here.

## Consequences

- **Accepted:** `PF-T12` (Relay) and `PF-T13` (Consumer) place compile-gated failpoints behind
  `#[cfg(feature = "failpoints")]`; `MSG-E01`, `MSG-E02`, `MSG-E07` use them.
- **Accepted:** `PF-T02` / `PF-T21` CI checks that a release build does not enable the feature.
- **To watch:** failpoints must be compiled out of release builds, not merely disabled at runtime.
- **To watch:** a failpoint must be named after the SAD scenario it proves (`E-01`, `E-02`, `E-07`) so the
  test and the evidence record are traceable.

## Open items

- None for PF. New failpoints for other scenarios would extend this mechanism, not change it.
