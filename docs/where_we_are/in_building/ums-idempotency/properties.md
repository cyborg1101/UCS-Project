# ums-idempotency — idempotent command keys inside the transaction

| Field | Value |
|---|---|
| Component ID | `ums-idempotency` |
| Name | `ums-idempotency` — in-transaction idempotency key claim/complete, `purge_expired`, SQL template |
| Parent General plan | `what_to_build/General_plans/rising_up/rising_up.md` |
| Parent Mini plan | `what_to_build/Mini_plans/phase-pf-platform-foundations/plan.md` §5.9, §9.4 `PF-T10` |
| Status lane | `in_building` |
| Status | `active` |
| Owner | WS-2 / Database lead |

## Purpose

Provide the `ums-idempotency` capability of SAD v3.2 §11.1: the idempotency key is persisted inside the same
write transaction (P-07); a repeated request with the same key returns the same response; TTL per `DEC-11`
(working value 24 h).

## Scope and boundaries

- **In scope:** `PF-T10`: `Claim`/`ClaimToken`/`StoredResponse`, `claim`, `complete`, `purge_expired`,
  `IdemKey`, `IdemError`; table `kernel.idempotency_key` (and template SQL fragment for module schemas);
  `IDM-01..06`, `DBM-04` for the new table, K-10 parity rows.
- **Out of scope:** `IDM-07` HTTP middleware (`PF-T17`); scheduling `purge_expired` (`PF-T16`); other
  module schemas applied later via the `new-module` template.

## Dependencies

| Depends on | Kind | Evidence |
|---|---|---|
| `PF-T08` | plan dependency (`T10 -> T08`) | `ums-db` accepted (`pf-m3-completion-2026-12-25.md`) |
| `DEC-11` | working value 24 h TTL | `pf-decisions-log.md` |
| `DEC-PF-05` | approved design (a): `{schema}.idempotency_key(...)` | `pf-decisions-log.md` |
| SAD v3.2 §11.1, §12.3, §13.2 | requirement | `docs/what_to_build/SAD/SAD_v3.2.md` |

## Expected behaviour

- `claim(tx, key, req_hash)` inserts the key inside the caller's `tenant_tx`; a repeated request with the same
  key and same request hash receives the stored response byte for byte without re-executing; a different body
  returns a classified conflict; a rolled-back transaction rolls back the key.
- The key is tenant-scoped through RLS (same key in another tenant is independent); FORCE RLS and least
  privilege grants apply to the new table.
- `purge_expired` deletes rows past TTL using an injected `now` clock and a batch bound.

## Acceptance criteria

From plan §5.9 and task card `PF-T10` (quoted):

| # | Criterion (plan wording) | Evidence that settles it |
|---|---|---|
| AC-1 | `IDM-01` The first request executes and stores; the second with the same key returns the identical response byte for byte without re-executing | pending |
| AC-2 | `IDM-02` Same key with a different body returns a classified conflict | pending |
| AC-3 | `IDM-03` 20 parallel requests with one key produce one effect and 19 replays (or wait-then-replay); repeated 20 consecutive times (`PFP-06`) | pending |
| AC-4 | `IDM-04` A rolled-back business transaction also rolls back the key; a retry executes again | pending |
| AC-5 | `IDM-05` The same key from another tenant is fully independent (RLS) | pending |
| AC-6 | `IDM-06` `purge_expired` deletes rows past TTL (`DEC-11`) using an injected clock; invoked directly (scheduling is `KRN-09`) | pending |
| AC-7 | `DBM-04` for `kernel.idempotency_key` (`FORCE RLS`, owner-only access) | pending |
| AC-8 | `PF-T10` done-when: "tests green; `IDM-03` 20/20; `K-10` parity rows closed." | pending |

`IDM-07` is wired in `PF-T17` and is not an acceptance criterion of `PF-T10`.

## Canonical plan link

- Plan: `what_to_build/Mini_plans/phase-pf-platform-foundations/plan.md` §5.9, §9.4 `PF-T10`
- Records: `execution_log.md`, `Issues.md`, `edit_log.md`
