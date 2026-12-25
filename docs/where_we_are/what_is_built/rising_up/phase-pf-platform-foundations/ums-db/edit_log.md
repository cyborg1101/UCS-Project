# ums-db — Edit log

Changes made after acceptance (or after the recorded baseline). Pre-acceptance work belongs in
`execution_log.md`.

| Date | Change | Rationale | Behaviour affected | Verification | Commit / PR |
|---|---|---|---|---|---|
| 2026-12-25 | Added additive `TenantTx::query_scalar_text_with` (`server/crates/platform/db/src/tx.rs`) and `Tx::query_scalar_i64_with` (`server/crates/platform/db/src/pool.rs`) | `PF-T10` `ums-idempotency` needs parameterised nullable-text and scalar-bigint queries inside the transaction and inside the background purge transaction | None to existing methods; new public helpers only | `cargo clippy -p ums-db -p ums-idempotency --all-targets -- -D warnings` exit 0; `cargo test -p ums-db --lib` 8 passed; gates 0 violations; CI on the PF-T10 green commit | PF-T10 green commit |
| 2026-12-25 | Added additive `Tx::execute_with` and `Tx::query_scalar_text_with` (`server/crates/platform/db/src/pool.rs`) taking text parameters | `PF-T11` `ums-audit` writes `audit.append`/`audit.ensure_month_partition` and reads `entry_hash` text inside its transactions | None to existing methods; two new public text-bind helpers | `cargo clippy -p ums-audit --all-targets -- -D warnings` exit 0; `cargo fmt -p ums-audit -- --check` exit 0; gates `check-arch`/`check-runtime`/`check-pools` 0 violations; CI run `51846429404` at `dd4b35fe` success | PF-T11 green commit `a6a30b28` |
