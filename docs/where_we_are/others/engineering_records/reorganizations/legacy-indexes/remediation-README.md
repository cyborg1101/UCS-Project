# UCS Remediation Records

This directory records project issues, their current status and the evidence supporting that status. It does not replace the BRD, SAD, implementation plans, source code or tests.

## Layout

| Path | Contents |
|---|---|
| `docs/remediation/MASTER_REMEDIATION_TRACKER.md` | The single central status record for all project issues, across all phases. |
| `docs/remediation/audits/` | Independent reviews and reconciliation audits, preserved with their review dates. |
| `docs/remediation/phase0/issues.md` | Detailed technical specifications for Phase 0 issues. |

## Rules

1. **One central tracker.** `MASTER_REMEDIATION_TRACKER.md` is the only central status record. Do not create a separate tracker per phase.
2. **All phases use the same tracker.** New issues found in any phase are added to the existing tracker with a unique ID.
3. **IDs are permanent.** Every new issue gets a new, unique ID. Never reuse an old ID, even if the old issue was closed, deferred or found not applicable.
4. **Audits are historical evidence.** Store independent reviews under `audits/` with the review date in the filename. Preserve the original content; if a later reconciliation changes the status, record it in the tracker or a separate reconciliation audit instead of rewriting the original review.
5. **Phase specifications are detail, not status.** Files under a phase directory hold technical detail. They are not a substitute for the Master Tracker and must not be treated as proof of closure.
6. **No closure without evidence.** A row may be closed only when:
   - the actual cause is fixed in code, SQL, configuration or process;
   - an acceptance test or executable check exercises the fix;
   - the relevant command was actually run and its result observed;
   - the evidence is recorded with the commit hash and test/check identifiers;
   - the affected documentation and traceability are updated.
7. **No status inflation.** Use `OPEN` until the evidence above exists. Do not introduce a `PARTIAL` status that hides unfinished work; record what is done and what remains in the row.
8. **Deferral requires owner approval.** A `DEFERRED` issue must record the approving owner, the date, the accepted risk and the condition for reopening.
9. **Fix the record, not the evidence.** Do not weaken a test or edit a historical audit to make an issue appear closed.
10. **Keep navigation current.** When documents move, update active path references in the tracker, context maps and agent instructions. Historical references inside audit reports may remain if clearly attributable to the date of the audit.

## Closing-record checklist

Every closed row should contain:

- issue ID and short title;
- actual fix and affected files;
- test/check name and exact command used;
- observed result (PASS/FAIL counts where applicable);
- commit hash;
- date and verifier;
- remaining risk or follow-up, if any.
