# ums-realtime — Issues

## Open

| ID | Title | Detail | Status | Next |
|---|---|---|---|---|
| ISSUE-REALTIME-01 | `RT-06` static check in `compose.rs` is BLOCKED on `PF-T19` | `RT-06` requires "static check in `compose.rs` plus an operational test with no DB variables". `server/bin/ums-server` and `compose.rs`/`ModuleRegistration` belong to `PF-T19` (plan §5.15, §9.4); this worktree does not create or edit them. The operational half (running the gateway with no DB environment variables set, no `ums-db`/`sqlx` dependency, `Role::Realtime.uses_database() == false`) is implemented and passes in `PF-T18` (`tests/rt_01_07.rs::rt_06_operational_run_without_database_variables`). | OPEN — follow-up outside the accepted criteria, `PF-T19` | `PF-T19` adds the `compose.rs` static assertion that the `realtime` role loads no pool/module |
| ISSUE-REALTIME-03 | `K-11` parity rows do not exist; `K-10` rows already classified by `PF-T10` | The parity matrix has 27 `K-10` rows (all classified `EQ`/`DIFF-D`/`N/A` by `PF-T10`) and zero `K-11` rows (`K-11` is the contract registry asset); `ums-realtime` has no legacy oracle rows (`NI-02`). No row was invented; a note was added to `parity-matrix.md`. | OPEN — informational | `PF-T25` parity report if new rows appear |
| ISSUE-REALTIME-05 | Red commit `7e06c8f8` has no separate CI run | The red commit was pushed to `pf-t18` before PR #2 was opened, and `ci.yml` runs on `push` to `main` and on `pull_request` only. Red was observed locally: `rt_06` failed with `NotImplemented("TicketKey::from_secret")`; `cfg_06` (compile-time) passed; all test binaries compiled; clippy/fmt clean. No red CI run is claimed. | OPEN — disclosure | none; disclosed in `pf-evidence.jsonl` EV-PF-T18-001 and the acceptance record |

## Closed

| ID | Title | Closed by | Evidence | Commit | Date |
|---|---|---|---|---|---|
| ISSUE-REALTIME-02 | Valkey/Testcontainers tests initially BLOCKED locally (no Docker) | Docker daemon available locally (29.10.2) and Linux CI run `53140048823`; `ValkeyServer::stop()` moved outside the Tokio runtime (`20c7d2f4`) | `cargo test -p ums-realtime --test rt_01_07 -- --test-threads=1` -> 9 passed; CI run `53140048823` Stage 3 -> `rt_01_07` 9 passed | `20c7d2f4` / `4619c08a` | 2027-01-01 |
| ISSUE-REALTIME-04 | Independent code and security review agents unavailable on first attempt | Retried once: `ucs-code-reviewer` and `ucs-security-engineer` both completed read-only reviews (PASS-WITH-FINDINGS); findings addressed in `f108946b` (security High revocation fail-closed, Medium input bounds, Low header allowlist/URL redaction/residual-risk doc; code Medium send timeout/connect revocation check, Low env guard/status assertions/frame validation/overflow/NotImplemented removal) | review reports in `execution_log.md`; `cargo test -p ums-realtime --lib` 4 passed; `rt_06`+`cfg_06` passed; `--no-run`, clippy, fmt, `check-arch/check-secrets/check-runtime/check-pools/check-sql` PASS | `f108946b` | 2027-01-01 |
