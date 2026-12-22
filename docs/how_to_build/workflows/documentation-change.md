# Workflow — documentation change

> **Class:** Workflow (how-to) · **Obligation:** Mandatory unless a step is marked *Recommended*.
> **Canonical owner:** `docs/how_to_build/workflows/documentation-change.md`. The reasoning is in
> `docs/how_to_build/policies/documentation-handling.md`; the review gate is
> `docs/how_to_build/policies/documentation-review.md`; the migration record template is
> `docs/how_to_build/templates/migration-report.md`; naming rules are in
> `docs/how_to_build/standards/naming-conventions.md`.

**Inputs:** the document(s) to add, move, merge or retire; the current `docs/` tree; a search of active references
to the old paths.

**Outputs:** the document in its single correct domain with history preserved (`git mv`); active references updated;
a migration report recording every move, rename, merge and deletion (with SHA-256 for deletions).

**Done when:** `docs/how_to_build/policies/documentation-review.md` passes as a manual review, the migration report is
recorded, and no duplicate canonical copy or broken active reference remains.

Use this when adding, moving, merging or retiring a document in `docs/`. It is the procedure the 2026-12-10
restructuring itself followed.

## 1. Decide the domain

| The document is… | Domain |
|---|---|
| A requirement, architecture, scope decision or plan | `docs/what_to_build/` |
| A reusable workflow, template, standard, policy or gate | `docs/how_to_build/` |
| Status, an execution record, evidence, an audit or a decision record | `docs/where_we_are/` |

If it could be two, ask which question it answers when someone searches for it. A plan *about fixing the current
state* is still a plan; its execution record is separate.

## 2. Search before you move

```bash
grep -rn --exclude-dir=.git --exclude-dir=node_modules "old/path" .
```

Record every active reference you will need to update. A reference inside a **historical** record that describes what
was true at that time stays as-is (optionally with a relocation note).

## 3. Move with history

Use `git mv` so the file's history follows it. Do not copy-then-delete: that loses rename detection.

## 4. Keep the invariants

- `docs/` immediate children are exactly `{what_to_build, how_to_build, where_we_are}` plus `README.md` and
  `traceability.json`.
- One canonical copy per document; no duplicates by subject.
- Established authoritative filenames do not change.
- A move never changes a document's status (a draft stays a draft).

## 5. Deletion policy

Delete **only**:

- byte-identical duplicates (record both paths and SHA-256),
- empty legacy directories after a verified migration,
- artifacts proven redundant after their unique content, references and provenance are preserved.

Never delete on grounds of age, overlap, supersession or inconvenient placement. Superseded documents are **labelled
historical**, not erased.

## 6. Update references

Root `README.md`, `AGENTS.md`, `.opencode/context/*`, agent/skill files, gates/CI/CODEOWNERS that resolve a `docs/`
path, and the code constants that read a docs file. Run the references search from step 2 again afterwards.

## 7. Record the migration

Produce a migration report from `docs/how_to_build/templates/migration-report.md` under
`docs/where_we_are/others/engineering_records/reorganizations/`, listing every move, rename, merge, deletion (with
SHA-256) and unresolved owner decision.

## 8. Verify

Run `docs/how_to_build/policies/documentation-review.md`. This is a manual review; there is no doc-validation CI gate,
and none is to be added.
