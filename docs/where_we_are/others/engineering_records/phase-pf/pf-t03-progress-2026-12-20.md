# PF-T03 — progress record (2026-12-20)

**Task:** `PF-T03 — ums-problem, ums-config, ums-observability` (plan §9.5, §5.1–§5.3).
**Status:** **partially delivered** — `ums-problem` implemented and tested; `ums-config` and
`ums-observability` are **not implemented**. This is not evidence that PF-T03 is done.

## What was verified in this round

| Check | Command | Result |
|---|---|---|
| `xtask gen` drift at baseline | `cargo xtask gen --root .` | **FAIL** `GEN-SNAPSHOT-DRIFT` on `contracts/generated/rust/error_codes.rs` — the generator change in `f6fd002` added `http_status`/`title_ar` but the snapshot was not regenerated. Fixed: snapshot regenerated, and the generator now emits `#[rustfmt::skip]` on `CODES` because `cargo fmt --all` would otherwise reformat the file that `ums-problem` includes as a module and break the byte-for-byte compare. |
| `xtask gen` after the fix | `cargo xtask gen --root .` | `PASS (7 generated artefact(s) match the contracts)` |
| `xtask check-arch` | `cargo xtask check-arch --root .` | `PASS (0 violations)` |
| `ums-problem` tests | `cargo test -p ums-problem` | 6 passed, 0 failed |
| `ums-problem` lint | `cargo clippy -p ums-problem --all-targets -- -D warnings` | clean |

## Delivered (ums-problem, plan §5.1)

- `Problem` with the seven RFC 9457 fields (`type,title,status,detail,instance,code,correlation_id`),
  `PROBLEM_JSON` content type, `Problem::from_error`, `Problem::internal` (500, no detail),
  `into_response`.
- `DomainError` trait; `ErrorCode`/`CODES`/`CODE_PATTERN` taken from the generated contract snapshot
  (`contracts/generated/rust/error_codes.rs`, included as a module — no hand-written copy).
- `CorrelationId` (ULID shape, validated; `generate()`).
- Tests `PRB-01`, `PRB-02`, `PRB-03`, `PRB-04`, `PRB-05` (vacuous-by-record until P1 assigns codes),
  each with a `trace:` tag.

## Not delivered (remain open)

| Item | State | Why |
|---|---|---|
| `ums-config` (`Secret<T>`, `Settings`, `SecretSource`, OpenBao KV/Transit adapter, `secret-handling.md`, `CFG-01..CFG-10`) | **NOT RUN** | not started in this round |
| `ums-observability` (JSON tracing, correlation_id in every record, OTLP exporter, `/metrics` constants, `OBS-01..04`) | **NOT RUN** | not started in this round |
| CFR-10 static gate (expose allowlist) and its ENF-01 negative fixture | **NOT RUN** | depends on `ums-config` |
| Red-first commit order (PFP-01) | **not observed in git history for this round** | the red and green changes landed in one commit |
| Integration tests that need containers (`CFG-03`, `CFG-04`, `CFG-05`, `OBS-04`) | **BLOCKED** | no Docker daemon in this sandbox (`docker` not installed); `DEC-17` verification environment is CI `ubuntu-latest` |
| `proptest` for `PRB-02` | approximated | dependency not added; the test uses a deterministic pseudo-random sweep |
| Arabic message for `Problem::internal` | open | the registry holds only the `EXAM-012` format exemplar; no internal code is invented (`DR-01`) |

## Files changed

- `server/crates/platform/problem/src/lib.rs`, `server/crates/platform/problem/Cargo.toml`
- `server/Cargo.toml` (`[workspace.dependencies]`: `http`, `serde`, `serde_json`, `getrandom`), `server/Cargo.lock`
- `server/xtask/src/contracts.rs` (`#[rustfmt::skip]` on `CODES`), `contracts/generated/rust/error_codes.rs`
