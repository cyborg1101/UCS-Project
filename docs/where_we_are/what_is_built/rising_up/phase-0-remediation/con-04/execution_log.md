# CON-04 — Execution log

**Newest summary at the top; chronology underneath.** Earlier entries are not rewritten; a later
entry corrects one that was wrong, and says so.

## Status summary

| Date | Summary | Evidence | Next action |
|---|---|---|---|
| 2026-12-06 | `xtask gen` accepted, 7 artefacts match | `cargo xtask gen` → PASS (`a866419`) | — accepted |

---

## 2026-12-06 — Generation and drift check (CON-04)

- **Commit:** `a866419` (`feat(xtask): CON-04 generate the Rust and OpenAPI snapshots and check them`)
- **Observed:**

  | Command | Exit | Observed |
  |---|---|---|
  | `cargo xtask gen` | 0 | PASS — 7 artefacts match |
  | `cargo xtask check-contracts` | 0 | PASS — 0 violations, 8 envelope fields, 16 producers |

- **Outcome:** `PASS`.
- **Not proven:** that the snapshots are *correct* contracts — only that they match their source. Contract
  correctness is CON-02 + DEC-09 (still open for owner confirmation).
- **Next action:** none for CON-04.
