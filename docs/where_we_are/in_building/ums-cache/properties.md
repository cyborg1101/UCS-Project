# ums-cache — Valkey cache-aside, local LRU, rate limits and revocation pulse

| Field | Value |
|---|---|
| Component ID | `ums-cache` |
| Name | `ums-cache` — Valkey adapter, local LRU, `RateLimiter`, `RevocationPulse` and TTL-enforcing key wrapper |
| Parent General plan | `what_to_build/General_plans/rising_up/MVP_Implementation_Plan.md` |
| Parent Mini plan | `what_to_build/Mini_plans/phase-pf-platform-foundations/plan.md` §5.7, §9.4 `PF-T09` |
| Status lane | `in_building` |
| Status | `active` |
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
| AC-1 | `CCH-01` Cache-aside: a miss reads from the source and stores; a hit does not read the source | pending |
| AC-2 | `CCH-02` `set_nx_ex` twice on one key: first `true`, second `false` | pending |
| AC-3 | `CCH-03` Valkey stopped: `get` returns a classified error within a short timeout; the caller continues without cache | pending |
| AC-4 | `CCH-04` Request 121 within one minute for (tenant, user) gets 429 + `Retry-After` | pending |
| AC-5 | `CCH-05` With Valkey stopped, the limiter switches to the local limit and never becomes unlimited | pending |
| AC-6 | `CCH-06` LRU: 60 s TTL expiry with an injected clock (no sleep) | pending |
| AC-7 | `CCH-07` Revocation pulse: a Pub/Sub message invalidates the local entry; if the message is lost, the periodic sync catches it within 5 s | pending |
| AC-8 | `CCH-09` Every key written carries a TTL (wrapper rejects TTL-less writes) | pending |
| AC-9 | `PF-T09` done-when: "tests green; no code treats Valkey as a source of truth (every failed `get` has a fallback path, confirmed by review and `CCH-03`)." | pending |

`CCH-08` (Compose restart of the Valkey primary, automatic reconnect, no panic) is in `PF-T20` and is
not accepted by `PF-T09`.

## Canonical plan link

- Plan: `what_to_build/Mini_plans/phase-pf-platform-foundations/plan.md` §5.7, §9.4 `PF-T09`
- Records: `execution_log.md`, `Issues.md`, `edit_log.md`
