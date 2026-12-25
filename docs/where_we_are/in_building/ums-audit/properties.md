# ums-audit — audit append, chainer, verification and WORM anchorer

| Field | Value |
|---|---|
| Component ID | `ums-audit` |
| Name | `ums-audit` — Rust library over `audit.append`, `Chainer` with lease, `verify_chain`, `Anchorer` |
| Parent General plan | `what_to_build/General_plans/rising_up/rising_up.md` |
| Parent Mini plan | `what_to_build/Mini_plans/phase-pf-platform-foundations/plan.md` §5.10, §9.4 `PF-T11` |
| Status lane | `in_building` |
| Status | `active` |
| Owner | WS-3 / Messaging lead |

## Purpose

Provide the `ums-audit` capability of SAD v3.2 §15.5, §7.6, §12.5: `audit.append()` in the same transaction as
the operation, `audit.chain_pending()` every 2 s from the scheduler role under the epoch-fenced lease
(`DEC-PF-12`), WORM anchor every hour to bucket `audit-anchor` through `ObjectStore`, append-only enforcement
and chain verification; no personal data in entries (`X-29`).

## Scope and boundaries

- **In scope:** `PF-T11`: Rust `append` over the existing `audit.append` SQL; `Chainer` with `DEC-PF-12` lease
  and 2 s loop (wired into scheduler in `PF-T19`); `verify_chain` library function; `Anchorer` through
  `ObjectStore`; `AUD-01..09`; K-07 parity rows; `ISSUE-005` classified and tested per `BAS-05`.
- **Out of scope:** operator-facing export/verification CLI (P5); scheduling in the composition root (`PF-T19`);
  audit partition SQL already migrated (`V202612061020`, `V202612061050`, `V202612061100`); production/WORM S3
  product choice (`SAD-OI-23`).

## Dependencies

| Depends on | Kind | Evidence |
|---|---|---|
| `PF-T08` | plan dependency (`T11 -> T08`) | `ums-db` accepted (`pf-m3-completion-2026-12-25.md`) |
| `PF-T15` | plan dependency for `AUD-07` (`T11 -> T15`) | `ums-object-store` accepted (`pf-m3-completion-2026-12-25.md`) |
| `DEC-PF-12` | lease in `kernel.leader_lease` via `app_kernel` scheduler pool | `pf-decisions-log.md`; ADR-49 |
| SAD v3.2 §15.5, §7.6, §12.5, §12.2 | requirement | `docs/what_to_build/SAD/SAD_v3.2.md` |
| `audit.*` SQL already migrated | existing objects | `db/migrations/_platform/V202612061020__expand_platform_audit.sql`, `V202612061050`, `V202612061100` |

## Expected behaviour

- `append(tx, entry)` calls `audit.append(...)` inside the caller's `tenant_tx`; a rolled-back transaction leaves
  no entry (`AUD-01`). Entries reject undefined fields and carry no content/personal data (`AUD-06`, `X-29`).
- `audit.audit_entry` is append-only for every application role (`AUD-02`); the trigger/guard cannot be disabled
  by a non-superuser owner (`AUD-08`, `ISSUE-005`).
- `Chainer` takes the epoch-fenced lease (`DEC-PF-12`), calls `audit.chain_pending` every 2 s; two instances
  one active/one idle; concurrent invocation leaves a valid chain (`AUD-03`, `AUD-05`).
- `verify_chain` reports the first bad position when a chained entry is tampered (`AUD-04`).
- `Anchorer` writes the latest hash to `audit-anchor` through `ObjectStore` (`AUD-07`).
- `audit.ensure_month_partition` is callable (wrapper only if `AUD-09` shows needed); failure raises the alert
  metric (SAD §12.5).

## Acceptance criteria

From plan §5.10 and task card `PF-T11` (quoted):

| # | Criterion (plan wording) | Evidence that settles it |
|---|---|---|
| AC-1 | `AUD-01` `append` inside a rolled-back transaction leaves no entry | pending |
| AC-2 | `AUD-02` `UPDATE` or `DELETE` on `audit.audit_entry` is rejected for every application role (append-only) | pending |
| AC-3 | `AUD-03` `chain_pending` links entries and `verify_chain` succeeds | pending |
| AC-4 | `AUD-04` Tampering with a chained entry (superuser in test) is detected by `verify_chain`, which reports the position | pending |
| AC-5 | `AUD-05` Two chainer instances: one active, one idle (epoch); concurrent `chain_pending` invocation leaves a valid chain (`DEC-PF-12`) | pending |
| AC-6 | `AUD-06` `AuditEntry` rejects undefined fields; a static check confirms the type has no content fields (`X-29`) | pending |
| AC-7 | `AUD-07` The anchor is written to a bucket through `ObjectStore` and carries the latest hash | pending |
| AC-8 | `AUD-08` `ISSUE-005`: a non-superuser owner cannot disable the audit trigger, or the constraint is recorded as `BAS-05` classified it | pending |
| AC-9 | `AUD-09` Monthly partitions of `audit.audit_entry` are pre-created by a callable function; failure to create raises the alert metric (SAD §12.5). Scheduling is `KRN-10` | pending |
| AC-10 | `PF-T11` done-when: "tests green; `K-07` parity rows closed; `ISSUE-005` classified and tested per `BAS-05`." | pending |

## Canonical plan link

- Plan: `what_to_build/Mini_plans/phase-pf-platform-foundations/plan.md` §5.10, §9.4 `PF-T11`
- Records: `execution_log.md`, `Issues.md`, `edit_log.md`
