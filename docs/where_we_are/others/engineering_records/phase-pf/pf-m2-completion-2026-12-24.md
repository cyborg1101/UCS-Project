# PF-M2 completion record (2026-12-24)

**Milestone:** `PF-M2` — layer 2 (`PF-T04` `ums-crypto`, `PF-T05` `ums-public-id` + K-06 vectors in Rust),
plan §9.3/§9.4; plan §5.4, §5.5; SAD v3.2 §6.5, §12.3 rule 3 (AC-039), §15.4, §15.10 (TD-07).
**Status:** **delivered** — `PF-T04` and `PF-T05` implemented and verified; final code head
`458de62a4f6a1d6b785ea2199d8a6b1946092116` passed GitHub Actions CI run
[`51466146984`](https://github.com/cyborg1101/UCS-Project/actions/runs/51466146984) (`success`).
Components `ums-crypto` and `ums-public-id` are accepted and moved to
`docs/where_we_are/what_is_built/rising_up/phase-pf-platform-foundations/`.

## 1. Commits in this milestone

| Commit | Message | Evidence / note |
|---|---|---|
| `b38943b0` | `chore(pf-m2): claim ums-crypto and ums-public-id records` | active component records created |
| `e9c5928b` | `docs(pf-m2): record owner-approved public-id wire format (2026-12-23)` | decision record `public-id-wire-format-2026-12-23.md` (`APPROVED`, owner Ramez `cyborg1101`) |
| `27a98782` | `test(pf-t04): red — CRY-01..05 and CRY-07 crypto acceptance tests with stub API` | local red observed (7 targets fail on assertions); independent vectors + reference script; deps pinned |
| `7cd5155c` | `feat(pf-t04): green — deterministic CBOR, COSE Sign1 ES256, HKDF/HMAC, AES-256-GCM and zeroizing Dek` | local `ums-crypto` tests green; pushed with `27a98782`; CI run `51457156111` **failure** at Stage 2/4/6 exit 50 (vector families marked implemented before xtask evaluator landed in PF-T05 green) |
| `29fa969f` | `test(pf-t05): red — PID-01..05 ums-public-id acceptance tests with stub API` | local red observed (5 targets fail on assertions); public-id MAC vectors + docs reconciled |
| `cab822af` | `feat(pf-t05): green — ums-public-id codec and real-type K-06 vector runner` | local `ums-public-id` + xtask green; CI run `51460039925` **success** |
| `5cd59198` | `test(pf-t04): red — reject CBOR undefined and non-empty COSE unprotected header` | local red observed (`cry_01` `Ok([246])` vs `Err(Malformed)`; `cry_03` `Ok(payload)` vs `Err(Malformed)`) |
| `458de62a` | `fix(pf-t04): reject CBOR undefined and unprotected COSE headers; zeroize AES schedule` | **final code head**; CI run `51466146984` **success** |

## 2. Done-when matrix

### `PF-T04` `ums-crypto`

Done-when (plan): *"exact vector match in stage 4; `proptest` passes with default settings."*

| Criterion | Test / check | Result | Evidence |
|---|---|---|---|
| `CRY-01` `cbor-deterministic/` vectors match byte for byte | `cargo test -p ums-crypto --test cry_01_cbor_vectors` | **PASS** | 11 vectors + undefined/null canonicalization (2 tests); local + CI `51466146984` |
| `CRY-02` insertion order invariance | `cargo test -p ums-crypto --test cry_02_key_order` | **PASS** | proptest default settings; local + CI |
| `CRY-03` `cose-sign1/` vectors valid/modified byte/wrong kid/non-ES256 | `cargo test -p ums-crypto --test cry_03_cose_vectors` | **PASS** | 11 vectors + unprotected-header/trailing-byte rejection (2 tests); local + CI |
| `CRY-04` AEAD different AAD fails | `cargo test -p ums-crypto --test cry_04_aead` | **PASS** | 4 tests (round trip, different AAD, tamper/wrong key/nonce freshness, empty plaintext); local + CI |
| `CRY-05` HKDF/HMAC RFC 5869 & RFC 4231 vectors | `cargo test -p ums-crypto --test cry_05_rfc_vectors` | **PASS** | 4 tests (RFC 4231 cases 1-7, verify refusal, RFC 5869 A.1-A.3, oversized output); local + CI |
| `CRY-07` `CFG-06`/`CFG-07` apply to `Dek` and key types | `cargo test -p ums-crypto --test cry_07_zeroize_bound`; `--test compile_fail` | **PASS** | trybuild pass `assert_zeroize_on_drop::<Dek>()`; 4 compile-fail cases (Debug/Display/Serialize/Clone); local + CI |
| `PF-T04` step 1 vectors/README/`SP-03` reconciliation | `cbor_cose_public_id.py --contracts contracts/test-vectors --check`; `cargo xtask check-contracts --root ..` | **PASS** | independent Python reference exit 0 (3 families); `cases.json` `implemented: true` / no `blocked_by`; README 6 implemented / 3 declared; `sync-item.cddl` `kid` corrected to bstr (RFC 9052) |
| `PF-T04` done-when | `cargo xtask vectors --root ..`; `cargo clippy --workspace --all-targets -- -D warnings` | **PASS** | 6 implemented families / 68 cases (`cbor-deterministic` 11, `cose-sign1` 11, `public-id` 13, `money` 16, `time` 8, `bigint` 9); clippy exit 0; CI `51466146984` |

### `PF-T05` `ums-public-id` and K-06 vectors in Rust

Done-when (plan): *"all K-06 vectors match in Rust; TypeScript money/time matching (from Phase 0) still green; Dart per `SP-03` (`XC-PF-05`)."*

| Criterion | Test / check | Result | Evidence |
|---|---|---|---|
| `PID-01` public-id vectors via crate | `cargo test -p ums-public-id --test pid_01_vectors`; `cargo xtask vectors --root ..` | **PASS** | 13 vectors; xtask public-id evaluator calls `ums_public_id::PublicIdCodec` |
| `PID-02` `decode(encode(x)) == x` | `cargo test -p ums-public-id --test pid_02_roundtrip` | **PASS** | proptest; local + CI |
| `PID-03` foreign tenant -> `CrossTenant`; upper layer 403 + audit code | `cargo test -p ums-public-id --test pid_03_cross_tenant` | **PASS** | same-code/different-id and different-code both `CrossTenant`; constants `HTTP_STATUS = 403`, `AUDIT_CODE = "SECURITY.CROSS_TENANT_ACCESS"`; HTTP route mapping remains a later composition-layer task |
| `PID-04` non-canonical encodings rejected | `cargo test -p ums-public-id --test pid_04_noncanonical` | **PASS** | 5 tests (length, case, padding/tail bits, invalid chars, property); legacy `ISSUE-014` is classified partial (not carried), so no legacy closure claimed |
| `PID-05` constant-time MAC comparison | `cargo test -p ums-public-id --test pid_05_constant_time` | **PASS** | MAC mutation sweep + `hmac_sha256_verify` prefix bit-flip; implementation uses `subtle` constant-time equality; timing not measured |
| `PF-T05` done-when | `cargo xtask vectors --root ..`; legacy vitest; Dart | **PASS / NOT RUN** | Rust 6 families / 68 cases PASS; `npx vitest run --project unit libs/shared/src/shared.spec.ts` in `legacy/ts-kernel` 34 passed; Dart `NOT RUN` (`SP-03`, `XC-PF-05`) |
| K-06 real-type runner | `server/xtask/src/vectors.rs` | **PASS** | `rust_decimal` money (half-up away from zero, exact-division guard), `time` UTC microsecond RFC 3339, `i64` string bigint, `ums-public-id`, `ums-crypto`; `cargo test -p xtask` 62 passed |

## 3. Deliverables

- `server/crates/platform/crypto/`:
  - `src/cbor.rs`: RFC 8949 §4.2.1 deterministic CBOR, shortest heads, definite lengths, bytewise
    sorted/deduplicated map keys, shortest exact float width, canonical NaN, `-0.0` preserved,
    structural pre-scan rejecting `undefined` and bounding depth at 256.
  - `src/cose.rs`: tagged COSE_Sign1 (tag 18) ES256 verification, protected `alg`/`kid` checks,
    empty-unprotected / exact-protected header enforcement, P-256 `r||s` verification.
  - `src/kdf.rs`: HKDF-SHA256 extract/expand/derive, HMAC-SHA256 and constant-time
    `hmac_sha256_verify` (full or truncated-left tag).
  - `src/aead.rs`: `Dek` (`Secret<[u8; 32]>`, `Zeroize`/`ZeroizeOnDrop`, no Debug/Display/Serialize/
    Clone), `Sealed`, AES-256-GCM seal/open with fresh random 96-bit nonce; `aes`/`aes-gcm` `zeroize`
    features and `Dek::generate` stack-copy wipe.
  - `src/error.rs`: `CryptoError` with stable contract codes (`malformed`, `unsupported_alg`,
    `wrong_kid`, `bad_signature`, ...).
  - `tests/`: `cry_01..cry_05`, `cry_07`, `compile_fail`, `ui/{pass,fail}`.
- `server/crates/platform/public-id/`:
  - `src/lib.rs`: `TenantRef`, `PublicId`, `PublicIdCodec`, `PublicIdError` (`bad_length`,
    `bad_tenant_code`, `bad_base32_char`, `non_canonical_padding`, `cross_tenant`), 41-char wire
    format (`2` tenant code + `26` base32 UUID + `13` base32 hmac8), raw 16+16 HMAC input,
    constant-time `hmac_sha256_verify`, `http_status()=403`, `audit_code()`.
  - `tests/`: `pid_01_vectors`, `pid_02_roundtrip`, `pid_03_cross_tenant`, `pid_04_noncanonical`,
    `pid_05_constant_time`.
- `server/xtask/src/vectors.rs`: real-type K-06 runner; `server/xtask/src/contracts.rs` 6 implemented /
  3 declared families.
- `server/crates/platform/test-kit/tests/reference/cbor_cose_public_id.py`: independent Python
  reference (`DEC-PF-01`/ADR-39) generating/checking `cbor-deterministic`, `cose-sign1`, `public-id`
  vector families; `--check` exit 0.
- Contracts/docs: `contracts/test-vectors/{cbor-deterministic,cose-sign1,public-id}/cases.json`,
  `public-id/NOTES.md`, `contracts/test-vectors/README.md`, `contracts/README.md`,
  `contracts/sync/sync-item.cddl`, `contracts/errors/error-codes.json`,
  `docs/where_we_are/others/decisions/public-id-wire-format-2026-12-23.md`,
  `docs/where_we_are/others/engineering_records/phase-pf/secret-handling.md`.
- Component records: `docs/where_we_are/what_is_built/rising_up/phase-pf-platform-foundations/ums-crypto/`
  and `.../ums-public-id/` (moved with `git mv` on acceptance).

## 4. Verification

### Linux GitHub Actions (`DEC-17`) — final code commit `458de62a`

| Check | Result |
|---|---|
| CI run `51466146984` | **PASS** — `success`; jobs: Affected paths, Stage 1 format+clippy, Stage 2/4/6 arch/pools/contracts/vectors/gen/migrate, Stage 3 Rust unit tests, Stage 5 database, Stage 8 docs, CI aggregate success; web/mobile/legacy/blocked-baseline skipped by path filter |
| Stage 2/4/6 vectors | **PASS** — `cargo xtask vectors --root ..` 6 implemented / 68 cases exact match |
| Stage 3 Rust unit tests | **PASS** — `cargo test --workspace` includes crypto 15, public-id 9, xtask 62 tests |
| Earlier CI on `cab822af` | run `51460039925` **success** (PF-T05 green before PF-T04 hardening) |
| Earlier CI on `7cd5155c` | run `51457156111` **failure** Stage 2/4/6 exit 50: vector gate before `xtask vectors` cbor/cose evaluator landed (fixed by `cab822af`) |

### Local (Windows 11, Rust 1.100.1 `x86_64-pc-windows-gnu` + temporary MSYS2 binutils)

| Check | Observed result |
|---|---|
| `cargo fmt --all -- --check` | **PASS** (exit 0) |
| `cargo clippy --workspace --all-targets -- -D warnings` | **PASS** (exit 0) |
| `cargo test -p ums-crypto -p ums-public-id -p xtask --no-fail-fast` | **PASS** — crypto 15, public-id 9, xtask 62; 0 failed |
| `cargo xtask vectors --root ..` | **PASS** — 6 implemented families / 68 cases; 3 declared not implemented |
| `cargo xtask check-arch --root ..` | **PASS** — 0 violations |
| `cargo xtask check-secrets --root ..` | **PASS** — 0 violations (allowlist covers `crypto/src/kdf.rs`, `crypto/src/aead.rs`) |
| `cargo xtask check-contracts --root ..` | **PASS** — 0 violations |
| `cargo xtask check-doc --root ..` | **PASS** — 0 unrecorded violations, 15 recorded exceptions |
| `cargo xtask check-legacy --root ..` | **PASS** — 0 violations |
| `python tools/dev/prove_gates.py` | **PASS** — `ENF-01: 39/39 proofs hold` |
| `cbor_cose_public_id.py --contracts contracts/test-vectors --check` | **PASS** — 3 families OK (`cbor2 6.3.0`, `cryptography 51.0.1`, `pycose 1.1.0`, Python 3.15.3) |
| `npx vitest run --project unit libs/shared/src/shared.spec.ts` (`legacy/ts-kernel`) | **PASS** — 34 passed (Phase 0 legacy TS money/time suite; `XC-PF-05`) |
| `Dart` (`SP-03` / `CRY-06` / `XC-PF-05`) | **NOT RUN** — `SP-03` not started; not part of `PF-T04`/`PF-T05` red-first set |
| `cargo xtask check-*` on final docs commit | re-run after the records/docs commit; CI triggered on push |

Environment note: local `rustup override` for `server/` was set to
`1.100.1-x86_64-pc-windows-gnu` and temporary MSYS2 binutils under `%TEMP%\opencode\mingw-binutils`
was used on `PATH`; no tool or dependency was added to the repository for this.

## 5. Security / data impact

- **Tenant isolation / public identifier:** wire format is the owner-approved 2026-12-23 decision:
  `{tenantCode:2}{base32(UUID):26}{base32(hmac8):13}` = 41 chars; `hmac8 = first 8 bytes of
  HMAC-SHA256(key, raw tenant UUID 16 bytes ‖ raw entity UUID 16 bytes)`; base32 uppercase A-Z2-7,
  no padding, unused tail bits must be zero. Decode rejects length/code/character/tail-bit
  non-canonical forms and returns `CrossTenant` for tenant-code or MAC mismatch (upper layer maps to
  403 + `SECURITY.CROSS_TENANT_ACCESS`; not wired in a route yet). MAC verification is constant-time
  via `ums_crypto::hmac_sha256_verify` (`subtle`).
- **Key handling / zeroization:** `Dek` and `PublicIdCodec.key` wrap `Secret`; no Debug/Display/
  Serialize/Clone; `Dek` and `Secret` implement `ZeroizeOnDrop` (compile-time assertion + trybuild
  compile-fail tests). AES-256-GCM round keys and GHASH subkey are zeroized on drop via
  `aes/zeroize` and `aes-gcm/zeroize`; `Dek::generate` wipes its stack copy. `hmac`/`hkdf` library
  internal copies remain recorded under residual risk `R-PF-15` in `secret-handling.md`.
- **COSE / CBOR:** strict tag 18, no trailing bytes, protected header exactly `{alg: ES256, kid}`
  (kid bstr per RFC 9052), empty unprotected header, 64-byte `r||s` P-256 SHA-256 verify; deterministic
  CBOR rejects duplicate canonical map keys and `undefined`, bounds depth at 256. No arbitrary input
  byte-size cap (recorded follow-up).
- **No database/RLS/migration changes**; no legacy tree changes; no secrets committed (all keys in
  fixtures/test-kit are TEST-ONLY and documented).

## 6. Review

- **PF-T04 security review (pre-hardening, read-only subagent):** no BLOCKER/HIGH; LOW-1 (CBOR
  `undefined` conflated with `null`), LOW-2 (no explicit size/depth cap), LOW-3 (AES-GCM expanded
  schedule not zeroized), LOW-4 (unprotected/extra protected COSE headers accepted). LOW-1, LOW-3 and
  LOW-4 were fixed with red/green commits `5cd59198`/`458de62a` and re-verified; LOW-2 is recorded as
  a follow-up outside acceptance.
- **Code review / final security re-review:** read-only subagent calls in this round failed with a
  provider error (`The last message must have role=user`), so no independent review result was
  recorded for the hardening commit or PF-T05. The Orchestrator inspected the full diff, ran all
  local checks above, and verified CI `51466146984`. This limitation is recorded in both component
  `Issues.md` files. Re-run independent review when the tooling is available.
- **Independent vector reference:** `DEC-PF-01`/ADR-39 — Python `cryptography`/stdlib reference is
  independent of the Rust `ciborium`/`coset`/`p256` implementation; `--check` exit 0.

## 7. Remaining gaps / handoff

- `CRY-06` / Dart CBOR/COSE parity (`SP-03`, `M-15`, `XC-PF-05`) — `NOT RUN`; not part of `PF-T04`/
  `PF-T05` acceptance.
- `ums-public-id` `CrossTenant` -> HTTP 403 + `SECURITY.CROSS_TENANT_ACCESS` mapping and the module
  code assignment for `SECURITY.CROSS_TENANT_ACCESS` remain for a later module/composition task;
  `contracts/errors/error-codes.json` still marks the code `UNASSIGNED` (no module owner yet).
- Public-identifier key loading from OpenBao at startup belongs to the composition root; the key is
  non-rotatable (`TD-07`).
- `contracts/sync/sync-item.cddl` "paper_id or session_id" constraint is not enforced by the crypto
  verifier; belongs to Sync Gateway (`SYN-...` unassigned).
- CBOR untrusted-input byte-size cap is left to the transport/caller (depth bounded at 256).
- Legacy `ISSUE-014` is classified partial in `legacy-issue-register.md`; plan's conditional closure
  not triggered; no Master Tracker row exists to close.
- Next tasks per plan §9.3: `PF-M3` (`PF-T06` `ums-db` part A: pools and timeouts, etc.); re-read
  plan §0.7 and the live tree before starting.

## 8. Files changed (milestone summary)

- `server/Cargo.toml`, `server/Cargo.lock`, `server/crates/platform/crypto/Cargo.toml`,
  `server/crates/platform/public-id/Cargo.toml`, `server/xtask/Cargo.toml`
- `server/crates/platform/crypto/src/{lib,error,cbor,cose,kdf,aead}.rs` and `tests/**`
- `server/crates/platform/public-id/src/lib.rs` and `tests/**`
- `server/xtask/src/{vectors.rs,contracts.rs}`
- `server/crates/platform/test-kit/tests/reference/cbor_cose_public_id.py` (new)
- `contracts/test-vectors/{cbor-deterministic,cose-sign1,public-id}/cases.json`,
  `contracts/test-vectors/public-id/NOTES.md`, `contracts/test-vectors/README.md`,
  `contracts/README.md`, `contracts/sync/sync-item.cddl`, `contracts/errors/error-codes.json`
- `docs/where_we_are/others/decisions/public-id-wire-format-2026-12-23.md`,
  `docs/where_we_are/others/decisions/README.md`
- `docs/where_we_are/others/engineering_records/phase-pf/{secret-handling.md, pf-m2-completion-2026-12-24.md, pf-evidence.jsonl}`
- `docs/where_we_are/what_is_built/rising_up/phase-pf-platform-foundations/{ums-crypto,ums-public-id}/**`
  (moved from `in_building/`)
- `.opencode/context/{source-map.md,repository-map.md}` (Context Impact Assessment)
