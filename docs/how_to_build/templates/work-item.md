# <TaskID> — <task title>

> **Class:** Template (reference) · **Obligation:** Required fields are mandatory; guidance in *italics* is
> non-normative and deleted when copied. **Canonical rules:** `docs/how_to_build/standards/evidence-standard.md`, `docs/how_to_build/standards/terminology.md` and `docs/how_to_build/standards/naming-conventions.md`.

> **Template.** Copy to `where_we_are/others/engineering_records/<class>/<task-id>.md`. Delete guidance.
>
> A **work record** states what was executed, the exact commands and the observed result. It is not a
> plan and not a status dashboard.

| Field | Value |
|---|---|
| Task | `<DB-05 \| CI-01 \| CON-03 \| …>` |
| Date | YYYY-MM-DD |
| Milestone | `<M4 \| M7 \| …>` |
| Authority | `<SAD section \| plan task row \| decision>` |
| Status | `PASS` \| `FAIL` \| `BLOCKED` \| `NOT RUN` |

## 1. What was asked

*The task's acceptance criterion, verbatim where possible.*

## 2. What was executed

| Command | Exit | Observed |
|---|---|---|
| `<exact command>` | `0` | <output summary, not a claim> |

## 3. What is proven, and what is not

*Separate the two. A green command proves what it ran, nothing more.*

## 4. Deviations, defects found, and follow-ups

*Anything discovered mid-task. Link the issue ID if one was raised.*

## 5. Related

- Plan: `what_to_build/Mini_plans/<phase>/plan.md` §<n>
- Component record: `where_we_are/<lane>/<component>/`
