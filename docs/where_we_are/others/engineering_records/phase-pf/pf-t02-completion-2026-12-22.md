# PF-T02 — completion record (2026-12-22)

**Task:** `PF-T02 — ums-test-kit, seeds, test infrastructure` (plan §7.2, §9.5, card `PF-T02`).
**Status:** **delivered** — the card's done-when is met: `TK-01..TK-06` are green in CI run
`51117278097` at `8d38a2bb`, all six container images are pinned by digest, and the test-environment
boot time is recorded as a reference (`TK_BOOT_TIME_MS=18723`, not a criterion). The earlier partial
record is `pf-t02-progress-2026-12-22.md`; this record supersedes it.

Cross-task items named in §7.2 remain with their owning task cards and are not claimed here:
failpoint sites behind the `failpoints` feature (`PF-T12` Relay, `PF-T13` Consumer; `DEC-PF-13`,
ADR-50 — T02 adds the CI release-exclusion check), the fixture refresh store and the test write route
(`PF-T14` / `PF-T20` harnesses for `ATH-12.3`/`ATH-12.4`), and the `ums-server` `migrate` role wiring
(`PF-T19`).

## 1. Commits in this round

| Commit | Message | CI observation |
|---|---|---|
| `ab582c66` | `test(pf-t02): red — TK-05 injected clock does not advance` | run `50933078460` failure (expected red) |
| `b9c550c1` | `feat(pf-t02): TK-05 injected clock advances without sleeping green` | run `51054387756` success |
| `6cd1ba68` | `test(pf-t02): red — arch gate rejects internal-crate consumers and non-dev test-kit deps` | local red proof only (ancestor of `8e350d7b`) |
| `a401f184` | `feat(pf-t02): arch gate enforces internal-crate consumers and test-kit dev-dependency green` | local green proof only (ancestor of `8e350d7b`) |
| `8e350d7b` | `refactor(pf-t02): extract shared ums-migrate library for xtask and server` | run `51060418936` success |
| `2d95b495` | `chore(pf-t02): nextest ci/nightly profiles, five test groups and test-kit dev-dependency` | run `51061931286` success |
| `6ab7b14f` | `docs(pf-t02): record progress, EV-PF-T02-001..006 and refresh context maps` | run `51063284255` success |
| `2be807cc` | `test(pf-t02): red — TK-01..TK-04, TK-06, tenants and internal-consumer proof` | run `51097800442` failure (expected red: Stage 3 tests failed; Stage 2/4/6 `arch/clean` failed `ARCH-INTERNAL-CONSUMER`, 36/37 proofs) |
| `4055e4b2` | `feat(pf-t02): TK-01..04, TK-06, tenants, pins and boot-time reference green` | run `51099640560` failure (Stage 3; exposed missing `app_*` CONNECT grant and OpenBao config) |
| `7488cc58` | `ci(pf-t02): surface rust-test failure lines as check-run annotations` | run `51105643689` failure (Stage 3) |
| `64217612` | `ci(pf-t02): narrow rust-test failure annotation filter` | run `51107493984` failure (Stage 3; diagnostics) |
| `6f3f2079` | `fix(pf-t02): app-role CONNECT grant, direct bao entrypoint, container diagnostics` | run `51114885712` failure (Stage 3: OpenBao 2.7 removed `file` storage) |
| `8d38a2bb` | `fix(pf-t02): use OpenBao 2.7 inmem storage in sealed mode` | run `51117278097` **success** — Stage 1, Stage 2/4/6, Stage 3, Stage 5, Stage 8 all success; boot-time notice `TK_BOOT_TIME_MS=18723` |

## 2. Done-when matrix

| Criterion | Test (trace tag) | Result | Evidence |
|---|---|---|---|
| `TK-01` `TestDb::fresh()` returns a database with the chain checksum applied | `tk_01_fresh_db_has_chain_checksum_applied` (`tests/tk.rs`) | **PASS** (CI `51117278097`) | compares every `platform.schema_migration` key/checksum to `ums_migrate::discover`; `app_tenancy` connects; dev seed yields 2 tenants |
| `TK-02` `app_kernel` through PgBouncer succeeds; nonexistent role fails | `tk_02_pgbouncer_app_kernel_succeeds_unknown_role_fails` | **PASS** (CI `51117278097`) | PgBouncer `[users] app_kernel = pool_size=4`, `pool_mode = transaction` (`SP-01`); `SELECT current_user` = `app_kernel`; `ucs_no_such_role` rejected |
| `TK-03` sealed OpenBao unseals with 3 of 5 shares | `tk_03_sealed_openbao_unseals_with_three_of_five_shares` | **PASS** (CI `51117278097`) | real sealed server (not dev mode), `storage "inmem"` (OpenBao 2.7 removed `file`), init 5/3, seal, 1 and 2 shares stay sealed, 3rd unseals |
| `TK-04` `TestIssuer` tokens verify with the independent JOSE reference | `tk_04_test_issuer_verifies_with_independent_jose_reference` | **PASS** (local + CI `51117278097`) | Node `jose@6.3.1` verifies ES256 JWT, DPoP proof and RFC 7638 `jkt`; rejects tampered signature/payload, tampered DPoP and `alg=none` |
| `TK-05` injected clock advances without sleep | `tk_05_injected_clock_advances_without_sleep` (`src/lib.rs`) | **PASS** (local + CI) | `TestClock::advance(1h)` moves `now()` exactly, wall time < 250 ms |
| `TK-06` OpenBao counting decorator records calls | `tk_06_openbao_counting_decorator_records_calls` | **PASS** (local + CI `51117278097`) | records method/path for successful and failing calls; `reset()` clears |
| Container images pinned by digest | `tk_boot_time_reference` assertions on `containers::all()` | **PASS** (local + CI) | six `sha256` digests; Postgres/PgBouncer digests match `deploy/compose/compose.dev.yaml` |
| Test-environment boot time recorded as a reference only | `tk_boot_time_reference` | **PASS** — `TK_BOOT_TIME_MS=18723` (CI run `51117278097`, check-run annotation) | written to `server/target/tk-boot-time.txt` and surfaced as a `::notice` annotation; no threshold assertion |

`Tenants::aa_bb()` is also implemented and tested (`tenants_aa_bb_match_dev_seed`) against
`db/seeds/dev/V202612061000__dev_tenants.sql`.

## 3. Deliverables

- `server/crates/platform/test-kit/`:
  - `clock::{Clock, TestClock}` (`TK-05`);
  - `db::TestDb` (`TK-01`, `TK-02`): PostgreSQL 17 + bootstrap roles + fresh database per test +
    chain through the shared `ums-migrate` crate + hardening + optional PgBouncer per `SP-01` +
    `seed_dev()`;
  - `openbao::SealedOpenBao` (`TK-03`): sealed-mode OpenBao 2.7.4 via `/usr/bin/bao server
    -config=<file>`, `storage "inmem"`, init/seal/unseal over the HTTP API;
  - `openbao::{OpenBaoClient, CountingOpenBao}` (`TK-06`);
  - `issuer::TestIssuer` (`TK-04`): ES256 JWTs, RFC 9449 DPoP proofs, RFC 7638 thumbprint,
    tamper helpers; checked-in Node `jose` reference `tests/reference/verify.mjs`;
  - `tenants::{Tenants, TenantFixture}` (`AA`/`BB` from the dev seed);
  - `containers` (six digest-pinned images) and `environment::TestEnvironment` (all six containers,
    boot-time reference);
  - integration tests `server/crates/platform/test-kit/tests/tk.rs`.
- Shared `ums-migrate` internal crate used by `xtask` and `ums-server` (already present; now also
  consumed by the dev-only `ums-test-kit`, allowed by `ARCH-INTERNAL-CONSUMER` with the `arch/clean`
  fixture control).
- `server/.config/nextest.toml` profiles `default`/`ci`/`nightly`; `server/tests/` group READMEs;
  `ums-test-kit` dev-dependency only (`ARCH-TEST-KIT-DEV`).
- `.github/workflows/ci.yml`: test-kit boot-time notice step and `DEC-PF-13` failpoint release
  exclusion check (`cargo tree -p ums-server --locked -e normal,build,features` must not contain
  `feature "failpoints"`).
- **Defect fixed by a new expand migration:** `V202612061010` revoked `PUBLIC` on the database and
  granted `CONNECT` only to service roles, omitting the sixteen `app_{schema}` roles, so no
  application role could connect. `db/migrations/_platform/V202612061200__expand_app_role_connect.sql`
  grants `CONNECT` to all sixteen and asserts it. Found by `TK-01`/`TK-02` on real PostgreSQL 17.

### Digest-pinned images (`server/crates/platform/test-kit/src/containers.rs`)

| Image | Tag | Digest |
|---|---|---|
| `mirror.gcr.io/library/postgres` | `17` | `sha256:2c8b5bd9fc09bfde001dd6a6f7cd19294a20be098d555b64c945a1de8a233a49` |
| `mirror.gcr.io/edoburu/pgbouncer` | `v1.23.1-p3` | `sha256:377dec3c0e4a66a1077ec043e16a26ed5702a6d954011a7983a1457c2e070b1d` |
| `mirror.gcr.io/valkey/valkey` | `8.1.13-alpine` | `sha256:082126f460d612af52b7266ca1b20e870a2f03487c680fabd1d6c053f6d2d6b1` |
| `mirror.gcr.io/openbao/openbao` | `2.7.4` | `sha256:6e7c059d654591ae0bc342e9d86d7f8e8c63ecc3353d1b7ea9087da302969908` |
| `mirror.gcr.io/chrislusf/seaweedfs` | `4.59` | `sha256:99e4fa17c0e5e449e75faa67957a6216b4c342f9c5ab868474c25d5f028c3aef` |
| `mirror.gcr.io/otel/opentelemetry-collector-contrib` | `0.167.0` | `sha256:f563e1c93442c64c14b6922c9ec92ef611b74af509987e17014e685d64f2b8d0` |

## 4. Verification

### Linux GitHub Actions `ubuntu-latest` (`DEC-17`) — final code commit `8d38a2bb`

| Check | Result |
|---|---|
| CI run `51117278097` | **PASS** — jobs: Affected paths, Stage 1 Rust format + Clippy, Stage 2/4/6 arch/pools/contracts/vectors/gen/migrate, Stage 3 Rust unit tests, Stage 5 migrate/hardening/invariants/seeds, Stage 8 document consistency, CI aggregate — all `success` (web/mobile/legacy skipped by path filter) |
| `cargo test --workspace` (Stage 3) | **PASS** — includes `tk_01..tk_06`, `tenants_aa_bb_match_dev_seed` and `tk_boot_time_reference` against Docker |
| Boot-time reference | **PASS** — check-run annotation `TK_BOOT_TIME_MS=18723` |
| Stage 5 database | **PASS** — the new `V202612061200` migration applies in the chain, hardening, invariants, seeds and idempotent re-apply |
| Red commit `2be807cc` | CI run `51097800442` **failure** as intended: Stage 3 tests failed and `prove_gates` failed 36/37 on `arch/clean` (`ARCH-INTERNAL-CONSUMER`) |
| Intermediate green attempts | runs `51099640560`, `51105643689`, `51107493984`, `51114885712` failed at Stage 3 only, each exposing a real defect fixed in the next commit |

### Local (Windows 11 host, Rust 1.100.1 `x86_64-pc-windows-gnu` + temporary MSYS2 binutils on `PATH`)

| Check | Observed result |
|---|---|
| `cargo fmt --all -- --check` | **PASS** (exit 0) |
| `cargo clippy --workspace --all-targets -- -D warnings` | **PASS** (exit 0) |
| `cargo xtask check-arch --root ..` | **PASS** (0 violations) |
| `cargo xtask check-sql --root ..` | **PASS** (0 violations) |
| `cargo xtask migrate --root ..` | **PASS** (validation clean; 8 migrations pending) |
| `python tools/dev/prove_gates.py` | **PASS** — `ENF-01: 37/37 proofs hold` (red state was 36/37) |
| `cargo test -p ums-test-kit --lib` (`tk_05`) | **PASS** — 1 passed |
| `tk_04_test_issuer_verifies_with_independent_jose_reference` | **PASS** — Node `jose@6.3.1` reference |
| `tk_06_openbao_counting_decorator_records_calls` | **PASS** |
| `tenants_aa_bb_match_dev_seed` | **PASS** |
| Container tests `tk_01`, `tk_02`, `tk_03`, `tk_boot_time_reference` locally | **BLOCKED** — no Docker/PostgreSQL/WSL on this host; verified in CI run `51117278097` |

Environment note: local Rust commands used a temporary MSYS2 binutils extraction under
`%TEMP%\opencode\mingw-binutils` and a `rustup override` for `server/` to
`1.100.1-x86_64-pc-windows-gnu`; no tool or dependency was added to the repository for this.

## 5. Remaining gaps / handoff

- `PF-T03` (`ums-config`, `ums-observability`) remains the open part of `PF-M1`; `ums-problem` is
  implemented. `PF-T02` unblocks `PF-T03` (plan §9.3 `T03 -> T02`).
- `DEC-PF-13`: no crate declares the `failpoints` feature yet; `PF-T12`/`PF-T13` add the sites and
  feature, and the CI release-exclusion check added here will fail if the release tree ever enables
  it.
- Fixture refresh store and test write route (`ATH-12.3`/`ATH-12.4`) depend on the `PF-T14`/`PF-T20`
  harnesses and the identity security-table decision (`DEC-PF-03`); not created in `PF-T02`.
- `ums-server` `migrate` role wiring is `PF-T19`; the dependency on `ums-migrate` is declared but the
  role still returns `NOT IMPLEMENTED` (exit 78).
- `db/seeds/dev/` was not extended: the two development tenants are sufficient for `Tenants::aa_bb()`.

## 6. Files changed (this round)

- `server/crates/platform/test-kit/Cargo.toml`
- `server/crates/platform/test-kit/src/lib.rs`
- `server/crates/platform/test-kit/src/{containers,db,environment,issuer,openbao,tenants}.rs`
- `server/crates/platform/test-kit/tests/tk.rs`
- `server/crates/platform/test-kit/tests/reference/verify.mjs`
- `server/xtask/src/check_arch.rs`
- `server/Cargo.lock`
- `tests/fixtures/gates/arch/clean/server/crates/platform/test-kit/Cargo.toml`
- `db/migrations/_platform/V202612061200__expand_app_role_connect.sql`
- `.github/workflows/ci.yml`
- `docs/where_we_are/others/engineering_records/phase-pf/pf-t02-completion-2026-12-22.md`
- `docs/where_we_are/others/engineering_records/phase-pf/pf-evidence.jsonl`
