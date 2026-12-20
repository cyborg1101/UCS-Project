# `engineering_records/` — dated execution evidence

A record here states **what was executed, the exact command, and the observed result** at a date. It is
not a plan (`../../../what_to_build/`) and not a tracker (`../../remediation/`).

| Folder | Content |
|---|---|
| `phase-0/` | Task reports and audits for Phase 0: `ci-01.md`, `ci-02.md`, `ci-03.md`, `db-01-role-inventory.md`, `db-parity-report.md`, `enf-02.md`, `m5-exit-audit.md`, `phase0-hardening-and-repository-hygiene-report.md` |
| `phase-pf/` | Records for the Platform Foundations phase. Today: `pf-plan-reconciliation-2026-12-17.md` — claim-by-claim reconciliation of the PF plan v1.2 against the repository |
| `spikes/` | `SP-08.md` — the OpenAPI 3.1 client-generation spike (SAD §22.4) |
| `security/` | `rls-threat-model.md` — the RLS / tenant-context threat assessment |
| `agent-environment/` | `agent-environment-v2-changelog.md` — what a prior agent-environment revision changed |
| `reorganizations/` | `documentation-reorganization-report.md` (2026-11-19), `docs-restructuring-2026-12-10.md` (this restructuring), and `legacy-indexes/` (the former `docs/where_we_are/others/engineering_records/README.md` and `docs/where_we_are/remediation/README.md`, preserved) |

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
| CI-01 / CI-02 / CI-03 | `phase-0/ci-01.md`, `ci-02.md`, `ci-03.md` |
| DB-01 / DB-05 / DB-07 | `phase-0/db-01-role-inventory.md`, `phase-0/db-parity-report.md`, and `db/tests/stage6-compat.sh` |
| ENF-02 | `phase-0/enf-02.md` |
| M5 (CON-01..CON-04) | `phase-0/m5-exit-audit.md`, `spikes/SP-08.md` |
| Hardening / hygiene | `phase-0/phase0-hardening-and-repository-hygiene-report.md` |
| DOC-01 / DOC-02 / DOC-03 | Recorded in `../../what_is_built/rising_up/phase-0-remediation/execution_log.md` §18 and §20 |
| DOC-04 / DOC-05 | **No report** — DOC-05 is not delivered |

A task with no report of its own has its evidence inside the Phase 0 execution log; that is recorded
openly rather than papered over with a stub file.
