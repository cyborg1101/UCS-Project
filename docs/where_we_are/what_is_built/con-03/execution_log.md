# CON-03 — Execution log

**Newest summary at the top; chronology underneath.** Earlier entries are not rewritten; a later
entry corrects one that was wrong, and says so.

## Status summary

| Date | Summary | Evidence | Next action |
|---|---|---|---|
| 2026-12-06 | Vectors + Rust runner accepted; 41 cases, 0 failed | `cargo xtask vectors` → PASS (`f3abfbe`) | — accepted |
| 2026-12-06 | M5 exit audit records the result and the Dart gap | `m5-exit-audit.md` §5 | Dart leg stays open |

---

## 2026-12-06 — Vectors and runner (CON-03)

- **Commit:** `f3abfbe` (`feat(contracts): CON-03 test vectors and a Rust runner (xtask vectors, exit 50)`)
- **Observed (recorded in `m5-exit-audit.md` §6):**

  | Command | Exit | Observed |
  |---|---|---|
  | `cargo xtask vectors` | 0 | PASS — 4 implemented, 41 cases, 0 failed |
  | `cargo test --workspace` | 0 | 50 passed, 0 failed |

- **Outcome:** `PASS` for the Rust leg and the vector family.
- **Not proven:** the TypeScript and Dart legs of the same vectors. The M5 audit records the Dart leg as
  `NOT VERIFIED` and sets the future gate verbatim.
- **Next action:** none for CON-03; CON-01's Dart leg remains open (see `Issues_tree.md`, declared gaps).
