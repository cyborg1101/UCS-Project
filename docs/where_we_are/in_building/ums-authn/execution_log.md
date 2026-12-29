# ums-authn — Execution log

**Newest summary at the top; chronology underneath.** Earlier entries are not rewritten.

## Status summary

| Date | Summary | Evidence | Next action |
|---|---|---|---|
| 2026-12-28 | Red phase committed: stubs + failing `ATH` tests + `ums-test-kit` identity fixtures and `TestIssuer` extensions | `cargo test -p ums-authn --test ath_unit` → 16 failed, 1 passed (`CFG-06` compile bound); Docker tests BLOCKED locally | green implementation of all `ums-authn` modules |
| 2026-12-27 | Component claimed for `PF-M4` (`PF-T14`) in worktree `UCS-Project-t14` (branch `pf-t14`); exploration starts | starting commit `6d233e65` (`origin/main`); isolated worktree, main working dir untouched | red-first `ATH` tests + compiling stubs; `K-03` parity rows |

---

## 2026-12-27 — Claim and start `PF-T14` `ums-authn`

- **Commit at start:** `6d233e65` (`origin/main`), worktree branch `pf-t14` at
  `C:\Users\ramez2\Desktop\UCS-Project-t14` (main working dir with `PF-T12` WIP left untouched).
- **Goal:** implement `PF-T14` of `ums-authn` per plan §5.12: ES256 token signing/verification with `cnf.jkt`,
  DPoP proof verification (RFC 9449) with Nonce and single-use `jti`, in-memory revocation list with 5 s sync and
  Pub/Sub pulse, permission scope cache, `authenticate()`, `purge_security_tables`, identity security-table
  fixtures per `DEC-PF-03` (b), `S-07` harnesses in `server/tests` / `ums-test-kit`; tests `ATH-01..08`,
  `ATH-11`, `ATH-13`, `ATH-14`, `ATH-12.5` (unit), `ATH-12.6`, `ATH-12.10`; `K-03` parity rows.
- **Commands run:** none yet.
- **Outcome:** `NOT RUN` — component claimed and exploration started.
- **Not proven by this round:** every acceptance criterion.
- **Files touched:** `docs/where_we_are/in_building/ums-authn/*`.
- **Next action:** update `server/crates/platform/authn/Cargo.toml`, write compiling stubs and failing acceptance
  tests (`tests/ath_unit.rs`, `tests/ath_01_08.rs`, `tests/ath_12.rs`), fixture tables in `ums-test-kit`, commit
  the red tests before production code.

---

## 2026-12-28 — Red phase: compiling stubs and failing `ATH` tests

- **Goal:** commit the red tests before production code (`AGENTS.md` PF rule).
- **Stubs:** `authn/src/{clock,error,keys,signer,nonce,jti,revocation,scope,authenticate,purge}.rs` with the public API
  from plan §5.12; every behavioural body returns `NotImplemented` / empty stub (no `unsafe`, `unwrap`, `expect`,
  `panic` in production code).
- **Fixtures (`DEC-PF-03` (b)):** `ums-test-kit::identity` installs `identity.token_revocation`,
  `identity.dpop_jti_used`, `identity.signing_key_ref` and the owner-rights `identity.purge_security_tables`
  function with FORCE RLS and least-privilege grants; `ums-test-kit::jose` exposes the independent Node
  `jose@6.3.1` reference (`DEC-PF-01`); `TestIssuer` gains `with_seed`, `dpop_jwk`, `sign_jws`,
  `sign_dpop_proof`, `ath`.
- **Tests:** `tests/ath_unit.rs` (`ATH-01`, `02`, `04`, `05`, `06`, `07`, `12.5`, `14`, `CFG-06`),
  `tests/ath_01_08.rs` (`ATH-01` integration, `03`, `08`, `11`, `13`; Testcontainers),
  `tests/ath_12.rs` (`ATH-12.6`, `ATH-12.10`; `ATH-12.8` left BLOCKED on `PF-T18`).
- **Commands run:** `cargo test -p ums-authn --no-run` → PASS (all three test binaries compile);
  `cargo test -p ums-authn --test ath_unit` → FAIL as intended (16 failed, 1 passed: `CFG-06` compile-time bound);
  Docker/Testcontainers tests → BLOCKED locally (no Docker, `DEC-17`).
- **Files touched:** `server/crates/platform/authn/{Cargo.toml,src/*,tests/*}`,
  `server/crates/platform/test-kit/src/{issuer.rs,lib.rs,identity.rs,jose.rs}`, `server/Cargo.lock`.
- **Next action:** green implementation (`ATH` tests pass, clippy/fmt clean), then `S-07` harnesses.

---

## 2026-12-29 - Green phase: `ums-authn` implementation

- **Goal:** implement all `ums-authn` modules against the red tests, no production `unsafe`/`unwrap`/`expect`/`panic`.
- **Implementation:**
  - `keys.rs`: `KeySet` from a P-256 scalar (`SigningKey::from_slice`), public JWK + RFC 7638 `jkt`,
    `OpenBaoSigningKeySource` maps `ConfigError::{Unavailable,Rejected}` to `KeyError`; `VerificationKeys`
    with `RwLock<KeyRing>`; `replace` atomically promotes old current to previous for 24 h (`DEC-PF-11`);
    `verify_jws` selects current, else previous while `now < valid_until`; `rotate_from` defers on any source
    error, raises the existing `Metrics::inc_openbao_rejected()` counter and `tracing::warn!` (`ISSUE-AUTHN-03`
    closed without editing `observability/src/metrics.rs`).
  - `signer.rs`: ES256 compact JWS (`alg ES256`, `typ JWT`, `kid`; low-S normalised signature).
  - `nonce.rs`: HKDF-SHA256 daily key (salt `ucs-dpop-nonce-v1`, info `ucs-dpop-nonce-v1:day:<utc-day>`) and
    HMAC-SHA256 per 5-minute window; `verify` classifies current / previous window / invalid (`DEC-PF-06` (a)).
  - `jti.rs`: Valkey `SET NX EX` keyed by SHA-256 of the `jti`; on Valkey error falls back to
    `tenant_tx` on `identity.dpop_jti_used` (`ON CONFLICT DO NOTHING`).
  - `revocation.rs`: in-memory `LocalLru` of revoked `jti`s, periodic 5 s sync from `RevocationSource`, and
    `identity.tokens_revoked` Pub/Sub listener (initial subscribe awaited, bounded reconnect backoff).
  - `scope.rs`: `ValkeyCache` -> 60 s local LRU -> `IdentityScopeBackend`, `identity.permissions_changed`
    Pub/Sub listener invalidates both layers; corrupt payloads treated as a miss.
  - `authenticate.rs`: strict compact-JWS parsing (`alg` must be ES256; rejects `none`/HS256), `kid` key
    verification, `exp`/`iat` (`±300 s` inclusive), revocation list, DPoP proof checks (`typ`, `ES256`,
    embedded EC P-256 JWK, signature, current-window Nonce with fresh challenge, `htm`/`htu`/`iat`/`ath`/`jti`),
    `cnf.jkt` equality, single-use `jti`, permission scope, and server-built `RequestContext`.
  - `purge.rs`: background `ModulePool::begin` transaction calling `identity.purge_security_tables($1)`.
- **Dependencies:** `futures-util = "0.3"` added to `ums-authn` (already in `Cargo.lock`, same declaration as `cache`);
  `ums-object-store` left in dev-deps (unused, harmless).
- **Allowlist:** `secret-handling.md` `CFG-10` allowlist extended with `authn/src/keys.rs` (scalar to `SigningKey`)
  and `authn/src/nonce.rs` (HKDF daily key to HMAC).
- **Commands run (local, wrapper env with zig cc/lld because no MSVC linker; offline):**
  `cargo test -p ums-authn --test ath_unit` PASS (17 passed, 0 failed);
  `cargo test -p ums-authn --test ath_12` PASS (2 passed, 0 failed);
  `cargo test -p ums-authn --test ath_01_08 --no-run` PASS (compiles);
  `cargo fmt --all -- --check` PASS; `cargo clippy -p ums-authn --all-targets -- -D warnings` PASS;
  `cargo xtask check-secrets --root ..` PASS (0 violations); `cargo xtask check-arch --root ..` PASS (0 violations).
- **Test adjustment:** `ath_14_*` token issued at `Utc::now()` because Node `jose.jwtVerify` checks `exp` against
  the real wall clock (no injected date); verification path is unchanged. Recorded as an edit to the red test.
- **Not proven locally:** Docker/Testcontainers tests (`ath_01_08`: `ATH-01` integration, `03`, `08`, `11`, `13`)
  BLOCKED (no Docker, `DEC-17`); `ATH-12.8` BLOCKED on `PF-T18`.
- **Files touched:** `server/crates/platform/authn/{Cargo.toml,src/*,tests/ath_unit.rs}`,
  `docs/where_we_are/others/engineering_records/phase-pf/secret-handling.md`,
  `docs/where_we_are/in_building/ums-authn/{properties.md,Issues.md,execution_log.md}`, `server/Cargo.lock`.
- **Next action:** `S-07` harnesses in `server/tests` (`ums-system-tests`), parity/evidence rows, checks, reviews.
