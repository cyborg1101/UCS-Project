# ums-idempotency — idempotent command keys inside the transaction

| Field | Value |
|---|---|
| Component ID | `ums-idempotency` |
| Name | `ums-idempotency` — in-transaction idempotency key claim/complete, `purge_expired`, SQL template |
| Parent General plan | `what_to_build/General_plans/rising_up/rising_up.md` |
| Parent Mini plan | `what_to_build/Mini_plans/phase-pf-platform-foundations/plan.md` §5.9, §9.4 `PF-T10` |
| Status lane | `what_is_built` |
| Status | `accepted` |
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
| AC-1 | `IDM-01` The first request executes and stores; the second with the same key returns the identical response byte for byte without re-executing | `idm_01_first_executes_and_second_replays_identical_response_without_reexecuting` (red `53c2820f`, green `c128f560`); **PASS** in CI run `51835925653` Stage 3 at `c128f560` |
| AC-2 | `IDM-02` Same key with a different body returns a classified conflict | `idm_02_same_key_with_different_body_returns_classified_conflict` returns `Claim::Conflict`; `IdemError::Conflict` maps to legacy `IDEMPOTENCY_KEY_REUSED` 422; **PASS** in CI `51835925653` Stage 3 |
| AC-3 | `IDM-03` 20 parallel requests with one key produce one effect and 19 replays (or wait-then-replay); repeated 20 consecutive times (`PFP-06`) | `idm_03_twenty_parallel_requests_one_effect_and_nineteen_replays_twenty_times`: 20 rounds × 20 parallel `tenant_tx` requests on a 20-connection PgBouncer pool, each round exactly 1 Fresh + 19 Replay and one effect; **PASS** in CI `51835925653` Stage 3 |
| AC-4 | `IDM-04` A rolled-back business transaction also rolls back the key; a retry executes again | `idm_04_rolled_back_transaction_rolls_back_key_and_retry_executes`; **PASS** in CI `51835925653` Stage 3 |
| AC-5 | `IDM-05` The same key from another tenant is fully independent (RLS) | `idm_05_same_key_in_another_tenant_is_independent` + `DBM-04` RLS test; **PASS** in CI `51835925653` Stage 3 |
| AC-6 | `IDM-06` `purge_expired` deletes rows past TTL (`DEC-11`) using an injected clock; invoked directly (scheduling is `KRN-09`) | `idm_06_purge_expired_deletes_rows_past_ttl_with_injected_clock` (batch 1 then 100, before/after expiry); `kernel.purge_expired_idempotency`; **PASS** in CI `51835925653` Stage 3 |
| AC-7 | `DBM-04` for `kernel.idempotency_key` (`FORCE RLS`, owner-only access) | `dbm_04_kernel_idempotency_key_has_force_rls_tenant_policy_and_purge_function`: ENABLE+FORCE RLS, `tenant_isolation` and `owner_all` policies, PK leading tenant, pinned SECURITY DEFINER purge, PUBLIC revoked, app_kernel DML, tenant isolation; **PASS** in CI `51835925653` Stage 3 |
| AC-8 | `PF-T10` done-when: "tests green; `IDM-03` 20/20; `K-10` parity rows closed." | **PASS**: CI `51835925653` at `c128f560` success (Stage 1/2/4/6/3/5/8); `IDM-03` 20/20; all 26 K-10 rows classified `EQ`/`DIFF-D`/`N/A` in `parity-matrix.md` (K-10 classification note); local `cargo test -p ums-idempotency --lib` 5 passed, gates 0 violations, `prove_gates` 42/42 |

`IDM-07` is wired in `PF-T17` and is not an acceptance criterion of `PF-T10`.

## Acceptance record

| Field | Value |
|---|---|
| Component | `ums-idempotency` |
| Accepted by | ucs-agent (Orchestrator), evidence-based acceptance under `docs/how_to_build/policies/component-acceptance.md` |
| Date | 2026-12-25 |
| Commit | `c128f560` (CI run `51835925653` success; red commit `53c2820f` precedes) |
| Criteria accepted | AC-1..AC-8 (`IDM-01..06`, `DBM-04`, K-10 parity closed; `IDM-07` is PF-T17) |
| Criteria **not** accepted | — |

Disclosed: the red commit `53c2820f` had no separate CI run observed because the green commit `c128f560` was pushed
before the red run completed; PFP-01 is satisfied by commit order (`53c2820f` adds tests + stubs, contains no production
SQL). Open follow-ups (`Issues.md`): idempotency error codes are not yet added to `contracts/errors/error-codes.json`
(plan §5.9 `[TBC]`); generator assembly of the template is `PF-T19`; HTTP middleware `IDM-07` is `PF-T17`.

## Canonical plan link

- Plan: `what_to_build/Mini_plans/phase-pf-platform-foundations/plan.md` §5.9, §9.4 `PF-T10`
- Records: `execution_log.md`, `Issues.md`, `edit_log.md`
