# ums-authn — Issues

## Open

| ID | Title | Detail | Status | Next |
|---|---|---|---|---|
| ISSUE-AUTHN-01 | `ATH-12.8` realtime ticket continuity BLOCKED on `T18` | `ATH-12.8` requires tickets signed with the in-memory `TicketSigner` accepted by the gateway during a 4 h OpenBao outage with single use enforced. `T18` (`ums-realtime`) is not implemented in this worktree (`PF-T14` depends on `T03, T04, T08, T09`; the card says "`ATH-12.8` (with T18)"). Not faked; no `TicketSigner` stub asserting continuity is written. | BLOCKED on `PF-T18` | implement `ATH-12.8` with `T18` and record the end-to-end evidence there |
| ISSUE-AUTHN-02 | Container/Testcontainers tests not run locally | Docker is not available on this Windows host (`docker` not recognized). `ATH-03`, `ATH-08`, `ATH-11`, `ATH-13`, `ATH-01` integration half and the `S-07` harnesses are BLOCKED locally (`DEC-17`: verified in Linux GitHub Actions `ubuntu-latest` CI). Unit/clock tests (`tests/ath_unit.rs`, `tests/ath_12.rs` including `ATH-12.6`, `ATH-12.10`) pass locally; the container test binary compiles (`--no-run`). | BLOCKED locally; pending CI | verify green in Linux CI, record run id and SHA in `pf-evidence.jsonl` |
| ISSUE-AUTHN-03 | `ATH-12.6` "metric/alert raised" without editing `observability/src/metrics.rs` | `server/crates/platform/observability/src/metrics.rs` is being modified by `PF-T12` in the main working dir and is off-limits for this branch (merge-conflict avoidance). `ATH-12.6` requires "a metric/alert is raised" for a deferred rotation during an OpenBao outage. Plan of record: use the existing observability surface (existing metric family that fits, or a tracing `warn!` alert event) without editing `metrics.rs`; if no existing metric fits, raise a named observability issue for `PF-T16` rather than editing `metrics.rs` here. | open | decide in green phase; record the chosen mechanism in `execution_log.md` |

## Closed

| ID | Title | Closed by | Evidence | Commit | Date |
|---|---|---|---|---|---|
| ISSUE-AUTHN-03 | `ATH-12.6` "metric/alert raised" without editing `observability/src/metrics.rs` | green implementation: `VerificationKeys::rotate_from` calls the existing `Metrics::inc_openbao_rejected()` counter and a `tracing::warn!` alert event; `metrics.rs` untouched | `tests/ath_12.rs` `ath_12_6_*`: `ucs_openbao_rejected_operations_total >= 1` and deferred rotation leaves current/previous keys verifying | green commit | 2026-12-29 |
