# ums-problem — Edit log

Changes made after acceptance (or after the recorded baseline). Pre-acceptance work belongs in
`execution_log.md`.

| Date | Change | Rationale | Behaviour affected | Verification | Commit / PR |
|---|---|---|---|---|---|
| 2027-01-01 | Activated `PRB-05` in `server/crates/platform/problem/src/lib.rs` (replaced the `assigned.is_empty()` vacuous guard with `!assigned.is_empty()`; updated the `Problem::internal` doc comment) | `DEC-PF-19` assigned `KERNEL-001..005` in `contracts/errors/error-codes.json` and `cargo xtask gen` regenerated `contracts/generated/rust/error_codes.rs`; the guard's own message said to re-enable the Arabic check once codes are assigned | Test only; no production behaviour change. Every assigned code must now carry an Arabic `title_ar` and an `http_status` | `cargo test -p ums-problem` PASS (PRB-01..05 + correlation_id); `cargo xtask check-contracts` 0 violations; `cargo xtask gen` 0 drift; `cargo clippy -p ums-problem --all-targets -- -D warnings` exit 0 | PF-T17 decision docs commit |
