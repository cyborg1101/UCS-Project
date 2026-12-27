# ums-messaging — Execution log

**Newest summary at the top; chronology underneath.** Earlier entries are not rewritten.

## Status summary

| Date | Summary | Evidence | Next action |
|---|---|---|---|
| 2026-12-26 | `PF-T12` RED phase committed: CF-PF-11 envelope contract + regenerated types, outbox SQL template, retention migration, `ums-messaging` stubs, `relay-harness`, `MSG-T01..T09`/`MSG-E01..E04` tests | unit tests 14 passed; `cargo xtask check-arch/check-sql/check-runtime/check-pools/check-contracts/gen/check-trace/check-doc` 0 violations; container tests compile, BLOCKED locally (no Docker) | push red, observe CI Stage 3 failure for intended reason; then green implementation |
| 2026-12-25 | Component claimed for `PF-M4` (`PF-T12`); exploration starts | starting commit `3f50d540` (branch `main`; untracked graphify files and modified `AGENTS.md` preserved) | red-first `MSG-T01/T02/T03/T06/T07/T08/T09`, `MSG-E01..E04`; K-08 parity rows |

---

## 2026-12-25 — Claim and start `PF-T12` `ums-messaging`

- **Commit at start:** `3f50d540` (branch `main`; pre-existing untracked `.graphifyignore`, `.opencode/plugins/`,
  `.opencode/skills/graphify/`, `graphify-out/` and modified `AGENTS.md` left untouched).
- **Goal:** implement `PF-T12` part A of `ums-messaging` per plan §5.11: Envelope types generated from
  `envelope.schema.json` with the `CF-PF-11` aggregate-ordering fields in a new `schema_version`; outbox SQL template
  fragment; Rust `outbox_write`; `Relay::run_once` per §5.11.2; failpoints (`DEC-PF-13`); publish `relay:wake`;
  `relay-harness` test binary; `purge_retention`; `MSG-T01/T02/T03/T06/T07/T08/T09`; `MSG-E01..E04`; `K-08` parity.
- **Commands run:** none yet.
- **Outcome:** `NOT RUN` — component claimed and exploration started.
- **Not proven by this round:** every acceptance criterion.
- **Files touched:** `docs/where_we_are/in_building/ums-messaging/*`.
- **Next action:** inspect existing `messaging.*`/`kernel.*` SQL, `contracts/events/envelope.schema.json`,
  `contracts/generated/rust/envelope.rs`, `xtask gen`/`contracts` paths, legacy K-08 oracle and parity rows; commit
  failing `MSG` tests.

---

## 2026-12-26 — `PF-T12` RED phase

- **Commit at start:** `6d233e65` (branch `main`, after `git pull` of the agent-env commits `a7bc7d7f`/`6d233e65`;
  the PF-T12 work was stashed/restored around the fast-forward). A parallel agent works on PF-T14 in a separate
  worktree; shared files (`source-map.md`, `parity-matrix.md`, `pf-evidence.jsonl`, `server/tests/Cargo.toml`) are
  not touched here beyond what PF-T12 needs.
- **Contract change (CF-PF-11):** `contracts/events/envelope.schema.json` adds nullable optional `aggregate_id`
  (uuid) and `aggregate_seq` (integer) with `x-envelope-version: 2`; the eight §17.3 fields stay required so old
  envelopes remain valid (`MSG-T06`). `server/xtask/src/contracts.rs` keeps `ENVELOPE_FIELDS` as the 8 required
  fields, adds `ENVELOPE_OPTIONAL_FIELDS`, validates the optional fields as nullable/non-required, generates
  `Option<Uuid>`/`Option<i64>` plus `ENVELOPE_OPTIONAL_FIELDS` and self-contained `Uuid`/`Timestamp` imports.
  `cargo xtask gen --write` regenerated `contracts/generated/rust/envelope.rs` and the three OpenAPI snapshots.
- **Outbox template:** `server/crates/platform/messaging/sql/outbox.sql` (table, FORCE RLS tenant policy, owner
  policy, `outbox_fetch`/`outbox_ack`/`purge_outbox` SECURITY DEFINER functions, `app_relay` EXECUTE only);
  rendered by `ums_messaging::outbox_sql` and `xtask new_module::outbox_sql` (single source, unit tests).
- **Retention migration:** `db/migrations/_platform/V202612261000__expand_messaging_retention.sql` adds
  `messaging.purge_event_dedup` (30 d), `messaging.purge_event_log` (90 d), `messaging.purge_outbox` (sent only,
  7 d, skips schemas without an outbox), SECURITY DEFINER with pinned `search_path`, EXECUTE to `app_relay`.
- **Metric:** `ucs_messaging_partition_failures_total` added to `ums-observability` (recorded in its `edit_log.md`).
- **Rust stubs (`ums-messaging`):** `envelope` (generated types), `error` (`MsgError`), `schema` (`SchemaName`,
  sixteen approved schemas, ISSUE-011 validation), `outbox` (`outbox_write`, `outbox_lag`), `relay` (`Relay`,
  `RelayConfig`, `RelayOutcome`), `purge` (`purge_retention`, `ensure_event_log_partitions`, `PurgeReport`),
  `wake` (`WakeNotifier`, `relay:wake`), `failpoints` (Cargo feature `failpoints`, `DEC-PF-13`). Stubs return
  `Err(MsgError::Db("... not implemented yet (PF-T12 red)"))`.
- **Tests:** `tests/msg_01_09.rs` (`MSG-T01`, `MSG-T03`, `MSG-T07`, `MSG-T08`, `MSG-T09`), `tests/msg_e01_e04.rs`
  (`MSG-E01`, `MSG-E02` gated by the `failpoints` feature, `MSG-E03` 20 iterations), `src/envelope.rs` unit tests
  (`MSG-T02`, `MSG-T06`), `src/schema.rs` (ISSUE-011 parity), `tests/msg_e04.rs` in `ums-system-tests` against
  `src/bin/relay-harness.rs` (`MSG-E04`, 20 iterations, Unix-only). `justfile rust-test` enables
  `--features ums-messaging/failpoints` (test builds only; CI release check unchanged).
- **Commands run:** `cargo fmt --all -- --check` exit 0; `cargo clippy -p ums-messaging -p ums-observability
  -p xtask -p ums-system-tests --all-targets --features ums-messaging/failpoints -- -D warnings` exit 0;
  `cargo test -p ums-messaging --lib --features failpoints` 14 passed; `cargo test -p ums-observability --lib
  --test obs_unit` 3 passed; `cargo test -p xtask` 69 passed; `cargo test -p ums-messaging --features failpoints
  --no-run` compiled all three test targets; `cargo test -p ums-system-tests --no-run` compiled the harness and
  `msg_e04`; `cargo xtask check-arch/check-sql/check-runtime/check-pools/check-contracts/gen/check-trace/check-doc`
  all 0 violations; `cargo xtask migrate --root ..` validation clean (new migration listed).
- **Outcome:** `RED` committed; unit tests for the contract pass, container tests compile and are BLOCKED locally
  (no Docker) — they must fail in Linux CI Stage 3 against the stubs.
- **Not proven by this round:** every container acceptance criterion; the green behaviour; K-08 parity rows.
- **Next action:** push the red commit, observe CI failure for the intended reason, then implement the green
  behaviour (`outbox_write`, `Relay::run_once`, `purge_retention`, `ensure_event_log_partitions`, failpoints).
