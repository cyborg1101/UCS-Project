# PF-T02 — progress record (2026-12-22)

**Task:** `PF-T02 — ums-test-kit, seeds, test infrastructure` (plan §7.2, §9.5, card `PF-T02`).
**Status:** **partially delivered** — injected clock (`TK-05`), shared internal migration library,
nextest profiles, test-group folders/README, and the `ums-test-kit` dev-dependency architecture rule
are implemented and verified. `TK-01`, `TK-02`, `TK-03`, `TK-04`, `TK-06` are **not implemented**
and the container-backed verification is **BLOCKED** on the Windows host (no Docker/PostgreSQL;
`DEC-17` verification environment is Linux GitHub Actions `ubuntu-latest`). This is not evidence
that `PF-T02` is done.

## Commits in this round

| Commit | Message | Where observed |
|---|---|---|
| `ab582c66` | `test(pf-t02): red — TK-05 injected clock does not advance` | pushed; CI run `50933078460` completed `failure` (expected red) |
| `b9c550c1` | `feat(pf-t02): TK-05 injected clock advances without sleeping green` | pushed; CI run `51054387756` completed `success` |
| `6cd1ba68` | `test(pf-t02): red — arch gate rejects internal-crate consumers and non-dev test-kit deps` | local git history (ancestor of `8e350d7b`); red proof run locally |
| `a401f184` | `feat(pf-t02): arch gate enforces internal-crate consumers and test-kit dev-dependency green` | local git history (ancestor of `8e350d7b`); green proof run locally |
| `8e350d7b` | `refactor(pf-t02): extract shared ums-migrate library for xtask and server` | pushed; CI run `51060418936` completed `success` |
| `2d95b495` | `chore(pf-t02): nextest ci/nightly profiles, five test groups and test-kit dev-dependency` | pushed; CI run `51061931286` completed `success` |

Base before this round: `ffd211c4` (`EV-PF-T00-019` record); head verified: `2d95b495`.

## What was implemented and verified

### 1. `TK-05` — injected clock (`server/crates/platform/test-kit/src/lib.rs`)

- `pub mod clock`: `Clock` trait (`now() -> SystemTime`, `Send + Sync + Debug`) and `TestClock`
  (`new(SystemTime)`, `advance(&self, Duration)`, `Clock for TestClock`). The instant is held in a
  `Mutex<SystemTime>`; `advance` moves it forward without sleeping; poison is recovered through
  `PoisonError::into_inner` (no `unwrap`/`expect`/`panic`).
- Test `tk_05_injected_clock_advances_without_sleep` tagged `// trace: PF-T02, TK-05, SAD-22.1`
  asserts `now() == start + 1h` after `advance(1h)` and wall-clock elapsed `< 250 ms`.
- **Red observed (local, commit `ab582c66`):** `cargo test -p ums-test-kit` compiled the test and
  failed on the assertion at `server/crates/platform/test-kit/src/lib.rs:81:9`
  (`assertion left == right failed: advance() must move now() by exactly the requested duration`;
  `left: SystemTime { intervals: 133444736000000000 }`,
  `right: SystemTime { intervals: 133444772000000000 }`), exit `101` — not a compile error.
- **Red CI disclosure:** run `50933078460` on `ab582c66` failed as expected at
  `Stage 3: Rust unit tests` (exit 101), and also failed at `Stage 1: Rust format + Clippy` because
  the red test module imported `SystemTime` without using it. That warning was removed in the green
  commit `b9c550c1`.
- **Green observed (local + CI, commit `b9c550c1`):**
  `cargo test -p ums-test-kit` → `1 passed; 0 failed`, exit `0`;
  `cargo fmt --all -- --check` → exit `0`;
  `cargo clippy --workspace --all-targets -- -D warnings` → exit `0`;
  CI run `51054387756` on `b9c550c1` completed `success`.

### 2. Shared internal migration library `ums-migrate`

- New workspace member `server/crates/internal/migrate/` (`ums-migrate`, 50 workspace members
  verified with `cargo metadata --no-deps --format-version 1`).
- Discovery, name/phase parsing, ordering/duplicate/checksum/insertion validation, lock-timeout
  check, `strip_comments`, and apply/reset logic moved out of `xtask`; `xtask` keeps thin adapters
  (`migrate.rs`, `migrate_apply.rs`, `check_sql.rs`) and the `MigrateCheck` gate with exit code 44.
  `ums-server` declares the dependency for its `migrate` role.
- `cargo test -p ums-migrate -p xtask` → `ums-migrate` 6 passed; `xtask` 62 passed; 0 failed.

### 3. Architecture gate rules (`server/xtask/src/check_arch.rs`)

- `CrateKind::Internal` for packages whose manifest is under `crates/internal/`.
- `ARCH-INTERNAL-CONSUMER`: only composition roots (`xtask`, `ums-server`, `ums-system-tests`) may
  depend on an internal crate.
- `ARCH-TEST-KIT-DEV`: `ums-test-kit` may only be a `DependencyKind::Development` dependency.
- ENF-01 negative fixtures added under `tests/fixtures/gates/arch/`:
  `internal-consumer/` (expects `ARCH-INTERNAL-CONSUMER`, exit 41) and `test-kit-normal-dep/`
  (expects `ARCH-TEST-KIT-DEV`, exit 41); `arch/clean/` extended with an internal crate and a
  dev-dependency control. `tools/dev/prove_gates.py` gained the two cases (35 → 37 proofs) and now
  passes `TEMP`/`TMP`/`TMPDIR` through to child processes (Windows linker scratch files).
- **Red observed (local, fixtures against pre-rule gate `6cd1ba68`):**
  `python tools/dev/prove_gates.py` → exit `1`, `ENF-01: 35/37 proofs hold`, with
  `[FAIL] check-arch on arch/internal-consumer ... rule ARCH-INTERNAL-CONSUMER MISSING` and
  `[FAIL] check-arch on arch/test-kit-normal-dep: exit=0 (want 41), rule ARCH-TEST-KIT-DEV MISSING`.
- **Green observed (local):** both fixtures exit `41` with the intended single rule;
  `python tools/dev/prove_gates.py` → exit `0`, `ENF-01: 37/37 proofs hold`.

### 4. nextest profiles, test-group folders and dev-dependency

- `server/.config/nextest.toml` now defines `ci` (inherits `default`, `retries = 0`) and `nightly`
  (`fail-fast = false`, `retries = 0`, same `slow-timeout` as `default`).
- `server/tests/README.md` and `server/tests/{integration,events,security,vectors,contract}/README.md`
  created; `ums-test-kit` added as a dev-dependency of `ums-system-tests`
  (`server/tests/Cargo.toml`).

### 5. Checks at the verified head `2d95b495` (local, Windows host)

| Check | Command | Observed result |
|---|---|---|
| Format | `cargo fmt --all -- --check` (cwd `server/`) | exit `0` — **PASS** |
| Lint | `cargo clippy --workspace --all-targets -- -D warnings` | exit `0` — **PASS** |
| Unit tests | `cargo test -p ums-migrate -p xtask -p ums-test-kit` | 6 + 1 + 62 passed, 0 failed, exit `0` — **PASS** |
| Gate proofs | `python tools/dev/prove_gates.py` | `ENF-01: 37/37 proofs hold`, exit `0` — **PASS** |
| Workspace count | `cargo metadata --no-deps --format-version 1` | 50 members / 50 packages — **PASS** |
| CI | GitHub Actions `CI` run `51061931286` on `2d95b495` | completed / `success` — **PASS** |

Environment note: the Windows host has no MSVC linker and the bundled GNU toolchain lacks a
standalone `as.exe` for `dlltool` raw-dylib import libraries. Local execution used a temporary
MSYS2 binutils package (`binutils 2.47-5`, `gettext`, `zlib`, `zstd`, `libiconv`) extracted under
`%TEMP%\opencode\mingw-binutils`, added to `PATH` only for the local run; no dependency or tool
was added to the repository. `rustup override` is set for `server/` to
`1.100.1-x86_64-pc-windows-gnu`.

## Not delivered (remain open)

| Item | State | Why |
|---|---|---|
| `TK-01` `TestDb::fresh()` with chain checksum applied and real roles | **NOT RUN** | not implemented |
| `TK-02` PgBouncer `app_kernel` connection succeeds, nonexistent role fails | **NOT RUN** | not implemented; needs containers |
| `TK-03` sealed OpenBao unseals with 3 of 5 shares | **NOT RUN** | not implemented; needs containers |
| `TK-04` `TestIssuer` ES256/DPoP + independent JOSE reference (`DEC-PF-01`) | **NOT RUN** | not implemented |
| `TK-06` OpenBao counting decorator records calls | **NOT RUN** | not implemented |
| Container image pins by digest (PostgreSQL 17, PgBouncer 1.23.1, Valkey, sealed OpenBao, SeaweedFS per `DEC-PF-09`, OTLP) | **BLOCKED** | no Docker/PostgreSQL on this host; Linux CI (`DEC-17`) is the verification environment |
| `Tenants::aa_bb()`, failpoints behind feature `failpoints` (`DEC-PF-13`), fixture refresh store, test write route | **NOT RUN** | not implemented |
| `ums-server` `migrate` role wiring | **NOT RUN** | still returns NOT IMPLEMENTED (exit 78); only the dependency is declared |
| `TK-01..TK-06` all green (PF-T02 done-when) | **NOT MET** | only `TK-05` green |

## Files changed in this round

- `server/crates/platform/test-kit/src/lib.rs`
- `server/crates/internal/migrate/Cargo.toml`, `server/crates/internal/migrate/src/lib.rs`
- `server/Cargo.toml`, `server/Cargo.lock`
- `server/xtask/Cargo.toml`, `server/xtask/src/check_arch.rs`, `server/xtask/src/check_sql.rs`,
  `server/xtask/src/migrate.rs`, `server/xtask/src/migrate_apply.rs`
- `server/bin/ums-server/Cargo.toml`
- `server/.config/nextest.toml`
- `server/tests/Cargo.toml`, `server/tests/README.md`, `server/tests/{integration,events,security,vectors,contract}/README.md`
- `tests/fixtures/gates/arch/clean/**` (extended) and new `tests/fixtures/gates/arch/internal-consumer/**`,
  `tests/fixtures/gates/arch/test-kit-normal-dep/**`
- `tools/dev/prove_gates.py`
- `docs/where_we_are/others/engineering_records/phase-pf/pf-evidence.jsonl`,
  `docs/where_we_are/others/engineering_records/phase-pf/pf-t02-progress-2026-12-22.md`
