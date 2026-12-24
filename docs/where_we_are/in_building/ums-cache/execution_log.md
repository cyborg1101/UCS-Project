# ums-cache — Execution log

**Newest summary at the top; chronology underneath.** Earlier entries are not rewritten.

## Status summary

| Date | Summary | Evidence | Next action |
|---|---|---|---|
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
