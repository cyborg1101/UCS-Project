# DB-01 — Edit log

Meaningful changes made **after** acceptance or after the recorded baseline. Git diff remains the
detailed change history; this file records intent, rationale and verification. Pre-acceptance work
belongs in `execution_log.md`.

| Date | Change | Rationale | Behaviour affected | Verification | Commit / PR |
|---|---|---|---|---|---|
| 2026-12-10 | Component record created (documentation restructuring) | The record had no four-file home before; content is transcribed from existing evidence | None — documentation only | `git diff --stat` on `docs/` shows no code change | `4af1473`+ |
| 2026-12-22 | Corrected stale report path after the 2026-12-20 lane move and the misplaced `where_we_are/decisions/` prefix in properties.md | Task report moved to reports/ on 2026-12-20; decisions live under `others/decisions/` | None — documentation only | Target paths checked on disk; no gate re-run | uncommitted working tree |

## Notes

Accepted 2026-12-06, before this record existed. Row documents record creation only.
