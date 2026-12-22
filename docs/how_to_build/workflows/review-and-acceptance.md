# Workflow — review and acceptance

> **Class:** Workflow (how-to) · **Obligation:** Mandatory unless a step is marked *Recommended*.
> **Canonical owner:** `docs/how_to_build/workflows/review-and-acceptance.md`. The gate itself is
> `docs/how_to_build/policies/component-acceptance.md`; the records are defined in
> `docs/how_to_build/policies/component-records.md`; evidence recording is
> `docs/how_to_build/standards/evidence-standard.md`; labels and states are in
> `docs/how_to_build/standards/terminology.md`.

**Inputs:** the component's `properties.md` acceptance criteria (quoted from the plan), its `execution_log.md`,
`Issues.md`, and the commit being reviewed.

**Outputs:** an acceptance decision (`accept` or `return for work`) with the criteria accepted, the evidence gaps and
any follow-up issue IDs; on accept, the updated records and the lane move defined in
`docs/how_to_build/workflows/component-lifecycle.md`.

**Done when:** every criterion has evidence on the reviewed commit or is labelled `NOT RUN`/`BLOCKED`, the decision
is recorded, and follow-ups exist as issues/tracker rows.

## What "accepted" may claim

Acceptance claims exactly one thing: **the component's stated acceptance criteria were verified at a recorded commit
with recorded evidence.** It does not claim the component is complete, production-ready, released, or free of issues
outside its criteria.

## Review sequence

1. **Criteria are the plan's.** Open `properties.md`; each criterion **MUST** be quoted from the plan, not
   paraphrased to fit what was built. If the plan's criterion and the implementation disagree, the plan wins and the
   gap is an issue.
2. **Evidence is specific.** For each criterion, find a line in `execution_log.md` with the command, the observed
   result, the date and the commit (`docs/how_to_build/standards/evidence-standard.md`).
3. **Evidence is on this commit.** A `PASS` from an earlier commit does not transfer.
4. **Gates that count as evidence were shown to fail.** A gate accepted as proof **MUST** have a planted violation
   that fails for the expected reason (ENF-01 rule; see `tools/dev/prove_gates.py`).
5. **What is not proven is stated.** Anything unrun is `NOT RUN`/`BLOCKED` with its reason — not omitted.
6. **Issues are honest.** `Issues.md` lists what is open. An open issue that contradicts an accepted criterion blocks
   acceptance.
7. **The lane is singular.** The folder exists in one lane only.

## Who may accept

Acceptance is evidence-based, not signature-based (owner decision 2026-12-20): a contributor or agent may accept a
component and move its folder when the checklist in `docs/how_to_build/policies/component-acceptance.md` holds on
recorded evidence. The acceptance record names who recorded it; an owner signature is needed only when the acceptance
rests on an owner decision (scope, architecture, a gate, or a gap accepted as superseded/carried forward).

## Reviewer output

| Field | Content |
|---|---|
| Decision | `accept` \| `return for work` |
| Commit reviewed | `<hash>` |
| Criteria | which criteria accepted, which not |
| Evidence gaps | what would be needed |
| Follow-ups | issues opened, tracker rows |

## Independent review

An independent audit (`docs/where_we_are/others/audits/`) is a **separate dated record**. It does not accept a
component and is not rewritten when the component later changes. Findings from an audit become tracker rows; the
audit body keeps its original findings (`docs/how_to_build/workflows/issue-handling.md`).
