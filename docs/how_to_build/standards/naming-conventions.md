# Naming conventions

## Files

| Kind | Pattern | Example |
|---|---|---|
| Records / reports / specs | `kebab-case.md` | `phase0-hardening-and-repository-hygiene-report.md` |
| Dated review / audit | `review-YYYY-MM-DD.md` or `<scope>-audit-YYYY-MM-DD.md` | `review-2026-11-18.md` |
| Work record | `<task-id>.md` (lowercase) | `db-parity-report.md`, `ci-01.md` |
| ADR (SAD §10.2) | `ADR-<NN>-<topic>.md` | `ADR-05-single-event-writer.md` |
| Component record | exactly `properties.md`, `execution_log.md`, `Issues.md`, `edit_log.md` | — |
| Plan | `plan.md` inside its phase folder | `Mini_plans/phase-0-kernel/plan.md` |

## Established exceptions (keep, do not rename)

The authoritative documents keep their existing names so that every historical reference still
resolves: `BRD.md`, `SAD_v3.2.md`, `MVP_Implementation_Plan.md`. The kernel plan is
`phase-0-kernel/plan.md` (the plan's own title is preserved inside the file).

## Open discrepancy — ADR filename

The SAD (§10.2) writes ADR filenames as `ADR-05-…` (uppercase, two digits). The pre-existing
engineering ADR is `adr-0001-timer-recurrence-semantics.md` (lowercase, four digits). Both are
recorded in `../guidelines/adr-process.md`; the owner decides before the first *SAD-numbered* ADR is
written. Do not rename the existing file to force consistency — it is referenced by tests and reports.

## Dates

- In filenames: `YYYY-MM-DD`.
- In document bodies: absolute dates (`2026-12-10`), never "last week" or "recently`.
- A filename date is the date of the *event recorded* (review date), not the date the file was last
  edited.

## Encoding

UTF-8. Some imported BRD source files use CRLF line endings and are preserved exactly as received
(see `what_to_build/BRD/README.md`); they are source material, not maintained files.
