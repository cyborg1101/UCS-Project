# CI-02 — Issues

Component-specific issue records. Global status is owned by
`where_we_are/remediation/MASTER_REMEDIATION_TRACKER.md`; an issue affecting several components is recorded there and referenced here, never
duplicated in full.

## Open

_None open for this component as of 2026-12-20._

## Closed

| Issue | Resolution | Evidence |
|---|---|---|
| Nightly had zero runs; CI-02 not accepted | Owner-triggered monitored dispatch observed green; nightly wired and green | Nightly `49903950554`, `49906123819`, `49907982584` (`reports/ci-02.md`) |
| Stage 7 supply-chain blockers (RUSTSEC-2026-0649/0650, license fields, wildcards) | Cleared before acceptance | commit `fa8e5d95`; stage 7 green in Nightly `49907982584` |

## Notes

Review issues `CI-01..CI-06` in the Master Tracker share the prefix but are not this plan task; see
`how_to_build/standards/identifier-conventions.md` §Known collision.
The original task report is preserved at `where_we_are/what_is_built/rising_up/phase-0-remediation/ci-02/reports/ci-02.md`.
