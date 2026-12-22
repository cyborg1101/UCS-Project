# <ComponentID> — Edit log

> **Class:** Template (reference) · **Obligation:** Required fields are mandatory; guidance in *italics* is
> non-normative and deleted when copied. **Canonical rules:** `docs/how_to_build/policies/component-records.md`, `docs/how_to_build/standards/evidence-standard.md` and `docs/how_to_build/standards/terminology.md`.

> **Template.** Copy to `<component-id>/edit_log.md`. Delete guidance in *italics*.
>
> Records **meaningful changes made after the component was accepted** (or after its recorded
> baseline). Git diff remains the detailed change history; this log records intent, rationale and
> verification. A change made *before* acceptance belongs in `execution_log.md`, not here.

| Date | Change | Rationale | Behaviour affected | Verification | Commit / PR |
|---|---|---|---|---|---|
| YYYY-MM-DD | <what changed> | <why, linked to an issue or decision> | <user-visible or contract impact, or "none"> | `<command>` → PASS | `<hash>` |

## Rules

- One row per meaningful change; group a commit that changes several things only if they share a
  rationale.
- "Behaviour affected: none" is a claim that must be true — say which check shows it.
- A change that moves the component out of its acceptance criteria is a re-open, not an edit: record
  it in `Issues.md` and the Master Tracker as well.
