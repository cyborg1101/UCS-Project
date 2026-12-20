# Workflow — component lifecycle

A tracked plan component occupies **exactly one** status lane at a time.

```text
                    create from template
   (not tracked) ─────────────────────────▶  where_we_are/in_building/<component>/
                                                        │  active / blocked / awaiting-acceptance
                                                        │  (all three are the SAME lane)
                                                        │
                            acceptance checklist passed ▼
                                              where_we_are/what_is_built/<component>/
                                                        │
                                          meaningful change after acceptance
                                                        ▼
                                              edit_log.md entry
                                    (+ re-open if acceptance criteria are broken)
```

## Creating

Create a record only for a component that is **actually being tracked** — accepted, or active now.
Do not create empty folders for every theoretical component in the plan.

## While in_building

- `properties.md` status: `active`, `blocked`, or `awaiting-acceptance`.
- "Blocked" and "on hold" are **metadata**, not a third folder. There is no `blocked/` lane.
- `execution_log.md` gains a dated entry per working round.
- Unresolved issues are referenced in `Issues.md` and indexed in `where_we_are/remediation/Issues_tree.md`.

## Transition to what_is_built

1. Run `how_to_build/policies/component-acceptance.md` to completion.
2. Set `properties.md` lane to `what_is_built`, status `accepted`, and record who ran the checklist
   (owner signature per component is **not** required — owner decision 2026-12-20).
3. **Move the whole folder** (`git mv`). Do not copy.
4. Remove the component's resolved blockers from `where_we_are/remediation/Issues_tree.md`.
5. Close the corresponding Master Tracker rows **in the tracker**, with the same evidence.

An agent or contributor may carry out all five steps once the checklist holds on recorded evidence.
Owner sign-off remains necessary only where the acceptance itself depends on an owner decision
(scope, architecture, a gate, or accepting a gap as superseded/carried forward).

## After acceptance

- Every meaningful change gets an `edit_log.md` row (date, change, rationale, behaviour impact,
  verification, commit).
- A change that breaks an acceptance criterion is a **re-open**: move the folder back to
  `in_building/`, record the issue in `Issues.md`, and open a tracker row. It is not an "edit".
- Never keep a folder in both lanes to represent "mostly done".
