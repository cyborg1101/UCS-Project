# DB-05 — Execution log

**Newest summary at the top; chronology underneath.** Earlier entries are not rewritten; a later
entry corrects one that was wrong, and says so.

## Status summary

| Date | Summary | Evidence | Next action |
|---|---|---|---|
| 2026-12-06 | Parity report complete as a classified diff, zero unexplained | `67a7a27`, `db/tests/parity-catalogue.sql` | — accepted |

---

## 2026-12-06 — Classified parity report (EC-16)

- **Commit:** `67a7a27` (`docs(db): DB-05 — classified catalogue parity report (EC-16)`)
- **Goal:** compare the rebuilt chain's catalogue against the frozen snapshot and classify every difference.
- **Observed:**

  | Check | Result |
  |---|---|
  | `db/tests/parity-catalogue.sql` | catalogue generated for `diff -u` against the baseline |
  | Report | every difference listed and attributed; **zero unexplained** |

- **Outcome:** `PASS` — EC-16 met *in the plan's own precise sense* (zero unexplained difference), and
  explicitly **not** as "identical output".
- **Not proven:** forward compatibility with a previous-release database — that is DB-07, whose recorded
  result is a documented incompatibility, not a failure.
- **Next action:** none for DB-05.
