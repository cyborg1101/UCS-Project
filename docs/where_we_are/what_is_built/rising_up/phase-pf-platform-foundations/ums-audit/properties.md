# ums-audit — audit append, chainer, verification and WORM anchorer

| Field | Value |
|---|---|
| Component ID | `ums-audit` |
| Name | `ums-audit` — Rust library over `audit.append`, `Chainer` with lease, `verify_chain`, `Anchorer` |
| Parent General plan | `what_to_build/General_plans/rising_up/rising_up.md` |
| Parent Mini plan | `what_to_build/Mini_plans/phase-pf-platform-foundations/plan.md` §5.10, §9.4 `PF-T11` |
| Status lane | `what_is_built` |
| Status | `accepted` |
| Owner | WS-3 / Messaging lead |

## Purpose

Provide the `ums-audit` capability of SAD v3.2 §15.5, §7.6, §12.5: `audit.append()` in the same transaction as
the operation, `audit.chain_pending()` every 2 s from the scheduler role under the epoch-fenced lease
(`DEC-PF-12`), WORM anchor every hour to bucket `audit-anchor` through `ObjectStore`, append-only enforcement
and chain verification; no personal data in entries (`X-29`).

## Scope and boundaries

- **In scope:** `PF-T11`: Rust `append` over the existing `audit.append` SQL; `Chainer` with `DEC-PF-12` lease
  and 2 s loop (wired into scheduler in `PF-T19`); `verify_chain` library function; `Anchorer` through
  `ObjectStore`; scheduler-callable partition wrapper `ensure_partition` (`AUD-09`); `AUD-01..09`; K-07 parity
  rows; `ISSUE-005` classified and tested per `BAS-05`.
- **Out of scope:** operator-facing export/verification CLI (P5); scheduling in the composition root (`PF-T19`,
  `KRN-10` for partitions); audit partition SQL already migrated (`V202612061020`, `V202612061050`,
  `V202612061100`); production/WORM S3 product choice (`SAD-OI-23`).

## Dependencies

| Depends on | Kind | Evidence |
|---|---|---|
| `PF-T08` | plan dependency (`T11 -> T08`) | `ums-db` accepted (`pf-m3-completion-2026-12-25.md`) |
| `PF-T15` | plan dependency for `AUD-07` (`T11 -> T15`) | `ums-object-store` accepted (`pf-m3-completion-2026-12-25.md`) |
| `DEC-PF-12` | lease in `kernel.leader_lease` via `app_kernel` scheduler pool | `pf-decisions-log.md`; ADR-49 |
| SAD v3.2 §15.5, §7.6, §12.5, §12.2 | requirement | `docs/what_to_build/SAD/SAD_v3.2.md` |
| `audit.*` SQL already migrated | existing objects | `db/migrations/_platform/V202612061020__expand_platform_audit.sql`, `V202612061050`, `V202612061100`; `db/hardening/0001`, `0002` |

## Expected behaviour

- `append(tx, entry)` calls `audit.append(...)` inside the caller's `tenant_tx`; a rolled-back transaction leaves
  no entry (`AUD-01`). Entries reject undefined top-level fields and the type declares no content fields
  (`AUD-06`, `X-29`); runtime validation of free-text/`details` content is open as ISSUE-AUDIT-11.
- `audit.audit_entry` is append-only for every application role (`AUD-02`); the trigger/guard cannot be disabled
  by a non-superuser owner (`AUD-08`, `ISSUE-005`).
- `Chainer` takes the epoch-fenced lease (`DEC-PF-12`), calls `audit.chain_pending` every 2 s; two instances
  one active/one idle; concurrent invocation leaves a valid chain (`AUD-03`, `AUD-05`).
- `verify_chain` reports the first bad position when a chained entry is tampered (`AUD-04`).
- `Anchorer` writes the latest hash to the encrypted `audit-anchor` bucket through `ObjectStore` (`AUD-07`).
- `ensure_partition` calls `audit.ensure_month_partition` and increments `ucs_audit_partition_failures_total`
  when the call fails (`AUD-09`, SAD §12.5).

## Acceptance criteria

From plan §5.10 and task card `PF-T11` (quoted):

| # | Criterion (plan wording) | Evidence that settles it |
|---|---|---|
| AC-1 | `AUD-01` `append` inside a rolled-back transaction leaves no entry | `aud_01_append_is_transactional_captures_context_and_rejects_blank_action` (rolled-back `tenant_tx` leaves 0 `TEST.ROLLBACK` rows; committed append persists 1 row with `seq > 0`; blank action returns `AuditError::InvalidEntry`); red `c22e1c9d`, green `a6a30b28`, harness fixes `ec8f878c`/`b92baed6`/`dd4b35fe`; **PASS** in CI run `51846429404` Stage 3 at `dd4b35fe` |
| AC-2 | `AUD-02` `UPDATE` or `DELETE` on `audit.audit_entry` is rejected for every application role (append-only) | `aud_02_update_delete_truncate_rejected_for_app_roles_owner_and_superuser`: `app_identity` UPDATE/DELETE/TRUNCATE/SELECT refused (privilege / append-only), `migrator` owner UPDATE and TRUNCATE refused (append-only), `postgres` superuser UPDATE and TRUNCATE refused (append-only), seeded row unchanged; **PASS** in CI `51846429404` Stage 3 |
| AC-3 | `AUD-03` `chain_pending` links entries and `verify_chain` succeeds | `aud_03_chain_pending_links_entries_and_verify_chain_succeeds`: tenant A seals 3, tenant B seals 2, re-run seals 0, `verify_chain` Ok for both tenants and for segment 2..=3, `chain_pos` dense 1..3 with `entry_hash` non-null, `audit.canonical()` key-order independent; **PASS** in CI `51846429404` Stage 3 |
| AC-4 | `AUD-04` Tampering with a chained entry (superuser in test) is detected by `verify_chain`, which reports the position | `aud_04_tampering_with_a_chained_entry_is_detected_and_position_reported`: transaction-local `session_replication_role = replica` superuser breach alters `chain_pos = 2`; `verify_chain` returns `ChainStatus::Broken { position: 2 }` and `broken_at() == Some(2)`; prefix 1..=1 still verifies; **PASS** in CI `51846429404` Stage 3 |
| AC-5 | `AUD-05` Two chainer instances: one active, one idle (epoch); concurrent `chain_pending` invocation leaves a valid chain (`DEC-PF-12`) | `aud_05_two_chainer_instances_one_active_one_idle_and_concurrent_chain_pending_is_valid`: `Chainer::run_once` links 3 under lease with `epoch > 0`, second instance returns `ChainerOutcome::NotLeader`, renewal keeps the same epoch and links 0, release then takeover bumps the fencing epoch; two concurrent `chain_pending` calls seal 5 rows together and `verify_chain` stays Ok with dense chain 1..=8; **PASS** in CI `51846429404` Stage 3 |
| AC-6 | `AUD-06` `AuditEntry` rejects undefined fields; a static check confirms the type has no content fields (`X-29`) | `entry::tests::audit_entry_rejects_undefined_fields` (serde `deny_unknown_fields`: `content` field rejected), `entry::tests::audit_entry_type_has_no_content_fields_static_check` (`AUDIT_ENTRY_FIELDS` exactly `action, resource_type, resource_id, purpose, details, actor_role`; `FORBIDDEN_CONTENT_FIELDS` absent), `entry::tests::audit_entry_rejects_blank_action`; **PASS** in CI `51846429404` Stage 3 (8 unit tests). Scope note: the static check covers top-level fields only; nested `details`/free-text content validation is open as ISSUE-AUDIT-11 (security review F-01) |
| AC-7 | `AUD-07` The anchor is written to a bucket through `ObjectStore` and carries the latest hash | `aud_07_anchor_is_written_through_object_store_and_carries_latest_hash`: encrypted `audit-anchor` bucket created in SeaweedFS, `Anchorer::anchor_tenant` writes sealed JSON to `anchors/{tenant}/{utc}.json`, object round-trips through `ObjectStore::get` + `open_object` (AAD bound to tenant/bucket/key), payload carries `chain_pos = 2` and the chain-tip `entry_hash`, raw S3 bytes expose neither hash nor schema, and the payload hash equals the database tip; **PASS** in CI `51846429404` Stage 3 |
| AC-8 | `AUD-08` `ISSUE-005`: a non-superuser owner cannot disable the audit trigger, or the constraint is recorded as `BAS-05` classified it | `aud_08_non_superuser_owner_cannot_disable_the_audit_guard_triggers`: owner (`migrator`) is not superuser; `ALTER TABLE ... DISABLE TRIGGER` for `audit_entry_immutable` and `audit_entry_no_truncate` and `DROP TRIGGER` are refused; both guard triggers remain installed and enabled; **PASS** in CI `51846429404` Stage 3. `ISSUE-005` is classified `جزئية` (partial) in `legacy-issue-register.md` (`BAS-05`), so no legacy closure is claimed (see `Issues.md` ISSUE-AUDIT-01; production WORM product remains `SAD-OI-23`) |
| AC-9 | `AUD-09` Monthly partitions of `audit.audit_entry` are pre-created by a callable function; failure to create raises the alert metric (SAD §12.5). Scheduling is `KRN-10` | `aud_09_future_month_partition_is_precreated_and_failure_raises_alert_metric`: `ensure_partition` creates the future month partition via `audit.ensure_month_partition` (`already_existed = false`, then `true` on re-run, TRUNCATE guard attached), and a role without EXECUTE returns `AuditError::Db` while `ucs_audit_partition_failures_total` changes; **PASS** in CI `51846429404` Stage 3. Scope note: the counter lives in the crate's private `Metrics` instance, not a process-wide `/metrics` registry (ISSUE-AUDIT-13, security review F-03); the executor role is `migrator` (ISSUE-AUDIT-12) |
| AC-10 | `PF-T11` done-when: "tests green; `K-07` parity rows closed; `ISSUE-005` classified and tested per `BAS-05`." | **PASS**: CI `51846429404` at `dd4b35fe` success (Stage 1/2/4/6/3/5/8; audit 8 unit + 7 `aud_01_09` + 1 `aud_07_anchor` tests green); all 17 K-07 rows classified `EQ` in `parity-matrix.md` (K-07 classification note); `ISSUE-005` `BAS-05` classification recorded in `Issues.md` ISSUE-AUDIT-01 |

## Acceptance record

| Field | Value |
|---|---|
| Component | `ums-audit` |
| Accepted by | ucs-agent (Orchestrator), evidence-based acceptance under `docs/how_to_build/policies/component-acceptance.md` |
| Date | 2026-12-25 |
| Commit | `dd4b35fe` (CI run `51846429404` success; red commit `c22e1c9d` precedes green `a6a30b28`; green-commit CI runs `51843273226`, `51845211047` failed only in Stage 3 on test-harness issues fixed in `ec8f878c`, `b92baed6`, `dd4b35fe`) |
| Criteria accepted | AC-1..AC-10 (`AUD-01..09`, K-07 parity closed, `ISSUE-005` classified) |
| Criteria **not** accepted | — |

Disclosed: the red commit `c22e1c9d` CI run `51841713539` failed Stage 3 on all seven `aud_01_09` tests, but the
failures mixed intended stub rejections with two test-harness defects (blocking `postgres::Client` calls inside a
Tokio runtime; `postgres::Error` Display only `"db error"`), fixed in `ec8f878c`; the green commit's CI run
`51843273226` failed Stage 3 for the same harness defects, then `ec8f878c` failed only on the `audit.canonical()`
probe cast (`bool::bigint` invalid), fixed in `b92baed6`/`dd4b35fe`. Container tests (`aud_01_09`, `aud_07_anchor`)
are BLOCKED on the Windows host (no Docker) and verified in Linux CI (`DEC-17`). Open follow-ups (`Issues.md`):
ISSUE-AUDIT-01 `ISSUE-005` legacy register not rewritten; ISSUE-AUDIT-02 scheduler wiring/tenant enumeration
(`PF-T19`); ISSUE-AUDIT-03 partition executor grants (`PF-T19`/`KRN-10`); ISSUE-AUDIT-04 audit error codes not in
`contracts/errors/error-codes.json`; ISSUE-AUDIT-05 `Anchorer` hourly scheduling + production WORM product
(`PF-T19`, `SAD-OI-23`); ISSUE-AUDIT-06 test-harness defect disclosure; ISSUE-AUDIT-07 `AUD-05` nightly x20
repetition not implemented; ISSUE-AUDIT-08 `K07-T12.1` future-dated insert not asserted; ISSUE-AUDIT-09
`LeaseLost` branch untested; ISSUE-AUDIT-10 missing `(tenant_id, chain_pos)` index; ISSUE-AUDIT-11 X-29
runtime validation of `details`/free text; ISSUE-AUDIT-12 partition pre-creation requires a `migrator` pool;
ISSUE-AUDIT-13 partition-failure metric is a private `Metrics` instance; ISSUE-AUDIT-14 anchor overwrite/key
precision; ISSUE-AUDIT-15 cross-tenant verify surface / owner-chain RLS policy / `audit_reader` placement.

**Post-acceptance independent review (2026-12-25):** two read-only reviews of the `c22e1c9d..dd4b35fe` diff were
performed after acceptance — `ucs-code-reviewer` (PASS-WITH-FINDINGS, minor/nits: M1..M6, N1..N7) and
`ucs-security-engineer` (PASS-WITH-FINDINGS, 2 Medium F-01/F-02, 3 Low F-03..F-05). Findings were recorded as
ISSUE-AUDIT-07..15; the two behaviour-neutral code fixes (M1 canonical metric constant, N5 stale RED-phase
comment) are in `edit_log.md`. No acceptance criterion was found to be contradicted; the AC-6 and AC-9 scope
notes above narrow the previously overstated wording.

## Canonical plan link

- Plan: `what_to_build/Mini_plans/phase-pf-platform-foundations/plan.md` §5.10, §9.4 `PF-T11`
- Records: `execution_log.md`, `Issues.md`, `edit_log.md`
