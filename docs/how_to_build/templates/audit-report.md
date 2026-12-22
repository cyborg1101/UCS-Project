# <Scope> audit — YYYY-MM-DD

> **Class:** Template (reference) · **Obligation:** Required fields are mandatory; guidance in *italics* is
> non-normative and deleted when copied. **Canonical rules:** `docs/how_to_build/policies/documentation-handling.md`, `docs/how_to_build/workflows/issue-handling.md`, `docs/how_to_build/standards/evidence-standard.md` and `docs/how_to_build/standards/terminology.md`.

> **Template.** Copy to `where_we_are/others/audits/<scope>-audit-YYYY-MM-DD.md`. Delete guidance in *italics*.
>
> An audit is a **dated, immutable** record of independent findings. It is never rewritten to match a
> later state. When a later reconciliation changes a status, add a dated follow-up or update the
> tracker — do not edit the findings below.

| Field | Value |
|---|---|
| Date | YYYY-MM-DD |
| Scope | <what was reviewed, with exact paths/IDs> |
| Reviewed commit | `<hash>` |
| Reviewer | <role> |
| Method | <read-only inspection / commands run / both> |

## 1. What was examined

*Exact paths, sections, commands. A finding is only as good as its evidence trail.*

## 2. Findings

| # | Finding | Severity | Evidence (`path:line` or command → output) | Recommended action |
|---|---|---|---|---|

## 3. What was **not** verified

*Explicitly list what this audit could not check, and why. "Not verified" is a finding about the
audit, not a pass for the code.*

## 4. Follow-ups handed to the tracker

| Finding | Issue ID | Tracker row |
|---|---|---|
