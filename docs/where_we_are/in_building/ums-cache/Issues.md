# ums-cache — Issues

## Open

| ID | Title | Detail | Status | Next |
|---|---|---|---|---|
| ISSUE-CACHE-02 | Container tests `CCH-01..05,07` not yet verified green in CI | CI run `51622813803` at `aa9c3463` failed Stage 3: `cch_02`, `cch_04`, `cch_07` raced `ValkeyServer::start` (TCP open without `PING` readiness). Fixed in `5b7fb90f` (`ValkeyServer` waits for `+PONG`). Commit `5b7fb90f` push pending (GitHub credential prompt) and CI NOT RUN yet. | open | push `5b7fb90f`, confirm CI Stage 3 green for `cch_01_07_09`, then update `properties.md`/`pf-evidence.jsonl` |
| ISSUE-CACHE-04 | Accepted LOW review notes deferred | Code review `0cb422ef^..4c4319a6` (2026-12-24) LOW findings: (L5) `LocalLru` purges the whole map/deque and clones on each read (O(n), fine at small capacity); (L6) remote `Retry-After` advertises the full window rather than remaining TTL (conservative; local path uses remaining); (L7) invalid rate-limit key silently falls back to local (now logged at warn, never unlimited); (L11) container test robustness notes: `cch_03` proves lazy-connect failure only, `cch_05` may be slow if connect timeout (not refusal) on stopped port, `cch_07` 5.5 s wait has ~0.5 s margin against the 5 s tick, `valkey.rs` waits on TCP only; (L12) `Ttl::as_secs()` truncates while wire TTL is ceiled; `ValkeyCache::connect` is lazy. | open (accepted as LOW; revisit if CI flakes or capacity grows) | track in PF-T20/tooling cleanup if needed |

## Closed

| ID | Title | Closed by | Evidence | Commit | Date |
|---|---|---|---|---|---|
| ISSUE-CACHE-03 | `futures-util` dependency needed for the redis 1.8 Pub/Sub `Stream` | accepted by orchestrator | already in `server/Cargo.lock` transitively at `0.3.34`; added as direct dep of `ums-cache` with no new supply-chain footprint | `4c4319a6` | 2026-12-24 |
| ISSUE-CACHE-01 | Independent review of `PF-T09` | `ucs-code-reviewer` subagent (session `ses_d57396d95ffeSJyBHPK1LuVO2d`) | Review found H1 (no Pub/Sub reconnect loop; sync coupled to subscribe), M2 (unbounded local fallback map), M3 (all errors `Unavailable`, `Backend` dead), M4 (`cache_aside` source error shaped as `CacheError`), L5–L12; H1/M2/M3/M4 fixed in `58442f43` (reconnect loop with bounded 5 s attempts + capped backoff and independent sync task via `Weak`; local window pruning at 4096 entries + hard cap 65,536 fail-closed + new unit test; IO/timeout/connection errors → `Unavailable`, others → `Backend`; `cache_aside<.., E>` keeps source error type and logs cache errors; Lua `incr_window` repairs TTL-less keys; fallback warnings via `tracing`). AC-9 judged satisfied at crate level. | `58442f43` | 2026-12-24 |
