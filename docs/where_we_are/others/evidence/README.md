# `evidence/` — immutable evidence

| Path | Content | Why immutable |
|---|---|---|
| `phase-0/baseline/` | Frozen previous-release DB snapshot: `schema.sql`, `roles.txt`, `rls.txt`, `secdef.txt`, `sql-pre-move.sha256`, and `SHA256SUMS` | It is the *comparison basis* for DB-01/DB-05/DB-07. Editing it would invalidate every parity claim. |
| `handoff/UCS_Project_Handoff_Brief.md` | Dated architecture handoff brief produced for a subsequent System Design session | It records the context handed over at a point in time. |

## Rules

1. **Do not edit anything here.** Not to fix a path, not to "tidy" it. Baseline files are hash-pinned;
   a changed byte is a broken audit trail.
2. `SHA256SUMS` and `sql-pre-move.sha256` describe the files **as they were when frozen**. They
   reference the paths that were true then (phase0/baseline/ (historical path, kept literal)); those paths are
   historical. Do not rewrite the checksum file to match the new location — that would break the one
   property that makes it evidence.
3. New evidence goes in a **new dated subfolder**, not appended to an existing snapshot.
4. Analysis of this evidence belongs in `../engineering_records/`, never inside `evidence/`.
