# ADR-41 — Location of the identity security tables required by `ums-authn`

| Field | Value |
|---|---|
| ADR number | ADR-41 |
| Title | Identity security-table location (fixtures now, tables in P1) |
| Status | Approved (owner decision `DEC-PF-03`, 2026-12-18, option (b); logged in `docs/where_we_are/others/decisions/pf-decisions-log.md`) |
| Gate | none |
| Date recorded | 2026-12-21 (ADR file written at `PF-T00`; the decision was taken 2026-12-18) |
| Owner | Product Owner |
| Supersedes / superseded by | none |
| SAD authority | `docs/what_to_build/SAD/SAD_v3.2.md` §26.1–§26.2; motivating sections §6.1, §12.2, §15.1 |

## Context

SAD §6.1 assigns `token_revocation`, `dpop_jti_used` and `signing_key_ref` to the Identity schema
(`identity`), which is P1 scope. PF's `ums-authn` (`PF-T14`) must nevertheless implement and test revocation,
DPoP `jti` replay protection and signing-key references (`ATH-08`, `ATH-09`, `ATH-10`). Creating an
`identity/` migration in PF would create module-owned tables for a module outside the PF phase, while the
SAD §12.2 role model forbids cross-schema shortcuts. The conflict is recorded as `CF-PF-05`.

## Decision

From `DEC-PF-03` (owner decision, 2026-12-18, option (b); `pf-decisions-log.md`):

- **Test fixtures now:** the authn tests run against fixture tables.
- **Real tables in P1:** the real identity security tables are created in P1.
- **PF creates no `identity/` migration.**

## Alternatives considered

The plan §2.3 records the decision as option **(b)**; the alternative was option (a), creating the identity
security tables in PF. Option (b) was chosen because SAD §6.1 assigns those tables to Identity (P1 scope)
and `CF-PF-05` records the conflict. No other alternative is recorded.

## Consequences

- **Accepted:** `PF-T14` uses fixture tables; `ATH-08`, `ATH-09`, `ATH-10` run on fixture tables.
- **Accepted:** `db/migrations/` gains no `identity/` migration during PF.
- **To watch:** P1 must create `identity.token_revocation`, `identity.dpop_jti_used` and
  `identity.signing_key_ref` with their roles and RLS before any production use; nothing in PF pretends
  these tables exist.
- **To watch:** fixture DDL must match the SAD §6.1 column intent closely enough that the authn repository
  layer does not change when the real tables arrive.

## Open items

- `CF-PF-05`: tracked in the PF plan; closed by this decision for PF, the P1 migration remains a P1 task.
- `SAD §15.1` / `Y-11` (owner of `signing_key_ref`): the SAD already assigns it to Identity; no change here.
