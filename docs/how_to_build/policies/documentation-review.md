# Checklist — documentation review

> **Class:** Policy (explanation + gate) · **Obligation:** Mixed — **MUST** = mandatory, **SHOULD** = recommended.
> This checklist is a gate: every box **MUST** hold before a documentation change is accepted.
> **Canonical owner:** `docs/how_to_build/policies/documentation-review.md` (review gate). The procedure is
> `docs/how_to_build/workflows/documentation-change.md`; the reasoning is
> `docs/how_to_build/policies/documentation-handling.md`; evidence recording is
> `docs/how_to_build/standards/evidence-standard.md`.

Operated by a human on a change to `docs/`. It is a manual review: there is deliberately no
documentation-validation CI check.

## Placement

- [ ] Every new or moved file sits in the domain that owns its purpose:
      definition/plan → `docs/what_to_build/`; reusable method → `docs/how_to_build/`; state/evidence →
      `docs/where_we_are/`.
- [ ] No duplicate canonical copy exists; the change did not create a second home for an existing doc.
- [ ] `docs/` still has exactly three directories plus `README.md` and `traceability.json`.
- [ ] Files kept their established names so historical references still resolve.

## Status honesty

- [ ] No document's approval/implementation status changed as a side effect of a move or a README.
- [ ] A README does not claim a document is approved unless the document says so.
- [ ] Drafts are still drafts; superseded documents are labelled, not deleted.
- [ ] Evidence claims carry command + result + date + commit (`docs/how_to_build/standards/evidence-standard.md`).

## References

- [ ] Old paths were searched for and updated where they were active references.
- [ ] Old paths inside **historical** records were left intact (they describe what was true then) or
      got a relocation note — never a rewritten conclusion.
- [ ] `docs/traceability.json` is still at its consumer path, or its consumers were updated too.
- [ ] `AGENTS.md`, `.opencode/context/`, agent/skill references and root `README.md` point at the
      new paths.
- [ ] Any gate or CI step that resolves a `docs/` path was checked and, if needed, updated.

## History

- [ ] A migration report records every move, rename, merge and deletion, with SHA-256 for deletions
      (`docs/how_to_build/templates/migration-report.md`).
- [ ] Deletions are limited to byte-identical duplicates or proven-redundant artifacts.
- [ ] No audit, decision log, execution log, tracker or baseline artifact was deleted.
