# Workflow — issue handling

> **Class:** Workflow (how-to) · **Obligation:** Mandatory unless a step is marked *Recommended*.
> **Canonical owner:** `docs/how_to_build/workflows/issue-handling.md` (registration) and
> `docs/how_to_build/policies/issue-closure.md` (closure gate). Together they are the canonical issue
> registration/closure policy. Issue states and severity labels are in `docs/how_to_build/standards/terminology.md`;
> identifier rules are in `docs/how_to_build/standards/identifier-conventions.md`.

**Inputs:** a defect, gap, audit finding or risk; the owning plan/tracker prefix for its identifier; the affected
component record (`Issues.md`) and the single Master Tracker.

**Outputs:** a never-reused issue ID; a Master Tracker row; the component `Issues.md` entry; an `Issues_tree.md` index
row when unresolved; the original audit left intact if an audit found it.

**Done when:** the issue is registered in the Master Tracker with severity, state, cause (or "not established"),
affected files and the verification that would close it, and its component record references the tracker row.

## The one tracker rule

`docs/where_we_are/remediation/MASTER_REMEDIATION_TRACKER.md` is the **single central status record** for project
issues across all phases. There is no per-phase tracker. A component's `Issues.md` — one of the four component
records defined in `docs/how_to_build/policies/component-records.md` — holds that component's records and references
the tracker; it does not replace it.

## Raising an issue

1. **Get a unique id that has never been used.** Choose the prefix the owning plan or tracker uses
   (`docs/how_to_build/standards/identifier-conventions.md`). Never reuse a closed id.
2. **Add the row to the Master Tracker** with: severity, state `OPEN`, actual cause (or "not established"), affected
   files, and the verification that would close it.
3. **Record it in the component's `Issues.md`** with impact, evidence and a link to the tracker row.
4. **Index it in `docs/where_we_are/remediation/Issues_tree.md`** if it is unresolved — blockers first.
5. **If an audit found it**, the audit keeps its original findings; the tracker row is separate. Do not rewrite the
   audit into the tracker.

## What not to do

| Don't | Why |
|---|---|
| Create `docs/<phase>/tracker.md` | There is one tracker. |
| Reuse `ISSUE-014` for a new finding | Ids are permanent. |
| Write `PARTIAL` to avoid saying what remains | Record what is done **and** what remains, in the row. |
| Close by editing a test or an audit | Fix the record, not the evidence. |
| Assert a root cause with no evidence | Say "not established" until it is. |

## Closing

Run `docs/how_to_build/policies/issue-closure.md`. If any box fails, the row stays `OPEN`.

## Deferring

`DEFERRED` requires, in the row: the approving owner, the date, the accepted risk and the reopen condition. A
deferral without all four is not a deferral — it is an open issue.

## Phase specifications vs status

`docs/where_we_are/remediation/phase0/issues.md` is a **technical specification** (ISSUE-001..028): it describes
problems in detail. It is not a status record and it is not proof an issue is open or fixed.
`docs/where_we_are/remediation/legacy-issue-register.md` is a dated (2026-12-04) reconciliation snapshot of those 28
specifications against the code then; treat it as history, not live status. Historical audits under
`docs/where_we_are/others/audits/` are preserved on the same basis.
