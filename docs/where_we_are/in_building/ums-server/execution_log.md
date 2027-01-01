# ums-server — Execution log

> **Class:** Record · **Canonical rules:** `docs/how_to_build/policies/component-records.md`,
> `docs/how_to_build/standards/evidence-standard.md`.

Newest summary on top; chronology underneath. An earlier entry's observed result is never rewritten.

## Status summary (newest first)

| Date | Summary | Evidence | Next action |
|---|---|---|---|
| 2027-01-01 | `PF-T17` red: `KRN-04..08` and `IDM-07` tests plus the stack API and stubs | `cargo test -p ums-server` → the acceptance tests fail against the stub | green: the nine §5.14 layers |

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
