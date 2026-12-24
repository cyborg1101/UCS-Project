# ums-cache — Issues

## Open

| ID | Title | Detail | Status | Next |
|---|---|---|---|---|
| ISSUE-CACHE-04 | Accepted LOW review notes deferred | Code review `0cb422ef^..4c4319a6` (2026-12-24) LOW findings: (L5) `LocalLru` purges the whole map/deque and clones on each read (O(n), fine at small capacity); (L6) remote `Retry-After` advertises the full window rather than remaining TTL (conservative; local path uses remaining); (L7) invalid rate-limit key silently falls back to local (logged at warn, never unlimited); (L11) container test robustness notes: `cch_03` proves lazy-connect failure only, `cch_07` wait margin; (L12) `Ttl::as_secs()` truncates while wire TTL is ceiled; `ValkeyCache::connect` is lazy. | open (accepted as LOW; outside accepted criteria) | revisit in PF-T20/tooling cleanup if needed |

## Closed

| ID | Title | Closed by | Evidence | Commit | Date |
|---|---|---|---|---|---|
| ISSUE-CACHE-02 | Container tests `CCH-01..05,07` not verified green in CI | CI run `51627993491` at `ba30e569` **success** | Stage 3 `cch_01_07_09` green (after initial CI failures `51622813803` on `aa9c3463` and `51625720081` on `82597163`: `ValkeyServer` PING readiness `5b7fb90f`, initial Pub/Sub subscribe `ce13c9b9`) | `ba30e569` | 2026-12-24 |
| ISSUE-CACHE-03 | `futures-util` dependency needed for the redis 1.8 Pub/Sub `Stream` | accepted by orchestrator | already in `server/Cargo.lock` transitively at `0.3.34`; added as direct dep of `ums-cache` with no new supply-chain footprint | `4c4319a6` | 2026-12-24 |
| ISSUE-CACHE-01 | Independent review of `PF-T09` | `ucs-code-reviewer` subagent (session `ses_d57396d95ffeSJyBHPK1LuVO2d`) | Review found H1 (no Pub/Sub reconnect loop; sync coupled to subscribe), M2 (unbounded local fallback map), M3 (all errors `Unavailable`, `Backend` dead), M4 (`cache_aside` source error shaped as `CacheError`), L5–L12; H1/M2/M3/M4 fixed in `58442f43`; `Backend` non-transient in `aa9c3463`; initial subscribe while keeping reconnect in `ce13c9b9`; AC-9 judged satisfied at crate level. | `58442f43`, `aa9c3463`, `ce13c9b9` | 2026-12-24 |
