# `engineering_records/` — dated execution evidence

A record here states **what was executed, the exact command, and the observed result** at a date. It is
not a plan (`../../../what_to_build/`) and not a tracker (`../../remediation/`).

| Folder | Content |
|---|---|
| `phase-0/` | `g0-exit-report.md` (Phase 0 exit report; `GAT-01` signed and `G0-EXIT` opened 2026-12-16) and `phase0-hardening-and-repository-hygiene-report.md` |
| `phase-pf/` | Records for the Platform Foundations phase: `pf-entry-report.md` (`PF-T00`), `pf-plan-reconciliation-2026-12-17.md`, `pf-t03-progress-2026-12-20.md`, `pf-t02-progress-2026-12-22.md`, `parity-matrix.md`, `legacy-test-count.txt`, `pf-evidence.jsonl` |
| `spikes/` | `SP-01.md` (PgBouncer per-user `pool_size`, `SPK-01`) and `SP-08.md` (the OpenAPI 3.1 client-generation spike, SAD §22.4) |
| `security/` | `rls-threat-model.md` — the RLS / tenant-context threat assessment |
| `agent-environment/` | `agent-environment-v2-changelog.md` — what a prior agent-environment revision changed |
| `reorganizations/` | `documentation-reorganization-report.md` (2026-11-19), `docs-restructuring-2026-12-10.md`, `docs-restructuring-2026-12-12.md`, `docs-restructuring-2026-12-20.md`, and `legacy-indexes/` (`engineering-README.md` and `remediation-README.md`, the former indexes preserved) |

Component task reports moved on 2026-12-20 (with the acceptance/move recorded in
`docs-restructuring-2026-12-20.md`) to their component folders — they are not duplicated here:
`../../what_is_built/rising_up/phase-0-remediation/ci-01/reports/ci-01.md` (`ci-02`, `ci-03` likewise),
`db-01/reports/db-01-role-inventory.md`, `db-05/reports/db-parity-report.md`,
`enf-02/reports/enf-02.md`, and the cross-component M5 exit audit at
`../../remediation/reports/m5-exit-audit.md`.

## Rules (carried from the former `docs/where_we_are/others/engineering_records/README.md`)

1. A report states what was actually run and observed. Mark unexecuted checks `NOT RUN` or `BLOCKED`;
   never infer `PASS`.
2. Reports are dated. Re-run relevant checks before relying on an old result.
3. An ADR records a decision; a *proposed* ADR is not accepted. Do not implement an open owner decision.
4. Do not put requirements, accepted scope or architecture here — link to `what_to_build/`.
5. Issue status belongs in `../../remediation/MASTER_REMEDIATION_TRACKER.md`, not in a report.
6. Do not edit a historical report to change its conclusion. Add a dated follow-up instead.

## Which task reports exist, and which do not

| Task | Report |
|---|---|
| CI-01 / CI-02 / CI-03 | `../../what_is_built/rising_up/phase-0-remediation/ci-01/reports/ci-01.md`, `ci-02/reports/ci-02.md`, `ci-03/reports/ci-03.md` (moved 2026-12-20) |
| DB-01 / DB-05 / DB-07 | `../../what_is_built/rising_up/phase-0-remediation/db-01/reports/db-01-role-inventory.md`, `db-05/reports/db-parity-report.md`, and `db/tests/stage6-compat.sh` |
| ENF-02 | `../../what_is_built/rising_up/phase-0-remediation/enf-02/reports/enf-02.md` (moved 2026-12-20) |
| M5 (CON-01..CON-04) | `../../remediation/reports/m5-exit-audit.md`, `spikes/SP-08.md` |
| Hardening / hygiene | `phase-0/phase0-hardening-and-repository-hygiene-report.md` |
| DOC-01 / DOC-02 / DOC-03 | Recorded in `../../what_is_built/rising_up/phase-0-remediation/execution_log.md` §18 and §20 |
| DOC-04 | **No standalone task report.** The remediation plan defines DOC-04 as updating `README.md`, `AGENTS.md` and `.opencode/**` onto SAD v3.2 and the real Phase 0 state (`../../../what_to_build/Mini_plans/phase-0-remediation/plan.md`); the authority-banner evidence is recorded in `../../what_is_built/rising_up/phase-0-remediation/execution_log.md` §2 and `phase-0/g0-exit-report.md` marks EC-02 met on BAS-03 |
| DOC-05 | Delivered as `../../../what_to_build/SAD/sad-0.8-status.md` (the §0.8 status matrix, snapshot 2026-12-16, consumed by `cargo xtask check-trace`; refresh owned by `PF-T27`); no standalone task report |

A task with no report of its own has its evidence recorded elsewhere in the tree (the Phase 0
execution log, the §0.8 status matrix, or the `phase-pf/` records); that is recorded openly rather
than papered over with a stub file.
