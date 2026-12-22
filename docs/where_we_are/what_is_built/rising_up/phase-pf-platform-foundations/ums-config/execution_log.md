# ums-config — Execution log

**Newest summary at the top; chronology underneath.** Earlier entries are not rewritten.

## Status summary

| Date | Summary | Evidence | Next action |
|---|---|---|---|
| 2026-12-22 | Accepted on CI run `51149847245` at `ac8d2e3c`: `CFG-01..CFG-10` green, `check-arch` 0 violations, `ENF-01` 39/39 | `cargo test -p ums-config`; `cargo xtask check-secrets`; `prove_gates.py`; CI `51149847245` | — accepted |
| 2026-12-22 | Red commit `c173bdf3`: tests failed as intended; `prove_gates` 37/39 | CI run `51139528985`; local cfg/trybuild runs | implement green |
| 2026-12-22 | Component claimed; implementation starts | starting commit `3722d27b` | red-first tests |

---

## 2026-12-22 — Acceptance on CI run `51149847245`

- **Commit at start:** `ac8d2e3c54b86a98c86f8950d1651bd6bf6c9aae` (branch `main`, tree clean except pre-existing untracked `docs/how_to_build.7z`)
- **Goal:** satisfy every `ums-config` acceptance criterion in `properties.md` and accept the component.
- **Commands run:**

  | Command | Exit | Observed |
  |---|---|---|
  | CI `51149847245` on `ac8d2e3c` | `0` | all required jobs success: Stage 1, Stage 2/4/6 (incl. `check-secrets` + ENF-01 39/39), Stage 3 (`cargo test --workspace` incl. `cfg_01..cfg_09`, `cfg_06`/`cfg_07` trybuild), Stage 5, Stage 8, CI aggregate |
  | `cargo test -p ums-config --test cfg -- --skip cfg_03 --skip cfg_05` | `0` | 5 passed (`cfg_01/02/04/08/09`) |
  | `cargo test -p ums-config --test cfg_06_zeroize_bound` | `0` | trybuild pass case ok |
  | `cargo test -p ums-config --test compile_fail` | `0` | 4 compile-fail cases ok |
  | `cargo xtask check-arch --root ..` | `0` | 0 violations |
  | `cargo xtask check-secrets --root ..` | `0` | 0 violations |
  | `python tools/dev/prove_gates.py` | `0` | `ENF-01: 39/39 proofs hold` |
  | `cargo fmt --all -- --check`; `cargo clippy -p ums-config -p ums-observability -p xtask --all-targets -- -D warnings` | `0` | clean |

- **Outcome:** `PASS` — `CFG-01..CFG-10` verified; `CFG-03`/`CFG-05` (container-backed) verified in CI
  `51149847245` (local host has no Docker).
- **Not proven by this round:** key types in `ums-crypto`/`ums-authn`/`ums-realtime` do not exist
  yet (T04/T14/T18); `/health/ready` readiness belongs to `PF-T19`; `CFG-09` metric labels are not
  produced by `ums-config`.
- **Files touched:** `server/crates/platform/config/**`,
  `docs/where_we_are/others/engineering_records/phase-pf/secret-handling.md`,
  `server/xtask/src/check_secrets.rs`, `tests/fixtures/gates/secrets/**`,
  `docs/where_we_are/others/engineering_records/phase-pf/pf-t03-completion-2026-12-22.md`.
- **Next action:** none for `ums-config`; `PF-T04`/`PF-T05` follow in `PF-M2`.

## 2026-12-22 — Red-first tests `CFG-01..CFG-10`

- **Commit at start:** `0f6dcc27` (tree clean except untracked `docs/how_to_build.7z`)
- **Goal:** commit failing tests and the `check-secrets` negative fixture before production code.
- **Commands run:**

  | Command | Exit | Observed |
  |---|---|---|
  | CI `51139528985` on `c173bdf3` | `1` | Stage 3 failed (`cfg_01..cfg_09`, `obs_01..obs_03`); Stage 2/4/6 failed `just prove` (`check-secrets` 37/39) |
  | `cargo test -p ums-config --test cfg -- --skip cfg_03 --skip cfg_05` | `101` | `cfg_01/02/04/08/09` failed for the intended missing behaviour |
  | `cargo test -p ums-config --test cfg_06_zeroize_bound` | `101` | trybuild pass failed (no `ZeroizeOnDrop` yet) |
  | `cargo test -p ums-config --test compile_fail` | `101` | UI cases compiled unexpectedly (Debug/Display/Serialize/Clone existed) |
  | `python tools/dev/prove_gates.py` | `1` | `ENF-01: 37/39 proofs hold`, `check-secrets` unknown command exit 64 |

- **Outcome:** `PASS` (red observed as intended) — red-first order `PFP-01` satisfied.
- **Not proven by this round:** no production behaviour.
- **Files touched:** `server/crates/platform/config/{Cargo.toml,src/**,tests/**}`,
  `tools/dev/prove_gates.py`, `tests/fixtures/gates/secrets/**`, `server/Cargo.lock`.
- **Next action:** implement green.

## 2026-12-22 — Claim and start `PF-T03` `ums-config`

- **Commit at start:** `3722d27b` (branch `main`, tree clean except pre-existing untracked `docs/how_to_build.7z`)
- **Goal:** implement `ums-config` per plan §5.2: `Secret<T>`, `Settings`, `SecretSource` with the
  OpenBao KV/Transit adapter, `secret-handling.md`, `CFG-01..CFG-10`, and the `CFG-10` static gate.
- **Commands run:** none yet.
- **Outcome:** `NOT RUN` — work has just started.
- **Not proven by this round:** every acceptance criterion.
- **Files touched:** `docs/where_we_are/in_building/ums-config/*`.
- **Next action:** commit the failing `CFG-01..CFG-10` tests and the `check-secrets` negative fixture.
