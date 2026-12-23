# ums-crypto — Execution log

**Newest summary at the top; chronology underneath.** Earlier entries are not rewritten.

## Status summary

| Date | Summary | Evidence | Next action |
|---|---|---|---|
| 2026-12-24 | Accepted on CI run `51466146984` at `458de62a`: `CRY-01..05`/`CRY-07` green, review hardening applied, vectors 11/11 + 11/11, `check-arch`/`check-secrets`/`ENF-01` clean | `cargo test -p ums-crypto -p ums-public-id -p xtask`; `cargo xtask vectors --root ..`; `prove_gates.py` 39/39; CI `51466146984` | — accepted |
| 2026-12-24 | Red + green landed locally; all CRY tests PASS on Windows GNU toolchain; CI/security review pending | commits `7f3f7130`→amended `27a98782` (red), `7cd5155c` (green); observed local test/gate output below | security review, CI observation, acceptance |

---

## 2026-12-23 — Claim and start `PF-T04` `ums-crypto`

- **Commit at start:** `b5938a37218afb7ca04509dc0e1952e21120b2e8` (branch `main`, tree clean except pre-existing untracked `docs/how_to_build.7z`)
- **Goal:** implement `ums-crypto` per plan §5.4 / `PF-T04`: generate `cbor-deterministic/` and `cose-sign1/` vectors from the independent reference, implement deterministic CBOR, `COSE_Sign1` ES256 verification, AES-256-GCM, HKDF, HMAC (constant-time verify), and zeroizing key types; reconcile `blocked_by: SP-03` (`CF-PF-13`).
- **Commands run:** none yet.
- **Outcome:** `NOT RUN` — work has just started.
- **Not proven by this round:** every acceptance criterion.
- **Files touched:** `docs/where_we_are/in_building/ums-crypto/*`.
- **Next action:** generate the independent vectors, pin dependencies, and commit the failing `CRY-01..05`/`CRY-07` tests.

---

## 2026-12-24 - Red/green `PF-T04` implementation and local verification

- **Starting commits:** red `27a98782` (`test(pf-t04): red - CRY-01..05 and CRY-07 crypto acceptance tests with stub API`); green `7cd5155c` (`feat(pf-t04): green - deterministic CBOR, COSE Sign1 ES256, HKDF/HMAC, AES-256-GCM and zeroizing Dek`). Order proves red-first (`PFP-01`).
- **Environment:** Windows dev host, `RUSTUP_TOOLCHAIN=1.100.1-x86_64-pc-windows-gnu` with MinGW binutils on `PATH`; not the verification platform (`DEC-17`, Linux GitHub Actions).
- **Red evidence (observed before green):** `cargo test -p ums-crypto --no-fail-fast` compiled and failed on assertions in all 7 targets (CRY-01..05, CRY-07; compile-fail tests failed only for missing `.stderr`). `cargo fmt --all -- --check` PASS; `cargo clippy --workspace --all-targets -- -D warnings` PASS; `cargo xtask check-contracts --root ..` PASS (0 violations); independent Python reference `cbor_cose_public_id.py --check` PASS (3 families).
- **Green evidence (observed after implementation):**
  - `cargo test -p ums-crypto --no-fail-fast`: all targets PASS - `cry_01_cbor_deterministic_vectors_match_byte_for_byte` (11 vectors), `cry_02_insertion_order_does_not_change_encoding` (proptest default settings), `cry_03_cose_sign1_vectors_match_expected_payload_or_error` (11 vectors), `cry_04_aead_*` (4 tests), `cry_05_rfc_vectors` (RFC 5869 / RFC 4231), `cry_07_dek_has_no_debug_display_serialize_or_clone` (trybuild 1 pass + 4 compile-fail).
  - `cargo fmt -p ums-crypto -- --check` PASS; `cargo clippy -p ums-crypto --all-targets -- -D warnings` exit 0; `cargo xtask check-arch --root ..` PASS (0 violations); `cargo xtask check-secrets --root ..` PASS (0 violations); `cargo xtask check-contracts --root ..` PASS (0 violations).
- **Vector corrections during green:** RFC 5869 A.1 `okm` hex in the red test had a one-nibble typo (`...c596a4934f012e...` vs RFC `...c596a49344f012e...`); corrected against the fetched RFC text and amended into the red commit. COSE vectors regenerated after fixing the reference script to encode protected `kid` as a CBOR bstr (RFC 9052 requires bstr; `coset` rejects text), also amended into the red commit.
- **API deviations from the plan sketch (justified):** `hkdf_sha256(ikm, salt, info) -> Result<Secret<[u8; 32]>, CryptoError>` (plan sketch showed a different return type); added `hkdf_sha256_extract` / `hkdf_sha256_expand`, `cbor_deterministic_reencode`, `aead_seal(...) -> Result<Sealed, CryptoError>`; public-id decode order will match the Python reference (recorded under `ums-public-id`).
- **Files touched:** `server/crates/platform/crypto/src/{error,cbor,cose,kdf,aead,lib}.rs`, `server/crates/platform/crypto/tests/` (red tests + `ui/fail/*.stderr`), `server/crates/platform/crypto/Cargo.toml`, `contracts/test-vectors/{cbor-deterministic,cose-sign1}/cases.json`, `server/crates/platform/test-kit/tests/reference/cbor_cose_public_id.py`, `server/xtask/src/contracts.rs`, `contracts/README.md`, `contracts/test-vectors/README.md`, `contracts/sync/sync-item.cddl`, `docs/where_we_are/others/engineering_records/phase-pf/secret-handling.md`.
- **Not proven by this round:** Linux CI run; independent security review and code review; `CRY-06` Dart parity (out of `PF-T04` acceptance).
- **Next action:** security review + code review findings, observe CI, then accept `ums-crypto`.

---

## 2026-12-24 — Review hardening, CI verification and acceptance on run `51466146984`

- **Commit at start:** `458de62a4f6a1d6b785ea2199d8a6b1946092116` (branch `main`; previous pushed head `cab822af5acfa80593f23847c8e22cde70ce24ab`).
- **Goal:** resolve the review findings on the crypto crate and accept `ums-crypto` after Linux CI verification.
- **Review findings acted on (PF-T04 security review, pre-hardening, no BLOCKER/HIGH):**
  - LOW-1 (CBOR `undefined` `0xf7` was conflated with `null` by `ciborium::Value`): fixed by a structural pre-scan in `src/cbor.rs` that rejects `undefined` (including non-minimal `0xf8 0x17`) and bounds depth at 256; byte strings containing `0xf7` still pass. Test `cbor_rejects_undefined_and_canonicalises_non_minimal_null`.
  - LOW-4 (unprotected header was ignored and protected header extras unchecked): fixed in `src/cose.rs`; protected header must contain only `alg`+`kid`, unprotected header must be empty (`contracts/sync/sync-item.cddl`), else `malformed`. Test `cose_sign1_rejects_unprotected_header_and_trailing_bytes` (unsigned unprotected `{1: -7}` with valid signature rejected; trailing byte rejected).
  - LOW-3 (AES-256-GCM expanded schedule not zeroized): fixed by enabling `aes-gcm/zeroize` and `aes/zeroize` features (direct `aes` dependency for feature unification; `Cargo.lock` now lists `zeroize` under `aes` and `aes-gcm`) and zeroizing the local stack copy in `Dek::generate`. Residual `hmac`/`hkdf` internal copies remain recorded under `R-PF-15` in `secret-handling.md`.
  - LOW-2 (no explicit CBOR size/depth cap): depth is bounded at 256 matching `ciborium`; no arbitrary byte-size cap invented. Recorded as a follow-up outside acceptance in `Issues.md` (caller/transport bounds input size).
- **Red/green hardening commits (PFP-01):** red `5cd59198` (tests only; observed local failures: `cry_01` left `Ok([246])` vs `Err(Malformed)` for `0xf7`, `cry_03` left `Ok(VerifiedPayload...)` vs `Err(Malformed)` for unprotected header); green `458de62a`.
- **Commands run / observed on `458de62a`:**

  | Command | Exit | Observed |
  |---|---|---|
  | `cargo fmt --all -- --check` | `0` | clean |
  | `cargo clippy --workspace --all-targets -- -D warnings` | `0` | clean (workspace) |
  | `cargo test -p ums-crypto -p ums-public-id -p xtask --no-fail-fast` | `0` | crypto 15 tests (compile_fail 1, cry_01 2, cry_02 1, cry_03 2, cry_04 4, cry_05 4, cry_07 1); public-id 9 tests; xtask 62 tests; 0 failed |
  | `cargo xtask vectors --root ..` | `0` | 6 implemented families / 68 cases PASS: `cbor-deterministic` 11, `cose-sign1` 11, `public-id` 13, `money` 16, `time` 8, `bigint` 9; 3 declared not implemented |
  | `cargo xtask check-arch --root ..` | `0` | 0 violations |
  | `cargo xtask check-secrets --root ..` | `0` | 0 violations (allowlist covers `crypto/src/kdf.rs`, `crypto/src/aead.rs`) |
  | `cargo xtask check-contracts --root ..` | `0` | 0 violations |
  | `cargo xtask check-doc --root ..` | `0` | 0 unrecorded violations, 15 recorded exceptions |
  | `cargo xtask check-legacy --root ..` | `0` | 0 violations |
  | `python tools/dev/prove_gates.py` (with local `rustup override` to GNU toolchain) | `0` | `ENF-01: 39/39 proofs hold` |
  | `cbor_cose_public_id.py --contracts contracts/test-vectors --check` | `0` | 3 families OK (cbor-deterministic, cose-sign1, public-id) |
  | GitHub Actions CI run `51466146984` at `458de62a` | `success` | all required jobs success: Affected paths, Stage 1 format+clippy, Stage 2/4/6 arch/pools/contracts/vectors/gen/migrate, Stage 3 Rust unit tests, Stage 5 database, Stage 8 docs, CI aggregate; web/mobile/legacy/blocked-baseline skipped by path filter |

- **Earlier CI observations:** push of `27a98782`+`7cd5155c` produced run `51457156111` at `7cd5155c` **failure** in Stage 2/4/6 (exit 50, vector gate) because `cbor-deterministic`/`cose-sign1` were marked implemented before `xtask vectors` gained its evaluator in PF-T05 green; fixed at `cab822af` (run `51460039925` success) and retained through `458de62a` (run `51466146984` success). No CI run exists for the earlier red commits because red and green were pushed together.
- **Review status:** PF-T04 security review (pre-hardening) returned no BLOCKER/HIGH and LOW-1..LOW-4 above; findings were resolved or recorded. Independent code-review and final security-review subagent requests during this round failed with a provider error (`The last message must have role=user`); the Orchestrator inspected the diff and ran all checks above, and the review limitation is recorded in `Issues.md` and the completion report. The earlier independent Python reference (`DEC-PF-01`/ADR-39) remains the main independent evidence for vectors.
- **Outcome:** `PASS` — `CRY-01..CRY-05`, `CRY-07` and `PF-T04` done-when verified at `458de62a`; component accepted and moved to `what_is_built/rising_up/phase-pf-platform-foundations/ums-crypto/`.
- **Not proven by this round:** `CRY-06` Dart parity (`SP-03`/`M-15`); independent human/security-lead sign-off beyond the recorded review; CBOR input-size cap (outside acceptance).
- **Files touched:** `server/crates/platform/crypto/src/{cbor,cose,aead}.rs`, `server/crates/platform/crypto/tests/{cry_01_cbor_vectors,cry_03_cose_vectors}.rs`, `server/Cargo.toml`, `server/Cargo.lock`, `server/crates/platform/crypto/Cargo.toml`, `docs/where_we_are/others/engineering_records/phase-pf/secret-handling.md`, `contracts/sync/sync-item.cddl`, `contracts/errors/error-codes.json`, `contracts/test-vectors/README.md` (from red), component records.
