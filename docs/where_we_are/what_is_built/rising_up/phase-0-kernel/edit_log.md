# phase-0-kernel — Edit log

Meaningful changes made **after** acceptance or after the recorded baseline. Git diff remains the
detailed change history; this file records intent, rationale and verification. Pre-acceptance work
belongs in `execution_log.md`.

| Date | Change | Rationale | Behaviour affected | Verification | Commit / PR |
|---|---|---|---|---|---|
| 2026-12-10 | Component record created (documentation restructuring) | The record had no four-file home before; content is transcribed from existing evidence | None — documentation only | `git diff --stat` on `docs/` shows no code change | `4af1473`+ |
| 2026-12-20 | Accepted and moved `in_building/phase-0-kernel/` → `what_is_built/rising_up/phase-0-kernel/`; lane `what_is_built`, status `accepted`; AC-2 recorded as superseded (plan §3.2), K-11 closed as superseded, K-12 closed (ADR-0001 approved 2026-12-18); `../../` links rebased to `../../../` | Owner decision 2026-12-20: all `in_building` records accepted and moved; per-component signature removed | None — documentation only | `git mv` renames; `git diff -M` shows `execution_log.md` content unchanged | this commit |

## Notes

Record created 2026-12-10; no behaviour change. The 2026-12-20 acceptance/move is recorded in
`../../../others/decisions/component-acceptance-2026-12-20.md`.
