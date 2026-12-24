# ums-object-store — Execution log

**Newest summary at the top; chronology underneath.** Earlier entries are not rewritten.

## Status summary

| Date | Summary | Evidence | Next action |
|---|---|---|---|
| 2026-12-24 | `PF-T15` red `99375208` (contract + stubs + `OBJ-01..05,07` tests + test-kit SeaweedFS/OpenBao Transit helpers); green next | local with zig-cc for ring: `cargo clippy -p ums-object-store -p ums-test-kit --all-targets -- -D warnings` exit 0; `cargo test -p ums-object-store --lib` 6 passed / 3 failed as intended; `cargo test -p ums-object-store --no-run` exit 0; gates 0 violations | push `99375208` (CI run to verify red), then implement green (`S3ObjectStore`, `OpenBaoKeyWrapper`, `Seal`, `Dek` byte access, classified Transit errors) |
| 2026-12-24 | Owner decision `DEC-PF-17` recorded: presign only for unencrypted buckets | `pf-decisions-log.md`; `Issues.md` ISSUE-OBJ-01 closed | implement `Bucket` encryption marker and rejected presign for encrypted buckets |
| 2026-12-24 | Component claimed for `PF-M3` (`PF-T15`); exploration starts (depends on `PF-T07` for P-05 finish) | starting commit `9f5dcffc` (branch `main`, clean tree) | finish exploration, confirm S3/OpenBao test-kit access, red-first `OBJ-01..05`/`OBJ-07` |

---

## 2026-12-24 — Claim and start `PF-T15` `ums-object-store`

- **Commit at start:** `9f5dcffc` (branch `main`, clean tree).
- **Goal:** implement `ums-object-store` per plan §5.8 / `PF-T15`: S3 adapter (`aws-sdk-s3`, `DEC-PF-07`), `ObjectStore` trait, presigned get/put URLs, `KeyWrapper` via OpenBao Transit with per-tenant KEK, DEK/KEK encryption and crypto-shredding, P-05 check (requires `PF-T07`), OpenBao outage classification (`DEC-PF-15`), red-first `OBJ-01..05` and `OBJ-07` (`OBJ-06` optional).
- **Commands run:** none yet.
- **Outcome:** `NOT RUN` — component claimed and exploration started.
- **Not proven by this round:** every acceptance criterion.
- **Files touched:** `docs/where_we_are/in_building/ums-object-store/*`.
- **Next action:** finish live-repo exploration (test-kit SeaweedFS/OpenBao, `ums-config` Transit, `ums-crypto` `Dek`, `aws-sdk-s3` availability, `ums-db` P-05 dependency), pin dependencies, and design red tests.

---

## 2026-12-24 — `PF-T15` design, `DEC-PF-17`, and red phase `99375208`

- **Design (from the 2026-12-24 read-only architecture analysis):** proposed details implemented in the contract: `Bucket` carries an encrypted/unencrypted marker (SAD §18.7 names); `Key` validation; `Sealed` envelope `{schema_version=1, alg="AES-256-GCM-DEK", wrapped: Wrapped, nonce: [u8;12], ciphertext}`; `Wrapped` opaque Transit ciphertext; per-object DEK wrapped by per-tenant Transit key `tenant-{uuid}` in the default `transit/` mount; AAD = test/caller-provided `tenant:bucket:key`; `WrapError::Unavailable { retry_after_seconds: 1 }` → 503 + `Retry-After` (`DEC-PF-15`); `StoreError` adds `Rejected`/`NotFound`/`Wrap`/`Backend`/`Unsupported`; every `ObjectStore`/`KeyWrapper` op calls `ums_db::assert_outside_tx` (P-05).
- **Owner decision `DEC-PF-17` (2026-12-24, recorded in `pf-decisions-log.md`):** `presign_get`/`presign_put` are allowed only for buckets explicitly marked as not DEK-encrypted; encrypted buckets reject presign with a classified error; `OBJ-04` tests TTL expiry on an unencrypted bucket.
- **Dependencies added:** workspace `aws-sdk-s3 = { version = "1", default-features = false, features = ["sigv4a", "http-1x", "rt-tokio", "legacy-https-client"] }` (ADR-45; `legacy-https-client` uses rustls-ring and avoids aws-lc/CMake; note `ring` needs a C compiler, locally zig cc via temp wrapper, CI ubuntu has gcc); `ums-db` normal dependency of `ums-object-store` (plan §5.8 line 698 mandates `ums_db::assert_outside_tx`; same-layer edge accepted via plan); `ums-object-store` dev-deps `ums-test-kit`, `reqwest`, `tokio`.
- **Red commit `99375208`:** `server/crates/platform/object-store/src/{lib,bucket,key,error,sealed,store,wrapper}.rs` (public contracts + stubs + pure validation unit tests); `tests/obj_01_07.rs` (`OBJ-01..OBJ-05`, `OBJ-07`; `OBJ-06` optional skipped); test-kit helpers `seaweedfs.rs` (`SeaweedServer` over pinned SEAWEEDFS:4.59 with static S3 credentials, TCP wait) and `openbao.rs` (`mount_transit`, `ensure_transit_key`, `destroy_transit_key`).
- **Red verification (local, with local-only zig-cc C compiler for `ring`; not committed):** `cargo clippy -p ums-object-store -p ums-test-kit --all-targets -- -D warnings` exit 0; `cargo test -p ums-object-store --lib` 6 passed / 3 failed as intended (`sealed_envelope_round_trips...`, `open_object_rejects_wrong_aad...`, `seal_object_returns...` all fail with `Backend("not implemented: PF-T15 green")`); `cargo test -p ums-object-store --no-run` exit 0; `cargo fmt -p ums-object-store -p ums-test-kit -- --check` exit 0; `check-arch`/`check-runtime`/`check-pools`/`check-secrets` 0 violations. Container tests `obj_01_07` BLOCKED locally (no Docker); CI pending on `99375208` (push attempted while DNS was failing; not yet confirmed).
- **Disclosure:** the `ucs-backend-engineer` subagent created the object-store contract/stub files and Cargo changes, then failed with the provider error "The last message must have role=user"; the orchestrator completed `tests/obj_01_07.rs`, the test-kit helpers, the compile/clippy fixes and the local verification.
- **Not proven yet:** green implementation (`S3ObjectStore`, `OpenBaoKeyWrapper`, `seal_object`/`open_object`/`Sealed::to_bytes/from_bytes`, `Dek` byte access, classified Transit errors in `ums-config`), CI for the red commit, container tests `OBJ-01..05,07`, done-when grep for no product name in production code.
- **Next action:** push `99375208`, then implement green.
