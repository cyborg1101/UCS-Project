---
name: contracts-money
description: API/event contracts, generated code, public IDs, time and money. Use when touching contracts/, DTOs or amounts.
---


# Contracts and values
- Sources: `contracts/{openapi,events,errors,sync,realtime}`. `contracts/generated/` is output only: `cargo xtask gen --write`; verify with `cargo xtask gen`.
- Check: `cargo xtask check-contracts` · `cargo xtask vectors`. Breaking changes need versioning and owner approval.
- Money: `rust_decimal::Decimal`, parsed from a plain decimal string with `from_str_exact`; never `f64`. No silent rounding or assumed currency. Vectors: `contracts/test-vectors/money/`.
- Time: UTC, `timestamptz`. Public IDs: crate `ums-public-id`. Errors: crate `ums-problem`.
