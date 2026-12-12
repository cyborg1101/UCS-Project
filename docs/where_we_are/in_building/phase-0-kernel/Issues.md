# phase-0-kernel — Issues

Component-specific issue records. Global status is owned by
`where_we_are/remediation/MASTER_REMEDIATION_TRACKER.md`; an issue affecting several components is recorded there and referenced here, never
duplicated in full.

## Open

### K-11 — Client generation incomplete (K11-T03/T04/T05)

| Field | Value |
|---|---|
| ID | `K-11` |
| Severity | Medium |
| Status | `OPEN` |
| Impact | No generated TypeScript types, no OpenAPI emission/drift gate, no TS/Dart clients from the plan's K-11 scope. Web and mobile must hand-maintain types. |
| Evidence | Root README K-11 row (2026-11-18 snapshot): «K11-T03, K11-T04, K11-T05 are genuinely absent (no json-schema-to-typescript, no openapi dependency, no db/openapi*)» |
| Root cause | Not established in the records; the plan records the absence, not a cause. |
| Master Tracker row | `where_we_are/remediation/MASTER_REMEDIATION_TRACKER.md` §K-11 |

**Resolution:** Generate OpenAPI from the controllers, then TS and Dart clients, with drift detection and a breaking-change scenario; keep `check:contracts` green.
**Reopen condition:** n/a — open, not deferred

### K-12 — Timer recurrence semantics undecided

| Field | Value |
|---|---|
| ID | `K-12` |
| Severity | Medium |
| Status | `OPEN` |
| Impact | Every missed occurrence is replayed. Behaviour is pinned by tests, but the policy is an open owner decision; changing it silently would be a behaviour change. |
| Evidence | `../../others/decisions/adr/adr-0001-timer-recurrence-semantics.md` — status: proposed, awaiting owner; replay-all pinned by `k12-timers.int.spec.ts` |
| Root cause | Owner decision outstanding, not a defect. |
| Master Tracker row | `where_we_are/remediation/MASTER_REMEDIATION_TRACKER.md` §K-12 |

**Resolution:** Owner selects replay-all / coalesce-to-next / per-job policy column / bounded cap and records it in the ADR.
**Reopen condition:** n/a — open, not deferred

## Closed

_No closed issue is attached to this component record._

## Notes

The 48 review issues in the Master Tracker (`SEC-*`, `API-*`, `MSG-*`, `AUD-*`, `KRN-*`, `MIG-*`, `REPO-*`, `TST-*`, and review `CI-01..CI-06`) concern this kernel and are recorded **there**, not duplicated here. They are indexed in `../../remediation/Issues_tree.md`.
