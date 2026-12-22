# <ComponentID> — Issues

> **Class:** Template (reference) · **Obligation:** Required fields are mandatory; guidance in *italics* is
> non-normative and deleted when copied. **Canonical rules:** `docs/how_to_build/policies/component-records.md`, `docs/how_to_build/workflows/issue-handling.md`, `docs/how_to_build/standards/evidence-standard.md` and `docs/how_to_build/standards/terminology.md`.

> **Template.** Copy to `<component-id>/Issues.md`. Delete guidance in *italics*.
>
> This file holds **this component's** issue records. Global issue status is owned by
> `where_we_are/remediation/MASTER_REMEDIATION_TRACKER.md`; an issue that affects several components
> is recorded there and referenced here, not duplicated in full.

## Open

### <ID> — <short title>

| Field | Value |
|---|---|
| ID | `<SEC-01 \| API-03 \| KRN-02 \| ISSUE-004 \| …>` (never reused) |
| Severity | `Critical` \| `High` \| `Medium` \| `Low` |
| Status | `OPEN` \| `DEFERRED` (owner-approved) |
| Impact | <concrete failure scenario and who is harmed> |
| Evidence | `<command>` / `<path>:<line>` |
| Root cause | <only if evidenced; otherwise "not established"> |
| Master Tracker row | `<path>#<anchor>` |

**Resolution:** <what would close it, and the check that would prove it>
**Reopen condition:** <for DEFERRED: the trigger that brings it back>

## Closed

| ID | Title | Closed by | Evidence | Commit | Date |
|---|---|---|---|---|---|
| <ID> | <title> | <fix> | `<command>` → PASS | `<hash>` | YYYY-MM-DD |
