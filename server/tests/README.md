# `ums-system-tests` — cross-module tests

Package: `ums-system-tests` (`server/tests/Cargo.toml`), not published.
Authority: SAD v3.2 §10.2, §22.1; PF plan §7.1.

This crate is the cross-module test target. Together with `ums-server` it is the only
place allowed to depend on module implementation crates (`DR-A2`). `ums-test-kit` is a
dev-dependency only (plan §7.2), enforced by `xtask check-arch` rule `ARCH-TEST-KIT-DEV`.

## Required test groups

| Folder | Purpose (SAD v3.2 §10.2) | Current state |
|---|---|---|
| `integration/` | Flows across several modules (`SAGA-01..SAGA-06`) | Declared; no tests yet |
| `contract/` | Matching OpenAPI and JSON Schema with the code | Declared; no tests yet |
| `security/` | `S-02`, `S-03`, `S-04`, `S-06`, `S-09`, `S-10` | Declared; no tests yet |
| `events/` | `E-01..E-11` that can be automated locally | Declared; no tests yet |
| `vectors/` | Running `contracts/test-vectors` on Rust | Declared; no tests yet |

Per Phase 0 remediation `RST-09`, each folder either holds a real test or declares
"not implemented". A folder that only carries a declaration is not test coverage and
must not be counted as green evidence.

## Running

From `server/`:

```sh
cargo test -p ums-system-tests
cargo nextest run -p ums-system-tests --profile ci
```

The `ci` and `nightly` profiles live in `server/.config/nextest.toml`. New tests carry
a `trace:` tag for their task and test ID (plan §7.6).
