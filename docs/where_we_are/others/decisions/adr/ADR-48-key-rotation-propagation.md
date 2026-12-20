# ADR-48 — Signing and ticket key rotation propagation

| Field | Value |
|---|---|
| ADR number | ADR-48 |
| Title | How running instances pick up a rotated signing or ticket key |
| Status | Approved (owner decision `DEC-PF-11`, 2026-12-18; logged in `docs/where_we_are/others/decisions/pf-decisions-log.md`) |
| Gate | none |
| Date recorded | 2026-12-21 (ADR file written at `PF-T00`; the decision was taken 2026-12-18) |
| Owner | Product Owner |
| Supersedes / superseded by | none |
| SAD authority | `docs/what_to_build/SAD/SAD_v3.2.md` §26.1–§26.2; motivating sections §15.1, §15.10 |

## Context

SAD §15.1 states that signing keys are unwrapped at startup and kept in memory, rotated every 90 days, with
the previous key remaining valid for verification for 24 hours. It is silent on how a running instance
learns about a rotated key: restart-only would break the 24-hour verification overlap, while a live
propagation mechanism touches Identity rotation (P1 scope). `PF-T14` (`ATH-07`, `ATH-12.6`, `ATH-12.9`)
needs a defined API and test.

## Decision

From `DEC-PF-11` (owner decision, 2026-12-18; `pf-decisions-log.md`):

- PF provides an **atomic `VerificationKeys::replace()` API** and tests it.
- The **propagation trigger** (how a running instance is told a key rotated) is **deferred to P1** with
  Identity rotation.

## Alternatives considered

The plan notes that restart-only would break the 24-hour overlap; that approach is therefore rejected. No
other alternative is recorded in the sources and none is invented here.

## Consequences

- **Accepted:** `PF-T14` exposes `VerificationKeys::replace()` atomically (readers never see a half-swapped
  key set) and tests it (`ATH-07`); `ATH-12.9` propagation is deferred.
- **Accepted:** no OpenBao call happens after startup outside `ums-object-store` (the plan's §5.16 design
  invariant, based on SAD §15.4, is unchanged).
- **To watch:** P1 must define the propagation trigger (for example a scheduler-driven refresh) together with
  Identity rotation; until then a key rollover requires a restart that preserves the previous key.
- **To watch:** zeroization of replaced key material is part of `PF-T03`/`PF-T14` rules; `replace()` must
  zeroize the dropped key.

## Open items

- Propagation trigger: P1, with Identity key rotation (owner: Product Owner / Identity workstream).
