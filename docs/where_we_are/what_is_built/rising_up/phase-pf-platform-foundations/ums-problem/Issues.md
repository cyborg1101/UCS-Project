# ums-problem — Issues

## Open

None.

## Follow-ups outside acceptance

- `PRB-05` remains vacuous-by-record until Phase 1 assigns real error codes; `EXAM-012` is a
  format exemplar only and must not be emitted.
- `Problem::internal` leaves `code` empty until the registry carries an internal code; no code is
  invented (`DR-01`). Recorded in `pf-t03-progress-2026-12-20.md`.
- `PRB-02` uses a deterministic pseudo-random sweep because `proptest` was not added.
- Process deviation: the initial `ums-problem` implementation round did not observe red-first commit
  order (`PFP-01`); recorded in `pf-t03-progress-2026-12-20.md`, not repairable retroactively.

## Closed

| ID | Title | Closed by | Evidence | Commit | Date |
|---|---|---|---|---|---|
| — | — | — | — | — | — |
