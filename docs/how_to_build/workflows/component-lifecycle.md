# Workflow — component lifecycle

> **Class:** Workflow (how-to) · **Obligation:** Mandatory unless a step is marked *Recommended*.
> **Canonical owner:** `docs/how_to_build/workflows/component-lifecycle.md` (procedure). The four records are
> defined in `docs/how_to_build/policies/component-records.md`; the gate is
> `docs/how_to_build/policies/component-acceptance.md`; lane and state names are in
> `docs/how_to_build/standards/terminology.md`.

**Inputs:** a tracked plan component; its record folder with the four records (`properties.md`, `execution_log.md`,
`Issues.md`, `edit_log.md`); the owning plan's verbatim acceptance criteria; evidence at the commit being accepted.

**Outputs:** the component either stays in `in_building/` with a recorded state, or is accepted and its whole folder is
moved to `what_is_built/`, with the Master Tracker rows closed on the same evidence.

**Done when:** exactly one lane holds the component, `properties.md` matches it, every acceptance criterion has
evidence at the recorded commit (or is labelled `NOT RUN`/`BLOCKED`), and the tracker/`Issues_tree.md` reflect the
result.

A tracked plan component occupies **exactly one** status lane at a time.

```text
                    create from template
   (not tracked) ─────────────────────────▶  docs/where_we_are/in_building/<component>/
                                                         │  active / blocked / awaiting-acceptance
                                                         │  (all three are the SAME lane)
                                                         │
                             acceptance checklist passed ▼
                                    docs/where_we_are/what_is_built/<component>/
                                                         │
                                           meaningful change after acceptance
                                                         ▼
                                              edit_log.md entry
                                    (+ re-open if acceptance criteria are broken)
```

## Creating

Create a record only for a component that is **actually being tracked** — accepted, or active now. You **MUST NOT**
create empty folders for every theoretical component in the plan. A new folder **MUST** contain all four records from
`docs/how_to_build/policies/component-records.md`, instantiated from `docs/how_to_build/templates/component-*.md`.

## While in_building

- `properties.md` status: `active`, `blocked`, or `awaiting-acceptance`.
- "Blocked" and "on hold" are **metadata**, not a third folder. There is no `blocked/` lane.
- `execution_log.md` gains a dated entry per working round.
- Unresolved issues are referenced in `Issues.md` and indexed in
  `docs/where_we_are/remediation/Issues_tree.md` (`docs/how_to_build/workflows/issue-handling.md`).

## Transition to what_is_built

1. Run `docs/how_to_build/policies/component-acceptance.md` to completion.
2. Set `properties.md` lane to `what_is_built`, status `accepted`, and record who ran the checklist (owner signature
   per component is **not** required — owner decision 2026-12-20,
   `docs/where_we_are/others/decisions/component-acceptance-2026-12-20.md`).
3. **Move the whole folder** with `git mv` (all four records and any `reports/` subfolder). Do not copy.
4. Remove the component's resolved blockers from
   `docs/where_we_are/remediation/Issues_tree.md`.
5. Close the corresponding Master Tracker rows **in the tracker**, with the same evidence
   (`docs/how_to_build/policies/issue-closure.md`).

An agent or contributor may carry out all five steps once the checklist holds on recorded evidence. Owner sign-off
remains necessary only where the acceptance itself depends on an owner decision (scope, architecture, a gate, or
accepting a gap as superseded/carried forward).

## After acceptance

- Every meaningful change gets an `edit_log.md` row (date, change, rationale, behaviour impact, verification, commit).
- A change that breaks an acceptance criterion is a **re-open**: move the whole folder back to
  `docs/where_we_are/in_building/` with `git mv`, record the issue in `Issues.md`, and open a Master Tracker row. It
  is not an "edit".
- A folder **MUST NOT** exist in both lanes to represent "mostly done".
