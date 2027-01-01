# ums-realtime — Execution log

## Status summary (newest first)

| Date | Summary | Evidence | Next action |
|---|---|---|---|
| 2027-01-01 | `PF-T18` green `536ce295`: ES256 tickets, `SET NX`, axum WS gateway, close codes, ping, injected clock, `identity.tokens_revoked`; local unit 4 passed, `rt_06` + `cfg_06` passed, clippy/fmt/gates 0 violations; container tests BLOCKED locally (no Docker, `DEC-17`), Linux CI run `53068584077` in progress | `cargo test -p ums-realtime --lib`; `cargo test -p ums-realtime --test rt_01_07 rt_06`; `cargo clippy -p ums-realtime --all-targets -- -D warnings`; `cargo xtask check-arch/check-secrets/check-runtime/check-pools --root ..` | wait CI Stage 3, record EV-PF-T18-002, reviews |
| 2027-01-01 | `PF-T18` red `7e06c8f8`: `tests/rt_01_07.rs` (`RT-01..07`, `ATH-12.8`, `CFG-06`) and compiling stubs (`error.rs`, `ticket.rs`, `gateway.rs`); local red observed: `rt_06` FAILED with `NotImplemented("TicketKey::from_secret")`, `cfg_06` passed, all test binaries compile | `cargo test -p ums-realtime --no-run`; `cargo test -p ums-realtime --test rt_01_07 rt_06` (FAILED as intended) | green implementation |
| 2027-01-01 | `PF-T18` claimed: component records created in `in_building/` (`Status: active`, starting commit `a7e13646`) | `git worktree add ..\UCS-Project-t18 -b pf-t18 origin/main` | red tests `RT-01..07` + `ATH-12.8` and compiling stubs |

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
