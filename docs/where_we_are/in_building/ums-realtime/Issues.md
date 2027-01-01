# ums-realtime — Issues

## Open

| ID | Title | Detail | Status | Next |
|---|---|---|---|---|
| ISSUE-REALTIME-01 | `RT-06` static check in `compose.rs` is BLOCKED on `PF-T19` | `RT-06` requires "static check in `compose.rs` plus an operational test with no DB variables". `server/bin/ums-server` and `compose.rs`/`ModuleRegistration` belong to `PF-T19` (plan §5.15, §9.4); this worktree does not create or edit them. The operational half (running the gateway with no DB environment variables set, no `ums-db`/`sqlx` dependency, `Role::Realtime.uses_database() == false`) is implemented and passes in `PF-T18` (`tests/rt_01_07.rs::rt_06_operational_run_without_database_variables`). | OPEN — BLOCKED on `PF-T19` | `PF-T19` adds the `compose.rs` static assertion that the `realtime` role loads no pool/module |
| ISSUE-REALTIME-02 | Valkey/Testcontainers tests are local BLOCKED (no Docker) and verified in Linux CI | `RT-01..RT-05`, `RT-07` and `ATH-12.8` need a Valkey container (and the WS gateway). The local Windows host has no Docker; `DEC-17` makes Linux GitHub Actions `ubuntu-latest` the authority. Local verification is limited to unit tests (4 passed), `rt_06` and `cfg_06` (passed), `--no-run`, clippy/fmt and xtask gates. | OPEN — environment (`DEC-17`) | Linux CI Stage 3 on green `536ce295` (run `53068584077`) |
| ISSUE-REALTIME-03 | `K-11` parity rows do not exist; `K-10` rows already classified by `PF-T10` | The parity matrix has 27 `K-10` rows (all classified `EQ`/`DIFF-D`/`N/A` by `PF-T10`) and zero `K-11` rows (`K-11` is the contract registry asset); `ums-realtime` has no legacy oracle rows (`NI-02`). No row was invented; a note was added to `parity-matrix.md`. | OPEN — informational | `PF-T25` parity report if new rows appear |
| ISSUE-REALTIME-04 | Independent code and security review agents unavailable (provider error) | `ucs-code-reviewer` and `ucs-security-engineer` read-only reviews of `a7e13646...pf-t18` were requested; both returned the harness/provider error `The last message must have role=user` (same failure recorded as `ISSUE-AUTHN-06` in `PF-T14`). No model switch was made. Substitute: orchestrator read-only self-review recorded in `execution_log.md`. | OPEN — disclosure | re-run the two read-only reviews when the subagent provider recovers |
| ISSUE-REALTIME-05 | Red commit `7e06c8f8` has no separate CI run | The red commit was pushed to `pf-t18` before PR #2 was opened, and `ci.yml` runs on `push` to `main` and on `pull_request` only. Red was observed locally: `rt_06` failed with `NotImplemented("TicketKey::from_secret")`; `cfg_06` (compile-time) passed; all test binaries compiled; clippy/fmt clean. No red CI run is claimed. | OPEN — disclosure | none; disclosed in `pf-evidence.jsonl` EV-PF-T18-001 |

## Closed

| ID | Title | Closed by | Evidence | Commit | Date |
|---|---|---|---|---|---|
| — | — | — | — | — | — |
