# Guideline — documentation handling

The reasoning behind `docs/`'s shape, so a future change does not reintroduce what the 2026-12-10
restructuring removed.

## The three domains exist because three questions were being confused

Before, `docs/` was organised by **project phase area** (`BRD Document/`, `SAD Document/`,
`Implementation Plan/`, `architecture/`, `engineering/`, `remediation/`, `adr/`, `runbooks/`). That
mixed three different things in every folder, so a reader could not tell a requirement from a report
from a status.

After, every document answers exactly one of:

| Domain | Question |
|---|---|
| `what_to_build/` | What must we build, and in what order? |
| `how_to_build/` | How do we do the work the same way every time? |
| `where_we_are/` | Where are we, and what proves it? |

## Canonical-home rule

Every retained document has exactly one home. If two documents cover the same subject, one is canonical
and the other is either a dated historical record (labelled) or a duplicate to be reconciled — never a
second live copy.

## Placement is not approval

A document's folder says what **kind** it is, never its status. The status is read from the document's
own control block:

- `SAD_v3.2.md` is *Approved* (Version 3.2, Approved) and sits at the top of `SAD/`.
- `SAD_v2-1.md` is *superseded* although it is a complete architecture document — it sits in
  `historical/` and is labelled, not deleted.
- A plan in `what_to_build/` is not proof its components are built.

This is why no README in this tree says "approved" unless the document says so.

## Historical records are preserved, not rewritten

Superseded documents, audits, decision logs, execution logs and baselines are **historical evidence**.
They may reference old paths and old conclusions. That is correct: they record what was true then.

Two operations are forbidden on a historical record:

1. Rewriting its conclusion to match the present.
2. Deleting it because it is out of date.

A later reconciliation is a **new dated record**, or an update to the tracker — never an edit to the
history.

## Status lanes

A tracked component is in `in_building/` **or** `what_is_built/`, never both and never a third
"blocked" folder. Blocked is a field in `properties.md`. The four record files and their semantics are
defined in `../templates/component-*.md` and enforced by `../workflows/component-lifecycle.md`.

## Duplicate policy

| Situation | Action |
|---|---|
| Byte-identical duplicates | Keep one canonical (prefer the richer format unless provenance says otherwise); record both paths + SHA-256 |
| Same subject, different content | Keep both until an owner identifies canonical; do not delete by subject alone |
| Derived/older versions | Preserve as source/history with a provenance label |
| Empty legacy directories | Delete after verified migration |

## No documentation-validation automation

This tree deliberately has **no** doc link-checker, no CI validation of `docs/`. Adding one was an
explicit non-goal of the restructuring. `how_to_build/policies/` gates are applied manually (component
acceptance is evidence-based and needs no owner signature per component — owner decision 2026-12-20). The single
documentation gate in the repo (`cargo xtask check-doc`) checks the **SAD's internal consistency**, not
this tree's links, and belongs to the SAD.
