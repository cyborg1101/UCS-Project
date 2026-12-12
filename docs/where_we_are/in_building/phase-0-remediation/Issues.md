# phase-0-remediation — Issues

This record owns **no issue of its own**. It is a plan work record: its open items are
**exit-criteria gaps** and **blocked deliverables**, not defects in delivered behaviour.

## Open (exit-criteria gaps — indexed, not tracked here)

| ID | Item | State | Owning record |
|---|---|---|---|
| EC-23 | `nightly.yml` has zero runs; CI-02/CI-03 acceptance needs an owner-run dispatch | Not met — external dependency | `engineering_records/phase-0/ci-02.md`, `ci-03.md` |
| EC-25 | DOC-05 `../../../what_to_build/SAD/sad-0.8-status.md` not delivered | Not met — M7 deliverable | plan §7.4 DOC-05 |
| EC-26 | `G0-EXIT` report and clean-clone verification | Not met — M8 not started | plan §11 |
| EC-11 | `search_path` SECURITY DEFINER policy | Not met — DEC-13 open | `decisions/phase0-decisions-log.md` DEC-13 |

These are **deliverable gaps with a named next action**, which is why they are not entered as review
issues in the Master Tracker. If any of them is ever abandoned rather than delivered, it becomes a
tracker row with a severity and an owner decision.

## Closed

_None. No issue is attached to this record._

## Notes

The 48 review issues (`SEC-*`, `API-*`, `MSG-*`, `AUD-*`, `KRN-*`, `MIG-*`, `REPO-*`, `TST-*`, and
review `CI-01..CI-06`) are recorded in `../../remediation/MASTER_REMEDIATION_TRACKER.md` and indexed in
`../../remediation/Issues_tree.md`. They are **not** duplicated here, and several of them are properties of the
legacy TS kernel that Phase 0 deliberately quarantines rather than repairs.
