# ADR-43 — Idempotency table placement

| Field | Value |
|---|---|
| ADR number | ADR-43 |
| Title | Idempotency table placement |
| Status | Approved (owner decision `DEC-PF-05`, 2026-12-18, option (a); logged in `docs/where_we_are/others/decisions/pf-decisions-log.md`) |
| Gate | none |
| Date recorded | 2026-12-21 (ADR file written at `PF-T00`; the decision was taken 2026-12-18) |
| Owner | Product Owner |
| Supersedes / superseded by | none |
| SAD authority | `docs/what_to_build/SAD/SAD_v3.2.md` §26.1–§26.2; motivating sections §11.1, §12.2, §10.9, P-02 |

## Context

SAD §11.1 requires `Idempotency-Key` on every `POST`, `PATCH`, `DELETE`, retained for 24 hours, with the same
response returned on retry. The SAD §10.9 template includes an idempotency table fragment, but the placement
was open: one table per module schema or a shared table. P-02 forbids cross-module `GRANT`s, and SAD §12.2
gives each module only DML on its own schema. `PF-T10` (`ums-idempotency`) and the Kernel copy need a fixed
placement and a migration owner (SAD §6.1.2).

## Decision

From `DEC-PF-05` (owner decision, 2026-12-18, option (a); `pf-decisions-log.md`):

- **One idempotency table per schema**, named `{module}.idempotency_key`, generated from the SAD §10.9
  template.
- **Kernel copy first** (`kernel.idempotency_key`, created by `PF-T10` as the SAD §6.1.2 owner).

## Alternatives considered

The plan records option (a) as the decision and bases it on P-02 (no cross-module `GRANT`), which rules out
a single shared table. The rejected option is not described further in the sources; it is not expanded here.

## Consequences

- **Accepted:** `PF-T10` delivers the idempotency SQL template fragment, the `kernel.idempotency_key`
  migration, `claim` / `complete` / `purge_expired`, and `DBM-04` RLS tests (`IDM-01..06`).
- **Accepted:** each module that needs idempotency gets its own table from the template; no module reads
  another module's idempotency table.
- **To watch:** the TTL is the approved working value `DEC-11` (24 h, SAD §11.1); the purge job is scheduled
  by `PF-T16` (`IDM-06`).
- **To watch:** the template is also applied to a test schema in `PF-T10` to prove it generalises.

## Open items

- None. `DEC-11` (24 h TTL) is already approved and logged.
