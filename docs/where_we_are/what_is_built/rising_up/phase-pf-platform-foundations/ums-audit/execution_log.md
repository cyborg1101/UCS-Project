# ums-audit — Execution log

**Newest summary at the top; chronology underneath.** Earlier entries are not rewritten.

## Status summary

| Date | Summary | Evidence | Next action |
|---|---|---|---|
| 2026-12-26 | Local Rust build env restored (zig cc wrapper + response-file handling); `ums-audit` local checks now pass | `cargo test -p ums-audit --lib` 8 passed; `cargo clippy -p ums-audit --all-targets -- -D warnings` exit 0; `cargo fmt -p ums-audit -- --check` exit 0 | local verification no longer BLOCKED; CI remains the container-test authority |
| 2026-12-25 | Post-acceptance independent code review (`ucs-code-reviewer`) and security review (`ucs-security-engineer`) both returned PASS-WITH-FINDINGS; findings recorded ISSUE-AUDIT-07..15; behaviour-neutral fixes M1/N5 applied; K07-T12.1 note narrowed | `properties.md` post-acceptance review block; `Issues.md` ISSUE-AUDIT-07..15; code-review findings M1..M6/N1..N7; security findings F-01..F-05 | component remains `accepted` (no criterion contradicted); follow-ups ISSUE-AUDIT-07..15; next PF-M4 task `PF-T12` |
| 2026-12-25 | `PF-T11` `ums-audit` **accepted** (`what_is_built`): `AUD-01..09` green in CI; all 17 K-07 rows classified `EQ`; `ISSUE-005` `BAS-05` classification recorded | CI run `51846429404` at `dd4b35fe` **success** (Stage 1/2/4/6/3/5/8; audit 8 unit + 7 `aud_01_09` + 1 `aud_07_anchor` tests); red `c22e1c9d` precedes green `a6a30b28`; local clippy/fmt/no-run/gates clean | moved to `what_is_built/rising_up/phase-pf-platform-foundations/ums-audit`; open follow-ups ISSUE-AUDIT-01..06; next PF-M4 task `PF-T12` |
| 2026-12-25 | `PF-T11` green `a6a30b28` CI failed Stage 3 on test-harness issues; fixed in `ec8f878c`, `b92baed6`, `dd4b35fe` | runs `51843273226` (blocking `postgres::Client` inside runtime + `postgres::Error` Display), `51845211047` (`bool::bigint` cast in `canonical()` probe), `51846429404` **success** | none |
| 2026-12-25 | `PF-T11` red `c22e1c9d` and green `a6a30b28` written and pushed | red CI run `51841713539` Stage 3 failure on the 7 `aud_01_09` tests (mixed stub + harness failures); green implementation adds `entry.rs`, `chainer.rs`, `verify.rs`, `partition.rs`, `anchor.rs`, `ums-db` `Tx` text-bind helpers, `ums-observability` partition-failure metric | local clippy/gates/test harness fixes, then CI |
| 2026-12-25 | Component claimed for `PF-M4` (`PF-T11`); exploration starts | starting commit `9e6e4993` (branch `main`, clean tree) | red-first `AUD-01..09`; K-07 parity rows; `ISSUE-005` classification per `BAS-05` |

---

## 2026-12-25 — Claim and start `PF-T11` `ums-audit`

- **Commit at start:** `9e6e4993` (branch `main`, clean tree).
- **Goal:** implement `ums-audit` per plan §5.10 / `PF-T11`: Rust `append` over the existing `audit.append` SQL,
  `Chainer` with the `DEC-PF-12` epoch lease and 2 s loop, `verify_chain` library function, `Anchorer` through
  `ObjectStore` to `audit-anchor`, `AUD-01..09`, K-07 parity rows, `ISSUE-005` (`AUD-08`).
- **Commands run:** none yet.
- **Outcome:** `NOT RUN` — component claimed and exploration started.
- **Not proven by this round:** every acceptance criterion.
- **Files touched:** `docs/where_we_are/in_building/ums-audit/*`.
- **Next action:** inspect existing `audit.*` SQL/migrations, guards, `ums-object-store` API, legacy K-07 oracle and
  parity-matrix K-07 rows; commit failing `AUD` tests.

---

## 2026-12-25 — `PF-T11` red `c22e1c9d` and green `a6a30b28`

- **Red commit `c22e1c9d`** (`test(pf-t11): red — audit append, chainer, verify, anchor and partition contracts`):
  - `server/crates/platform/audit/src/{lib,error,entry,chainer,verify,partition,anchor}.rs`: public contracts and
    compiling stubs — `AuditError` (`InvalidEntry` 400, `Db` retryable 503 with `RETRY_AFTER_SECONDS`, store error
    delegated to `StoreError` classification), `AuditEntry` (`deny_unknown_fields`, `AUDIT_ENTRY_FIELDS`,
    `FORBIDDEN_CONTENT_FIELDS`, `append`), `Chainer`/`ChainerOutcome`/`chain_pending` (`2 s` tick, `DEC-PF-12`
    lease name `kernel.audit_chainer`, default batch 1000), `verify_chain`/`ChainReport`/`ChainStatus`
    (`OK`/`BROKEN:<pos>`), `ensure_partition`/`PartitionReport`/`partition_failure_metrics`, `Anchorer`/
    `AnchorPayload`/`AnchorReport` (`DEFAULT_ANCHOR_BUCKET = audit-anchor`, hourly `ANCHOR_INTERVAL`).
  - `server/crates/platform/audit/tests/aud_01_09.rs` (`AUD-01..05`, `AUD-08`, `AUD-09`) and
    `tests/aud_07_anchor.rs` (`AUD-07`) container tests against real PostgreSQL 17 + PgBouncer + sealed OpenBao +
    SeaweedFS through `ums-test-kit`; `Cargo.toml`/`Cargo.lock` dev/deps.
  - CI run `51841713539` at `c22e1c9d`: Stage 3 failed on all 7 `aud_01_09` tests; **disclosed:** failures mixed
    intended stub rejections with test-harness defects (blocking `postgres::Client` calls inside the Tokio runtime;
    `postgres::Error` Display is only `"db error"`), fixed later in `ec8f878c`.
- **Green commit `a6a30b28`** (`feat(pf-t11): green — ums-audit append, chainer, verify, anchor and partition`):
  - `entry.rs`: `append` calls `SELECT audit.append($1::text, $2::text, $3::text::uuid, $4::text, $5::text::jsonb,
    $6::text)::bigint` inside the caller's `tenant_tx`, rejecting blank action before touching the DB.
  - `chainer.rs`: `Chainer::new`/`run_once`/`run_tenants`/`release_lease` over `ums_db::lease` in
    `kernel.leader_lease` via the `app_kernel` scheduler pool; active instance renews and executes
    `audit.chain_pending`, non-leader returns `NotLeader`, fenced renewal returns `Fenced`.
  - `verify.rs`: `verify_chain` over `audit.verify_chain(tenant, from, to)` parsed into `ChainStatus::Ok` /
    `Broken { position }`, anchored-segment handling.
  - `partition.rs`: `ensure_partition` calls `audit.ensure_month_partition(p_ts)` in a Background-profile
    transaction, reports `already_existed`, increments `ucs_audit_partition_failures_total` on failure.
  - `anchor.rs`: `Anchorer::anchor_tenant` reads the chain tip through the `audit_reader` pool, seals the JSON
    payload with `seal_object` (tenant DEK via Transit, AAD `{tenant}:{bucket}:{key}`), writes through
    `ObjectStore::put` to encrypted bucket `audit-anchor` at `anchors/{tenant}/{utc}.json`.
  - Additive `ums-db` helpers in `server/crates/platform/db/src/pool.rs`: `Tx::execute_with` and
    `Tx::query_scalar_text_with` (text parameters only).
  - Additive `ums-observability` metric in `server/crates/platform/observability/src/metrics.rs`:
    `ucs_audit_partition_failures_total` (`AUDIT_PARTITION_FAILURES_TOTAL`, in `ALL`, `inc_audit_partition_failure`,
    `audit_partition_failures_total`, Prometheus exposition).
  - Local checks: `cargo fmt -p ums-audit -- --check` exit 0; `cargo clippy -p ums-audit --all-targets -- -D warnings`
    exit 0; `cargo test -p ums-audit --lib` 8 passed; `cargo xtask check-arch/check-runtime/check-pools --root ..`
    0 violations; container tests BLOCKED locally (no Docker) — evidence comes from Linux CI (`DEC-17`).
- **CI fix commits (test-harness only, no production change):**
  - `ec8f878c` (`fix(pf-t11): run blocking admin queries outside the async runtime and assert PostgreSQL error
    messages`): split sync admin-client phases outside `rt.block_on` in `aud_01_09.rs`/`aud_07_anchor.rs`;
    `assert_rejected` formats `as_db_error()` severity/message.
  - `b92baed6` (`fix(pf-t11): cast canonical() comparison to bigint for query_scalar_i64`): replaced `::int`
    (sqlx INT4 vs i64 mismatch) with `::bigint`.
  - `dd4b35fe` (`fix(pf-t11): avoid bool-to-bigint cast in canonical() key-order probe`): `::bigint` on a boolean
    is not a PostgreSQL cast; use `CASE WHEN ... THEN 1::bigint ELSE 0::bigint END`.
  - CI runs at `a6a30b28` (`51843273226`) and `ec8f878c` (`51845211047`) failed only in Stage 3 (harness issues
    above); Stage 1, 2/4/6, 5, 8 and Blocked gates were success in both.
- **Disclosure:** earlier subagent attempts failed with provider errors; the orchestrator implemented and verified
  the task directly.

### CI confirmation and acceptance — run `51846429404` at `dd4b35fe`

- **CI run `51846429404` at `dd4b35fe` = success** (Stage 1 fmt+clippy, Stage 2/4/6 arch/pools/contracts/vectors/gen/
  migrate, Stage 3 workspace tests, Stage 5 migrate/hardening/invariants/seeds, Stage 8 document consistency,
  Blocked gates). Stage 3 log (`job 160288991404`) shows `ums-audit` unit tests `8 passed`, `tests/aud_01_09.rs`
  `7 passed` (`AUD-01`, `AUD-02`, `AUD-03`, `AUD-04`, `AUD-05`, `AUD-08`, `AUD-09`), `tests/aud_07_anchor.rs`
  `1 passed` (`AUD-07`).
- **`parity-matrix.md` K-07 rows:** all 17 rows classified `EQ` with the `ums-audit` test names; K-07
  classification note added.
- **`ISSUE-005` / `BAS-05`:** `legacy-issue-register.md` classifies `ISSUE-005` as `جزئية` (partial: non-superuser
  trigger disable + no external anchoring), not "carried"; `AUD-08` verifies the non-superuser owner cannot disable
  or drop the guard triggers, and `AUD-07` verifies the WORM anchor through `ObjectStore`; the legacy register is
  not rewritten and no legacy closure is claimed (recorded as ISSUE-AUDIT-01).
- **Accepted 2026-12-25** on commit `dd4b35fe` (CI `51846429404`) under
  `docs/how_to_build/policies/component-acceptance.md`; AC-1..AC-10 verified; folder moved to
  `docs/where_we_are/what_is_built/rising_up/phase-pf-platform-foundations/ums-audit/`. Open follow-ups
  ISSUE-AUDIT-01..06.

---

## 2026-12-25 — Post-acceptance independent reviews (code + security)

- **Commit at start:** `3f50d540` (branch `main`). Read-only reviews of the `c22e1c9d..dd4b35fe` diff and the
  acceptance docs commit `3f50d540`.
- **Code review (`ucs-code-reviewer`, read-only):** **PASS-WITH-FINDINGS** — no blocker/major; minor findings
  M1..M6, nits N1..N7. M1 canonical metric constant duplicated; M2 `LeaseLost` branch untested; M3 `AUD-05`
  nightly x20 not implemented/disclosed; M4 `K07-T12.1` parity row overstated; M5 acceptance block omitted the
  independent-review disclosure; M6 missing `(tenant_id, chain_pos)` index; N1 `aud_02` no owner/superuser DELETE;
  N2 `aud_09` metric assertion partly tautological; N3 `Fenced` wording; N4 `::bigint` wording; N5 stale RED-phase
  comment; N6 anchor no-chained-entry classified `InvalidEntry`; N7 second-precision anchor key.
- **Security review (`ucs-security-engineer`, read-only):** **PASS-WITH-FINDINGS** — 2 Medium (F-01 X-29
  validation only on top-level fields; F-02 partition pre-creation requires a `migrator` pool), 3 Low (F-03
  partition-failure metric is a private `Metrics` instance; F-04 anchor unconditional overwrite/key precision;
  F-05 cross-tenant verify surface / owner-chain RLS policy / `audit_reader` placement), plus residual risks.
- **Corrections to earlier entries (append-only rule):** the green entry above says fenced renewal returns
  `Fenced`; the actual enum variant is `ChainerOutcome::LeaseLost` (N3). The SQL shown there as
  `SELECT audit.append(...)::bigint` has no `::bigint` cast in `entry.rs` (N4).
- **Changes made:** `partition.rs` re-exports `ums_observability::metrics::AUDIT_PARTITION_FAILURES_TOTAL` (M1);
  `lib.rs` stale RED-phase comment replaced with delivered statement (N5); `parity-matrix.md` `K07-T12.1` note
  narrowed (M4/ISSUE-AUDIT-08); `Issues.md` ISSUE-AUDIT-07..15 added; `properties.md` AC-6/AC-9 scope notes and
  post-acceptance review block added (M5); `edit_log.md` rows added. Behaviour-neutral: no acceptance criterion
  contradicted; component remains `accepted`.
- **Commands run:** `cargo fmt -p ums-audit -- --check` exit 0; `cargo clippy -p ums-audit --all-targets -- -D
  warnings` and `cargo test -p ums-audit --lib` **BLOCKED** locally (host has no C compiler/linker: `cc-rs` cannot
  find `gcc.exe`); container tests BLOCKED on the Windows host (no Docker), verified in CI (`DEC-17`).
- **Not proven by this round:** review findings that need new container tests (ISSUE-AUDIT-07..15) are not fixed
  here; recorded as open follow-ups.

---

## 2026-12-26 — Local verification environment restored (correction to the review entry)

- **Correction:** the 2026-12-25 review entry recorded `cargo clippy`/`cargo test` as BLOCKED locally (no C
  compiler/linker). The environment was restored by using the existing local zig-cc wrapper in temp
  (`ziggcc.cmd`/`zigcc.py`) with `RUSTFLAGS="-L native=<rust gnu self-contained> -L native=C:\Windows\System32
  -L native=<temp ziglib>"` and the mingw-binutils `dlltool.exe` on `PATH`; the wrapper now passes
  response files through unless a `.def` input needs rewriting.
- **Commands run (2026-12-26, commit `aac41de3` + pending local edits):**
  - `cargo fmt -p ums-audit -- --check` → exit 0.
  - `cargo clippy -p ums-audit --all-targets -- -D warnings` → exit 0.
  - `cargo test -p ums-audit --lib` → 8 passed, 0 failed.
- **Outcome:** `PASS` for the local fmt/clippy/unit checks. Container tests (`aud_01_09`, `aud_07_anchor`) remain
  BLOCKED on this Windows host (no Docker) and are verified in Linux CI (`DEC-17`).
- **Not proven by this round:** nothing new; the M1/N5 edits compile and unit tests stay green.
