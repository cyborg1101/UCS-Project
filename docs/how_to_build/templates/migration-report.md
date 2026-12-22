# <Migration> report — YYYY-MM-DD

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
