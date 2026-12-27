# ums-authn — Execution log

**Newest summary at the top; chronology underneath.** Earlier entries are not rewritten.

## Status summary

| Date | Summary | Evidence | Next action |
|---|---|---|---|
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
