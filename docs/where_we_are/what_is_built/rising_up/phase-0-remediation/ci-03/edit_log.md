# CI-03 — Edit log

Meaningful changes made **after** acceptance or after the recorded baseline. Git diff remains the
detailed change history; this file records intent, rationale and verification. Pre-acceptance work
belongs in `execution_log.md`.

| Date | Change | Rationale | Behaviour affected | Verification | Commit / PR |
|---|---|---|---|---|---|
| 2026-12-20 | Component four-file record created and `in_building/ci-03/` moved to `what_is_built/rising_up/phase-0-remediation/ci-03/`; lane `what_is_built`, status `accepted` | Owner decision 2026-12-20: all `in_building` records accepted and moved; report already recorded ACCEPTED 2026-12-16 | None — documentation only | `git mv` rename of `reports/ci-03.md`; record transcribed from the existing report and g0-exit report | this commit |
| 2026-12-22 | Corrected stale report path after the 2026-12-20 lane move in Issues.md | Task report moved to reports/ on 2026-12-20 | None — documentation only | Target path checked on disk; no gate re-run | uncommitted working tree |

## Notes

The report `reports/ci-03.md` was moved unchanged. No new check was run on 2026-12-20; the evidence
is the recorded runs listed in `execution_log.md`.
