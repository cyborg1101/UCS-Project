# ums-cache — Issues

## Open

| ID | Title | Detail | Status | Next |
|---|---|---|---|---|
| ISSUE-CACHE-01 | Independent review of `PF-T09` is pending | The `ucs-code-reviewer` subagent call failed with the provider free-usage limit after the green commit `4c4319a6`; the orchestrator completed the implementation and self-review only. | open (disclosed fallback, AGENTS §8) | run an independent review of `0cb422ef..4c4319a6` when subagents are available again |
| ISSUE-CACHE-02 | Container tests `CCH-01..05,07` not yet verified in CI | Local host has no Docker; `0cb422ef` and `4c4319a6` (and docs commits `92840d1b`, `ece5ffe0`) are committed locally but the push is blocked on the GitHub credential-manager prompt. | open | push after user sign-in, confirm CI Stage 3, then update `properties.md`/evidence |

## Closed

| ID | Title | Closed by | Evidence | Commit | Date |
|---|---|---|---|---|---|
| ISSUE-CACHE-03 | `futures-util` dependency needed for the redis 1.8 Pub/Sub `Stream` | accepted by orchestrator | already in `server/Cargo.lock` transitively at `0.3.34`; added as direct dep of `ums-cache` with no new supply-chain footprint (`server/Cargo.lock` shows it under `ums-cache` only) | `4c4319a6` | 2026-12-24 |
