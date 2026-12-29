# ums-authn — Issues

## Open

| ID | Title | Detail | Status | Next |
|---|---|---|---|---|
| ISSUE-AUTHN-01 | `ATH-12.8` realtime ticket continuity BLOCKED on `T18` | `ATH-12.8` requires tickets signed with the in-memory `TicketSigner` accepted by the gateway during a 4 h OpenBao outage with single use enforced. `T18` (`ums-realtime`) is not implemented in this worktree (`PF-T14` depends on `T03, T04, T08, T09`; the card says "`ATH-12.8` (with T18)"). Not faked; no `TicketSigner` stub asserting continuity is written. | BLOCKED on `PF-T18` | implement `ATH-12.8` with `T18` and record the end-to-end evidence there |
| ISSUE-AUTHN-02 | Container/Testcontainers tests not run locally | Docker is not available on this Windows host (`docker` not recognized). `ATH-03`, `ATH-08`, `ATH-11`, `ATH-13`, `ATH-01` integration half and the `S-07` container harness tests are BLOCKED locally (`DEC-17`: verified in Linux GitHub Actions `ubuntu-latest` CI). Unit/clock tests (`tests/ath_unit.rs` 18 passed, `tests/ath_12.rs` including `ATH-12.6`, `ATH-12.10` 2 passed, `ums-system-tests --lib` 3 passed) pass locally; container binaries compile (`--no-run`). CI run on the accepted commit is recorded in `pf-evidence.jsonl` and below. | BLOCKED locally; verified in CI (run id in `pf-evidence.jsonl`) | keep container tests in Linux CI |
| ISSUE-AUTHN-04 | S-07 test write route uses a test-only idempotency grant bridge | `ums-test-kit::s07::install_write_route_fixture` applies `tenancy.outbox` (via `ums_messaging::outbox_sql`) and, in the test database only, grants `USAGE ON SCHEMA kernel` and `SELECT, INSERT, UPDATE ON kernel.idempotency_key` to `app_tenancy` so `TestWriteRoute` can commit idempotency + outbox in one `tenant_tx` with one module role. No `db/migrations` file is added; the real per-schema `{schema}.idempotency_key` copies are `DEC-PF-05` (a) in P1. | open (fixture only; outside acceptance criteria) | replace the bridge with the per-schema idempotency table when P1 creates it |
| ISSUE-AUTHN-05 | Red commit `5cfa1025` has no separate CI run | Red (`5cfa1025`) and green (`d5815e9a`) were pushed together after the network returned; the first CI run (`52617118585`) ran on the S-07 harness commit `7f829c4b` and failed on two defects (fixture SQL inside a Rust literal; blocking container setup inside a Tokio runtime), both fixed in `ee7efa12`. The red-phase failure was observed locally only (`ath_unit` 16 failed / 1 passed before green). Disclosed; no red CI run is claimed. | open (disclosure) | none; disclosed in `pf-evidence.jsonl` EV-PF-T14-001 |

## Closed

| ID | Title | Closed by | Evidence | Commit | Date |
|---|---|---|---|---|---|
| ISSUE-AUTHN-03 | `ATH-12.6` "metric/alert raised" without editing `observability/src/metrics.rs` | green implementation: `VerificationKeys::rotate_from` calls the existing `Metrics::inc_openbao_rejected()` counter and a `tracing::warn!` alert event; `metrics.rs` untouched | `tests/ath_12.rs` `ath_12_6_*`: `ucs_openbao_rejected_operations_total >= 1` and deferred rotation leaves current/previous keys verifying | green commit | 2026-12-29 |
