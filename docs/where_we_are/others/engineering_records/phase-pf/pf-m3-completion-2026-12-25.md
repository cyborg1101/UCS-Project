# PF-M3 completion — `ums-db`, `ums-cache`, `ums-object-store` (2026-12-25)

**Milestone:** `PF-M3` (plan §9.4: `PF-T06`, `PF-T07`, `PF-T08`, `PF-T09`, `PF-T15`).
**Status:** delivered and accepted (evidence-based acceptance, `docs/how_to_build/policies/component-acceptance.md`; no per-component owner signature per the 2026-12-20 decision).
**Verification environment:** Linux GitHub Actions `ubuntu-latest` with Docker (`DEC-17`) for container tests; Windows 11 local host (Rust 1.100.1 GNU) for non-container checks. Local Docker is unavailable, so PostgreSQL/PgBouncer/Valkey/OpenBao/SeaweedFS tests are verified in CI only.

## Components accepted

| Component | Tasks | Accepted commit | CI run | Records |
|---|---|---|---|---|
| `ums-db` | `PF-T06`, `PF-T07`, `PF-T08` | `ba30e569` (DB code head `5d35fd0d`; container code head `b0c1a444`) | `51627993491` success | `docs/where_we_are/what_is_built/rising_up/phase-pf-platform-foundations/ums-db/` |
| `ums-cache` | `PF-T09` | `ba30e569` (cache code head `ce13c9b9`) | `51627993491` success | `docs/where_we_are/what_is_built/rising_up/phase-pf-platform-foundations/ums-cache/` |
| `ums-object-store` | `PF-T15` | `15ce9f5e` (green code head `dd22b13e`) | `51829733611` success | `docs/where_we_are/what_is_built/rising_up/phase-pf-platform-foundations/ums-object-store/` |

## Delivered

- **`ums-db`** (`PF-T06`/`PF-T07`/`PF-T08`, plan §5.6): `ModulePool`/`PoolRegistry`/`PoolSpec`/`TxProfile` timeouts (SAD §13.3), task-local P-05 guard (`assert_outside_tx`, Panic/Record modes), `tenant_tx(pool, &TxContext, f)` with transaction-local `set_config(..., true)`, nested rejection (`DbError::NestedTransaction`), rollback on error/panic/cancellation, `Send` future (review M3), epoch-fenced `kernel.leader_lease` + lease module + migration `db/migrations/kernel/V202612241000__expand_kernel_leader_lease.sql` (`DBM-04` FORCE RLS, owner-only functions), transaction advisory locks, `DBM-06` duplicate-object scan (`MIGRATE-DUPLICATE-OBJECT` in `ums-migrate`), `DB-T01..T17` tests, `DB-T15` Rust fixtures, K-04 parity (all 31 rows `EQ` or `DIFF-D`; `K04-T10.1..13,T10.15` `DIFF-D` **proposed** to owner because Rust `tenant_tx` takes an explicit `TxContext` and has no ambient `ContextStore` — request-boundary guarantee belongs to `PF-T14`/`PF-T17`).
- **`ums-cache`** (`PF-T09`, plan §5.7): `redis` 1.8 `ValkeyCache` (`ConnectionManager`, bounded timeout, `SET ... EX`/`SET ... NX EX`, Lua `incr_window` with TTL repair), `cache_aside` with source fallback and generic source error type, `LocalLru` with injected clock (60 s TTL, capacity eviction), `RateLimiter` with SAD §11.2 defaults, per-tenant overrides, local fallback window pruning + fail-closed hard cap, `check_exempt`, `RevocationPulse` (initial subscribe + reconnect loop with capped backoff + independent 5 s sync via `Weak`), mandatory-TTL `CacheKey`/`Ttl`, `CCH-01..07`/`CCH-09` tests (`CCH-08` Compose restart belongs to `PF-T20`).
- **`ums-object-store`** (`PF-T15`, plan §5.8): `ObjectStore`/`S3ObjectStore` (`aws-sdk-s3`, ADR-45) with path-style client, per-operation timeout, `put`/`get`/`presign_get`/`presign_put` calling `ums_db::assert_outside_tx`; `KeyWrapper`/`OpenBaoKeyWrapper` with per-tenant Transit key `tenant-{uuid}` and fail-fast timeout; per-object DEK wrapped in Transit, AES-256-GCM AEAD with caller AAD, deterministic envelope; presign only for buckets marked unencrypted (`DEC-PF-17`, owner 2026-12-24) with TTL 1..=300 s; `OBJ-01..05`, `OBJ-07` tests (`OBJ-06` optional, not written); additive `Dek::expose_bytes`/`from_secret_bytes` in `ums-crypto` and classified `ConfigError::Rejected` in `ums-config`; `secret-handling.md` updated; no product name in production code (grep check PASS).

## Key commits and CI

- `ums-db`: red `7143985a` → green `2a223a54` → fixes `b7cd1487`, `7813a967` (DBM-06 red) → `06f68295` (DBM-06 green); parity tests `14b47ca9` → fix `b0c1a444`; review fixes `5d35fd0d`. CI: `51604215810` failure red; `51605173031` failure (fixed); `51606235222` success; `51609939538` success; `51613760664` failure (`k04_t09_1` runtime panic, fixed); `51615146473` success; `51627993491` success (includes review fixes).
- `ums-cache`: red `0cb422ef` → green `4c4319a6` → review fixes `58442f43`, `aa9c3463`; CI failures `51616620155` (expected red), `51622813803` (Valkey start race), `51625720081` (`cch_07` publish-before-subscribe); fixes `5b7fb90f` (`ValkeyServer` waits for `PING`), `ce13c9b9` (initial subscribe before `start` returns); CI `51627993491` success.
- `ums-object-store`: red `99375208` → green `dd22b13e` → fixes `56d6bd82`, `e7db25f1`, `15ce9f5e`; CI red `51639072674` failure as intended; `51642676868` failure (SeaweedFS bucket readiness), `51647998581` failure (store timeout, OpenBao stop inside async); CI `51829733611` at `15ce9f5e` success.
- Owner decisions during the milestone: `DEC-PF-17` (2026-12-24, presigned URLs vs DEK encryption), `SIG-MIP` on `rising_up.md` (owner commit `a5bb25c4`, 2026-12-24; `MVP_Implementation_Plan.md` superseded).

## Evidence entries

- `EV-PF-T08-001..003` (ums-db), `EV-PF-T09-001..002` (ums-cache), `EV-PF-T15-001..002` (ums-object-store) in `docs/where_we_are/others/engineering_records/phase-pf/pf-evidence.jsonl`.

## Independent review

- `PF-T08`: `ucs-code-reviewer` review of `ee916324..b0c1a444` found no BLOCKER/HIGH; M1/M2/M3 and L4 fixed in `5d35fd0d`; L1–L3/L5 accepted as ISSUE-DB-05.
- `PF-T09`: `ucs-code-reviewer` review of `0cb422ef^..4c4319a6` found H1/M2/M3/M4 (fixed in `58442f43`/`aa9c3463`/`ce13c9b9`) and L5–L12 accepted as ISSUE-CACHE-04; AC-9 satisfied.
- `PF-T15`: architecture analysis (`ucs-architect`) 2026-12-24; implementation and verification by the orchestrator; no separate reviewer subagent completed (disclosed in `EV-PF-T15-002`).

## Open follow-ups (outside accepted criteria)

| ID | Summary | Next |
|---|---|---|
| ISSUE-DB-01 | `tools/dev/make_gate_fixtures.py` still stale for several fixture trees (arch/tooling/test-kit, secrets, etc.); `duplicate-object` added in `5d35fd0d` | generator determinism + CI check (`PF-T20` tooling) |
| ISSUE-DB-03 | `K04-T10.x` `DIFF-D` classification is **proposed**, awaiting Product Owner confirmation | owner confirmation |
| ISSUE-DB-05 | LOW/INFO review notes (renew/release validation, DBM-06 `E'…'` handling, test RLS wrapper shape, K04-T01.2 mapping, NOTIFY scan) | hardening task |
| ISSUE-CACHE-04 | LOW review notes (L5 `LocalLru` cost, L6 remote Retry-After window, L7 invalid key fallback, L11 test robustness, L12 `Ttl::as_secs` truncation) | `PF-T20`/hardening if needed |
| ISSUE-OBJ-03 | (c) `check-arch` intra-platform layer-order enforcement, (d) Architecture confirmation of plan-authored `object-store → db` edge, (e) S3 endpoint/credential settings in `PF-T19`, (f) `Anchorer` connection in `PF-T11`, (g) error registry codes / HTTP `Retry-After` header mapping | follow-up tasks |
| SAD-OI-23 | Production/WORM S3 candidate remains open (not a PF blocker) | owner/launch level |

## Context Impact Assessment (2026-12-25)

Reviewed `.opencode/context/source-map.md`, `.opencode/context/repository-map.md`, `.opencode/context/known-missing-paths.json`, `.opencode/context/handoff-protocol.md`.
Updated `source-map.md` and `repository-map.md` for PF-M3 delivery (`PF-M3` delivered; `ums-db`, `ums-cache`, `ums-object-store` accepted; test-kit Valkey/SeaweedFS helpers; PF-M3 completion record). `known-missing-paths.json` and `handoff-protocol.md` unchanged (no target added or removed; coordination rules unchanged).
