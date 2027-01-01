# ums-server — Execution log

> **Class:** Record · **Canonical rules:** `docs/how_to_build/policies/component-records.md`,
> `docs/how_to_build/standards/evidence-standard.md`.

Newest summary on top; chronology underneath. An earlier entry's observed result is never rewritten.

## Status summary (newest first)

| Date | Summary | Evidence | Next action |
|---|---|---|---|
| 2027-01-01 | `PF-T17` green: the nine §5.14 layers, `ums-config` middleware group, codes `KERNEL-001..005`; `KRN-04/05/06/08`, `IDM-07` PASS locally; `KRN-07` BLOCKED (no Docker) | `cargo test -p ums-server --test krn_middleware` → 9 passed; `cargo test -p ums-config -p ums-server --lib` → 6 + 13 passed; gates PASS | reviews, push, Linux CI for `KRN-07` |
| 2027-01-01 | `PF-T17` red: `KRN-04..08` and `IDM-07` tests plus the stack API and stubs | `cargo test -p ums-server` → the acceptance tests fail against the stub | green: the nine §5.14 layers |

---

## 2027-01-01 — PF-T17 green (middleware and concurrency quota)

- **Commit at start:** `1317a07f` (branch `pf-t17`; the owner decisions `DEC-PF-18..21` and the
  `KERNEL-001..005` codes landed in the parent commit `9a8ef8c8`, recorded by the owner)
- **Goal:** implement the nine §5.14 layers over the red tests, align the route groups, timeout and error codes
  with `DEC-PF-18..21`/`DEC-PF-19`, and run the gates.
- **Commands run:**

  | Command | Exit | Observed |
  |---|---|---|
  | `cargo test -p ums-config -p ums-server --lib --offline` | `0` | 6 passed (`ums-config`), 13 passed (`ums-server`) |
  | `cargo test -p ums-server --test krn_middleware --offline` | `0` | 9 passed in 0.61 s: `KRN-04`, `KRN-05`, `KRN-06`, `KRN-08`, `IDM-07`, correlation, tenant, Nonce challenge, timeout |
  | `cargo test -p ums-server --no-run --offline` | `0` | `tests/krn_07_s09.rs` compiles (container test, not run here) |
  | `cargo test -p ums-config --offline` | `101` | `tests/cfg.rs`: 5 passed, 2 failed — `cfg_03` and `cfg_05` are OpenBao container tests (no Docker); not touched by this round |
  | `cargo clippy -p ums-config -p ums-server --all-targets --offline -- -D warnings` | `0` | zero warnings |
  | `cargo fmt --all -- --check` | `0` | clean |
  | `cargo xtask check-arch/check-sql/check-pools/check-secrets/check-contracts/check-trace --root ..` | `0` | PASS, 0 violations |
  | `cargo xtask check-doc --root ..` | `0` | PASS (3 waived `DOC-UNDEFINED-ID` SP rows, pre-existing) |
  | `cargo xtask check-runtime --root ..` | `0` | PASS, 0 violations |
  | `cargo test -p ums-server --test krn_middleware --offline` at red `1317a07f` (re-observed with the green work stashed) | `101` | RED is genuine: 8 of 9 tests FAILED; `krn_04_257th_non_exam_request_gets_503_while_an_exam_route_is_still_served` ran > 60 s without finishing (the stub stack never applies the quota layer, so the held requests park) and was stopped |

- **Outcome:** `PASS` for `KRN-04`, `KRN-05`, `KRN-06`, `KRN-08`, `IDM-07` and the layering/tenant/timeout/Nonce
  behaviours; `KRN-07` is **BLOCKED** on this host (no Docker, `DEC-17`) and must be proven by Linux CI.
- **Not proven by this round:** the `KRN-07` container assertions; the wiring of the stack into a listening
  `api` role (`PF-T19`, ISSUE-PF17-05); the idempotency replay path (ISSUE-PF17-06); the `/sync/v1` rate-limit
  exemption (ISSUE-PF17-07); an independent review (pending).
- **Files touched:** `server/bin/ums-server/src/middleware/*` (11 modules),
  `server/bin/ums-server/tests/krn_middleware.rs` and `common/mod.rs`,
  `server/crates/platform/config/src/{middleware.rs,routes.rs,settings.rs,lib.rs}`,
  `server/crates/platform/config/tests/cfg.rs`, `docs/where_we_are/in_building/ums-server/*`,
  `docs/where_we_are/others/engineering_records/phase-pf/parity-matrix.md` (PF-T17 note),
  `docs/where_we_are/others/engineering_records/phase-pf/pf-evidence.jsonl` (`EV-PF-T17-001`).
- **Next action:** code review + security review, push, Linux CI for `KRN-07`.

---

## 2027-01-01 — PF-T17 red (middleware and concurrency quota)

- **Commit at start:** `a7e13646` (branch `pf-t17`, tree clean; worktree from `origin/main`)
- **Goal:** claim `ums-server`, write the failing acceptance tests for `KRN-04..08` and `IDM-07`, and the public
  API of the §5.14 middleware stack with stubs that prove nothing yet.
- **Commands run:**

  | Command | Exit | Observed |
  |---|---|---|
  | `cargo check -p ums-server --all-targets --offline` | `0` | lib + tests compile; `axum`/`tower`/`futures-util`/`tokio` resolve from the lock |
  | `cargo test -p ums-server --offline` | `101` | red: the acceptance tests and the unit tests fail against the stub stack |

- **Outcome:** `PASS` (red committed) — the tests exist and fail for the expected reason.
- **Not proven by this round:** the behaviour of every layer; the `KRN-07` container test cannot run on this host
  (no Docker, `DEC-17`) and is BLOCKED locally until CI.
- **Files touched:** `server/bin/ums-server/src/lib.rs` (new), `server/bin/ums-server/src/main.rs`,
  `server/bin/ums-server/src/middleware/*`, `server/bin/ums-server/tests/*`,
  `server/crates/platform/config/src/routes.rs` (new), `server/crates/platform/config/src/lib.rs`,
  `server/bin/ums-server/Cargo.toml`.
- **Next action:** implement the nine layers in the §5.14 order.
