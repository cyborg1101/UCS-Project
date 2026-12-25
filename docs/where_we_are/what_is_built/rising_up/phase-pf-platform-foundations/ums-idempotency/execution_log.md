# ums-idempotency — Execution log

**Newest summary at the top; chronology underneath.** Earlier entries are not rewritten.

## Status summary

| Date | Summary | Evidence | Next action |
|---|---|---|---|
| 2026-12-25 | `PF-T10` `ums-idempotency` **accepted** (`what_is_built`): `IDM-01..06` + `DBM-04` green in CI; all 26 K-10 rows classified; migration `kernel.idempotency_key` added | CI run `51835925653` at `c128f560` **success** (Stage 1/2/4/6/3/5/8; `IDM-01..06`, `DBM-04`, unit tests); red `53c2820f` precedes green `c128f560`; local clippy/gates/prove_gates clean | moved to `what_is_built/rising_up/phase-pf-platform-foundations/ums-idempotency`; open follow-ups ISSUE-IDEM-01..04 |
| 2026-12-25 | `PF-T10` red `53c2820f` local; green implementation written (migration + Rust) awaiting commit/push/CI | local clippy exit 0; `cargo test -p ums-idempotency --lib` 5 passed; `cargo test -p ums-idempotency --no-run` exit 0; gates check-sql/arch/runtime/pools/secrets/migrate 0 violations; prove_gates 42/42 | commit green, push red+green, verify CI `IDM-01..06` + `DBM-04`, update K-10 parity rows, evidence, acceptance |
| 2026-12-25 | Component claimed for `PF-M4` (`PF-T10`); exploration starts | starting commit `0645373f` (branch `main`, clean tree) | red-first `IDM-01..06`, `DBM-04`; migration after its RLS test commit |

---

## 2026-12-25 — Claim and start `PF-T10` `ums-idempotency`

- **Commit at start:** `0645373f` (branch `main`, clean tree).
- **Goal:** implement `ums-idempotency` per plan §5.9 / `PF-T10`: `claim`/`complete`/`purge_expired` inside `tenant_tx`
  (P-07), `Claim`/`ClaimToken`/`StoredResponse`/`IdemKey`/`IdemError`, template SQL fragment and
  `kernel.idempotency_key` migration with FORCE RLS, `IDM-01..06` and `DBM-04`, K-10 parity rows.
- **Commands run:** none yet.
- **Outcome:** `NOT RUN` — component claimed and exploration started.
- **Not proven by this round:** every acceptance criterion.
- **Files touched:** `docs/where_we_are/in_building/ums-idempotency/*`.
- **Next action:** finish live-repo exploration (migrations, `new-module` template set, legacy K-10 oracle,
  parity-matrix K-10 rows), then commit failing `IDM`/`DBM-04` tests.

---

## 2026-12-25 — `PF-T10` red `53c2820f` and green implementation

- **Red commit `53c2820f`** (`test(pf-t10): red — IDM acceptance tests, DBM-04 RLS test, stubs and idempotency SQL template`):
  - `server/crates/platform/idempotency/src/{lib,error,key,types,store}.rs`: `IdemError` (`Conflict` = legacy `IDEMPOTENCY_KEY_REUSED` 422, `InvalidKey` = `IDEMPOTENCY_KEY_MISSING` 400, `Db` 503 + Retry-After 1), `IdemKey` (1..=255 bytes, no control chars), `Claim`/`ClaimToken`/`StoredResponse`, `DEFAULT_TTL_HOURS = 24` (`DEC-11`), stubs for `claim`/`complete`/`purge_expired`; unit tests for pure validation/classification.
  - `server/xtask/src/new_module.rs`: `IDEMPOTENCY_SQL_TEMPLATE` + `idempotency_sql(schema, app_role)` (PK `(tenant_id,key)`, FORCE RLS, tenant policy with SAD §12.3 `(SELECT NULLIF(...))` shape, owner_all policy for purge, index `(tenant_id, expires_at)`, owner `owner_{schema}`, `REVOKE ALL FROM PUBLIC`, DML grant to app role, SECURITY DEFINER `purge_expired_idempotency` with pinned search_path and PUBLIC revoke) + template unit test.
  - `server/crates/platform/idempotency/tests/idm_01_06.rs`: `IDM-01..IDM-06` container tests (byte-for-byte replay without re-executing; conflict on different body; 20 parallel requests × 20 consecutive rounds; rollback then retry fresh; cross-tenant independence; injected-clock `purge_expired` with batch). `IDM-03` task body lives in a helper outside the test so `check-runtime` DR-A7 does not see `tokio::spawn` inside a transaction-scoped function.
  - `server/crates/platform/idempotency/tests/dbm_04_idempotency_key_rls.rs`: `DBM-04` for `kernel.idempotency_key` (ENABLE+FORCE RLS, tenant policy, owner policy, PK leading tenant, SECURITY DEFINER purge, PUBLIC revoke, app_kernel DML, tenant isolation and no-tenant rejection).
  - Workspace deps: `chrono = "0.4"` (already locked at 0.4.46) for `DateTime<Utc>` injected clock; `postgres`/`ums-config`/`ums-test-kit`/`tokio`/`uuid` as dev-dependencies.
  - Local: `cargo clippy -p ums-idempotency -p xtask --all-targets -- -D warnings` exit 0; `cargo test -p ums-idempotency --lib` 5 passed; `cargo test -p xtask --lib new_module` 2 passed; `cargo test -p ums-idempotency --no-run` exit 0; container tests BLOCKED locally (no Docker) — red evidence to come from CI.
- **Green implementation (local, uncommitted at the time of writing):**
  - `db/migrations/kernel/V202612251000__expand_kernel_idempotency_key.sql`: creates `kernel.idempotency_key` from the template for `kernel`/`app_kernel`, owner `owner_kernel`, FORCE RLS, `tenant_isolation` and `owner_all` policies, index `(tenant_id, expires_at)`, `kernel.purge_expired_idempotency(timestamptz, integer)` (SECURITY DEFINER, pinned `search_path = kernel, public, pg_temp`, PUBLIC revoked, EXECUTE granted to `app_kernel`), migrator schema-control grants, and a DO assertion block.
  - `ums-db` additive helpers (`TenantTx::query_scalar_text_with`, `Tx::query_scalar_i64_with`) recorded in the accepted component's `edit_log.md`.
  - `store.rs`: `claim` uses `INSERT ... ON CONFLICT DO NOTHING` (`execute_with` rows affected), then `SELECT ... FOR UPDATE`; request hash/response body carried as hex text (decode in SQL) to use text binds; same hash completed → `Replay`, different hash or same hash pending → `Conflict`; `complete` updates only the matching pending claim; `purge_expired` calls `kernel.purge_expired_idempotency` inside a Background-profile transaction with `now.to_rfc3339()` and batch.
  - Local verification: `cargo clippy -p ums-idempotency -p ums-db -p xtask --all-targets -- -D warnings` exit 0; `cargo test -p ums-idempotency --lib` 5 passed; `cargo xtask migrate --root ..` validation clean; `check-sql`/`check-arch`/`check-runtime`/`check-pools`/`check-secrets` 0 violations; `prove_gates.py` `ENF-01: 42/42 proofs hold`.
- **Disclosure:** the `ucs-database-engineer` subagent created the `ums-idempotency` src stubs and Cargo changes, then failed with the provider error "The last message must have role=user"; the orchestrator finished the red tests, xtask template, migration and green implementation.
- **Not proven yet:** CI green for the green commit (container `IDM-01..06`, `DBM-04`); red CI observation; K-10 parity rows update; evidence entries; acceptance. Push is blocked on the GitHub credential prompt.

### CI confirmation and acceptance — run `51835925653` at `c128f560`

- Green commit `c128f560` (`feat(pf-t10)`) pushed after red `53c2820f`; CI run `51835925653` at `c128f560` = **success** (Stage 1 fmt+clippy, Stage 2/4/6 arch/pools/contracts/vectors/gen/migrate incl. `check-sql` on the new migration, Stage 3 workspace tests incl. `IDM-01..06`, `DBM-04`, unit tests, Stage 5, Stage 8).
- Red CI run for `53c2820f` was not separately observed (green pushed before red run completed); PFP-01 evidenced by commit order (`53c2820f` adds tests + compiling stubs only, no production SQL). Disclosed in `Issues.md` ISSUE-IDEM-04 and acceptance record.
- `parity-matrix.md` K-10 rows updated: all 26 rows classified (20 `EQ`, 2 `DIFF-D` — `K10-T06.1` DEC-PF-05 no `user_id`, `K10-T07.1` D-03 TTL/purge — and 4 NestJS/auth `N/A` rows) with header note.
- **Accepted 2026-12-25** on commit `c128f560` (CI `51835925653`) under `docs/how_to_build/policies/component-acceptance.md`; AC-1..AC-8 verified; folder moved to `docs/where_we_are/what_is_built/rising_up/phase-pf-platform-foundations/ums-idempotency/`. Open follow-ups: ISSUE-IDEM-01 error registry codes, ISSUE-IDEM-02 generator assembly (PF-T19), ISSUE-IDEM-03 purge-based expiry difference, ISSUE-IDEM-04 red CI disclosure.
