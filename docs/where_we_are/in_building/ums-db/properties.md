# ums-db — module pools, tenant_tx, P-05 guard, leases and locks

| Field | Value |
|---|---|
| Component ID | `ums-db` |
| Name | `ums-db` — module pools, `tenant_tx()`, P-05 guard, leases and transaction locks |
| Parent General plan | `what_to_build/General_plans/rising_up/MVP_Implementation_Plan.md` |
| Parent Mini plan | `what_to_build/Mini_plans/phase-pf-platform-foundations/plan.md` §5.6, §9.4 `PF-T06`, `PF-T07`, `PF-T08` |
| Status lane | `in_building` |
| Status | `active` |
| Owner | WS-2 / Database lead |

## Purpose

Provide the database platform capability of SAD v3.2 §11.3, §12.3 and §13.1–13.3: one pool per module,
`tenant_tx()` as the only transaction path with transaction-local settings and timeouts, the P-05
outside-transaction guard, epoch-fenced leases, and transaction-level lock helpers.

## Scope and boundaries

- **In scope:** `PF-T06` (`ModulePool`, `PoolSpec`, pool registry from `pools/{role}.toml`, `TxProfile`
  timeouts, borrow-time metric, `DB-T11`, `DB-T12`, `DB-T16`, `DB-T17`); `PF-T07` (task-local P-05
  guard, `assert_outside_tx`, negative fixtures in `ENF-01`, `DB-T08`, `DB-T09`, `DB-T10`);
  `PF-T08` (`tenant_tx()`, `TxContext`, `TenantTx`, rollback on error/panic/cancellation, lease module
  and `kernel.leader_lease` migration, transaction lock helpers, `DB-T01..DB-T07`, `DB-T13`,
  `DB-T14`, `DB-T15`, `DBM-04` for `kernel.leader_lease`, `DBM-06`).
- **Out of scope:** business module pools/schemas and row policies outside `kernel.leader_lease`;
  `ums-idempotency` (`PF-T10`), `ums-audit`/`ums-messaging` (`PF-T11`–`PF-T13`), kernel timers
  (`PF-T16`), composition root wiring (`PF-T19`), PostgreSQL server/PgBouncer provisioning given by
  `PF-T02`.

## Dependencies

| Depends on | Kind | Evidence |
|---|---|---|
| `PF-T03` | plan dependency (`T06 -> T03`) | `pf-t03-completion-2026-12-22.md`; `ums-config`, `ums-observability` |
| `PF-T04` | plan dependency for P-05 `Dek`/types? (`T07` depends `T06`; `T15` depends `T04`/`T07`) | `pf-m2-completion-2026-12-24.md`; `ums-crypto` |
| `DEC-12` | approved gate (`check-runtime`, exit 53) | `pf-decisions-log.md`; `server/xtask/src/check_runtime.rs` |
| `DEC-13` | approved `search_path` policy | `sql-policy.toml`; `check-sql` |
| SAD v3.2 §11.3, §12.2–12.3, §13.1–13.3, §7.5 | requirement | `docs/what_to_build/SAD/SAD_v3.2.md` |

## Expected behaviour

- `ModulePool` wraps a private `sqlx::PgPool` (never exposed outside `ums-db`; DR-A6); pools exist only
  for modules listed in the role's `pools/{role}.toml` and have the SAD §13.1 budgets; requesting an
  unregistered pool fails with a classified error.
- `TxProfile::Interactive` applies transaction-local `statement_timeout = 5s` (raisable per query up
  to 30 s), `idle_in_transaction_session_timeout = 10s`, `lock_timeout = 2s`; `Background` applies
  `300s`, `60s`, `10s`; all settings are transaction-local (`set_config(..., true)`), never session
  `SET`.
- `tenant_tx()` sets `app.tenant_id`, `app.user_id`, `app.correlation_id` locally, rolls back on
  closure error, panic, or future cancellation, and returns a healthy connection to the pool.
- The P-05 task-local flag is raised on entry and lowered on exit (including panic/cancellation);
  `assert_outside_tx` panics in development/test and records a metric and alert in production.
- Locks use `pg_advisory_xact_lock` / `pg_try_advisory_xact_lock` only; leases are epoch-fenced:
  competing holders, expiry gives a higher epoch, stale-epoch writes are rejected; session locks and
  `LISTEN/NOTIFY` stay prohibited.
- PgBouncer transaction mode is used for integration tests; `sqlx` extended protocol with
  `max_prepared_statements = 200` works through PgBouncer (`DB-T17`).

## Acceptance criteria

From the plan §5.6 and task cards `PF-T06`, `PF-T07`, `PF-T08` (quoted):

| # | Criterion (plan wording) | Evidence that settles it |
|---|---|---|
| AC-1 | `PF-T06` red-first `DB-T11`, `DB-T12`, `DB-T16`, `DB-T17`; done-when "tests green through PgBouncer; `check-pools` green." | pending |
| AC-2 | `DB-T11` Interactive `statement_timeout`: a `pg_sleep` longer than 5 s is cancelled with a classified error | pending |
| AC-3 | `DB-T12` Pool exhaustion: an excess request fails after 1,000 ms with an error mapped to 503 + `Retry-After` | pending |
| AC-4 | `DB-T16` Pools exist only for modules in the role file; requesting an unregistered pool fails | pending |
| AC-5 | `DB-T17` 500 distinct prepared statements through PgBouncer without "prepared statement does not exist" | pending |
| AC-6 | `PF-T07` red-first `DB-T08`, `DB-T09`, `DB-T10`; done-when "all three green; the violating fixture fails for the expected reason." | pending |
| AC-7 | `DB-T08` `assert_outside_tx` inside a transaction panics in test mode (P-05) | pending |
| AC-8 | `DB-T09` `tokio::spawn` inside a transaction is rejected by the `DEC-12` mechanism (`check-runtime`, violating fixture) | pending |
| AC-9 | `DB-T10` `trybuild`: a module accessing a raw `PgPool` fails to compile (DR-A6) | pending |
| AC-10 | `PF-T08` red-first `DB-T01..T07`, `DB-T13`, `DB-T14`, `DB-T15`, `DBM-04` for `kernel.leader_lease`; `DB-T02` first; done-when "all tests green; concurrency tests 20/20; `K-04` parity rows are all `EQ` or `DIFF-D`; `DBM-06` shows `kernel.leader_lease` created once." | pending |
| AC-11 | `DB-T01` `tenant_tx` sets the three settings, readable inside the transaction | pending |
| AC-12 | `DB-T02` Context leakage: two consecutive transactions for different tenants on one backend connection (PgBouncer `default_pool_size=1` to force sharing); the second does not see the first's `app.tenant_id`. First test written in PF | pending |
| AC-13 | `DB-T03` Without `app.tenant_id`, a FORCE RLS table returns zero rows and inserts are rejected (`NULLIF`) | pending |
| AC-14 | `DB-T04` Tenant AA neither sees nor writes BB rows (`WITH CHECK`) | pending |
| AC-15 | `DB-T05` An error inside the closure rolls back | pending |
| AC-16 | `DB-T06` Cancelling the future mid-transaction: no effect, connection returns healthy to the pool | pending |
| AC-17 | `DB-T07` Panic inside the closure: rollback, task-local flag lowered | pending |
| AC-18 | `DB-T13` `pg_advisory_xact_lock` is released on commit and on rollback | pending |
| AC-19 | `DB-T14` Lease: two instances compete; one wins; the other obtains a higher epoch after expiry; a write with a stale epoch is rejected | pending |
| AC-20 | `DB-T15` Session-level `SET` in any SQL or Rust file is caught by `check-sql` (inherited; Rust fixtures added) | pending |

## Canonical plan link

- Plan: `what_to_build/Mini_plans/phase-pf-platform-foundations/plan.md` §5.6, §9.4 `PF-T06`, `PF-T07`, `PF-T08`
- Records: `execution_log.md`, `Issues.md`, `edit_log.md`
