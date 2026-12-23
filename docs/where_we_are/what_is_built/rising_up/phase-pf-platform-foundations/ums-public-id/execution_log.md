# ums-public-id — Execution log

**Newest summary at the top; chronology underneath.** Earlier entries are not rewritten.

## Status summary

| Date | Summary | Evidence | Next action |
|---|---|---|---|
| 2026-12-24 | Accepted on CI run `51466146984` at `458de62a`: `PID-01..05` green, K-06 vectors 68/68 in Rust, legacy TS shared suite 34/34, independent reference 3/3 | `cargo test -p ums-public-id -p xtask`; `cargo xtask vectors --root ..`; `npx vitest ...`; CI `51466146984` | — accepted |
| 2026-12-23 | Component claimed for `PF-M2`; implementation starts | starting commit `b5938a37` | add MAC vectors and red-first `PID-01..05` |

---

## 2026-12-23 — Claim and start `PF-T05` `ums-public-id`

- **Commit at start:** `b5938a37218afb7ca04509dc0e1952e21120b2e8` (branch `main`, tree clean except pre-existing untracked `docs/how_to_build.7z`)
- **Goal:** implement `ums-public-id` per plan §5.5 / `PF-T05`: `PublicIdCodec`, owner-approved wire format (`hmac8` = 13 base32 chars, input raw 16+16 bytes), `PID-01..05`, MAC vectors generated from an independent reference, and switch `cargo xtask vectors` to real crates and types for K-06.
- **Commands run:** none yet.
- **Outcome:** `NOT RUN` — work has just started.
- **Not proven by this round:** every acceptance criterion.
- **Files touched:** `docs/where_we_are/in_building/ums-public-id/*`.
- **Next action:** add the public-id MAC vectors, pin dependencies, and commit the failing `PID-01..05` tests.

---

## 2026-12-24 — Red/green `PF-T05`, vector runner switch, verification and acceptance on CI run `51466146984`

- **Starting commits:** wire-format decision `e9c5928b` (owner-approved 2026-12-23); red `29fa969f` (`test(pf-t05): red — PID-01..05 ums-public-id acceptance tests with stub API`); green `cab822af` (`feat(pf-t05): green — ums-public-id codec and real-type K-06 vector runner`); later code head `458de62a` (PF-T04 hardening; no `ums-public-id` code change). Red precedes green (`PFP-01`).
- **Red evidence (observed locally):** `cargo test -p ums-public-id --no-fail-fast` compiled and failed on assertions in all 5 PID targets against the stub; `cargo fmt --check`, clippy, `check-arch`, `check-secrets`, `check-contracts` passed in red. No CI run exists for `29fa969f` alone because red and green were pushed together.
- **Green evidence (observed locally on `cab822af`):** `cargo test -p ums-public-id --no-fail-fast`: `pid_01_vectors` (13 vectors), `pid_02_roundtrip` (proptest), `pid_03_cross_tenant`, `pid_04_noncanonical` (5 tests), `pid_05_constant_time` — 9 tests, 0 failed. `cargo xtask vectors --root ..`: PASS 6 implemented families / 68 cases (`public-id` 13, `money` 16, `time` 8, `bigint` 9, `cbor-deterministic` 11, `cose-sign1` 11); 3 declared not implemented. `cargo test -p xtask`: 62 passed. `cargo xtask check-arch`, `check-secrets`, `check-contracts`: 0 violations.
- **Vector generation:** `contracts/test-vectors/public-id/cases.json` (13 cases) + `public-id/NOTES.md` generated from the independent Python reference `server/crates/platform/test-kit/tests/reference/cbor_cose_public_id.py` (`DEC-PF-01`/ADR-39; Python 3.15.3, stdlib `hmac`/`hashlib`/`base64`; optional `cbor2 6.3.0`). `cbor_cose_public_id.py --contracts contracts/test-vectors --check` exit 0 for all 3 families (re-run 2026-12-24). Contract docs updated: `contracts/test-vectors/README.md` (6 implemented/3 declared, public-id row now asserts full 41-char id and MAC), `contracts/errors/error-codes.json` (`SECURITY.CROSS_TENANT_ACCESS` wire format no longer pending), `contracts/sync/sync-item.cddl` (COSE `kid` corrected to bstr per RFC 9052 and vectors).
- **K-06 real-type runner:** `server/xtask/src/vectors.rs` now evaluates `money` with `rust_decimal` (half-up away from zero; exact-division guard via reduced mantissa), `time` with `time` crate RFC 3339 (UTC, microsecond limit), `bigint` as `i64` string, `public-id` with `ums_public_id::PublicIdCodec`, `cbor-deterministic`/`cose-sign1` with `ums_crypto`. Earlier CI run `51457156111` at `7cd5155c` failed Stage 2/4/6 exit 50 because those two families were marked implemented before this evaluator landed; fixed by `cab822af` (CI run `51460039925` success) and green again at `458de62a` (CI run `51466146984` success).
- **TypeScript status (`XC-PF-05`):** `npx vitest run --project unit libs/shared/src/shared.spec.ts` in `legacy/ts-kernel` PASS — 34 tests (includes K06-T05/T06/T07 money/time and ISSUE-014 legacy tests). This is the Phase 0 legacy oracle suite; TypeScript was not executed against the new contract vector JSON beyond that existing suite (SAD §6.5 scope money/timestamp). Dart `NOT RUN` (`SP-03` not started).
- **`ISSUE-014` / `BAS-05`:** `docs/where_we_are/remediation/legacy-issue-register.md` classifies ISSUE-014 as `جزئية` (partial; padding check not run), not "carried"; therefore `PID-04` is implemented and verified for the new crate, but this acceptance does not rewrite the legacy register or claim closure under the plan's conditional. Master Tracker has no ISSUE-014 row to close.
- **Security/data impact:** platform key stays in `Secret<Vec<u8>>` inside `PublicIdCodec` (no Debug/Clone/Display/Serialize; no direct `.expose()` — passed to allowlisted `ums_crypto::hmac_sha256`/`hmac_sha256_verify`); `hmac8` input is raw 16-byte tenant UUID ‖ raw 16-byte entity UUID; decode order length → tenant code chars → UUID base32 (incl. canonical tail bits) → MAC base32 (incl. canonical tail bit) → tenant-code match → constant-time MAC verify; code/MAC mismatch -> `CrossTenant`; no secret in error strings. No DB/RLS/migration changes.
- **Review status:** `PF-T05` has no dedicated security/code reviewer result: the read-only review subagent requests in this round failed with a provider error (`The last message must have role=user`). The Orchestrator inspected the code and tests and ran the checks above; the limitation is recorded in `Issues.md` and the completion report.
- **Acceptance commands / observed on `458de62a`:**

  | Command | Exit | Observed |
  |---|---|---|
  | `cargo test -p ums-crypto -p ums-public-id -p xtask --no-fail-fast` | `0` | crypto 15, public-id 9, xtask 62 tests; 0 failed |
  | `cargo xtask vectors --root ..` | `0` | 6 implemented / 68 cases PASS; 3 declared |
  | `cargo xtask check-arch/check-secrets/check-contracts/check-doc/check-legacy --root ..` | `0` | 0 violations each (check-doc 0 unrecorded, 15 recorded) |
  | `python tools/dev/prove_gates.py` | `0` | `ENF-01: 39/39 proofs hold` |
  | `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings` | `0` | clean |
  | `npx vitest run --project unit libs/shared/src/shared.spec.ts` (`legacy/ts-kernel`) | `0` | 34 passed |
  | GitHub Actions CI run `51466146984` at `458de62a` | `success` | Affected paths, Stage 1, Stage 2/4/6 (vectors), Stage 3, Stage 5, Stage 8, CI aggregate success |

- **Outcome:** `PASS` — `PID-01..PID-05` and `PF-T05` done-when verified at `458de62a`; component accepted and moved to `what_is_built/rising_up/phase-pf-platform-foundations/ums-public-id/`.
- **Not proven by this round:** Dart parity (`SP-03`, `CRY-06`, `XC-PF-05`); HTTP/route mapping of `CrossTenant` to 403 + `SECURITY.CROSS_TENANT_ACCESS` (upper layer); OpenBao key loading at startup (composition root); independent re-review of the crate (subagent provider error).
- **Files touched:** `server/crates/platform/public-id/{Cargo.toml,src/lib.rs,tests/**}`, `server/xtask/{Cargo.toml,src/vectors.rs}`, `server/Cargo.lock`, `contracts/test-vectors/public-id/{cases.json,NOTES.md}`, `contracts/test-vectors/README.md`, `contracts/errors/error-codes.json`, `contracts/sync/sync-item.cddl`, `docs/where_we_are/others/engineering_records/phase-pf/secret-handling.md`, `docs/where_we_are/others/decisions/public-id-wire-format-2026-12-23.md`, `server/crates/platform/test-kit/tests/reference/cbor_cose_public_id.py`.
