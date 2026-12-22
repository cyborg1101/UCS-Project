# ums-config — configuration and OpenBao secrets at startup

| Field | Value |
|---|---|
| Component ID | `ums-config` |
| Name | `ums-config` — configuration loading and OpenBao secrets at startup |
| Parent General plan | `what_to_build/General_plans/rising_up/MVP_Implementation_Plan.md` |
| Parent Mini plan | `what_to_build/Mini_plans/phase-pf-platform-foundations/plan.md` §5.2, §9.5 `PF-T03` |
| Status lane | `in_building` |
| Status | `active` |
| Owner | WS-1 / Platform lead |

## Purpose

Load the process configuration from file and environment, fetch secrets from OpenBao at startup
only, and keep them in memory for the lifetime of the process (SAD §12.2, §15.9).

## Scope and boundaries

- **In scope:** `Secret<T>` zeroization semantics; `Settings`/`DbSettings`; `SecretSource` with the
  OpenBao KV and Transit adapter; `load`/`load_with`; the `secret-handling.md` inventory; the
  `CFG-10` static gate and its `ENF-01` negative fixture.
- **Out of scope:** request-path OpenBao calls (`ums-object-store` Transit operations only, SAD
  §5.16); composition-root readiness/exit handling (`PF-T19`); key types owned by `PF-T04`,
  `PF-T14`, `PF-T18`.

## Dependencies

| Depends on | Kind | Evidence |
|---|---|---|
| `PF-T02` | plan dependency (`T03 -> T02`) | `pf-t02-completion-2026-12-22.md`; `ums-test-kit` dev-dependency |
| `ums-problem` | crate contract | `server/crates/platform/problem/src/lib.rs` |
| SAD §12.2, §15.9 | requirement | `docs/what_to_build/SAD/SAD_v3.2.md` |
| `DEC-PF-01` | decision (JOSE/COSE; no impact on config) | `pf-decisions-log.md` |

## Expected behaviour

- `Secret<T>` wraps secret material, implements `Zeroize` and `ZeroizeOnDrop`, exposes via
  `expose()` only, and has no `Debug`, `Display`, `Serialize` or `Clone`.
- `load(role, src)` reads the required configuration keys, fails with an error naming the missing
  key (no partial `Settings`), and reads required secrets through `SecretSource` at startup only.
- `OpenBaoSource` reads KV v2 secrets and performs Transit encrypt/decrypt; error messages never
  include the token or secret bytes.
- `Settings` debug output never includes secret values.

## Acceptance criteria

From the plan §5.2 and the `PF-T03` card (quoted):

| # | Criterion (plan wording) | Evidence that settles it |
|---|---|---|
| AC-1 | `CFG-01` Missing configuration fails startup with a non-zero exit code and a message naming the key | `cargo test -p ums-config` (`cfg_01_*`) |
| AC-2 | `CFG-02` A secret never appears in tracing output at any level (canary value; captured subscriber output is searched) | `cargo test -p ums-config` (`cfg_02_*`) |
| AC-3 | `CFG-03` A real secret is fetched from sealed-then-unsealed OpenBao (Testcontainer) with AppRole or token credentials | `cargo test -p ums-config` (`cfg_03_*`) in CI |
| AC-4 | `CFG-04` OpenBao unavailable at startup: fast failure, no partial start, readiness never green | `cargo test -p ums-config` (`cfg_04_*`); readiness itself is `PF-T19` |
| AC-5 | `CFG-05` OpenBao stops after startup: loaded secrets keep working, and no OpenBao call is attempted on the request path | `cargo test -p ums-config` (`cfg_05_*`) in CI |
| AC-6 | `CFG-06` Compile-time assertion: `Secret<T>` and every key type in `ums-crypto`, `ums-authn`, `ums-realtime` satisfy `ZeroizeOnDrop` | `cargo test -p ums-config` (`cfg_06_*`); key types arrive with T04/T14/T18 |
| AC-7 | `CFG-07` `trybuild` compile-fail: `{:?}`, `{}`, `serde::Serialize`, and `.clone()` on `Secret<T>` do not compile | `cargo test -p ums-config --test compile_fail` |
| AC-8 | `CFG-08` Deterministic zeroize behaviour: (a) `zeroize()` on `Secret<Vec<u8>>` leaves the owned buffer all-zero; (b) an instrumented type records `zeroize()` once on drop | `cargo test -p ums-config` (`cfg_08_*`) |
| AC-9 | `CFG-09` Exposure paths: canary absent from logs, panic payloads, `Problem` bodies, error `Display` chains, metric labels | `cargo test -p ums-config` (`cfg_09_*`) |
| AC-10 | `CFG-10` Static check: `Secret::expose` call sites outside the allowlist in `secret-handling.md` fail CI stage 2 (negative fixture added to ENF-01) | `cargo xtask check-secrets`; `python tools/dev/prove_gates.py` |
| AC-11 | `PF-T03` done-when: all tests green; `check-arch` confirms no higher crate dependency; zeroization checklist signed | CI run on the accepted commit; `execution_log.md` |

## Canonical plan link

- Plan: `what_to_build/Mini_plans/phase-pf-platform-foundations/plan.md` §5.2, §9.5 `PF-T03`
- Inventory: `where_we_are/others/engineering_records/phase-pf/secret-handling.md`
- Records: `execution_log.md`, `Issues.md`, `edit_log.md`
