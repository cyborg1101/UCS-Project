# phase-0-remediation — Issues

This record owns **no issue of its own**. It is a plan work record: its items were
**exit-criteria gaps** and **blocked deliverables**, not defects in delivered behaviour.
All were settled at `G0-EXIT` (opened 2026-12-16); nothing is open in this record as of 2026-12-20.

## Open

_None._

## Closed (settled at G0-EXIT, 2026-12-16)

| ID | Item | State | Evidence |
|---|---|---|---|
| EC-23 | `nightly.yml` runs; CI-02/CI-03 acceptance | **Met** | CI `49907983032`, Nightly `49907982584`; `ci-02/reports/ci-02.md`, `ci-03/reports/ci-03.md` |
| EC-25 | DOC-05 `sad-0.8-status.md` | **Met** | `../../../../what_to_build/SAD/sad-0.8-status.md` |
| EC-26 | `G0-EXIT` report and clean-clone verification | **Met — GAT-01 signed; G0-EXIT opened** | `../../../others/engineering_records/phase-0/g0-exit-report.md` |
| EC-11 | `search_path` SECURITY DEFINER policy | **Met — DEC-13 approved 2026-12-16** | `../../../others/decisions/phase0-decisions-log.md` DEC-13 |
| EC-22 (mobile) | `flutter analyze` | **Met** | Nightly `49907982584`, job `153813414255` |

These were **deliverable gaps with a named next action**, which is why they were not entered as review
issues in the Master Tracker.

## Notes

The 48 review issues (`SEC-*`, `API-*`, `MSG-*`, `AUD-*`, `KRN-*`, `MIG-*`, `REPO-*`, `TST-*`, and
review `CI-01..CI-06`) are recorded in `../../../remediation/MASTER_REMEDIATION_TRACKER.md` and indexed in
`../../../remediation/Issues_tree.md`. They are **not** duplicated here, and several of them are properties of the
legacy TS kernel that Phase 0 deliberately quarantines rather than repairs.

Carried-forward gaps recorded in `g0-exit-report.md` (not component issues): SP-08 Dart generator leg
unverified; SAD IG-01..IG-11 owner/architecture inputs; DEC-11 and DEC-16 resolved in writing
(2026-12-18 / 2026-12-16).
