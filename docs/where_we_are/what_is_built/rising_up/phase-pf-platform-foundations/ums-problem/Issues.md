# ums-problem — Issues

## Open

None.

## Follow-ups outside acceptance

- `PRB-05` became active on 2027-01-01 when `DEC-PF-19` assigned `KERNEL-001..005`
  (`prb_05_every_assigned_code_has_an_arabic_title` now checks real assigned codes); `EXAM-012`
  remains a format exemplar only and must not be emitted.
- `Problem::internal` leaves `code` empty until the registry carries an internal (500) code; the
  assigned `KERNEL-001..005` codes cover the middleware refusals only. No code is invented
  (`DR-01`). Recorded in `pf-t03-progress-2026-12-20.md`.
- `PRB-02` uses a deterministic pseudo-random sweep because `proptest` was not added.
- Process deviation: the initial `ums-problem` implementation round did not observe red-first commit
  order (`PFP-01`); recorded in `pf-t03-progress-2026-12-20.md`, not repairable retroactively.

## Closed

| ID | Title | Closed by | Evidence | Commit | Date |
|---|---|---|---|---|---|
| — | — | — | — | — | — |
