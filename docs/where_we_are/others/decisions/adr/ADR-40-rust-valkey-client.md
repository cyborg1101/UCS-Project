# ADR-40 — Rust Valkey client

| Field | Value |
|---|---|
| ADR number | ADR-40 |
| Title | Rust Valkey client (`redis` 1.8.x) |
| Status | Approved (owner decision `DEC-PF-02`, 2026-12-19; logged in `docs/where_we_are/others/decisions/pf-decisions-log.md`) |
| Gate | none |
| Date recorded | 2026-12-21 (ADR file written at `PF-T00`; the decision was taken 2026-12-19) |
| Owner | Product Owner |
| Supersedes / superseded by | none |
| SAD authority | `docs/what_to_build/SAD/SAD_v3.2.md` §26.1–§26.2; motivating sections §14.4, §15.1, §11.1 |

## Context

SAD v3.2 §14.4 requires Valkey with a primary and **three Sentinels**; §15.1 requires a Pub/Sub pulse for the
revocation list synced every 5 seconds; §11.1 and §15.1 require single-use WS tickets (`SET NX`) and a
nonce/jti cache. The SAD fixes the behaviour but not the Rust client crate. The client must support Sentinel,
asynchronous Pub/Sub on a separate connection, `SET NX EX`, and reconnection.

## Decision

From `DEC-PF-02` (owner decision, 2026-12-19; `pf-decisions-log.md`):

- Use the `redis` crate **1.8.x** (latest stable 1.8.5; pin `1.8`, do **not** use `2.0.0-rc`).
- Features: `tokio-comp`, `aio`, `sentinel`, `connection-manager`.
- The Pub/Sub connection uses an explicit reconnect loop in `RevocationPulse`.
- License: BSD-3-Clause. Add `tokio-rustls-comp` **only** if TLS is enforced on Valkey connections.

## Alternatives considered

The decision log records that `2.0.0-rc` is rejected (a release candidate, not a stable release). No further
alternatives are recorded; they are not invented here. SAD §3.4 names Valkey without a client crate.

## Consequences

- **Accepted:** `PF-T09` (`ums-cache` adapter, `CCH-07`/`CCH-08`) is the implementing task.
- **Accepted:** the cache is never a source of truth; every failed `get` has a fallback path (SAD §5.2 step 5,
  §14.4).
- **To watch:** the Sentinel and Pub/Sub paths are exercised on Compose in `PF-T20`; reconnection behaviour is
  part of `CCH-07`/`CCH-08`.
- **To watch:** TLS on Valkey is not decided here; `tokio-rustls-comp` is added only if TLS is enforced.

## Open items

- None for PF. Deployment TLS configuration for Valkey remains an environment/P1 concern (not stated by the
  SAD; do not treat this ADR as a TLS decision).
