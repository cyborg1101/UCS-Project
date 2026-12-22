# PF-T03 — completion record (2026-12-22)

**Task:** `PF-T03 — ums-problem, ums-config, ums-observability` (plan §5.1–§5.3, §9.5; `PF-M1`).
**Status:** **delivered** — `PF-M1` is complete: `ums-problem` was already implemented
(`pf-t03-progress-2026-12-20.md`), and `ums-config` and `ums-observability` are implemented and
verified with `CFG-01..CFG-10` and `OBS-01..OBS-04` green in CI run `51149847245` at `ac8d2e3c`.
This record supersedes `pf-t03-progress-2026-12-20.md`.

## 1. Commits in this round

| Commit | Message | CI observation |
|---|---|---|
| `0f6dcc27` | `chore(pf-t03): claim ums-config/ums-observability records and add OpenBao test helpers` | local support commit; adds `SealedOpenBao::api_request`/`stop` for `CFG-03`/`CFG-05` |
| `c173bdf3` | `test(pf-t03): red — CFG-01..CFG-10 and OBS-01..OBS-04` | run `51139528985` failure (expected red): Stage 3 failed `cfg_01..cfg_09`, `cfg_06`/`cfg_07` trybuild, `obs_01..obs_03`; Stage 2/4/6 `just prove` failed on the new `check-secrets` proof (37/39) |
| `a4a3c7d6` | `feat(pf-t03): CFG-01..CFG-10 and OBS-01..OBS-04 green` | run `51141068951` failure: `cfg_03`/`cfg_05` nested Tokio runtime panic |
| `90fff55e` | `fix(pf-t03): run OpenBao container tests outside a Tokio runtime` | run `51142111770` failure: `obs_04` hyper executor needed Tokio runtime context |
| `cfbb3e9c` | `fix(pf-t03): run OTLP exporter test inside a Tokio runtime context` | run `51143362628` failure: `obs_04` collector did not receive the span (thread-based batch processor had no runtime) |
| `5f5e3084` | `fix(pf-t03): use async-runtime OTLP batch span processor` | run `51146134123` failure: `obs_04` provider shutdown returned an error |
| `3d62d537` | `test(pf-t03): surface OTLP shutdown error in OBS-04` | run `51148996570` failure: exporter `broken pipe` because the collector gRPC receiver was not ready yet |
| `ac8d2e3c` | `fix(pf-t03): wait for OTLP collector readiness before exporting` | run `51149847245` **success** — all required jobs green |

## 2. Done-when matrix

`PF-T03` done-when: *"all tests green; `check-arch` confirms these three crates depend on no higher
crate; the zeroization review checklist (Appendix B item 9) is signed in the PR."*

| Criterion | Test (trace tag) | Result | Evidence |
|---|---|---|---|
| `CFG-01` missing configuration fails with a message naming the key | `cfg_01_missing_configuration_names_the_key` | **PASS** (local + CI `51149847245`) | `UCS_DB_HOST`, `UCS_DB_PORT`, missing secret path named |
| `CFG-02` secret never appears in tracing output | `cfg_02_secret_never_appears_in_tracing_output` | **PASS** (local + CI) | canary absent from JSON trace/debug/info/warn/error output |
| `CFG-03` real secret from sealed-then-unsealed OpenBao | `cfg_03_real_secret_from_sealed_then_unsealed_openbao` | **PASS** (CI `51149847245`) | OpenBao 5/3 init, seal, unseal 3 shares; KV v2 read + missing → `None`; Transit encrypt/decrypt round-trip |
| `CFG-04` OpenBao unavailable at startup fails fast | `cfg_04_openbao_unavailable_at_startup_fails_fast` | **PASS** (local + CI) | `ConfigError::Unavailable`, < 5 s, token absent; readiness itself is `PF-T19` |
| `CFG-05` OpenBao stops after startup; loaded secrets keep working; no request-path call | `cfg_05_openbao_stops_after_startup_loaded_secrets_keep_working` | **PASS** (CI `51149847245`) | one startup read; container stopped; secret still exposed; read count still 1 |
| `CFG-06` `Secret<T>` (and future key types) satisfy `ZeroizeOnDrop` | `cfg_06_secret_and_key_types_implement_zeroize_on_drop` (trybuild pass) | **PASS** (local + CI) | `assert_zeroize_on_drop` for `Secret<Vec<u8>>`, `Secret<String>`, `Secret<[u8; 32]>`; key types in T04/T14/T18 arrive later and use the same helper |
| `CFG-07` `{:?}`, `{}`, `Serialize`, `.clone()` on `Secret<T>` do not compile | `cfg_07_secret_has_no_debug_display_serialize_or_clone` (trybuild compile-fail) | **PASS** (local + CI) | four UI cases with recorded `.stderr` |
| `CFG-08` deterministic zeroize | `cfg_08_zeroize_is_deterministic` | **PASS** (local + CI) | `Vec<u8>` wiped/cleared, fixed buffer all-zero, instrumented type zeroized exactly once on drop |
| `CFG-09` exposure paths do not leak the canary | `cfg_09_exposure_paths_do_not_leak_canary` | **PASS** (local + CI) | absent from error `Display`/`Debug`, `Problem` bodies, JSON logs, redacted `Settings` debug |
| `CFG-10` `Secret::expose` allowlist gate | `cargo xtask check-secrets` + `ENF-01` fixtures | **PASS** (local + CI) | `prove_gates.py` 39/39; negative fixture exits 49 `SECRET-EXPOSE-ALLOWLIST`; clean fixture passes |
| `OBS-01` every log record in a request span carries `correlation_id` | `obs_01_every_log_record_in_request_span_carries_correlation_id` | **PASS** (local + CI) | JSON records include `span.correlation_id` |
| `OBS-02` valid incoming ULID reused; invalid replaced | `obs_02_valid_incoming_correlation_id_is_reused_invalid_replaced` | **PASS** (local + CI) | valid reused, invalid/absent replaced by valid ULID |
| `OBS-03` `/metrics` exposes minimum metrics from single constants module | `obs_03_metrics_exposes_minimum_names_from_single_constants_module` | **PASS** (local + CI) | all 10 `ucs_` names from `metrics::ALL`; `text/plain; version=0.0.4` |
| `OBS-04` trace exported to OTLP collector and received | `obs_04_trace_is_exported_to_otlp_collector_and_received` | **PASS** (CI `51149847245`) | async-runtime batch processor on `runtime::Tokio`; collector logs `obs_04_probe_span` |
| `check-arch` confirms no higher crate dependency | `cargo xtask check-arch --root ..` | **PASS** (local + CI Stage 2) | 0 violations; `ums-config` depends only on `ums-problem`; `ums-observability` on `ums-config`/`ums-problem` |
| Zeroization review checklist (Appendix B item 9) signed | `secret-handling.md` | **PASS** (recorded) | checklist signed in `secret-handling.md`; single-agent review disclosed |

## 3. Deliverables

- `server/crates/platform/config/`:
  - `src/secret.rs`: `Secret<T>` with `Zeroize` + `ZeroizeOnDrop`, no `Debug`/`Display`/`Serialize`/`Clone`.
  - `src/settings.rs`: `Role`, `DbSettings`, `Settings`, `ConfigError`, `SecretSource`, `load`, `load_with`, `assert_zeroize_on_drop`; redacted debug output.
  - `src/openbao.rs`: `OpenBaoSource` with KV v2 read and Transit encrypt/decrypt; token held in `Secret`.
  - `tests/cfg.rs`, `tests/cfg_06_zeroize_bound.rs`, `tests/compile_fail.rs`, `tests/ui/{fail,pass}/`.
- `server/crates/platform/observability/`:
  - `src/lib.rs`: `resolve_correlation_id`, `request_span`, `json_subscriber`, `init_otlp_tracing`, `TracingGuard`.
  - `src/metrics.rs`: single `ucs_` constants module + `Metrics` Prometheus exposition.
  - `tests/obs_unit.rs`, `tests/obs_otlp.rs`.
- `server/xtask/src/check_secrets.rs` (exit 49), wired in `main.rs`, `lib.rs`, `justfile`, and `tools/dev/prove_gates.py` with fixtures under `tests/fixtures/gates/secrets/`.
- `docs/where_we_are/others/engineering_records/phase-pf/secret-handling.md` (inventory, CFG-10 allowlist, residual risks, checklist).
- Component records: `docs/where_we_are/in_building/ums-config/` and `.../ums-observability/` (moved to
  `what_is_built/rising_up/phase-pf-platform-foundations/` on acceptance).

## 4. Verification

### Linux GitHub Actions (`DEC-17`) — final code commit `ac8d2e3c`

| Check | Result |
|---|---|
| CI run `51149847245` | **PASS** — Affected paths, Stage 1 format+clippy, Stage 2/4/6 arch/pools/contracts/vectors/gen/migrate (incl. `check-secrets` + ENF-01 39/39), Stage 3 Rust unit tests, Stage 5 database, Stage 8 docs, CI aggregate all `success` (web/mobile/legacy skipped by path filter) |
| `cargo test --workspace` (Stage 3) | **PASS** — `cfg_01..cfg_09`, `cfg_06`/`cfg_07` trybuild, `obs_01..obs_04`, `ums-problem` tests, and the full existing suite |
| Red commit `c173bdf3` | CI run `51139528985` **failure** as intended: Stage 3 failed `cfg_01..cfg_09` and `obs_01..obs_03`; Stage 2/4/6 `just prove` failed on `check-secrets` (37/39) |

### Local (Windows 11, Rust 1.100.1 `x86_64-pc-windows-gnu` + temporary MSYS2 binutils)

| Check | Observed result |
|---|---|
| `cargo fmt --all -- --check` | **PASS** (exit 0) |
| `cargo clippy -p ums-config -p ums-observability -p xtask --all-targets -- -D warnings` | **PASS** (exit 0) |
| `cargo xtask check-arch --root ..` | **PASS** (0 violations) |
| `cargo xtask check-secrets --root ..` | **PASS** (0 violations) |
| `python tools/dev/prove_gates.py` | **PASS** — `ENF-01: 39/39 proofs hold` (red was 37/39) |
| `cargo test -p ums-config --test cfg -- --skip cfg_03 --skip cfg_05` | **PASS** — 5 passed |
| `cargo test -p ums-config --test cfg_06_zeroize_bound` | **PASS** — trybuild pass case ok |
| `cargo test -p ums-config --test compile_fail` | **PASS** — 4 compile-fail cases ok |
| `cargo test -p ums-observability --test obs_unit` | **PASS** — 3 passed |
| `CFG-03`, `CFG-05`, `OBS-04` locally | **BLOCKED** — no Docker/PostgreSQL/WSL on this host; verified in CI run `51149847245` |

Environment note: local Rust commands used a temporary MSYS2 binutils extraction under
`%TEMP%\opencode\mingw-binutils` and a `rustup override` for `server/` to
`1.100.1-x86_64-pc-windows-gnu`; no tool or dependency was added to the repository for this.

## 5. Security / data impact

- `Secret<T>` never implements `Debug`/`Display`/`Serialize`/`Clone` (`CFG-07`); drop zeroizes
  exactly once (`CFG-08`); error and debug output name keys/paths only (`CFG-09`).
- `OpenBaoSource` holds the client token in `Secret<Vec<u8>>`; its two third-party copies (HTTP
  header, Transit base64 body) are recorded as accepted residual risks `R-PF-15` in
  `secret-handling.md`.
- `check-secrets` fails CI stage 2 on any production `Secret::expose` call outside the allowlist;
  `ENF-01` proves the gate fails with `SECRET-EXPOSE-ALLOWLIST` (exit 49).
- No tenant-isolation, RLS, migration or legacy changes in this round. No secrets in the repository.

## 6. Remaining gaps / handoff

- `CFG-06`: key types in `ums-crypto` (`PF-T04`), `ums-authn` (`PF-T14`) and `ums-realtime`
  (`PF-T18`) do not exist yet; they must call `ums_config::assert_zeroize_on_drop` and add their
  expose sites to `secret-handling.md`.
- `CFG-04`: `/health/ready` readiness is the composition root (`PF-T19`); this round proves startup
  failure is fast and returns no partial `Settings`.
- `CFG-09`: metric labels are not produced by `ums-config`; the log/error/`Problem` paths were
  tested. Panic payloads: no panic path exists in `ums-config`; the test asserts error/log/Problem
  non-leakage.
- `ums-problem` was implemented before the red-first rule was enforced; the deviation remains
  recorded in `pf-t03-progress-2026-12-20.md` and is not rewritten.
- Independent security review was not performed (single-agent implementation); the zeroization
  checklist is signed in `secret-handling.md` with that disclosure.
- Next tasks per plan §9.3: `PF-T04` (`ums-crypto`) and `PF-T05` (`ums-public-id`) for `PF-M2`.

## 7. Files changed

- `server/crates/platform/config/{Cargo.toml, src/lib.rs, src/secret.rs, src/settings.rs, src/openbao.rs}`
- `server/crates/platform/config/tests/{cfg.rs, cfg_06_zeroize_bound.rs, compile_fail.rs, ui/fail/*, ui/pass/*}`
- `server/crates/platform/observability/{Cargo.toml, src/lib.rs, src/metrics.rs, tests/obs_unit.rs, tests/obs_otlp.rs}`
- `server/crates/platform/test-kit/src/openbao.rs` (`api_request`, `stop`)
- `server/xtask/src/{check_secrets.rs, lib.rs, main.rs}`, `justfile`, `tools/dev/prove_gates.py`
- `tests/fixtures/gates/secrets/{clean,exposed}/**`
- `server/Cargo.lock`
- `docs/where_we_are/others/engineering_records/phase-pf/{secret-handling.md, pf-t03-completion-2026-12-22.md, pf-evidence.jsonl}`
- `docs/where_we_are/what_is_built/rising_up/phase-pf-platform-foundations/{ums-config,ums-observability,ums-problem}/**`
- `AGENTS.md`, `README.md`, `.opencode/context/{source-map.md,repository-map.md}`, `docs/what_to_build/SAD/sad-0.8-status.md`
