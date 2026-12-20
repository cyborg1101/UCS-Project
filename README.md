# UCS — Phase 0 closed; PF (Platform Foundations) in progress

> **Authority notice (BAS-03, 2026-12-04):** The binding architecture source is
> `docs/what_to_build/SAD/SAD_v3.2.md` (SAD v3.2). SAD v2.1 and SAD v3 are superseded and must not be
> used as binding. Phase 0 is closed (`GAT-01` signed, `G0-EXIT` opened 2026-12-16;
> `docs/where_we_are/others/engineering_records/phase-0/g0-exit-report.md`). The current execution plan
> is `docs/what_to_build/Mini_plans/phase-pf-platform-foundations/plan.md` (PF, v1.5, `SIG-EP-PF`
> signed 2026-12-19). Working authority values are recorded as `PENDING-CONFIRM` in
> `docs/where_we_are/others/decisions/phase0-decisions-log.md` and
> `docs/where_we_are/others/decisions/pf-decisions-log.md`.

Integrated University Management System. The target implementation is a Rust workspace under
`server/` (SAD v3.2). The Phase 0 TypeScript kernel is kept read-only as the parity oracle in
`legacy/ts-kernel/`.

This README is a **status and handoff document**, not a source of product scope.
For scope and design use the authoritative documents listed under
[Authoritative documents](#authoritative-documents).

---

## Current state (snapshot: 2026-12-20, head `d85f3d2c`, `origin/main` in sync)

**Phase 0 is closed.** `GAT-01` was signed and `G0-EXIT` opened on 2026-12-16; `EC-01..EC-26` each
have evidence in `docs/where_we_are/others/engineering_records/phase-0/g0-exit-report.md` (recorded
CI run `49907983032` and Nightly run `49907982584` SUCCESS at `059a02b3`).

**The current phase is PF (Platform Foundations)** under plan v1.5 (`SIG-EP-PF` signed 2026-12-19,
entry conditions `EN-01..EN-07` met). It re-implements the kernel/platform behaviour in Rust with
parity against the legacy oracle, turns the fourteen platform crates from skeletons into tested
libraries, builds the composition root, and deletes the legacy code only after parity is signed
(`PF-T26`). **PF-M0 is not started and PF-M1 is only partially delivered — do not claim either
complete.**

| Area | State (2026-12-20) | Evidence |
|---|---|---|
| Phase 0 / legacy oracle | **Closed 2026-12-16**; oracle kept read-only (`MP-08`, `PFP-04`) | `g0-exit-report.md`; `legacy/ts-kernel/` ≈16,400 TS lines / 31 test files; `cargo xtask check-legacy` |
| Rust workspace | **49 crate members** | `cargo metadata --no-deps --format-version 1` (observed 2026-12-20) |
| PF-M0 (`PF-T00`, `PF-T23`, `PF-T01`, `PF-T02`) | **Not started** — no commits | `git log` (no PF-T00/01/02/23 commits); plan §9.2 |
| `ums-problem` (part of PF-T03) | **Implemented** — `PRB-01..PRB-05` recorded passing | `server/crates/platform/problem/src/lib.rs` (≈437 lines); `docs/where_we_are/others/engineering_records/phase-pf/pf-t03-progress-2026-12-20.md` |
| `ums-config`, `ums-observability` (rest of PF-T03 / PF-M1) | **Not implemented** | same progress record; both crates are 14-line skeletons |
| Other 13 platform crates | **Skeleton** (14 lines each) | `server/crates/platform/` |
| 16 module + 16 `-api` crates | **Skeleton** (15–16 lines, dependency edges and marker traits only) | `server/crates/modules/` |
| `ums-server` composition root | Six roles accepted; **every role returns `NOT IMPLEMENTED` (exit 78)**; unknown role exits 64 | `server/bin/ums-server/src/main.rs` |
| DB | 7 migrations (`_platform` 6, `tenancy` 1); roles, seeds and invariant tests present | `db/migrations/`, `db/bootstrap/`, `db/seeds/`, `db/tests/` |
| Contracts | error codes, event envelope, kernel `job_due`, OpenAPI ×3, realtime, sync CDDL; 4 vector families implemented, 5 declared not implemented | `contracts/`, `contracts/test-vectors/README.md` |
| Web (`web/`) | **Scaffolding** (20 TS/TSX files, ≈486 lines) | `web/apps/{admin,proctor}`, `web/packages/*` |
| Mobile (`mobile/`) | **Scaffolding** (≈124 Dart lines) | `mobile/app/lib` |
| CI | `ci.yml` stages 1–8 and `nightly.yml`; `release.yml`, `mobile-release.yml`, `load-tests.yml` are placeholders failing `NOT IMPLEMENTED (NI-15)` | `.github/workflows/` |
| ADR files | `adr-0001-timer-recurrence-semantics.md` (pre-existing engineering ADR) plus the 14 PF ADR files `ADR-39..ADR-52` written 2026-12-21 | `docs/where_we_are/others/decisions/adr/`; plan §2.3 |

### PF milestone position (plan §9.2)

| Milestone | Tasks | State 2026-12-20 |
|---|---|---|
| `PF-M0` Entry and preparation | T00, T23 (`SP-01` first), T01, T02 | **Not started** |
| `PF-M1` Layer 1 | T03 | **Partially delivered** — `ums-problem` only |
| `PF-M2..PF-M9` | remaining tasks | Not started |

Critical path (plan §9.4): `T00 → T23 (SP-01) → T02 → T03 → T06 → T07 → T08 → T12 → T13 → T16 → T19 → T20 → T25 → T26 → T27`.

---

## Verification (observed or recorded, 2026-12-20)

| Command | Result |
|---|---|
| `git rev-parse origin/main main` | both `d85f3d2c` — in sync |
| `cargo metadata --no-deps --format-version 1` | **PASS** — 49 workspace members |
| `cargo --version` | **PASS** — 1.100.1 |
| `cd legacy/ts-kernel && npm run check:agent-config` | **PASS** — OpenCode V1 permission maps validated for 10 agents (observed 2026-12-20) |
| `cargo test -p ums-problem` | **BLOCKED** — this Windows host has no MSVC linker (`linker link.exe not found`); `DEC-17` verification environment is Linux GitHub Actions `ubuntu-latest` |
| `just --version` | **BLOCKED** — `just` is not installed on this host; run the equivalent `cargo xtask ...` commands directly |
| Full `just check` / CI / Nightly on this head | **NOT RUN** here; the last recorded green runs are CI `49907983032` and Nightly `49907982584` at `059a02b3` (2026-12-16) |

Re-run the gates before relying on any earlier result. **A green CI run of an older commit is not
evidence about the current head.**

---

## Repository layout

```
server/                         Rust workspace (49 crates, SAD v3.2)
  crates/platform/              problem (implemented), config, observability, crypto, public-id,
                                db, cache, object-store, idempotency, audit, messaging, authn,
                                realtime, test-kit
  crates/modules/               16 module crates + 16 `<module>-api` interface crates (skeletons)
  bin/ums-server/               composition root (six roles, all NOT IMPLEMENTED)
  xtask/                        executable gates: check-arch, check-pools, check-sql, check-runtime,
                                check-legacy, check-doc, check-trace, check-contracts, migrate,
                                gen, vectors, new-module
  tests/                        ums-system-tests
  .config/nextest.toml          cargo-nextest profile (`default` only; `ci`/`nightly` are PF-T02)
legacy/ts-kernel/               TypeScript oracle, read-only until parity is signed
web/                            pnpm workspace (apps/admin, apps/proctor, packages/*) — scaffolding
mobile/                         Flutter app (Android) — scaffolding
contracts/                      error codes, events, openapi, realtime, sync, test-vectors, generated/
db/                             bootstrap roles, hardening, migrations, seeds, tests
deploy/compose/compose.dev.yaml PostgreSQL 17 + PgBouncer 1.23.1 (images pinned by digest)
tools/                          dev bootstrap, gate negative proofs (`tools/dev/prove_gates.py`)
docs/                           BRD, SAD, MVP plan, mini plans, current-state records
.opencode/                      agent kit (agents, commands, skills, context, templates, workflows)
justfile                        coordination layer: check, test, gen, gen-check, fmt, clippy, dev-up, …
```

---

## Authoritative documents

| Concern | Path |
|---|---|
| Documentation navigation | `docs/README.md` |
| Accepted MVP scope and sequencing | `docs/what_to_build/General_plans/rising_up/MVP_Implementation_Plan.md` |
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

1. **PF-M0 — Entry and preparation (not started).**
   - `PF-T00`: fresh-clone baseline verification and `pf-entry-report.md`; ADR files
     `ADR-39..ADR-52` are allocated but not written.
   - `PF-T23`: link the recorded `SP-01` PASS (PgBouncer 1.23.1 per-user pool_size); close the
     `SP-08` Dart leg or record its fallback without inventing a tool.
   - `PF-T01`: extract the `K-03..K-12` parity matrix from `legacy/ts-kernel/tests/` (row count must
     equal the automated `it` count).
   - `PF-T02`: `ums-test-kit` (PostgreSQL, PgBouncer, Valkey, sealed OpenBao, SeaweedFS, OTLP
     collector — images pinned by digest), `server/tests/{integration,events,security,vectors}/`,
     `nextest` profiles `ci`/`nightly`, shared migrate library; red-first `TK-01..TK-06`.
2. **PF-M1 — Layer 1 / `PF-T03` (partially delivered).**
   - `ums-problem`: implemented; `PRB-01..PRB-05` recorded passing.
   - `ums-config`: **not implemented** (`Secret<T>`, `Settings`, `SecretSource` with OpenBao KV and
     Transit adapters, `secret-handling.md`, `CFG-01..CFG-10`).
   - `ums-observability`: **not implemented** (JSON tracing with `correlation_id`, OTLP exporter,
     `/metrics` names per `DEC-PF-10`, `OBS-01..OBS-04`).
   - Red-first commit order (`PFP-01`) was not observed for the delivered part — red and green
     landed in one commit.
3. **Documentation gaps:** `docs/kernel-guide.md` is still missing; `docs/README.md` still names
   `docs/where_we_are/in_building/`, which was removed in the 2026-12-20 restructuring (records now
   live under `docs/where_we_are/what_is_built/rising_up/`).
4. **Release/load workflows** are placeholders failing `NOT IMPLEMENTED (NI-15)`.
5. **Legacy deletion** (`PF-T26`) follows the signed parity report (`PF-T25`) only.

### Guardrails for the next agent

- Use `SAD_v3.2.md`, the accepted MVP plan, the BRD and the PF plan; never `SAD_v3.md`.
- Do not weaken RLS, grants, tests, or architecture checks to get green.
- Do not use superuser/owner connections to prove application tenant isolation.
- Do not edit applied migrations; add corrective ones.
- Do not modify `legacy/ts-kernel/` before parity is signed.
- Do not expand MVP scope from this README; read the source documents.
- Report failed/blocked/not-run items explicitly.
