---
name: testing-tdd
description: Write or run Rust tests. Use before implementing, for red-green commits, database tests or nextest.
---


# Tests
- Red first. In the PF phase commit `test(<task>): red — <what>` before the production commit.
- One: `cargo test -p <crate> <name>`. All: `cargo test --workspace` or `cargo nextest run --profile ci`. No retries.
- Database tests use `ums_test_kit::db::TestDb` with `app_*` roles; model: `server/crates/platform/db/tests/db_t01_t07_tenant_tx.rs`. They need Docker: without it report BLOCKED (Linux CI verifies).
- Test files allow `clippy::unwrap_used/expect_used/panic` at the top.
- Tag with the ID: `// trace: <task>, <test-id>, <SAD section>`.
- Never delete, `#[ignore]` or loosen a test to get green.
