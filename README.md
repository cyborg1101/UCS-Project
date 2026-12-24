# UCS — Phase 0 closed; PF (Platform Foundations) in progress

> **Authority notice (BAS-03, 2026-12-04):** The binding architecture source is
> `docs/what_to_build/SAD/SAD_v3.2.md` (SAD v3.2). SAD v2.1 and SAD v3 are superseded and must not be
> used as binding. Phase 0 is closed (`GAT-01` signed, `G0-EXIT` opened 2026-12-16;
> `docs/where_we_are/others/engineering_records/phase-0/g0-exit-report.md`). The current execution plan
> is `docs/what_to_build/Mini_plans/phase-pf-platform-foundations/plan.md` (PF, v1.5, `SIG-EP-PF`
> signed 2026-12-19). Decision records live in
> `docs/where_we_are/others/decisions/phase0-decisions-log.md` and
> `docs/where_we_are/others/decisions/pf-decisions-log.md`; recorded decisions are `APPROVED`
> (no `PENDING-CONFIRM` decision remains as of 2026-12-22; PF working values stay marked in
> `pf-decisions-log.md`).

Integrated University Management System. The target implementation is a Rust workspace under
`server/` (SAD v3.2). The Phase 0 TypeScript kernel is kept read-only as the parity oracle in
`legacy/ts-kernel/`.

This README is a **status and handoff document**, not a source of product scope.
For scope and design use the authoritative documents listed under
[Authoritative documents](#authoritative-documents).

---

## Current state (snapshot: 2026-12-24, PF-M2 code head `458de62a`, CI `51466146984` green)

**Phase 0 is closed.** `GAT-01` was signed and `G0-EXIT` opened on 2026-12-16; `EC-01..EC-26` each
have evidence in `docs/where_we_are/others/engineering_records/phase-0/g0-exit-report.md` (recorded
CI run `49907983032` and Nightly run `49907982584` SUCCESS at `059a02b3`).

**The current phase is PF (Platform Foundations)** under plan v1.5 (`SIG-EP-PF` signed 2026-12-19,
entry conditions `EN-01..EN-07` met). It re-implements the kernel/platform behaviour in Rust with
parity against the legacy oracle, turns the fourteen platform crates from skeletons into tested
libraries, builds the composition root, and deletes the legacy code only after parity is signed
(`PF-T26`). **`PF-T02`, `PF-T03` (`PF-M1`) and `PF-M2` (`PF-T04` `ums-crypto`, `PF-T05` `ums-public-id`) are delivered**:
`PF-T03` has `CFG-01..CFG-10` and `OBS-01..OBS-04` green in CI `51149847245` at `ac8d2e3c`; `PF-M2` has
`CRY-01..CRY-05`/`CRY-07` and `PID-01..PID-05` green in CI `51466146984` at `458de62a` (K-06 vectors
6 implemented families / 68 cases in Rust); `ums-problem`, `ums-config`, `ums-observability`,
`ums-crypto` and `ums-public-id` are accepted under `docs/where_we_are/what_is_built/rising_up/phase-pf-platform-foundations/`.
Next per plan §9.3: `PF-T06`/`PF-T07` (critical path), `PF-T09` (`ums-cache`, from T03) and `SP-03` (`PF-T24`, now unblocked by T04).

| Area | State (2026-12-24) | Evidence |
|---|---|---|
| Phase 0 / legacy oracle | **Closed 2026-12-16**; oracle kept read-only (`MP-08`, `PFP-04`) | `g0-exit-report.md`; `legacy/ts-kernel/` ≈16,400 TS lines / 31 test files; `cargo xtask check-legacy` |
| Rust workspace | **50 crate members** (including the internal `ums-migrate` binary) | `cargo metadata --no-deps --format-version 1` (observed 2026-12-22) |
| PF-M0 (`PF-T00`, `PF-T23`, `PF-T01`, `PF-T02`) | All four **delivered with records**: `PF-T02` has `TK-01..TK-06` green in CI `51117278097` at `8d38a2bb`, six digest-pinned containers, boot-time reference `TK_BOOT_TIME_MS=18723`, shared `ums-migrate`, nextest profiles, test-group READMEs, arch rules and the app-role CONNECT fix migration | `phase-pf/pf-entry-report.md`, `spikes/SP-01.md`, `spikes/SP-08.md`, `parity-matrix.md`, `legacy-test-count.txt`, `phase-pf/pf-t02-completion-2026-12-22.md` |
| `ums-problem` (part of PF-T03) | **Accepted** — `PRB-01..PRB-05` green in CI `51149847245` | `server/crates/platform/problem/src/lib.rs` (437 lines); `pf-t03-completion-2026-12-22.md` |
| `ums-test-kit` | **PF-T02 delivered** — `Clock`/`TestClock`, `TestDb`, PgBouncer, sealed OpenBao, `TestIssuer`, OpenBao counting decorator, `Tenants::aa_bb()`, digest-pinned containers and boot-time reference | `server/crates/platform/test-kit/`; `phase-pf/pf-t02-completion-2026-12-22.md` |
| `ums-config`, `ums-observability` (rest of PF-T03 / PF-M1) | **Accepted** — `Secret<T>`, `Settings`, OpenBao KV/Transit `SecretSource`, `CFG-01..CFG-10`, `check-secrets` gate; JSON tracing with `correlation_id`, OTLP export, `ucs_` metrics, `OBS-01..OBS-04` (CI `51149847245` at `ac8d2e3c`) | `server/crates/platform/{config,observability}/`; `phase-pf/pf-t03-completion-2026-12-22.md`, `phase-pf/secret-handling.md` |
| `ums-crypto`, `ums-public-id` (PF-M2 / PF-T04, PF-T05) | **Accepted** — deterministic CBOR (RFC 8949 §4.2.1), tagged COSE_Sign1 ES256, HKDF/HMAC with constant-time verify, AES-256-GCM + zeroizing `Dek`; 41-char public id `{tenantCode}{base32(UUID)}{base32(hmac8)}` per owner decision 2026-12-23; K-06 vectors on real Rust types; `CRY-01..05`/`CRY-07`, `PID-01..05` green in CI `51466146984` at `458de62a` | `server/crates/platform/{crypto,public-id}/`; `phase-pf/pf-m2-completion-2026-12-24.md`; `docs/where_we_are/others/decisions/public-id-wire-format-2026-12-23.md` |
| Other 8 platform crates | **Skeleton** (db, cache, object-store, idempotency, audit, messaging, authn, realtime) | `server/crates/platform/` |
| 16 module + 16 `-api` crates | **Skeleton** (15–16 lines, dependency edges and marker traits only) | `server/crates/modules/` |
| `ums-server` composition root | Six roles accepted; **every role returns `NOT IMPLEMENTED` (exit 78)**; unknown role exits 64 | `server/bin/ums-server/src/main.rs` |
| DB | 8 migrations (`_platform` 7, `tenancy` 1; `V202612061200` grants CONNECT to the sixteen `app_{schema}` roles); roles, seeds and invariant tests present | `db/migrations/`, `db/bootstrap/`, `db/seeds/`, `db/tests/` |
| Contracts | error codes, event envelope, kernel `job_due`, OpenAPI ×3, realtime, sync CDDL; 6 vector families implemented (money, time, bigint, public-id, cbor-deterministic, cose-sign1), 3 declared not implemented | `contracts/`, `contracts/test-vectors/README.md` |
| Web (`web/`) | **Scaffolding** (20 TS/TSX files, ≈486 lines) | `web/apps/{admin,proctor}`, `web/packages/*` |
| Mobile (`mobile/`) | **Scaffolding** (≈124 Dart lines) | `mobile/app/lib` |
| CI | `ci.yml` stages 1–8 and `nightly.yml`; `release.yml`, `mobile-release.yml`, `load-tests.yml` are placeholders failing `NOT IMPLEMENTED (NI-15)` | `.github/workflows/` |
| ADR files | `adr-0001-timer-recurrence-semantics.md` (pre-existing engineering ADR) plus the 14 PF ADR files `ADR-39..ADR-52` written 2026-12-21 | `docs/where_we_are/others/decisions/adr/`; plan §2.3 |

### PF milestone position (plan §9.2)

| Milestone | Tasks | State 2026-12-24 |
|---|---|---|
| `PF-M0` Entry and preparation | T00, T23 (`SP-01` first), T01, T02 | T00/T23/T01/T02 **delivered with records** (PF-T02: CI `51117278097` at `8d38a2bb`) |
| `PF-M1` Layer 1 | T03 | **Delivered** — `ums-problem`, `ums-config`, `ums-observability` accepted (CI `51149847245` at `ac8d2e3c`) |
| `PF-M2` Layer 2 | T04, T05 | **Delivered** — `ums-crypto`, `ums-public-id` accepted (CI `51466146984` at `458de62a`) |
| `PF-M3..PF-M9` | remaining tasks | Not started |

Critical path (plan §9.4): `T00 → T23 (SP-01) → T02 → T03 → T06 → T07 → T08 → T12 → T13 → T16 → T19 → T20 → T25 → T26 → T27`.

---

## Verification (observed or recorded, 2026-12-24)

| Command | Result |
|---|---|
| `git rev-parse origin/main main` | in sync at the recorded PF-M2 code head `458de62a` (CI run `51466146984` green); the docs/records commit follows; re-check the live head |
| `cargo metadata --no-deps --format-version 1` | **PASS** — 50 workspace members |
| `cargo --version` | **PASS** — 1.100.1 |
| `cd legacy/ts-kernel && npm run check:agent-config` (or `node tools/ci/check-agent-config.mjs` from `legacy/ts-kernel`) | **PASS** - `check:agent-config OK — OpenCode V2 permissions validated for 10 agents (29 global rules, 9 specialists).` (re-run after the 2026-12-24 documentation update) |
| `cargo test -p ums-crypto -p ums-public-id -p xtask --no-fail-fast` (local Windows host, GNU toolchain + temporary binutils) | **PASS** (observed 2026-12-24) — crypto 15, public-id 9, xtask 62 tests; 0 failed |
| `cargo xtask vectors --root ..`; `python tools/dev/prove_gates.py` (local) | **PASS** — 6 implemented families / 68 cases; `ENF-01: 39/39 proofs hold` |
| Default MSVC `cargo` on this Windows host | **BLOCKED** — no MSVC linker (`linker link.exe not found`); `DEC-17` verification environment is Linux GitHub Actions `ubuntu-latest` |
| `just --version` | **BLOCKED** — `just` is not installed on this host; run the equivalent `cargo xtask ...` commands directly |
| Full `just check` / CI / Nightly on this head | **NOT RUN** locally (no `just`); recorded green CI runs include `50929490606`@`7d6cea7b`, `51054387756`@`b9c550c1`, `51060418936`@`8e350d7b`, `51061931286`@`2d95b495`, `51063284255`@`6ab7b14f`, `51117278097`@`8d38a2bb`, `51149847245`@`ac8d2e3c`, `51460039925`@`cab822af` and `51466146984`@`458de62a` (Stage 1/2/3/5/8 all green; recorded in `.opencode/context/repository-map.md`) |
| CI run `51457156111` at `7cd5155c` | **FAILURE** (recorded, expected intermediate) — Stage 2/4/6 exit 50 because `cbor-deterministic`/`cose-sign1` were marked implemented before `xtask vectors` gained its evaluator; fixed at `cab822af` |

Re-run the gates before relying on any earlier result. **A green CI run of an older commit is not
evidence about the current head.**

---

## Repository layout

```
server/                         Rust workspace (50 crates, SAD v3.2)
  crates/platform/              problem, config, observability, test-kit (PF-T02/PF-T03 delivered),
                                crypto, public-id (PF-M2 delivered), db, cache, object-store,
                                idempotency, audit, messaging, authn, realtime
  crates/modules/               16 module crates + 16 `<module>-api` interface crates (skeletons)
  crates/internal/migrate/      shared `ums-migrate` crate (PF-T02)
  bin/ums-server/               composition root (six roles, all NOT IMPLEMENTED)
  xtask/                        executable gates: check-arch, check-pools, check-sql, check-runtime,
                                check-legacy, check-doc, check-trace, check-contracts, migrate,
                                gen, vectors, new-module
  tests/                        ums-system-tests + test-group READMEs (integration, events,
                                security, vectors, contract)
  .config/nextest.toml          cargo-nextest profiles `default`, `ci`, `nightly`
legacy/ts-kernel/               TypeScript oracle, read-only until parity is signed
web/                            pnpm workspace (apps/admin, apps/proctor, packages/*) — scaffolding
mobile/                         Flutter app (Android) — scaffolding
contracts/                      error codes, events, openapi, realtime, sync, test-vectors, generated/
db/                             bootstrap roles, hardening, migrations, seeds, tests
deploy/compose/compose.dev.yaml PostgreSQL 17 + PgBouncer 1.23.1 (images pinned by digest)
tools/                          dev bootstrap, gate negative proofs (`tools/dev/prove_gates.py`)
docs/                           BRD, SAD, general plan, mini plans, current-state records
.opencode/                      agent kit (agents, commands, skills, context, templates, workflows)
justfile                        coordination layer: check, test, gen, gen-check, fmt, clippy, dev-up, …
```

---

## Authoritative documents

| Concern | Path |
|---|---|
| Documentation navigation | `docs/README.md` |
| Accepted general plan: scope, phases and sequencing | `docs/what_to_build/General_plans/rising_up/rising_up.md` (MIP-BL v2.0, `SIG-MIP` signed 2026-12-24) |
| Functional/business requirements | `docs/what_to_build/BRD/BRD.md` |
| Target architecture (binding SAD v3.2) | `docs/what_to_build/SAD/SAD_v3.2.md` |
| Phase 0 plans (closed 2026-12-16) | `docs/what_to_build/Mini_plans/phase-0-kernel/plan.md`, `docs/what_to_build/Mini_plans/phase-0-remediation/plan.md` |
| **Current phase plan (PF)** | `docs/what_to_build/Mini_plans/phase-pf-platform-foundations/plan.md` (v1.5; `SIG-EP-PF` signed 2026-12-19) |
| Central recorded issue status (all phases) | `docs/where_we_are/remediation/MASTER_REMEDIATION_TRACKER.md` |
| Phase 0 closure evidence | `docs/where_we_are/others/engineering_records/phase-0/g0-exit-report.md` |
| PF decision register | `docs/where_we_are/others/decisions/pf-decisions-log.md` |
| Phase 0 decisions | `docs/where_we_are/others/decisions/phase0-decisions-log.md` |
| Engineering execution evidence | `docs/where_we_are/others/engineering_records/` |
| Historical audits | `docs/where_we_are/others/audits/` |

`SAD_v3.md` and `SSD.md` were deleted by commit `0a89d0b` as superseded. Do not
reintroduce them as target sources.

> **Agent-environment note:** the repository-local OpenCode kit is maintained under `.opencode/`, with repository-wide rules in `AGENTS.md`. After changing `opencode.json`, `.opencode/`, or `AGENTS.md`, run `cd legacy/ts-kernel && npm run check:agent-config`.

---

## Requirements and local setup

- Rust `1.100.1` (pinned in `server/rust-toolchain.toml`), with a C linker
- PostgreSQL `17`
- PgBouncer `1.23.1` (transaction mode)
- Node ≥ 22 (legacy oracle and web workspace), pnpm (web), Flutter 3.50.3 (mobile, pinned in CI)
- `just` (optional coordination layer; `bash` required by its recipes)
- Linux is the verification environment (`DEC-17`). On Windows install MSVC Build Tools or use WSL;
  without a linker, Rust builds fail.

```bash
# Gates (run from the repository root; each recipe cd's into its subtree)
just check                 # rust-lint + rust-check + web-check + mobile-check
just gen-check             # generated-contract snapshot check
just prove                 # ENF-01 negative proofs (tools/dev/prove_gates.py)

# Equivalent direct commands
cd server
cargo xtask check-arch --root ..
cargo xtask gen --root ..
cargo xtask gen --write --root ..   # regenerate contracts/generated after a contract change
cargo xtask vectors --root ..
cargo xtask migrate --root ..
cargo test -p ums-problem

# Local dev containers (PostgreSQL 17 + PgBouncer 1.23.1, pinned by digest)
just dev-up                # deploy/compose/compose.dev.yaml + tools/dev/bootstrap.sh

# Legacy oracle checks (read-only; do not modify legacy/ts-kernel/)
cd legacy/ts-kernel && npm ci && npm run check
```

---

## Architecture invariants

- **Rust modular monolith** under `server/`: 16 module crates, 16 `-api` interface crates, 14
  platform crates, `ums-server`, `xtask`, `ums-system-tests`.
- **Dependency edges are executable policy:** `cargo xtask check-arch` enforces `DR-A1` (a module
  implementation crate never depends on another module's implementation crate), `DR-A2`
  (implementation crates reachable only from `ums-server` and `ums-system-tests`) and `DR-A4`
  (interface crates never depend on `sqlx`/`axum`/Tokio IO or another interface crate).
- **Layer order** (SAD §10.3, `PFP-07`): `problem`, `config`, `observability` → `crypto`,
  `public-id` → `db`, `cache`, `object-store` → `idempotency`, `audit`, `messaging`, `authn` →
  `realtime`. Platform crates never depend on module crates.
- **The database is the security boundary:** `FORCE RLS` on every tenant-scoped table,
  `set_config(..., true)` inside each transaction, no `BYPASSRLS` role anywhere. `check-sql`
  enforces the `search_path` policy (`DEC-13`); `check-runtime` enforces `DR-A6` (no `PgPool` in
  module crates) and `DR-A7` (transaction-helper discipline).
- **Tenant transactions** go through `tenant_tx()`; never session-scoped tenant settings.
- **Money** is decimal/string only (SAD §6.5, `contracts/test-vectors/money/`); never binary
  floating point.
- **Events** go through the transactional outbox; consumers are at-least-once with inbox
  deduplication.
- **Generated contracts** (`contracts/generated/`) come from `cargo xtask gen`; never hand-edit them.
- **Legacy oracle** `legacy/ts-kernel/` is read-only until the parity report is signed (`PF-T25`,
  `MP-08`).
- `SAD_v3.2.md` is the approved architecture; `SAD_v3.md` is not.

---

## Remaining work (current)

1. **PF-M0 — Entry and preparation (delivered).**
   - `PF-T00`: delivered — fresh-clone baseline verification and `pf-entry-report.md`; the ADR files
     `ADR-39..ADR-52` were written 2026-12-21 (`docs/where_we_are/others/decisions/adr/`).
   - `PF-T23`: delivered — recorded `SP-01` PASS (PgBouncer 1.23.1 per-user pool_size); the `SP-08`
     Dart leg/fallback is recorded (`spikes/SP-08.md`).
   - `PF-T01`: delivered — `K-03..K-12` parity matrix extracted (`phase-pf/parity-matrix.md`,
     `legacy-test-count.txt`).
   - `PF-T02`: delivered — `ums-test-kit` (`TK-01..TK-06` green in CI `51117278097` at `8d38a2bb`),
     shared `ums-migrate` crate, nextest profiles, test-group READMEs, arch rules, six digest-pinned
     containers and boot-time reference (`phase-pf/pf-t02-completion-2026-12-22.md`).
2. **PF-M1 — Layer 1 / `PF-T03` (delivered; CI `51149847245` at `ac8d2e3c`).**
   - `ums-problem`: accepted; `PRB-01..PRB-05` green.
   - `ums-config`: accepted — `Secret<T>`, `Settings`, `SecretSource` with OpenBao KV/Transit,
     `secret-handling.md`, `CFG-01..CFG-10`, `check-secrets` gate exit 49.
   - `ums-observability`: accepted — JSON tracing with `correlation_id`, OTLP exporter, `ucs_`
     metrics per `DEC-PF-10`, `OBS-01..OBS-04`.
   - Records accepted under `docs/where_we_are/what_is_built/rising_up/phase-pf-platform-foundations/`.
   - Known earlier deviation: red-first order (`PFP-01`) was not observed for the initial
     `ums-problem` implementation round (recorded in `pf-t03-progress-2026-12-20.md`).
3. **PF-M2 — Layer 2 (delivered; CI `51466146984` at `458de62a`).**
   - `ums-crypto`: accepted — deterministic CBOR (`CRY-01`/`CRY-02`), COSE_Sign1 ES256
     (`CRY-03`), AES-256-GCM (`CRY-04`), HKDF/HMAC (`CRY-05`), zeroizing `Dek` (`CRY-07`).
   - `ums-public-id`: accepted — 41-char wire format (owner decision 2026-12-23), `PID-01..05`,
     K-06 real-type xtask runner (`money`/`time`/`bigint`/`public-id`/`cbor-deterministic`/
     `cose-sign1`; 68 cases in Rust; legacy TS shared suite 34 passed; Dart `NOT RUN` per `SP-03`).
   - Records accepted under `docs/where_we_are/what_is_built/rising_up/phase-pf-platform-foundations/`;
     `phase-pf/pf-m2-completion-2026-12-24.md`. `CRY-06` Dart parity stays with `SP-03`/`PF-T24`.
4. **PF-M3 — Layer 3 (next per plan §9.3):** `PF-T06` (next on the critical path), `PF-T07`, `PF-T09`;
   `PF-T15` follows `T07`; `PF-T24`/`SP-03` is now unblocked by `T04`.
5. **Documentation gaps:** `docs/kernel-guide.md` is still missing.
6. **Release/load workflows** are placeholders failing `NOT IMPLEMENTED (NI-15)`.
7. **Legacy deletion** (`PF-T26`) follows the signed parity report (`PF-T25`) only.

### Guardrails for the next agent

- Use `SAD_v3.2.md`, the accepted general plan (`rising_up.md`), the BRD and the PF plan; never `SAD_v3.md` or the superseded `MVP_Implementation_Plan.md`.
- Do not weaken RLS, grants, tests, or architecture checks to get green.
- Do not use superuser/owner connections to prove application tenant isolation.
- Do not edit applied migrations; add corrective ones.
- Do not modify `legacy/ts-kernel/` before parity is signed.
- Do not expand MVP scope from this README; read the source documents.
- Report failed/blocked/not-run items explicitly.
