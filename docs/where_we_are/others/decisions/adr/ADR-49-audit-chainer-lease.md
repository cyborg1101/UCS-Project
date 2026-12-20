# ADR-49 — Audit chainer lease mechanism

| Field | Value |
|---|---|
| ADR number | ADR-49 |
| Title | Lease mechanism for the audit chainer |
| Status | Approved (owner decision `DEC-PF-12`, 2026-12-18; logged in `docs/where_we_are/others/decisions/pf-decisions-log.md`) |
| Gate | none |
| Date recorded | 2026-12-21 (ADR file written at `PF-T00`; the decision was taken 2026-12-18) |
| Owner | Product Owner |
| Supersedes / superseded by | none |
| SAD authority | `docs/what_to_build/SAD/SAD_v3.2.md` §26.1–§26.2; motivating sections §12.2, §13.4, §7.6, §6.1 |

## Context

SAD §12.2 grants `app_audit_chainer` **only** `EXECUTE on audit.chain_pending()` (no table privileges).
SAD §7.6 runs `audit.chain_pending()` from the scheduler every two seconds, and §13.4 sizes the scheduler's
`app_kernel` pool. The chainer needs a single-writer lease, but `kernel.leader_lease` is a Kernel table the
`app_audit_chainer` role cannot read, and adding a `GRANT` would violate SAD §12.2. This was a blocking
decision for `PF-T11` (`AUD-05`).

## Decision

From `DEC-PF-12` (owner decision, 2026-12-18; `pf-decisions-log.md`):

- The lease is held in **`kernel.leader_lease`** via the scheduler's **`app_kernel` pool** (SAD §13.4).
- `audit.chain_pending()` is called on the **`app_audit_chainer` pool**.
- The migrated `chain_pending(p_tenant, p_limit)` already serialises per chain with
  `pg_advisory_xact_lock`, so the lease remains an efficiency and single-writer measure; `AUD-05` still
  proves it.

## Alternatives considered

Granting `app_audit_chainer` access to `kernel.leader_lease` would create an undocumented `GRANT` and
violate SAD §12.2, so it is rejected. No other alternative is recorded in the sources.

## Consequences

- **Accepted:** `PF-T11` implements the Chainer with the lease in `kernel.leader_lease`, iterating tenants,
  on a 2 s loop wired into the scheduler in `PF-T19`.
- **Accepted:** SAD §12.2 role grants remain unchanged; no new `GRANT` to `app_audit_chainer`.
- **Accepted:** `PF-T08` owns `kernel.leader_lease` and its lease functions; `PF-T11` consumes them.
- **To watch:** `AUD-05` must show the lease prevents duplicate chaining even though `pg_advisory_xact_lock`
  already serialises; a lost lease retries on the next tick.

## Open items

- `AUD-05` verification is an implementation deliverable of `PF-T11`, not an open decision.
