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
