# DB-01 — Execution log

**Newest summary at the top; chronology underneath.** Earlier entries are not rewritten; a later
entry corrects one that was wrong, and says so.

## Status summary

| Date | Summary | Evidence | Next action |
|---|---|---|---|
| 2026-12-06 | Role/policy inventory complete, every difference classified | `db-01-role-inventory.md` | — accepted |

---

## 2026-12-06 — Role and policy inventory (M4)

- **Commit:** `1a53435` (`feat(db): M4 — rebuild the migration chain in the ADR-38 layout (DB-01..04, DB-08)`)
- **Comparison basis:** the frozen baseline (`BAS-04`) and the live catalogue of the legacy `ucs` database.
- **Observed:**

  | Measurement | Value |
  |---|---|
  | Legacy non-system roles | 11 (baseline `roles.txt` and live catalogue agree exactly) |
  | Differences classified | F-01..F-05, each attributed to a decision |

- **Outcome:** `PASS` — no unexplained difference.
- **Not proven:** that the *new* chain matches the classification; that is DB-05/DB-06.
- **Next action:** DB-03 rebuild (done in the same milestone).
