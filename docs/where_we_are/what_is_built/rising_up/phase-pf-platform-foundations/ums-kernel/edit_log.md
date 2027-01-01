# ums-kernel — Edit log

Changes made after acceptance (or after the recorded baseline). Pre-acceptance work belongs in
`execution_log.md`.

| Date | Change | Rationale | Behaviour affected | Verification | Commit / PR |
|---|---|---|---|---|---|
| — | — | — | — | — | — |
| 2027-01-01 | Re-open round after independent review `CHANGES REQUESTED` on the accepted commit `3a7518bc`: `schedule_job` validates the recurrence literal in Rust (`KernelError::InvalidArgument`, 400, no retry) instead of letting the SQL `interval` cast surface as a retryable `Db` error; `KRN-01`, `K12-T03.1`, `K12-T08.1` run N = 20 (plan §7.5); `krn_02` expires the lease deterministically through the admin connection; comment-only fix of the unreleased `_platform/V202701011000` grants assertion; `tenants.rs` documents that every tenant status is read | Review findings; `DEC-PF-22` records `PF-T16` ownership of `kernel.ensure_job_schedule` and the corrective expand migrations for migrated Kernel objects it consumes | `schedule_job` rejects malformed recurrences before SQL (no row written); no schema or grant change (migration comment only, checksum disclosed) | `cargo fmt --all -- --check` exit 0; `cargo clippy -p ums-kernel -p ums-tenancy-api -p ums-db -p ums-migrate --all-targets -- -D warnings` exit 0; `cargo test -p ums-db --lib` 8 passed; `cargo test -p ums-migrate` 11 passed; ten xtask gates exit 0; CI run `53174708305` at `d0d0c43c` success; local container tests BLOCKED (no Docker, `ring` `LNK1143`) | red `f08191b3`, green `d0d0c43c` |
