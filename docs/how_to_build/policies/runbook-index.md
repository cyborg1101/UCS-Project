# Operating guides (runbooks) — index

> **Class:** Policy (explanation + gate) · **Obligation:** Mixed — **MUST** = mandatory, **SHOULD** = recommended.
> **Canonical owner:** `docs/how_to_build/policies/runbook-index.md` — the index of the seven SAD-named operating
> guides and their true status. **Authority:** SAD v3.2 §10.2 (repository layout), §24.2 (operations). **Owner task:**
> DOC-02 (M7).

> **Relocated 2026-12-10 (documentation restructuring).** In the SAD's own prescribed layout (`runbooks/`) these
> guides are listed under the SAD's repository layout; this project's three-domain tree records the same seven named
> guides here instead. No guide file was created, renamed or invented by the move. When a guide is eventually written
> it is created in this project's tree and this index records its real path.

SAD v3.2 §10.2 names exactly **seven** operating guides. This file is the index required by DOC-02.
It records each guide and its true status.

> **Status of the guide set: all seven are NOT WRITTEN.** This index contains no guide text. A row
> below is a *name reserved by the SAD*, not a document that exists. DOC-02 deliberately creates no
> placeholder files: a file containing only a heading would look like a delivered guide and would be
> indistinguishable from one, which is the failure mode the plan forbids ("seven guides named, with
> no filler files").

## The seven guides named in SAD v3.2 §10.2

| # | Guide (SAD §10.2) | Status | File present | Related SAD section |
|---|---|---|---|---|
| 1 | `valkey-failure.md` | **Not written** | No | §13 (connection pools), §15.3 (WS tickets via Valkey Pub/Sub) |
| 2 | `openbao-unseal.md` | **Not written** | No | §15.10 (key lifecycle), ADR-31 |
| 3 | `postgres-failover-manual.md` | **Not written** | No | §19.3 (the pilot profile), §21.4, ADR-16 |
| 4 | `dlq-handling.md` | **Not written** | No | §17 (events and integration), ADR-05 |
| 5 | `key-rotation.md` | **Not written** | No | §15.10 (key lifecycle), §14.2 (exam key) |
| 6 | `dr-exercise.md` | **Not written** | No | §21.4 (the exercise — RTO measured here) |
| 7 | `exam-window-readiness.md` | **Not written** | No | §24.2 (readiness checklist 24 h before a window, freeze 1 h before) |

The SAD explicitly names `runbooks/dr-exercise.md` a second time in §21.4:

> "A full restore exercise at Site B before launch and periodically, and its guide is
> runbooks/dr-exercise.md. The RTO is measured in it, and the audit chain and isolation are verified."

That reference is a **requirement on the guide's content** (measure the RTO, verify the audit chain
and tenant isolation). It is not evidence that the file exists — it does not.

## What exists, and what this means for acceptance

- Guide files present: **0 of 7**.
- EC-25 requires "§0.8 table filled with a path and evidence per row, and the ADR index and runbooks
  index". The **index** part is satisfied by this file. The guides themselves are not a Phase 0
  exit requirement — they are operating documentation for a running system, and Phase 0 delivers no
  running system (NI-01..NI-15). Their absence is therefore **declared, not a hidden gap**.
- Writing a guide before the behaviour it describes exists would produce documentation that cannot
  be verified. The honest Phase 0 position is the one recorded here: named, indexed, not written.

## Operations still required by SAD §24.2 (not runbooks)

§24.2 also requires operational behaviour that no guide can satisfy and that Phase 0 does not claim:

| Requirement (§24.2) | Status in Phase 0 |
|---|---|
| A readiness checklist 24 h before an exam window, and a freeze 1 h before | Not in Phase 0 scope; guide `exam-window-readiness.md` not written |
| Critical incidents: response within 15 minutes | Operational commitment; nothing to operate in Phase 0 |
| Maintenance outside the windows (NFR-AVL-005) | Operational commitment |
| A blameless review within 5 working days | Operational commitment |

Recording these here keeps §24.2 traceable without implying any of them is in place.

## Rule for adding a guide

Write a guide only when the subsystem it documents exists and its steps can be executed. A guide
**MUST** state the preconditions, the exact commands, the expected observable result, and the rollback —
the same "observed, not assumed" standard the gates use (`docs/how_to_build/standards/terminology.md`). When a guide is
written, change its row above from **Not written** to **Written** and link the file in the same commit.

## Related

- `docs/what_to_build/SAD/SAD_v3.2.md` §10.2 and §24.2 — the authority for the guide set.
- `docs/how_to_build/standards/terminology.md` — capability states used in the status column.
