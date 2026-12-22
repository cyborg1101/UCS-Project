# `vectors/` — test vectors on Rust

**Status: declared, not implemented** (PF-T02, plan §7.1; Phase 0 remediation `RST-09`).

This folder is reserved for tests that run `contracts/test-vectors` against the Rust
implementations (SAD v3.2 §10.2); the vector runner is `cargo xtask vectors`
(plan §7.1). No test exists here yet. The folder is not coverage; the owning delivery
task adds tests with `trace:` tags (plan §7.6) before this group can be marked green.
