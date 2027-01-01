# ums-authn — Execution log

**Newest summary at the top; chronology underneath.** Earlier entries are not rewritten.

## Status summary

| Date | Summary | Evidence | Next action |
|---|---|---|---|
| 2027-01-01 | Independent reviews obtained: `ucs-code-reviewer` APPROVE WITH FINDINGS, `ucs-security-engineer` **CHANGES REQUIRED** (major: `DpopJtiStore::first_use` short-circuited on Valkey and never touched `identity.dpop_jti_used`, violating SAD §15.1 / P-03; replay after a Valkey restart accepted). Fixed in PR #3 (red `4f8dbbc5` run `53174823417`, green `a1311ca7` run `53179239552`): PostgreSQL authoritative on every first use, Valkey reject-only, HKDF failure fails closed, dead `NotImplemented` variants removed. Re-review: APPROVE / APPROVE WITH FINDINGS (low note applied). `ISSUE-AUTHN-06` and `ISSUE-AUTHN-01` (closed by accepted `PF-T18`) closed; nits in `ISSUE-AUTHN-07`; `EV-PF-T14-003/004` recorded | `pf-evidence.jsonl` EV-PF-T14-003/004; `properties.md` "Post-acceptance security review fix" | merge PR #3 into `main` |
| 2026-12-30 | CI run `52622458817` on `7e3c9a89` success (Stage 1/2/4/6/3/5/8); reviews requested but subagent provider unavailable (`ISSUE-AUTHN-06`), orchestrator self-review recorded; K-03 23 rows classified (`16 EQ`, `5 DIFF-D`, `2 N/A`); **PF-T14 accepted** (AC-1..11, AC-13..16; AC-12 deferred to `PF-T18`); EV-PF-T14-001/002 recorded; folder moved to `what_is_built` with `Status: accepted` | `pf-evidence.jsonl` EV-PF-T14-001/002; `properties.md` acceptance record | merge `pf-t14` into `main` and push |
| 2026-12-29 | S-07 harnesses added (issuance, refresh fixture store, test write route); `K-03` parity rows classified; CI run `52617118585` on `7f829c4b` failed on two defects (fixture SQL in a Rust literal, nested Tokio runtime in container tests) fixed in `ee7efa12`; CI rerun pending | local `ath_unit` 18 passed, `ums-system-tests --lib` 3 passed, `ath_01_08 --no-run` PASS, `check-sql` PASS; container tests BLOCKED locally (no Docker, `DEC-17`) | CI green on `ee7efa12`, reviews, evidence, acceptance |
| 2026-12-29 | Green phase committed: all `ums-authn` modules implemented; unit/clock tests green locally | `ath_unit` 17 passed, `ath_12` 2 passed; `fmt`/`clippy`/`check-secrets`/`check-arch` PASS | S-07 harnesses, parity rows, evidence |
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

---

## 2026-12-29 - S-07 harnesses, K-03 parity classification and CI failure fixes

- **S-07 harnesses (plan §5.16, §7.2; `ATH-12.2`, `ATH-12.3`, `ATH-12.4`):**
  - `ums-test-kit::s07`: fixture refresh store `identity.fixture_refresh_session` (FORCE RLS, `owner_identity`,
    `app_identity` DML; no `db/migrations` file, `DEC-PF-03` (b)) and a test-only write-route fixture that applies
    `ums_messaging::outbox_sql("tenancy", "app_tenancy")` plus a documented grant bridge on
    `kernel.idempotency_key` for `app_tenancy` (until the `DEC-PF-05` (a) per-schema idempotency copies exist in P1;
    recorded as ISSUE-AUTHN-04).
  - `ums-system-tests::s07`: `IssuanceHarness` (in-memory `TokenSigner` + `VerificationKeys`, no OpenBao handle),
    `RefreshHarness` (`tenant_tx` reads/rotates the fixture refresh store, checks `RevocationList`, signs and
    verifies a new access token), `TestWriteRoute` (`tenant_tx` commits `ums-idempotency::claim/complete` and
    `ums-messaging::outbox_write` together, deterministic UUIDv7-shaped event id, identical replay bytes).
  - `server/tests/tests/s07_authn.rs`: container tests `ath_12_3_*` and `ath_12_4_*` (BLOCKED locally without
    Docker, `DEC-17`); local unit test `s07::tests::ath_12_2_issuance_harness_signs_and_verifies_without_openbao`
    PASS. Relay/consumer legs of `ATH-12.4` are wired in `PF-T20`/`PF-T13`.
- **K-03 parity classification:** all 23 K-03 rows classified in `parity-matrix.md`: 16 `EQ` (with `ums-authn::<test>`
  Rust-Test-IDs), 5 `DIFF-D` (NestJS ambient `AsyncLocalStorage` context and runtime `Object.freeze` have no Rust
  counterpart), 2 `N/A` (legacy logger context/redaction belongs to observability, `PF-T03`); zero `GAP`.
  Added unit test `ath_01_absent_empty_and_uuid_correlation_are_replaced_with_server_ulid`.
- **CI run `52617118585` (PR #1, `pull_request`, head `7f829c4b`) FAILED** (disclosed, not hidden):
  - Stage 2/4/6 `check-sql` exit 43: `[SQL-SET-SESSION] server/crates/platform/test-kit/src/identity.rs:72` — the
    `SECURITY DEFINER` fixture function's `SET search_path` inside a Rust string literal is refused by the
    token-scanner. Fixed in `ee7efa12` by moving the fixture SQL to
    `server/crates/platform/test-kit/sql/identity_fixtures.sql` and `include_str!` (no SQL in a Rust literal).
  - Stage 3: all five `ath_01_08` container tests panicked with "Cannot start a runtime from within a runtime":
    the tests called blocking `TestDb::fresh()` / `ValkeyServer::start()` / `postgres::Client` inside
    `rt.block_on(async { ... })`. Fixed in `ee7efa12` by keeping blocking setup and assertions outside the Tokio
    runtime (same pattern as `s07_authn.rs`); local `ath_01_08 --no-run` PASS after the fix.
- **Commands run locally (wrapper env, offline):** `cargo test -p ums-authn --test ath_unit` PASS (18 passed);
  `cargo test -p ums-authn --test ath_01_08 --no-run` PASS; `cargo test -p ums-system-tests --lib` PASS (3 passed);
  `cargo xtask check-sql --root ..` PASS (0 violations); `cargo fmt --all -- --check` PASS.
- **Commits:** `7f829c4b` (S-07 harnesses), `ee7efa12` (CI failure fixes + correlation test + K-03 rows);
  branch rebased onto `origin/main` `b0f266e5` before pushing (`d11eb120`, `5cfa1025`, `d5815e9a`).
- **Files touched:** `server/crates/platform/test-kit/{src/{s07,identity,lib}.rs,sql/identity_fixtures.sql}`,
  `server/tests/{Cargo.toml,src/{s07,lib}.rs,tests/s07_authn.rs}`,
  `server/crates/platform/authn/tests/{ath_unit.rs,ath_01_08.rs}`,
  `docs/where_we_are/others/engineering_records/phase-pf/parity-matrix.md`, `server/Cargo.lock`.
- **Next action:** CI green on `ee7efa12`; independent code/security reviews; evidence records; acceptance move.

---

## 2026-12-30 - CI green, reviews requested (provider unavailable), acceptance of `PF-T14`

- **CI:** run `52622458817` on `7e3c9a89` (PR #1, `pull_request`) **PASS** (Stage 1/2/4/6/3/5/8 success).
  Stage 3 on `7e3c9a89`: `ums-authn` `ath_unit` 18 passed, `ath_12` 2 passed, `ath_01_08` 5 passed (`ATH-01`
  integration, `ATH-03`, `ATH-08`, `ATH-11`, `ATH-13`), `ums-system-tests` lib 3 passed and
  `tests/s07_authn.rs` 2 passed (`ATH-12.3` refresh harness, `ATH-12.4` test write route); Node `jose`
  `ATH-14` passed.
- **Intermediate CI failures (disclosed, not hidden):** run `52617118585` (`7f829c4b`) failed Stage 2
  `check-sql` (`SQL-SET-SESSION` on fixture SQL inside a Rust literal) and Stage 3 (`ath_01_08` blocking
  container setup inside a Tokio runtime), fixed in `ee7efa12`; run `52620450939` (`ee7efa12`) failed Stage 3
  only on `s07_authn::ath_12_3` (missing fixture row surfaced as `QueryFailed` because
  `query_scalar_text_with` uses `fetch_one`), fixed in `7e3c9a89`. Red commit `5cfa1025` has no separate CI run
  (`ISSUE-AUTHN-05`).
- **Reviews requested on `origin/main...pf-t14`:** `ucs-code-reviewer` and `ucs-security-engineer` (read-only)
  were requested repeatedly; every call failed with the subagent provider error
  `The last message must have role=user` and no report was produced. No model switch; not counted as a pass
  (`ISSUE-AUTHN-06`).
- **Orchestrator read-only self-review (substitute):** inspected the diff for algorithm confusion (`none`/HS256
  rejected), ES256 key selection (current + previous < 24 h), RFC 7638 `cnf.jkt` equality, current-window Nonce
  only with fresh challenge, single-use `jti` (Valkey → PostgreSQL fallback via `tenant_tx`), revocation sync and
  Pub/Sub payload handling, scope invalidation isolation, `Secret::expose` only in allowlisted
  `authn/src/{keys,nonce}.rs`, FORCE RLS and least-privilege grants in fixtures, test-only write-route grant
  bridge (`ISSUE-AUTHN-04`) and no token/PII logging. No blocking defect found; notes recorded in
  `ISSUE-AUTHN-04..06`.
- **K-03 parity:** 23 rows classified in `parity-matrix.md`: 16 `EQ` with `ums-authn::<test>` IDs, 5 `DIFF-D`
  (ambient `AsyncLocalStorage` context, runtime `Object.freeze`), 2 `N/A` (legacy logger), zero `GAP`.
- **Acceptance:** checklist `docs/how_to_build/policies/component-acceptance.md` completed; AC-1..AC-11 and
  AC-13..AC-16 accepted; AC-12 (`ATH-12.8`) deferred to `PF-T18` per card "`ATH-12.8` (with T18)"
  (`ISSUE-AUTHN-01`, not faked); folder moved to
  `docs/where_we_are/what_is_built/rising_up/phase-pf-platform-foundations/ums-authn/` with `Status: accepted`.
- **Commands run locally (wrapper env, offline):** `cargo fmt --all -- --check` PASS;
  `cargo clippy --workspace --all-targets -- -D warnings` PASS; `cargo test -p ums-authn --test ath_unit` PASS
  (18); `cargo test -p ums-system-tests --lib` PASS (3); `cargo test -p ums-authn --test ath_01_08 --no-run` and
  `cargo test -p ums-system-tests --test s07_authn --no-run` PASS;
  `cargo xtask check-arch/check-pools/check-runtime/check-secrets/check-contracts/check-legacy/check-doc/check-trace/check-sql --root ..`
  all PASS (0 violations).
- **Not proven locally:** Docker/Testcontainers tests (verified in CI, `DEC-17`); `ATH-12.8` (deferred to
  `PF-T18`); long Compose `ATH-12.1..12.4`, `12.7`, `12.9` (`PF-T20`).
- **Evidence:** `EV-PF-T14-001` (red), `EV-PF-T14-002` (green/CI) in `pf-evidence.jsonl`.
- **Next action:** merge `pf-t14` into `main` (fast-forward) after CI green and push; move records done.

---

## 2027-01-01 - Post-acceptance security review and the `jti`/PostgreSQL fix

- **Reviews retried and obtained** (read-only, on `git diff 1c427ff5..489b6b67`): `ucs-code-reviewer` **APPROVE WITH
  FINDINGS** (minor: HKDF zero-key fallback in `nonce.rs`, five dead `NotImplemented` error variants; nits: `htm`
  case-insensitive compare, one previous key only, empty root secret, `htu` normalisation for `PF-T17`; rules 1-11
  clean). `ucs-security-engineer` **CHANGES REQUIRED**: major - `DpopJtiStore::first_use` returned on the Valkey
  `SET NX EX` answer and never read or wrote `identity.dpop_jti_used` while Valkey answered (SAD §15.1 "Stored in
  Valkey and in identity.dpop_jti_used"; P-03 "PostgreSQL is the sole source of truth, and Valkey is for
  acceleration only, including for security"), so a proof accepted during a Valkey outage was recorded only in
  PostgreSQL and a replay after a Valkey restart was accepted (DPoP replay, S-03 class). Minor: error `Display`
  embeds downstream detail and must not reach `problem+json` (`PF-T17`); questions 1-10 otherwise clean,
  `check-secrets --root ..` PASS.
- **Confirmed before acting:** `jti.rs:97-108` returned `Ok(first)` from `cache.set_nx_ex`; the only `ATH-08` test
  covered "Valkey stopped" (`ath_01_08.rs`), so the hole was untested. AC-8/AC-16 evidence had overstated the
  dual-write; `ISSUE-AUTHN-06` was the disclosure.
- **Red (test only, `4f8dbbc5`):** added
  `ath_08_jti_is_written_to_dpop_jti_used_while_valkey_answers_and_survives_a_valkey_restart` (`ath_01_08.rs`,
  container test). CI run `53174823417` failed Stage 3 only on it (5 passed, 1 failed; assertion on
  `identity.dpop_jti_used` count while Valkey answers). Container tests remain BLOCKED locally (no Docker, `DEC-17`).
- **Green (`9cd9881e`, refined by `a1311ca7`):** `jti.rs` - Valkey `SET NX EX` only rejects early; the
  `identity.dpop_jti_used` insert through `tenant_tx` (`ON CONFLICT (tenant_id, jti) DO NOTHING`) is the accept
  signal on every first use and a PostgreSQL error fails closed with `JtiError::Db` even when Valkey answers;
  `nonce.rs` - HKDF failure returns `AuthnError::Key` instead of an all-zero daily key (`current_nonce`/`verify`/
  `is_valid` now `Result`, `authenticate.rs` propagates with `?`); `error.rs` - dead `NotImplemented` variants
  removed; test call sites adapted with `.expect`.
- **Re-review of `593e5250..9cd9881e`:** `ucs-code-reviewer` **APPROVE** (control flow, API churn, variant removal,
  red-to-green test fidelity, scope clean); `ucs-security-engineer` **APPROVE WITH FINDINGS** (no security defect;
  low: reject a Valkey hit before the authoritative insert - applied in `a1311ca7`).
- **Local gates on the fix (fresh worktree `UCS-Project-t14fix`, branch `pf-t14-jti-fix` from `593e5250`):**
  `cargo fmt --all -- --check` PASS; `cargo clippy -p ums-authn --all-targets -- -D warnings` PASS;
  `cargo test -p ums-authn --test ath_unit` 18 PASS; `--test ath_12` 2 PASS; `ath_01_08`/`s07_authn` compile PASS;
  `cargo xtask check-arch/check-sql/check-pools/check-runtime/check-secrets/check-contracts/check-legacy/check-doc/check-trace --root ..`
  PASS (0 violations). Main working tree and its uncommitted `PF-T13`/`PF-T16` files untouched.
- **CI on the final green commit:** run `53179239552` at `a1311ca7` (PR #3) - see `EV-PF-T14-004`.
- **Records:** AC-8 evidence updated with the new test and runs; AC-12 now cites accepted `PF-T18` (`ums-realtime`
  `rt_01_07.rs::ath_12_8_ticket_signer_works_during_openbao_outage_single_use_enforced`, CI run `53140048823`);
  `ISSUE-AUTHN-01` and `ISSUE-AUTHN-06` closed; review nits in `ISSUE-AUTHN-07`; `EV-PF-T14-003/004` added.
- **Next action:** merge PR #3 into `main` after the green CI run.
