# <Migration> report — YYYY-MM-DD

> **Class:** Template (reference) · **Obligation:** Required fields are mandatory; guidance in *italics* is
> non-normative and deleted when copied. **Canonical rules:** `docs/how_to_build/workflows/documentation-change.md`, `docs/how_to_build/policies/documentation-handling.md` and `docs/how_to_build/standards/naming-conventions.md`.

> **Template.** Copy to `where_we_are/others/engineering_records/reorganizations/<name>.md`.
>
> Records every move, rename, merge, deletion and unresolved decision of a documentation or data
> migration, so that a reader can reconstruct exactly what existed before and where it went.

| Field | Value |
|---|---|
| Date | YYYY-MM-DD |
| Baseline commit | `<hash>` (branch, tree state) |
| Final commit | `<hash>` |
| Scope | <what was migrated — docs only / data only> |
| Authorisation | <plan / owner decision / instruction> |

## 1. Before → after tree

## 2. Moves and renames

| From | To |
|---|---|

## 3. Merges (content combined)

| Sources | Into | What was kept, what was dropped, why |
|---|---|---|---|

## 4. Deletions (each justified and hashed)

| Path | SHA-256 | Identical to | Reason | Reference scan |
|---|---|---|---|---|

## 5. Reference updates

| File | Change |
|---|---|

## 6. Unresolved owner decisions

| # | Question | Why deferred | Blocking? |
|---|---|---|---|

## 7. Verification

| Check | Result |
|---|---|
