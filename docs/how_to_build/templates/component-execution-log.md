# <ComponentID> — Execution log

> **Class:** Template (reference) · **Obligation:** Required fields are mandatory; guidance in *italics* is
> non-normative and deleted when copied. **Canonical rules:** `docs/how_to_build/policies/component-records.md`, `docs/how_to_build/standards/evidence-standard.md` and `docs/how_to_build/standards/terminology.md`.

> **Template.** Copy to `<component-id>/execution_log.md`. Delete guidance in *italics*.
> **Newest summary at the top; chronology underneath.** Append-only in spirit: do not rewrite an
> earlier entry's observed result. Correct it with a later entry that says what was wrong.

## Status summary (newest first)

| Date | Summary | Evidence | Next action |
|---|---|---|---|
| YYYY-MM-DD | <one line> | `<command>` / `<path>` | <next concrete step> |

---

## YYYY-MM-DD — <round / task title>

- **Commit at start:** `<hash>` (branch `<branch>`, tree `<clean|dirty: …>`)
- **Goal:** <what this round set out to do>
- **Commands run:**

  | Command | Exit | Observed |
  |---|---|---|
  | `<exact command>` | `0` | <what the output said> |

- **Outcome:** `PASS` / `FAIL` / `BLOCKED` / `NOT RUN` — <what is actually proven>
- **Not proven by this round:** <what remains unverified and why>
- **Files touched:** `<path>` …
- **Next action:** <one concrete task>
