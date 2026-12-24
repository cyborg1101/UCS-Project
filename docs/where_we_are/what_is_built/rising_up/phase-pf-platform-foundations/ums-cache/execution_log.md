# ums-cache — Execution log

**Newest summary at the top; chronology underneath.** Earlier entries are not rewritten.

## Status summary

| Date | Summary | Evidence | Next action |
|---|---|---|---|
| 2026-12-24 | `PF-T09` `ums-cache` **accepted** (`what_is_built`): all criteria AC-1..AC-9 verified; container tests `CCH-01..05,07` green in CI | CI run `51627993491` at `ba30e569` **success** (Stage 3 `cch_01_07_09` + unit tests; Stage 2/4/6 gates); review fixes `58442f43`, `aa9c3463`, `ce13c9b9`; independent review satisfied AC-9 | moved to `what_is_built/rising_up/phase-pf-platform-foundations/ums-cache`; open follow-up ISSUE-CACHE-04 (LOW review notes) |
| 2026-12-24 | `PF-T09` red `0cb422ef` and green `4c4319a6` committed locally; unit tests green locally, container `CCH-01..05,07` pending CI | `cargo test -p ums-cache --lib` 6 passed; `cargo clippy -p ums-cache --all-targets -- -D warnings` exit 0; `cargo test -p ums-cache --no-run` exit 0; gates check-arch/runtime/pools/secrets 0 violations | push `0cb422ef`+`4c4319a6` and docs (blocked: GitHub credential prompt), verify CI, update parity/evidence, independent review, component acceptance |
| 2026-12-24 | Component claimed for `PF-M3` (`PF-T09`); exploration starts | starting commit `9f5dcffc` (branch `main`, clean tree) | finish exploration, pin `redis` 1.8.x, red-first `CCH-01..07`/`CCH-09` |

---

## 2026-12-24 — Claim and start `PF-T09` `ums-cache`

- **Commit at start:** `9f5dcffc` (branch `main`, clean tree).
- **Goal:** implement `ums-cache` per plan §5.7 / `PF-T09`: `Cache` trait/Valkey adapter (`redis` 1.8.x, `DEC-PF-02`), local LRU with injected clock, `RateLimiter` with per-tenant config and SAD §11.2 defaults, local fallback on Valkey failure, `RevocationPulse`, TTL-enforcing key wrapper; red-first `CCH-01..07` and `CCH-09` (`CCH-08` belongs to `PF-T20`).
- **Commands run:** none yet.
- **Outcome:** `NOT RUN` — component claimed and exploration started.
- **Not proven by this round:** every acceptance criterion.
- **Files touched:** `docs/where_we_are/in_building/ums-cache/*`.
- **Next action:** finish live-repo exploration (Valkey test-kit/compose, config, clock, redis availability), pin dependencies, and commit failing `CCH` tests.

---

## 2026-12-24 — `PF-T09` red `0cb422ef` and green `4c4319a6`

- **Starting commit:** `14b47ca9` (with PF-T08 work already delivered). **Commits:** `0cb422ef` red — CCH acceptance tests + compiling stubs + `test-kit/src/valkey.rs` (`ValkeyServer`) + workspace `redis` 1.8 / `async-trait` deps; `4c4319a6` green — real implementation in `server/crates/platform/cache/src/**` (+ `futures-util = "0.3"` direct dep, already locked transitively at 0.3.34, for `StreamExt` on the Pub/Sub stream; `server/Cargo.lock` updated). Not yet pushed (GitHub credential prompt blocked the push).
- **Goal:** implement `ums-cache` per plan §5.7 / `PF-T09`: `Cache` trait + Valkey adapter (`redis` 1.8, ADR-40/`DEC-PF-02`), cache-aside, `SET NX EX`, `LocalLru` with injected clock, `RateLimiter` (SAD §11.2 defaults, per-tenant overrides, local fallback), `RevocationPulse` (Pub/Sub + 5 s authoritative sync), mandatory-TTL key wrapper; `CCH-01..07` and `CCH-09` (`CCH-08` belongs to `PF-T20`).
- **What landed:**
  - `src/error.rs` — `CacheError { Unavailable, InvalidKey, InvalidTtl, Backend }` with `code`, `status`, `retry_after_seconds`.
  - `src/key.rs` + `src/ttl.rs` — `CacheKey` format `{env}:{module}:{tenant_id}:{entity}:{id}:v{n}` with segment validation; `Ttl::new` rejects zero (`CCH-09`).
  - `src/cache.rs` — `Cache` port; `ValkeyCache::connect(url, timeout)` lazy `ConnectionManager` with `connection_timeout`/`response_timeout` = timeout, 0 retries; `get`/`set`/`set_nx_ex`/`delete`; `incr_window` via Lua `INCR` + `EXPIRE` only on creation; all commands wrapped in `tokio::time::timeout` and mapped to `CacheError::Unavailable`; `cache_aside` returns cached hit or loads from source and best-effort stores (cache errors never fail the caller).
  - `src/lru.rs` — thread-safe bounded `LocalLru` with injected `CacheClock`, TTL expiry (60 s `PERMISSION_SCOPE_TTL`), LRU eviction.
  - `src/rate_limit.rs` — `RateLimitClass` with SAD §11.2 defaults/windows/entities (12/min Sync, 120/min Api, 10/h PaymentUpload, 30/min WsTicket, 600/min PortalCode, 600/min LoginAllowedNat, 30/min LoginOther); `RateLimitConfig` per-tenant overrides; `RateLimiter` remote `incr_window` with local fixed-window fallback on `None`/error using injected clock; `RateLimitDecision::status()` 200/429; `check_exempt(exempt=true)` always allowed and consumes nothing.
  - `src/revocation.rs` — `RevocationSource`; `RevocationPulse::start` opens `get_async_pubsub`, subscribes to the channel, spawns a listener task (removes message id from shared `LocalLru`) and a periodic task (`interval(sync_interval)` with `Delay` missed-tick behaviour) calling `sync_once` (removes all ids returned by source); `shutdown` aborts and awaits both tasks.
  - `server/crates/platform/test-kit/src/valkey.rs` — `ValkeyServer` (`start/url/port/stop`) over the pinned `VALKEY` image for `CCH-01..05,07`.
  - `tests/cch_01_07_09.rs` — container acceptance tests (`cch_01`, `cch_02`, `cch_03`, `cch_04`, `cch_05`, `cch_07`) with local `TestClock` and fake `RevocationSource`.
- **Red evidence (`0cb422ef`):** local `cargo test -p ums-cache --lib` → 0 passed / 6 failed for intended reasons (`cch_09` panicked `a one-second TTL is valid: InvalidTtl`; `cache_key...` `InvalidKey("not implemented")`; `cch_06_lru_expires` left `None` right `Some([115,99,111,112,101])`; `cch_06_lru_evicts` left `0` right `2`; `rate_limit_class_defaults` left `0` right `12`; `rate_limit_config_override` left `0` right `500`). CI run `51616620155` at `0cb422ef`: Stage 3 `just rust-test` failed as intended; all other stages success.
- **Green verification observed (`4c4319a6`, local):**

  | Command | Exit | Observed |
  |---|---|---|
  | `cargo fmt -p ums-cache -- --check` | `0` | clean |
  | `cargo clippy -p ums-cache -p ums-test-kit --all-targets -- -D warnings` | `0` | clean |
  | `cargo test -p ums-cache --lib` | `0` | 6 passed (CCH-06 expiry + eviction, CCH-09 TTL + key format, rate-limit defaults + override) |
  | `cargo test -p ums-cache --no-run` | `0` | lib + `tests/cch_01_07_09.rs` compiled |
  | `cargo xtask check-arch --root ..`; `check-runtime`; `check-pools`; `check-secrets` | `0` | 0 violations each |
  | `cargo test -p ums-cache --test cch_01_07_09` | — | **BLOCKED locally** (no Docker); CI pending once pushed |

- **Implementation fallback disclosed:** the `ucs-backend-engineer` subagent hit the provider free-usage limit during the green round; it had already produced `cache.rs`, `key.rs`, `ttl.rs`, `lru.rs`, `rate_limit.rs`, `Cargo.toml`/`Cargo.lock`; the orchestrator completed `revocation.rs`, ran all local verification and committed `4c4319a6`. An independent code-review subagent call likewise failed with the free-usage limit, so independent review of PF-T09 is still pending (AGENTS §8 fallback disclosure).
- **Outcome:** `PASS` for local unit/gate verification; container tests `CCH-01..05,07` **NOT RUN locally** (Docker absent) and **NOT RUN in CI yet** (`4c4319a6` not pushed because the GitHub credential prompt needs user action).
- **Not proven by this round:** CI green for `4c4319a6` (`CCH-01..05,07`), independent review, `CCH-08` (PF-T20), composition-root wiring and HTTP `Retry-After` header emission (PF-T17/PF-T19).
- **Files touched:** `server/Cargo.toml`, `server/Cargo.lock`, `server/crates/platform/cache/**`, `server/crates/platform/test-kit/src/{lib.rs,valkey.rs}`.
- **Next action:** push `0cb422ef`..`4c4319a6` (and the PF-T08 docs commits `92840d1b`, `ece5ffe0`) after GitHub auth is restored; verify CI; update `pf-evidence.jsonl`; run independent review; then PF-T15.

### Follow-up — independent review `58442f43`, first CI run `51622813803` and fixes `aa9c3463`, `5b7fb90f`

- **Independent review completed** (`ucs-code-reviewer`, session `ses_d57396d95ffeSJyBHPK1LuVO2d`, diff `0cb422ef^..4c4319a6`): HIGH H1 (`RevocationPulse` had no Pub/Sub reconnect loop and the 5 s sync task was only spawned after a successful subscribe; ADR-40 requires an explicit reconnect loop), MEDIUM M2 (unbounded local rate-limit fallback map), M3 (all Redis errors classified `Unavailable`, `CacheError::Backend` dead), M4 (`cache_aside` forced source errors into `CacheError` and silently dropped cache errors), LOW L5–L12. AC-9 judged satisfied at crate level.
- **Fixes in `58442f43`:** H1 — `start` validates the URL, spawns the sync task independently (with `Weak<Self>` so the task does not keep the pulse alive) and the Pub/Sub listener runs a reconnect loop with bounded 5 s connect/subscribe timeouts and capped exponential backoff (500 ms → 5 s); M2 — local windows pruned at 4,096 entries, hard cap 65,536 with fail-closed denial, new unit test `local_fallback_windows_are_pruned_when_expired`; M3 — IO/timeout/connection errors → `Unavailable`, other server/protocol errors → `Backend`, Lua `incr_window` repairs a TTL-less key; M4 — `cache_aside<C, F, Fut, E>` keeps the source error type `E` and logs cache read/write failures via `tracing::warn`.
- **Fixes in `aa9c3463`:** `CacheError::Backend` is not transient (`retry_after_seconds() == None`, status stays 503) with unit test `cache_error_classification_separates_outage_from_permanent_failures`.
- **First pushed CI run `51622813803` at `aa9c3463` = failure (Stage 3):** 3 passed / 3 failed in `tests/cch_01_07_09.rs`: `cch_02` failed at the first `set_nx_ex` (line 148), `cch_04` 121st request was allowed (line 225), `cch_07` raw publisher connection failed (line 332). Pattern: `ValkeyServer::start()` returned as soon as the TCP port opened (no `PING`), so the first client command raced Valkey startup; in `cch_04` the first 120 calls could fall back to the local limiter and the 121st then reached a ready Valkey returning count 1 → allowed. This matches review L11 (`valkey.rs` waits on TCP only).
- **Fix `5b7fb90f`:** `ValkeyServer` now waits for a RESP `PING` → `+PONG` (2 s connect/read timeouts) before returning; error message updated to "did not answer PING". Local: `cargo fmt -p ums-test-kit -- --check` exit 0, `cargo clippy -p ums-test-kit --all-targets -- -D warnings` exit 0, `cargo test -p ums-cache --no-run` exit 0. Push pending (GitHub credential prompt); CI for `5b7fb90f` NOT RUN yet.
- **Not proven yet:** `cch_01_07_09` green in CI after the `PING` readiness fix; `EV-PF-T09-*` evidence entries; acceptance.

### CI confirmation and acceptance — run `51627993491` at `ba30e569`

- Pushed commits `92840d1b`..`ba30e569` (including `ce13c9b9` which establishes the initial Pub/Sub subscription before `start` returns while keeping the background reconnect loop). CI runs on the way: `51622813803` at `aa9c3463` failure (3/3 `cch_02`/`cch_04`/`cch_07`), `51625720081` at `82597163` failure (`cch_07` only: message published before the spawned subscriber connected), then **`51627993491` at `ba30e569` = success** (Stage 3 `cch_01..05,07` and 8 unit tests green; Stage 2/4/6 gates and `prove_gates.py` 42/42 green).
- Local verification on the same code: `cargo test -p ums-cache --lib` 8 passed; `cargo clippy -p ums-cache -p ums-test-kit --all-targets -- -D warnings` exit 0; `cargo fmt -p ums-cache -- --check` exit 0; `cargo test -p ums-cache --no-run` exit 0; `check-arch`/`check-runtime`/`check-pools`/`check-secrets` 0 violations.
- **Accepted 2026-12-24** on commit `ba30e569` (CI `51627993491`) under `docs/how_to_build/policies/component-acceptance.md`; AC-1..AC-9 all verified; folder moved to `docs/where_we_are/what_is_built/rising_up/phase-pf-platform-foundations/ums-cache/`. Open follow-up ISSUE-CACHE-04 (LOW review notes, outside criteria). `CCH-08` remains `PF-T20`.
