---
name: legacy-parity
description: Port behaviour from the TypeScript kernel to Rust. Use for parity tasks or when legacy/ts-kernel is mentioned.
---


# Legacy parity
- `legacy/ts-kernel/` is a read-only oracle for behaviour, not design.
- Start from `docs/where_we_are/others/engineering_records/phase-pf/parity-matrix.md`.
- Port each legacy assertion to a Rust test with its ID; record differences and ask.
- Check: `cargo xtask check-legacy`.
