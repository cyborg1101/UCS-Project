# ums-realtime — Issues

## Open

| ID | Title | Detail | Status | Next |
|---|---|---|---|---|
| ISSUE-REALTIME-01 | `RT-06` static check in `compose.rs` is BLOCKED on `PF-T19` | `RT-06` requires "static check in `compose.rs` plus an operational test with no DB variables". `server/bin/ums-server` and `compose.rs`/`ModuleRegistration` belong to `PF-T19` (plan §5.15, §9.4); this worktree does not create or edit them. The operational half (running the gateway with no DB environment variables set) is implemented and tested in `PF-T18`. | OPEN — BLOCKED on `PF-T19` | `PF-T19` adds the `compose.rs` static assertion that the `realtime` role loads no pool/module |
| ISSUE-REALTIME-02 | Valkey/Testcontainers tests are local BLOCKED (no Docker) and verified in Linux CI | `RT-01..RT-07` and `ATH-12.8` need a Valkey container (and the WS gateway). The local Windows host has no Docker; `DEC-17` makes Linux GitHub Actions `ubuntu-latest` the authority. Local verification is limited to unit tests, `--no-run`, clippy/fmt and xtask gates. | OPEN — environment (`DEC-17`) | Linux CI Stage 3 on the green commit |
| ISSUE-REALTIME-03 | `K-11` parity rows do not exist; `K-10` rows already classified by `PF-T10` | The parity matrix has 27 `K-10` rows (all classified `EQ`/`DIFF-D`/`N/A` by `PF-T10`) and zero `K-11` rows; no `ums-realtime` legacy oracle rows exist to classify. No row was invented. | OPEN — informational | `PF-T25` parity report if new rows appear |

## Closed

| ID | Title | Closed by | Evidence | Commit | Date |
|---|---|---|---|---|---|
| — | — | — | — | — | — |
