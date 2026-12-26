---
name: rust-module
description: Create or change a Rust crate under server/crates. Use for module or platform code, Cargo.toml edits, -api traits, or check-arch failures.
---


# Rust crates
- Layout: `server/crates/modules/<name>` + `<name>-api`; `server/crates/platform/<name>`.
- New module: `cargo xtask new-module <name> --stamp <YYYYMMDDhhmm>` (from `server/`; only the 16 approved names).
- Dependencies: implementation crate never depends on another implementation crate; platform never depends on modules; `-api` crates have no `sqlx`/`axum`/Tokio IO.
- Platform order: problem/config/observability → crypto/public-id → db/cache/object-store → idempotency/audit/messaging/authn → realtime.
- Shared versions live in `[workspace.dependencies]`. Each crate has `[lints] workspace = true`.
- Many crates are still skeletons: open `src/lib.rs` before assuming an API exists.

Check: `cargo test -p <crate>` · `cargo clippy -p <crate> --all-targets -- -D warnings` · `cargo xtask check-arch` · `cargo xtask check-runtime`
