# ums-server — Edit log

> **Class:** Record · **Canonical rules:** `docs/how_to_build/policies/component-records.md`.

Records **meaningful changes made after the component was accepted** (or after its recorded baseline). The
component is in `in_building` and has no accepted baseline yet: every change of this round is recorded in
`execution_log.md`, not here.

| Date | Change | Rationale | Behaviour affected | Verification | Commit / PR |
|---|---|---|---|---|---|
| — | — | — | — | — | — |

## Rules

- One row per meaningful change; group a commit that changes several things only if they share a rationale.
- "Behaviour affected: none" is a claim that must be true — say which check shows it.
- A change that moves the component out of its acceptance criteria is a re-open, not an edit: record it in
  `Issues.md` and the Master Tracker as well.
