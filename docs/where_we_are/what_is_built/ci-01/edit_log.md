# CI-01 — Edit log

Meaningful changes made **after** acceptance or after the recorded baseline. Git diff remains the
detailed change history; this file records intent, rationale and verification. Pre-acceptance work
belongs in `execution_log.md`.

| Date | Change | Rationale | Behaviour affected | Verification | Commit / PR |
|---|---|---|---|---|---|
| 2026-12-10 | Component record created (documentation restructuring) | The record had no four-file home before; content is transcribed from existing evidence | None — documentation only | `git diff --stat` on `docs/` shows no code change | `4af1473`+ |

## Notes

Accepted on 2026-12-08, before this record existed. The single row documents record creation only; the acceptance evidence is in `execution_log.md`.
