# ums-realtime — Execution log

## Status summary (newest first)

| Date | Summary | Evidence | Next action |
|---|---|---|---|
| 2027-01-01 | **PF-T18 accepted** (`what_is_built`, `Status: accepted`) on evidence-based acceptance under `docs/how_to_build/policies/component-acceptance.md` and explicit owner instruction to merge `pf-t18` into `main` as component-end declaration; folder moved `git mv` from `in_building/` to `what_is_built/rising_up/phase-pf-platform-foundations/` | CI runs `53140048823` (4619c08a) and `53142375492` (030bde36) success; local `rt_01_07` 9 passed + 4 unit; EV-PF-T18-001..004 | merge PR #2 into `main`; `PF-T19` adds the `compose.rs` static half of `RT-06` (`ISSUE-REALTIME-01`) |
| 2027-01-01 | **Linux CI run `53140048823` on `4619c08a` SUCCESS** (Stage 1/2/3/4/5/6/8 + blocked gates); Stage 3 `ums-realtime rt_01_07` 9 passed (`RT-01..RT-07`, `ATH-12.8`, `CFG-06`); local 9 passed + 4 unit passed; reviews completed and findings resolved | `https://github.com/cyborg1101/UCS-Project/actions/runs/53140048823`; CI log `Running tests/rt_01_07.rs` -> `test result: ok. 9 passed`; EV-PF-T18-001/002/003 | `PF-T19` adds the `compose.rs` static half of `RT-06` (`ISSUE-REALTIME-01`); acceptance deferred |
| 2027-01-01 | Docker daemon available locally (29.10.2): `RT-01..RT-07`, `ATH-12.8` and `CFG-06` run against a real Valkey container; `RT-07` needed `ValkeyServer::stop()` moved off the Tokio runtime (`20c7d2f4`); all 9 tests PASS locally | `cargo test -p ums-realtime --test rt_01_07 -- --test-threads=1` -> 9 passed, 0 failed | Linux CI Stage 3 on the final commit |
| 2027-01-01 | Reviews completed (code + security, both PASS-WITH-FINDINGS on retry) and findings resolved in `f108946b`: fail-closed revocation feed + reject revoked session at connect, send timeouts + frame/channel bounds, strict header allowlist (`alg`/`typ`/`kid` only), URL redaction, `NotImplemented` removed, `rt_06` env guard, exact HTTP status assertions; `origin/main` merged (`2d12e7d1`) to pick up the `PF-T16` CI harness fix | review reports in this log; `cargo test -p ums-realtime --lib` 4 passed; `rt_06`+`cfg_06` passed; `--no-run`, clippy, fmt, `check-arch/check-secrets/check-runtime/check-pools/check-sql` PASS; CI `53137773498` on `2d12e7d1` in progress | wait CI Stage 3 on `2d12e7d1`, record EV-PF-T18-002 |
| 2027-01-01 | `PF-T18` green `536ce295`: ES256 tickets, `SET NX`, axum WS gateway, close codes, ping, injected clock, `identity.tokens_revoked`; local unit 4 passed, `rt_06` + `cfg_06` passed, clippy/fmt/gates 0 violations; container tests BLOCKED locally (no Docker, `DEC-17`); CI run `53068584077` on `536ce295` failed Stage 3 only on pre-existing `PF-T16` kernel tests `krn_09`/`krn_10` (fixed on `main` in `7fb8d3b4`/`fe611474`), not on `ums-realtime` | `cargo test -p ums-realtime --lib`; `cargo test -p ums-realtime --test rt_01_07 rt_06`; `cargo clippy -p ums-realtime --all-targets -- -D warnings`; `cargo xtask check-arch/check-secrets/check-runtime/check-pools --root ..`; CI run `53068584077` annotations | merge `origin/main`, resolve reviews, re-run CI |
| 2027-01-01 | `PF-T18` red `7e06c8f8`: `tests/rt_01_07.rs` (`RT-01..07`, `ATH-12.8`, `CFG-06`) and compiling stubs (`error.rs`, `ticket.rs`, `gateway.rs`); local red observed: `rt_06` FAILED with `NotImplemented("TicketKey::from_secret")`, `cfg_06` passed, all test binaries compile | `cargo test -p ums-realtime --no-run`; `cargo test -p ums-realtime --test rt_01_07 rt_06` (FAILED as intended) | green implementation |
| 2027-01-01 | `PF-T18` claimed: component records created in `in_building/` (`Status: active`, starting commit `a7e13646`) | `git worktree add ..\UCS-Project-t18 -b pf-t18 origin/main` | red tests `RT-01..07` + `ATH-12.8` and compiling stubs |

---

## 2027-01-01 — PF-T18 Linux CI on 4619c08a

- **Commit at start:** `4619c08a` (branch `pf-t18`, tree clean before evidence edits)
- **Goal:** confirm the green implementation and review fixes in Linux CI (`DEC-17`).
- **Commands run:**

  | Command | Exit | Observed |
  |---|---|---|
  | GitHub Actions CI run `53140048823` on `4619c08a` (PR #2) | `0` (success) | Stages 1, 2/4/6, 3, 5, 8 and blocked gates success; Stage 3 `tests/rt_01_07.rs`: `rt_01`..`rt_07`, `ath_12_8`, `cfg_06` all ok (`test result: ok. 9 passed; 0 failed`) |

- **Disclosed intermediate CI failures (not hidden):** run `53068584077` (`536ce295`) failed Stage 3 only on pre-existing `PF-T16` `krn_09`/`krn_10` (fixed on `main` in `7fb8d3b4`/`fe611474`); run `53137773498` (`2d12e7d1`) failed Stage 3 only on pre-existing `PF-T13` `msg_t08` date-bug (fixed on `main` in `c83bc478`, merged in `59399e57`); run `53139139035` (`59399e57`) failed `RT-07` locally-caught `ValkeyServer::stop()` inside the Tokio runtime (fixed in `20c7d2f4`). None was hidden or waived; all fixed upstream or in this branch.
- **Outcome:** `PASS` — CI success with all PF-T18 tests green; EV-PF-T18-001/002/003 appended to `pf-evidence.jsonl`.
- **Not proven by this round:** `RT-06` static `compose.rs` half BLOCKED on `PF-T19` (`ISSUE-REALTIME-01`); no `K-10`/`K-11` parity row applies (`ISSUE-REALTIME-03`).
- **Files touched:** component records, `parity-matrix.md`, `pf-evidence.jsonl`.
- **Next action:** `PF-T19` composes the `realtime` role and adds the `compose.rs` static assertion; then evidence-based acceptance.

---

## 2027-01-01 — PF-T18 local container test run

- **Commit at start:** `59399e57` (branch `pf-t18`, tree clean except docs)
- **Goal:** run the Valkey/Testcontainers acceptance tests (`RT-01..RT-07`, `ATH-12.8`, `CFG-06`) now that the Docker daemon answers (Docker Engine 29.10.2).
- **Commands run:**

  | Command | Exit | Observed |
  |---|---|---|
  | `cargo test -p ums-realtime --test rt_01_07 --offline -- --test-threads=1` | `101` | 8 passed; `rt_07` panicked: `Cannot start a runtime from within a runtime` (`ValkeyServer::stop()` blocking call inside Tokio) |
  | same after `20c7d2f4` (`std::thread` + oneshot for `stop`) | `0` | **9 passed, 0 failed** in 71.90 s (`ath_12_8`, `cfg_06`, `rt_01..rt_07`) |

- **Outcome:** `PASS` — all acceptance tests green locally against real Valkey.
- **Not proven by this round:** Linux CI confirmation still pending; `RT-06` static `compose.rs` half BLOCKED on `PF-T19` (`ISSUE-REALTIME-01`).
- **Files touched:** `server/crates/platform/realtime/tests/rt_01_07.rs` (`20c7d2f4`), component records.
- **Next action:** push, wait Linux CI Stage 3, record evidence.

---

## 2027-01-01 — PF-T18 reviews, fixes and merge

- **Commit at start:** `536ce295` (branch `pf-t18`, tree clean)
- **Reviews:** `ucs-code-reviewer` and `ucs-security-engineer` read-only reviews of `a7e13646...536ce295`. First attempt on both failed with the harness/provider error `The last message must have role=user`; one retry completed both:
  - **Code review: PASS-WITH-FINDINGS.** Medium: (1) unbounded `sender.send` inside `select!` can park lifetime/revocation close; (2) pulse-only revocation with duplicate Pub/Sub code, no authoritative sync; (3) `ws_handler` did not reject an already-revoked session at connect. Low: (4) `rt_06` process-global env mutation without guard/restore; (5) `rt_07` asserted only `is_err()`; (6) `clientFrame` lacked `deny_unknown_fields` and empty-channel validation; (7) unchecked `exp - iat`; (8) `NotImplemented` left in production error; (9) docs/evidence pending.
  - **Security review: PASS-WITH-FINDINGS.** High: (1) revocation fails open when the Pub/Sub feed is lost/reconnecting (no ≤5 s guarantee). Medium: (2) unbounded WS message size and channel count. Low: (3) `jku`/`x5u` null and unknown header members accepted; (4) transient `SigningKey` copy not wiped (`p256` 0.13 has no zeroize feature); (5) Valkey URL echoed in errors/logs; (6) revocation close uses `4001` (only `4001`/`4003` named by CON-03).
- **Fix commit `f108946b`:** fail-closed revocation (`RevocationWatch` trait, `healthy` flag, 503 on connect and `4001` on existing connections while unhealthy, reject revoked session at connect, `4001` "session revoked"), bounded frames (`max_message_size` 64 KiB, `max_frame_size` 16 KiB, `MAX_CHANNELS` 32), strict header allowlist (`alg`/`typ`/`kid` only, null/unknown rejected), send timeout (5 s), `deny_unknown_fields` client frames, `saturating_sub` lifetime, `NotImplemented` removed, URL redaction, `rt_06` guard + `Drop` restore, exact HTTP status assertions in `RT-02`/`RT-07`/`RT-05`, transient `SigningKey` copy recorded as accepted residual risk in `secret-handling.md`. The gateway has no database, so the authoritative 5 s sync stays in the `api` role; the realtime feed fails closed instead of falling back to a DB query (`ISSUE-REALTIME-01`/`RT-06` invariant preserved).
- **Merge:** `2d12e7d1` merges `origin/main` (`fe611474`, T16 fixes) into `pf-t18` to resolve the PR conflict in `parity-matrix.md` (kept both the PF-T18 note and the PF-T16 K-12 line) and pick up the T16 test-harness fixes; no T16 file was edited by this task.
- **Commands run:**

  | Command | Exit | Observed |
  |---|---|---|
  | `cargo test -p ums-realtime --lib --offline` | `0` | 4 passed |
  | `cargo test -p ums-realtime --test rt_01_07 rt_06 --offline` | `0` | 1 passed |
  | `cargo test -p ums-realtime --test rt_01_07 cfg_06 --offline` | `0` | 1 passed |
  | `cargo test -p ums-realtime --no-run --offline` | `0` | container tests compile |
  | `cargo clippy -p ums-realtime --all-targets --offline -- -D warnings` | `0` | zero warnings |
  | `cargo fmt --all -- --check` | `0` | clean |
  | `cargo xtask check-arch/check-secrets/check-runtime/check-pools/check-sql --root ..` | `0` | 0 violations each |

- **Outcome:** `PASS` (local) — all review findings fixed or recorded as accepted residual risk; CI run `53137773498` on `2d12e7d1` in progress.
- **Not proven by this round:** container tests (`Valkey`) locally BLOCKED (no Docker, `DEC-17`), verified in Linux CI.
- **Files touched:** `server/crates/platform/realtime/{src/{error,gateway,lib,ticket}.rs,tests/rt_01_07.rs}`, `docs/where_we_are/in_building/ums-realtime/{properties,Issues,execution_log}.md`, `docs/where_we_are/others/engineering_records/phase-pf/{parity-matrix,secret-handling}.md`.
- **Next action:** wait Linux CI Stage 3 on `2d12e7d1`, record evidence and parity.

---

## 2027-01-01 — PF-T18 green

- **Commit at start:** `7e06c8f8` (branch `pf-t18`, tree clean)
- **Goal:** implement ES256 ticket signing/verification, single-use `SET NX` through `ums-cache`, the axum WS gateway with close codes `4001`/`4003`, 25 s ping, injected clock and the `identity.tokens_revoked` subscription.
- **Commands run:**

  | Command | Exit | Observed |
  |---|---|---|
  | `cargo test -p ums-realtime --lib` | `0` | 4 passed (`ticket::tests::*`: round trip/expiry/30 s lifetime, alg none/HS256/jku/x5u/wrong kid/tampered, channel authorization, TTL) |
  | `cargo test -p ums-realtime --test rt_01_07 rt_06` | `0` | `rt_06_operational_run_without_database_variables` 1 passed (no DB vars, no DB dependency, gateway serves a ticket) |
  | `cargo test -p ums-realtime --test rt_01_07 cfg_06` | `0` | `cfg_06_realtime_key_types_zeroize_on_drop` 1 passed |
  | `cargo test -p ums-realtime --no-run` | `0` | `rt_01_07` container tests compile; not run locally (no Docker, `DEC-17`) |
  | `cargo clippy -p ums-realtime --all-targets --offline -- -D warnings` | `0` | zero warnings |
  | `cargo fmt --all -- --check` | `0` | clean |
  | `cargo xtask check-arch/check-secrets/check-runtime/check-pools --root ..` | `0` | 0 violations each |

- **Outcome:** `PASS` (local) — implementation complete; container tests BLOCKED locally (no Docker) and verified in Linux CI (`DEC-17`); CI run `53068584077` on `536ce295` in progress.
- **Not proven by this round:** `RT-01..RT-05`, `RT-07`, `ATH-12.8` container tests (Valkey) BLOCKED locally; `RT-06` static `compose.rs` half BLOCKED on `PF-T19` (`ISSUE-REALTIME-01`).
- **Files touched:** `server/Cargo.toml`, `server/crates/platform/realtime/{Cargo.toml,src/*,tests/rt_01_07.rs}`, `docs/where_we_are/others/engineering_records/phase-pf/secret-handling.md`, `server/Cargo.lock`.
- **Next action:** wait Linux CI Stage 3 and record the evidence.

---

## 2027-01-01 — PF-T18 red

- **Commit at start:** `2499ae05` (branch `pf-t18`, tree clean)
- **Goal:** write `RT-01..RT-07`, `ATH-12.8` and `CFG-06` acceptance tests plus compiling stubs in `src/`.
- **Commands run:**

  | Command | Exit | Observed |
  |---|---|---|
  | `cargo test -p ums-realtime --no-run` | `0` | stubs and `tests/rt_01_07.rs` compile |
  | `cargo test -p ums-realtime --test rt_01_07 rt_06` | `101` (FAILED as intended) | `rt_06` failed at `TicketKey::from_secret: NotImplemented("TicketKey::from_secret")` |
  | `cargo test -p ums-realtime --test rt_01_07 cfg_06` | `0` | compile-time `ZeroizeOnDrop` bound passed (it is a compile-time assertion) |
  | `cargo clippy -p ums-realtime --all-targets -- -D warnings`; `cargo fmt --all -- --check` | `0` | clean |

- **Outcome:** `PASS` (red observed locally) — no red CI run exists: the branch was pushed before the PR was opened (`ISSUE-REALTIME-05`).
- **Not proven by this round:** no container test was executed locally (no Docker); red failure was observed on `rt_06` and unit stubs only.
- **Files touched:** `server/Cargo.toml`, `server/Cargo.lock`, `server/crates/platform/realtime/{Cargo.toml,src/{lib,error,ticket,gateway}.rs,tests/rt_01_07.rs}`, `docs/where_we_are/others/engineering_records/phase-pf/secret-handling.md`.
- **Next action:** green implementation.

---

## 2027-01-01 — PF-T18 claim

- **Commit at start:** `a7e13646` (branch `pf-t18`, tree clean; worktree from `origin/main`)
- **Goal:** claim `ums-realtime` component records for `PF-T18` before writing code.
- **Commands run:**

  | Command | Exit | Observed |
  |---|---|---|
  | `git worktree add ..\UCS-Project-t18 -b pf-t18 origin/main` | `0` | worktree created at `a7e13646` |

- **Outcome:** `PASS` — four component records created under `docs/where_we_are/in_building/ums-realtime/` with `Status: active`.
- **Not proven by this round:** no code or test exists yet.
- **Files touched:** `docs/where_we_are/in_building/ums-realtime/{properties,Issues,execution_log,edit_log}.md`
- **Next action:** red commit with `tests/rt_01_07.rs` and compiling stubs in `server/crates/platform/realtime/src/`.

---

## 2027-01-01 — PF-T18 acceptance and component end

- **Commit at start:** `030bde36` (branch `pf-t18`; working tree clean)
- **Goal:** complete the component-acceptance checklist and declare the component end by merging `pf-t18` into `main`, per explicit owner instruction of 2027-01-01.
- **Acceptance checklist (`docs/how_to_build/policies/component-acceptance.md`):**
  - Criteria quoted from plan §5.13/§5.16/§5.4 and `PF-T18` card in `properties.md`; each criterion carries command, result, date and commit in this log and `pf-evidence.jsonl`.
  - Evidence run on the accepted code (`4619c08a`, carried unchanged into `030bde36`): CI run `53140048823` and final-head run `53142375492` success; Stage 3 `rt_01_07` 9 passed; local 9 passed with Docker/Valkey + 4 unit tests; clippy/fmt and `check-arch/check-secrets/check-runtime/check-pools/check-sql` 0 violations.
  - `Issues.md` has no open issue contradicting an accepted criterion; `ISSUE-REALTIME-01` (`compose.rs` static check) is a named `PF-T19` follow-up outside accepted criteria (same pattern as `PF-T16` `ISSUE-KRN-03`), `ISSUE-REALTIME-03` informational, `ISSUE-REALTIME-05` red-CI disclosure.
  - Lane/status updated (`what_is_built`, `accepted`) and the whole folder moved with `git mv` (four records, no copy left in `in_building/`).
- **Outcome:** `PASS` — component accepted; `EV-PF-T18-004` appended; PR #2 merged into `main` (component-end declaration).
- **Not proven by this round:** `RT-06` `compose.rs` static check remains `PF-T19` (`ISSUE-REALTIME-01`); no `K-10`/`K-11` parity row applies (`ISSUE-REALTIME-03`).
- **Files touched:** folder move `docs/where_we_are/in_building/ums-realtime/` -> `docs/where_we_are/what_is_built/rising_up/phase-pf-platform-foundations/ums-realtime/`; `properties.md` acceptance record; `execution_log.md`; `pf-evidence.jsonl` (`EV-PF-T18-004`).
- **Next action:** `PF-T19` composes the `realtime` role and adds the `compose.rs` static assertion; close `ISSUE-REALTIME-01`.
