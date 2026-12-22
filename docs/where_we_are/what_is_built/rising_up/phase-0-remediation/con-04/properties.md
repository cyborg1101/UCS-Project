# CON-04 — Generated snapshots (`xtask gen`) and drift detection

| Field | Value |
|---|---|
| Component ID | `CON-04` |
| Name | Generated snapshots (`xtask gen`) and drift detection |
| Parent General plan | `what_to_build/General_plans/rising_up/MVP_Implementation_Plan.md` |
| Parent Mini plan | `what_to_build/Mini_plans/phase-0-remediation/plan.md` §7.3 (M5 task table), 8.1 (EC-20) |
| Status lane | `what_is_built` |
| Status | `accepted` |
| Owner | Contracts owner (M5) |

## Purpose

Generate the OpenAPI and Rust contract artefacts from their source and compare them against the committed snapshots, so a hand-edited snapshot is a failure rather than an undetected drift.

## Scope and boundaries

- **In scope:** `server/xtask/src/gen.rs`, `contracts/openapi/*`, and the comparison against committed artefacts.
- **Out of scope:** SP-08's client generation results (CON-01) and the web/mobile clients themselves.

## Dependencies

| Depends on | Kind | Evidence |
|---|---|---|
| `CON-01` | plan dependency | ``where_we_are/others/engineering_records/spikes/SP-08.md`` |
| `CON-02` | plan dependency | ``contracts/events/envelope.schema.json`` |

## Expected behaviour

`cargo xtask gen` regenerates the artefacts and fails when a committed snapshot differs from what the source produces; a manual edit to a snapshot is therefore caught.

## Acceptance criteria

From the plan: «التعديل اليدوي يُسقط الفحص» — a manual edit to a snapshot fails the check.

| # | Criterion | Evidence that settles it |
|---|---|---|
| AC-1 | Generated artefacts match the committed snapshots | `cargo xtask gen` → PASS, 7 artefacts match (observed in `m5-exit-audit.md` §6; committed `a866419`) |
| AC-2 | A manual snapshot edit is detected | `cargo xtask gen` re-derives and compares; drift is reported, not written |
| AC-3 | Only a 3.1 OpenAPI document is accepted | `accepts_a_31_document` / `rejects_a_30_document` / `rejects_non_json` tests in `gen.rs` |

## Canonical plan link

- Plan: `what_to_build/Mini_plans/phase-0-remediation/plan.md` §7.3 (M5 task table), 8.1 (EC-20)
- Work record: `where_we_are/what_is_built/rising_up/phase-0-remediation/execution_log.md`
- Records: `execution_log.md`, `Issues.md`, `edit_log.md`
