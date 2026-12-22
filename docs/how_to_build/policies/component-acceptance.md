# Checklist — component acceptance (`in_building` → `what_is_built`)

> **Class:** Policy (explanation + gate) · **Obligation:** Mixed — **MUST** = mandatory, **SHOULD** = recommended.
> This checklist is a gate: every box **MUST** be true before the move.
> **Canonical owner:** `docs/how_to_build/policies/component-acceptance.md` (gate). The four records are defined in
> `docs/how_to_build/policies/component-records.md`; the procedure is
> `docs/how_to_build/workflows/component-lifecycle.md`; the review workflow is
> `docs/how_to_build/workflows/review-and-acceptance.md`; evidence recording is
> `docs/how_to_build/standards/evidence-standard.md`; labels and lane/state names are in
> `docs/how_to_build/standards/terminology.md`.

A component moves to `what_is_built/` only when **every** box below is true. A partial list is not "mostly accepted";
the component stays in `in_building/`.

**Owner signature per component is not required** (owner decision 2026-12-20,
`docs/where_we_are/others/decisions/component-acceptance-2026-12-20.md`). Acceptance is evidence-based: any
contributor or agent may complete this checklist and perform the move when the recorded evidence satisfies each
criterion. Owner sign-off is still required for decisions that belong to the owner — product scope, architecture/ADR
status, gates (`G0-EXIT`, `SIG-EP-*`) and decisions logs — and an unverified criterion (`NOT RUN` / `BLOCKED`) still
blocks acceptance.

## Acceptance criteria

- [ ] Every acceptance criterion in `properties.md` is quoted from the plan (not paraphrased).
- [ ] Each criterion is **checkable** — it names a command, a test or an observable result.
- [ ] Each criterion has evidence in `execution_log.md` with command, result, date and commit.
- [ ] No criterion is marked `PASS` on the strength of code inspection alone.

## Evidence

- [ ] The check was run **on the commit being accepted**, not on an earlier one.
- [ ] The evidence is reproducible: another person can run the same command and get the same result.
- [ ] If a gate is the evidence, it has been shown to fail on a planted violation for the expected reason (ENF-01
      rule; `docs/how_to_build/standards/evidence-standard.md`).
- [ ] Anything not run is labelled `NOT RUN` or `BLOCKED` with its reason.

## Records

The four component records and their required content are defined only in
`docs/how_to_build/policies/component-records.md`.

- [ ] All four records exist under their exact names: `properties.md`, `execution_log.md`, `Issues.md`, `edit_log.md`
      (never merged, never renamed).
- [ ] `properties.md` status is `accepted` and the lane field says `what_is_built`.
- [ ] `Issues.md` has no open issue that contradicts the acceptance criteria (open follow-ups are fine if they are
      outside the accepted criteria, and are named).
- [ ] The folder was **moved** with `git mv`, not copied — no copy remains in `in_building/`.

## Whole-tree invariants

- [ ] No other component with the same ID exists in another lane.
- [ ] `docs/where_we_are/remediation/Issues_tree.md` no longer lists this component's resolved blockers.
- [ ] Any Master Tracker rows this acceptance closes are closed **there**, with the same evidence
      (`docs/how_to_build/policies/issue-closure.md`).

## Acceptance record (fill in `properties.md` / `execution_log.md`, not a sign-off)

| Field | Value |
|---|---|
| Component | `<ID>` |
| Accepted by | <person, role or agent that ran the checklist> |
| Date | YYYY-MM-DD |
| Commit | `<hash>` |
| Criteria accepted | <list ids> |
| Criteria **not** accepted (component would stay in `in_building` if any) | — |

An owner decision is cited only when the acceptance rests on one (e.g. an owner-recorded decision that a gap is
superseded or carried forward); it is not a routine field.
