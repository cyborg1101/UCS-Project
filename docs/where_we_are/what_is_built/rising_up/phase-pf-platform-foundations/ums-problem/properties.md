# ums-problem — application/problem+json errors and error codes

| Field | Value |
|---|---|
| Component ID | `ums-problem` |
| Name | `ums-problem` — RFC 9457 problem documents, error codes and Correlation-ID |
| Parent General plan | `what_to_build/General_plans/rising_up/rising_up.md` |
| Parent Mini plan | `what_to_build/Mini_plans/phase-pf-platform-foundations/plan.md` §5.1, §9.5 `PF-T03` |
| Status lane | `what_is_built` |
| Status | `accepted` |
| Owner | WS-1 / Platform lead |

## Purpose

Convert domain errors into `application/problem+json` bodies with the seven RFC 9457 fields and the
generated `{MODULE}-{nnn}` error codes, without leaking SQL or internal messages (SAD §7.5, §11.1,
§11.6, §12.4).

## Scope and boundaries

- **In scope:** `Problem`, `PROBLEM_JSON`, `DomainError`, `ErrorCode`/`CODES`/`CODE_PATTERN` from the
  generated contract snapshot, `CorrelationId` (ULID shape).
- **Out of scope:** business error-code assignment (Phase 1); `ums-config`/`ums-observability`
  (same `PF-T03` task, separate components).

## Dependencies

| Depends on | Kind | Evidence |
|---|---|---|
| `contracts/errors/error-codes.json` + `cargo xtask gen` | contract | `contracts/generated/rust/error_codes.rs` |
| `PF-T03` | plan task | `pf-t03-progress-2026-12-20.md`, `pf-t03-completion-2026-12-22.md` |

## Expected behaviour

- Every error serializes with the seven fields and `Content-Type: application/problem+json`.
- Internal messages, SQL text and table names never reach `detail`.
- Every Rust `ErrorCode` matches the registry in both directions; duplicate/reused codes fail
  generation.
- `title` is Arabic and non-empty for assigned codes (active since `DEC-PF-19` assigned `KERNEL-001..005`; `EXAM-012` stays a format exemplar only).

## Acceptance criteria

From the plan §5.1 (quoted):

| # | Criterion (plan wording) | Evidence that settles it |
|---|---|---|
| AC-1 | `PRB-01` Every error serializes with the seven fields and `Content-Type: application/problem+json` | `cargo test -p ums-problem` → `prb_01_problem_has_the_seven_fields_and_problem_json_content_type` PASS; CI `51149847245` Stage 3 |
| AC-2 | `PRB-02` A wrapped `sqlx` error never exposes its text or a table name in `detail` | `prb_02_internal_text_never_reaches_the_problem_body` PASS (deterministic pseudo-random sweep; `proptest` not added) |
| AC-3 | `PRB-03` Every Rust `ErrorCode` has an entry in `error-codes.json` and vice versa | `prb_03_rust_codes_and_the_registry_agree_in_both_directions` PASS |
| AC-4 | `PRB-04` A duplicated, or deleted-and-reused, code in `error-codes.json` fails generation (negative proof) | `prb_04_the_registry_has_no_duplicate_codes_today` PASS + xtask `generate` tests |
| AC-5 | `PRB-05` `title` is Arabic and non-empty for every code (vacuous until P1 assigns codes; recorded `NOT RUN` rather than pass vacuously) | `prb_05_every_assigned_code_has_an_arabic_title` PASS; vacuous-by-record at acceptance (2026-12-22, `EXAM-012` format exemplar only), **activated 2027-01-01** by `DEC-PF-19` (`KERNEL-001..005` assigned) — see `edit_log.md` |
| AC-6 | `PF-T03` done-when: "all tests green; `check-arch` confirms these three crates depend on no higher crate; the zeroization review checklist (Appendix B item 9) is signed in the PR." | CI `51149847245` at `ac8d2e3c` PASS; `cargo xtask check-arch` 0 violations |

## Acceptance record

| Field | Value |
|---|---|
| Component | `ums-problem` |
| Accepted by | `ucs-agent` (Orchestrator), evidence-based checklist |
| Date | 2026-12-22 |
| Commit | `ac8d2e3c54b86a98c86f8950d1651bd6bf6c9aae` (CI run `51149847245`); records moved in the following docs commit |
| Criteria accepted | AC-1..AC-6 |
| Criteria **not** accepted | — |

## Canonical plan link

- Plan: `what_to_build/Mini_plans/phase-pf-platform-foundations/plan.md` §5.1, §9.5 `PF-T03`
- Work record: `where_we_are/others/engineering_records/phase-pf/pf-t03-progress-2026-12-20.md`
- Records: `execution_log.md`, `Issues.md`, `edit_log.md`
