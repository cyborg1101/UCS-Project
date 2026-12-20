# phase-0-kernel — Issues

Component-specific issue records. Global status is owned by
`where_we_are/remediation/MASTER_REMEDIATION_TRACKER.md`; an issue affecting several components is recorded there and referenced here, never
duplicated in full.

## Open

_None open for this component as of 2026-12-20._

## Closed

### K-11 — Client generation incomplete (K11-T03/T04/T05) — closed as superseded

| Field | Value |
|---|---|
| ID | `K-11` |
| Severity | Medium |
| Status | `CLOSED` — superseded 2026-12-20 |
| Impact | No generated TypeScript types, no OpenAPI emission/drift gate, no TS/Dart clients from the plan's K-11 scope. Web and mobile must hand-maintain types. |
| Evidence | Root README K-11 row (2026-11-18 snapshot): «K11-T03, K11-T04, K11-T05 are genuinely absent (no json-schema-to-typescript, no openapi dependency, no db/openapi*)»; remediation plan §3.2 maps K-11 → `CON-02` / `CON-04` |
| Root cause | Not established in the records; the plan records the absence, not a cause. |
| Resolution | Legacy K-11 scope is replaced by remediation plan §3.2 (`CON-02`, `CON-04`); owner accepted all `in_building` records and closed Phase 0 on 2026-12-20 (`../../../others/decisions/component-acceptance-2026-12-20.md`). SP-08 Dart generator leg remains recorded-unverified in `g0-exit-report.md` EC-20 |
| Reopen condition | If a future phase requires TS/Dart client generation not covered by the Phase 1 `PF` scope |

### K-12 — Timer recurrence semantics undecided — closed

| Field | Value |
|---|---|
| ID | `K-12` |
| Severity | Medium |
| Status | `CLOSED` — resolved 2026-12-18 (ADR-0001 approved) |
| Impact | Every missed occurrence is replayed. Behaviour was pinned by tests; the policy is now an approved owner decision. |
| Evidence | `../../../others/decisions/adr/adr-0001-timer-recurrence-semantics.md` — status: **approved 2026-12-18** (Option A, replay-all); replay-all pinned by `k12-timers.int.spec.ts` |
| Root cause | Owner decision outstanding, not a defect. |
| Resolution | Owner selected Option A (replay-all) and recorded it in ADR-0001 on 2026-12-18 |
| Reopen condition | If a later phase changes timer recurrence semantics through a new ADR |

## Notes

The 48 review issues in the Master Tracker (`SEC-*`, `API-*`, `MSG-*`, `AUD-*`, `KRN-*`, `MIG-*`, `REPO-*`, `TST-*`, and review `CI-01..CI-06`) concern this kernel and are recorded **there**, not duplicated here. They are indexed in `../../../remediation/Issues_tree.md`.
