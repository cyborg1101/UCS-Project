# Checklist — component acceptance (`in_building` → `what_is_built`)

Operated by a human. A component moves to `what_is_built/` only when **every** box is true. A partial
list is not "mostly accepted"; the component stays in `in_building/`.

## Acceptance criteria

- [ ] Every acceptance criterion in `properties.md` is quoted from the plan (not paraphrased).
- [ ] Each criterion is **checkable** — it names a command, a test or an observable result.
- [ ] Each criterion has evidence in `execution_log.md` with command, result, date and commit.
- [ ] No criterion is marked `PASS` on the strength of code inspection alone.

## Evidence

- [ ] The check was run **on the commit being accepted**, not on an earlier one.
- [ ] The evidence is reproducible: another person can run the same command and get the same result.
- [ ] If a gate is the evidence, it has been shown to fail on a planted violation for the expected
      reason (ENF-01 rule).
- [ ] Anything not run is labelled `NOT RUN` or `BLOCKED` with its reason.

## Records

- [ ] All four files exist: `properties.md`, `execution_log.md`, `Issues.md`, `edit_log.md`.
- [ ] `properties.md` status is `accepted` and the lane field says `what_is_built`.
- [ ] `Issues.md` has no open issue that contradicts the acceptance criteria (open follow-ups are
      fine if they are outside the accepted criteria, and are named).
- [ ] The folder was **moved**, not copied — no copy remains in `in_building/`.

## Whole-tree invariants

- [ ] No other component with the same ID exists in another lane.
- [ ] `where_we_are/remediation/Issues_tree.md` no longer lists this component's resolved blockers.
- [ ] Any Master Tracker rows this acceptance closes are closed **there**, with the same evidence.

## Sign-off

| Field | Value |
|---|---|
| Component | `<ID>` |
| Accepted by | <role> |
| Date | YYYY-MM-DD |
| Commit | `<hash>` |
| Criteria accepted | <list ids> |
| Criteria **not** accepted (component would stay in `in_building` if any) | — |
