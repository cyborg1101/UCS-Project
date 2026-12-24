# Naming conventions

> **Class:** Standard (reference) · **Obligation:** Mandatory (**MUST**).
> **Canonical owner:** `docs/how_to_build/standards/naming-conventions.md` — file naming for records, audits, ADRs,
> phase specs and component records. The four component record file names are defined in
> `docs/how_to_build/policies/component-records.md`; identifiers are in
> `docs/how_to_build/standards/identifier-conventions.md`; ADR numbering and status are in
> `docs/how_to_build/policies/adr-process.md`.

## Files

| Kind | Pattern | Example |
|---|---|---|
| Records / reports / specs | `kebab-case.md` | `phase0-hardening-and-repository-hygiene-report.md` |
| Dated review / audit | `review-YYYY-MM-DD.md` or `<scope>-audit-YYYY-MM-DD.md` | `review-2026-11-18.md` |
| Work record | `<task-id>.md` (lowercase) | `db-parity-report.md`, `ci-01.md` |
| ADR (SAD §10.2) | `ADR-<NN>-<topic>.md` | `ADR-05-single-event-writer.md` |
| Component record | exactly `properties.md`, `execution_log.md`, `Issues.md`, `edit_log.md` (`docs/how_to_build/policies/component-records.md`) | — |
| Plan | `plan.md` inside its phase folder | `Mini_plans/phase-0-kernel/plan.md` |

## Established exceptions (keep, do not rename)

The authoritative documents keep their existing names so that every historical reference still
resolves: `BRD.md`, `SAD_v3.2.md`, `rising_up.md` (MIP-BL v2.0, the accepted general plan),
`MVP_Implementation_Plan.md` (superseded, kept under its historical name). The kernel plan is
`phase-0-kernel/plan.md` (the plan's own title is preserved inside the file).

## Resolved discrepancy — ADR filename (2026-12-21)

The SAD v3.2 (§10.2) writes ADR filenames as `ADR-05-…` (uppercase `ADR-`, two digits, kebab
topic). The pre-existing engineering ADR is `adr-0001-timer-recurrence-semantics.md` (lowercase,
four digits). The discrepancy recorded in `../policies/adr-process.md` was resolved on 2026-12-21
in favour of the binding SAD §10.2: new ADRs use `ADR-<NN>-<topic>.md` (the 14 PF files
`ADR-39..ADR-52` follow it). The existing `adr-0001-…` file is a grandfathered exception and must
not be renamed — it is referenced by tests and reports, and renaming it would invent a SAD number.

## Dates

- In filenames: `YYYY-MM-DD`.
- In document bodies: absolute dates (`2026-12-10`), never "last week" or "recently`.
- A filename date is the date of the *event recorded* (review date), not the date the file was last
  edited.

## Encoding

UTF-8. Some imported BRD source files use CRLF line endings and are preserved exactly as received
(see `what_to_build/BRD/README.md`); they are source material, not maintained files.
