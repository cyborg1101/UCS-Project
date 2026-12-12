# `remediation/` — issue records

| File | Role | Status semantics |
|---|---|---|
| `MASTER_REMEDIATION_TRACKER.md` | **The single central issue-status record**, all phases, 48 review issues | Its rows are the recorded state. A row is not proof a defect is fixed. |
| `phase0/issues.md` | Technical specification `ISSUE-001..028` — what each problem is, in detail | **Detail, not status.** Never read as "open" or "fixed" on its own. |
| `legacy-issue-register.md` | Dated 2026-12-04 (BAS-05) reconciliation of the 28 specifications against the code then | **History.** A snapshot of what was believed on that date. |

## Rules (carried from the former `docs/where_we_are/remediation/README.md`, which is preserved in
`../others/engineering_records/reorganizations/legacy-indexes/remediation-README.md`)

1. **One central tracker.** No per-phase tracker, ever.
2. **All phases use the same tracker.** New issues get a new unique ID.
3. **IDs are permanent.** Never reuse one, even after closure or a "not applicable" finding.
4. **Audits are historical evidence** and live in `../others/audits/` — not here.
5. **Phase specifications are detail, not status.**
6. **No closure without evidence** — cause, fix, exercising check, observed run, commit, verifier.
7. **No status inflation.** No `PARTIAL` that hides remaining work.
8. **Deferral requires owner approval**, date, accepted risk and reopen condition.
9. **Fix the record, not the evidence.**

## Unresolved issues at a glance

`Issues_tree.md` (blockers first). It links back to rows here; it never replaces them.

## Owner question still open

Does `legacy-issue-register.md` contain issue state or evidence that the Master Tracker does not? If
yes, those rows migrate into the tracker; if no, the register stays a dated snapshot. Until that is
answered the register is **retained unchanged** — it was not deleted and not merged.
