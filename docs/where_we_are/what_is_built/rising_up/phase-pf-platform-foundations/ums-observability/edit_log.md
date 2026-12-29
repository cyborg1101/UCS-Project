# ums-observability — Edit log

Changes made after acceptance (or after the recorded baseline). Pre-acceptance work belongs in
`execution_log.md`.

| Date | Change | Rationale | Behaviour affected | Verification | Commit / PR |
|---|---|---|---|---|---|
| 2026-12-25 | Added `ucs_audit_partition_failures_total` (`AUDIT_PARTITION_FAILURES_TOTAL`, in `ALL`, `inc_audit_partition_failure`, `audit_partition_failures_total`, Prometheus exposition) in `server/crates/platform/observability/src/metrics.rs` | `PF-T11` `ums-audit` `AUD-09` needs the canonical alert metric for failed monthly partition pre-creation (SAD §12.5, `DEC-PF-10`) | Additive metric only; `ALL` list and Prometheus output gain one counter | `cargo clippy -p ums-audit --all-targets -- -D warnings` exit 0; `cargo test -p ums-audit --lib` 8 passed; CI run `51846429404` at `dd4b35fe` success (Stage 3) | PF-T11 green commit `a6a30b28` |
| 2026-12-26 | Added `ucs_messaging_partition_failures_total` (`MESSAGING_PARTITION_FAILURES_TOTAL`, in `ALL`, `inc_messaging_partition_failure`, `messaging_partition_failures_total`, Prometheus exposition) in `server/crates/platform/observability/src/metrics.rs` | `PF-T12` `ums-messaging` `MSG-T09` needs the canonical alert metric for failed `messaging.event_log` monthly partition pre-creation (SAD §12.5, `DEC-PF-10`) | Additive metric only; `ALL` list and Prometheus output gain one counter | `cargo clippy --workspace --all-targets -- -D warnings` exit 0; `cargo test -p ums-observability --lib --test obs_unit` 3 passed; container `obs_otlp` BLOCKED locally (no Docker); CI run `52613235762` at `b0f266e5` success (Stage 3) | PF-T12 red commit `d91358f3` |
