# CON-04 — Edit log

Meaningful changes made **after** acceptance or after the recorded baseline. Git diff remains the
detailed change history; this file records intent, rationale and verification. Pre-acceptance work
belongs in `execution_log.md`.

| Date | Change | Rationale | Behaviour affected | Verification | Commit / PR |
|---|---|---|---|---|---|
| 2026-12-10 | Component record created (documentation restructuring) | The record had no four-file home before; content is transcribed from existing evidence | None — documentation only | `git diff --stat` on `docs/` shows no code change | `4af1473`+ |
| 2026-12-22 | Corrected stale `SP-08.md` path in `properties.md` (missing `others/` prefix) | Evidence file lives under `docs/where_we_are/others/engineering_records/spikes/SP-08.md` | None — documentation only | Target path checked on disk; no gate re-run | uncommitted working tree |

## Notes

Accepted 2026-12-06 (M5). Row documents record creation only.
