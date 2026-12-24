# ums-cache — Valkey cache-aside, local LRU, rate limits and revocation pulse

| Field | Value |
|---|---|
| Component ID | `ums-cache` |
| Name | `ums-cache` — Valkey adapter, local LRU, `RateLimiter`, `RevocationPulse` and TTL-enforcing key wrapper |
| Parent General plan | `what_to_build/General_plans/rising_up/MVP_Implementation_Plan.md` |
| Parent Mini plan | `what_to_build/Mini_plans/phase-pf-platform-foundations/plan.md` §5.7, §9.4 `PF-T09` |
| Status lane | `what_is_built` |
| Status | `accepted` |
| Owner | WS-5 / Runtime lead |

## Purpose

Provide the `ums-cache` capability of SAD v3.2 §14.1–14.3, §7.4.1 and §11.2: Valkey for cache-aside,
Pub/Sub, non-critical rate limits, `SET NX` tickets and the first `jti` layer, with a local LRU and
revocation pulse. Valkey is never a source of truth (P-03).

## Scope and boundaries

- **In scope:** `PF-T09` (`Cache` trait and Valkey adapter with `redis` 1.8.x per `DEC-PF-02`,
  `LocalLru` with injected clock and 60 s TTL for permission scope, `RateLimiter` with per-tenant
  configuration and SAD §11.2 defaults, local fallback when Valkey fails, `RevocationPulse` with
  Pub/Sub invalidation and periodic PostgreSQL sync, TTL-enforcing key format helper, `CCH-01..07`
  and `CCH-09`). `CCH-08` (Compose restart) belongs to `PF-T20`.
- **Out of scope:** `CCH-08` Compose restart (`PF-T20`); JWT/JTI authentication layers
  (`PF-T14`/`PF-T18`); HTTP middleware and 429 response wiring (`PF-T17`/`PF-T19`); Valkey container
  provisioning (`PF-T02`); treating Valkey as authoritative storage.

## Dependencies

| Depends on | Kind | Evidence |
|---|---|---|
| `PF-T03` | plan dependency (`T09 -> T03`) | `pf-t03-completion-2026-12-22.md`; `ums-config`, `ums-observability` |
| `DEC-PF-02` | approved dependency choice (`redis` 1.8.x, features `tokio-comp`, `aio`, `sentinel`, `connection-manager`) | `pf-decisions-log.md`; `server/Cargo.toml` |
| SAD v3.2 §14.1–14.3, §7.4.1, §11.2; `NFR-SCL-002` | requirement | `docs/what_to_build/SAD/SAD_v3.2.md`, BRD |
| `ums-test-kit` Valkey container | test infrastructure | `server/crates/platform/test-kit/src/**`; `deploy/compose/compose.dev.yaml` |

## Expected behaviour

- Cache-aside: a miss reads from the source and stores; a hit does not read the source; every write
  carries a mandatory TTL (`{env}:{module}:{tenant_id}:{entity}:{id}:v{n}`) and TTL-less writes are
  rejected by the wrapper (`CCH-09`).
- `set_nx_ex` returns `true` for the first caller and `false` for the second on the same key.
- When Valkey is stopped/unavailable, `get`/operations return a classified error within a short
  timeout and the caller continues without cache (`CCH-03`); the rate limiter falls back to local
  per-instance limits and never becomes unlimited (`CCH-05`).
- Rate limits follow SAD §11.2 defaults, configurable per tenant: `/sync/v1` 12/min per
  (tenant, device) with delivery and return event always allowed; `/bff` and `/api` 120/min per
  (tenant, user); payment notification upload 10/h; WS tickets 30/min; hall and closing codes
  600/min. Exceeding returns 429 with `Retry-After` (`CCH-04`).
- `LocalLru` expires entries after 60 s using an injected clock without sleeping (`CCH-06`);
  `RevocationPulse` invalidates a local entry on a Pub/Sub message and, if the message is lost, the
  periodic PostgreSQL sync catches it within 5 s (`CCH-07`).
- Every failed `get` has a fallback path; Valkey is never a source of truth (`CCH-03` and review).

## Acceptance criteria

From the plan §5.7 and task card `PF-T09` (quoted):

| # | Criterion (plan wording) | Evidence that settles it |
|---|---|---|
| AC-1 | `CCH-01` Cache-aside: a miss reads from the source and stores; a hit does not read the source | test `cch_01_cache_aside_miss_loads_and_stores_and_hit_does_not_call_source` in `tests/cch_01_07_09.rs` (red `0cb422ef`, green `4c4319a6`); **PASS** in CI run `51627993491` Stage 3 on commit `ba30e569` (container test; separately BLOCKED locally without Docker) |
| AC-2 | `CCH-02` `set_nx_ex` twice on one key: first `true`, second `false` | test `cch_02_set_nx_ex_twice_first_true_second_false`; `ValkeyCache::set_nx_ex` uses `SET ... NX EX`; **PASS** in CI `51627993491` Stage 3 (after the `ValkeyServer` PING readiness fix `5b7fb90f`) |
| AC-3 | `CCH-03` Valkey stopped: `get` returns a classified error within a short timeout; the caller continues without cache | test `cch_03_valkey_stopped_get_returns_classified_error_within_short_timeout_and_caller_continues`; `ValkeyCache` maps IO/timeout errors to `CacheError::Unavailable` and other server/protocol errors to `CacheError::Backend`; `cache_aside` falls back to `source` on any cache error; **PASS** in CI `51627993491` Stage 3 |
| AC-4 | `CCH-04` Request 121 within one minute for (tenant, user) gets 429 + `Retry-After` | test `cch_04_rate_limit_121st_request_within_minute_is_429_with_retry_after`; `RateLimiter::check` uses `incr_window` and returns `429` + `retry_after_seconds`; `check_exempt(exempt=true)` allowed; **PASS** in CI `51627993491` Stage 3 |
| AC-5 | `CCH-05` With Valkey stopped, the limiter switches to the local limit and never becomes unlimited | test `cch_05_valkey_stopped_limiter_uses_local_limit_and_is_never_unlimited`; `RateLimiter::check_local` uses injected `CacheClock`, `limit_for`, bounded/pruned local windows and fail-closed hard cap; **PASS** in CI `51627993491` Stage 3 |
| AC-6 | `CCH-06` LRU: 60 s TTL expiry with an injected clock (no sleep) | unit tests `lru::tests::cch_06_lru_expires_after_permission_scope_ttl_with_injected_clock` and `cch_06_lru_evicts_oldest_entries_at_capacity`: `cargo test -p ums-cache --lib` **PASS** locally on `ce13c9b9`/`ba30e569` (8 passed including review tests) and in CI `51627993491` |
| AC-7 | `CCH-07` Revocation pulse: a Pub/Sub message invalidates the local entry; if the message is lost, the periodic sync catches it within 5 s | test `cch_07_revocation_pulse_pubsub_invalidates_local_and_periodic_sync_catches_lost_message`; `RevocationPulse::start` establishes the initial subscription before returning, then keeps a reconnect loop (bounded 5 s attempts, capped backoff) and an independent periodic `sync_once` every `sync_interval` (5 s default); **PASS** in CI `51627993491` Stage 3 |
| AC-8 | `CCH-09` Every key written carries a TTL (wrapper rejects TTL-less writes) | unit tests `key::tests::cch_09_ttl_rejects_zero_and_accepts_positive` and `cache_key_new_rejects_invalid_segments_and_formats_valid_key`: `cargo test -p ums-cache --lib` **PASS** locally on `ce13c9b9`/`ba30e569` (8 passed) and in CI `51627993491`; every `set`/`set_nx_ex`/`incr_window` requires `Ttl` and the Lua counter repairs a TTL-less key |
| AC-9 | `PF-T09` done-when: "tests green; no code treats Valkey as a source of truth (every failed `get` has a fallback path, confirmed by review and `CCH-03`)." | **PASS**: independent review (`ucs-code-reviewer`, 2026-12-24) judged AC-9 satisfied at crate level; H1/M2/M3/M4 fixed in `58442f43`, `Backend` non-transient in `aa9c3463`, initial subscribe in `ce13c9b9`; LOW notes accepted as ISSUE-CACHE-04; unit tests 8 passed local; container tests `CCH-01..05,07` **PASS** in CI run `51627993491` on commit `ba30e569` |

`CCH-08` (Compose restart of the Valkey primary, automatic reconnect, no panic) is in `PF-T20` and is
not accepted by `PF-T09`.

## Acceptance record

| Field | Value |
|---|---|
| Component | `ums-cache` |
| Accepted by | ucs-agent (Orchestrator), evidence-based acceptance under `docs/how_to_build/policies/component-acceptance.md` |
| Date | 2026-12-24 |
| Commit | `ba30e569` (CI run `51627993491` success; cache code head `ce13c9b9`) |
| Criteria accepted | AC-1..AC-9 (`CCH-01..07`, `CCH-09`; `CCH-08` excluded, belongs to `PF-T20`) |
| Criteria **not** accepted | — (CCH-08 is not a `PF-T09` criterion) |

## Canonical plan link

- Plan: `what_to_build/Mini_plans/phase-pf-platform-foundations/plan.md` §5.7, §9.4 `PF-T09`
- Records: `execution_log.md`, `Issues.md`, `edit_log.md`
