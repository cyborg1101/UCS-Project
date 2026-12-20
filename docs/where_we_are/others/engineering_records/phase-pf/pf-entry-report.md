# PF-T00 — Entry report: Phase 0 baseline verification and PF entry

| Field | Value |
|---|---|
| Task | `PF-T00` (PF plan v1.5 §9.5: baseline verification and entry) |
| Plan | `docs/what_to_build/Mini_plans/phase-pf-platform-foundations/plan.md` v1.5, `SIG-EP-PF` signed 2026-12-19 |
| Date recorded | 2026-12-21 (`PF-T00` at `PF-M0`) |
| Executor | Orchestrator agent (opencode), local Windows host |
| Working tree tested | `main` at `24600dbb8ece7e2bd6fe60ca9b6fa5127e93dc8d` plus this task's documentation files |
| Verification environment | Local Windows 11 Pro development workspace only (`DEC-06`); per `DEC-17` the verification environment is Linux GitHub Actions `ubuntu-latest`, and a result observed only on Windows is reported as `BLOCKED` / `NOT RUN`, never `PASS` for the verification platform |
| Result | **Partially verified locally; gates green locally on 2026-12-21 via the GNU Rust toolchain** (see §7), and **Linux CI run #40 (`50929490606`) on head `7d6cea7b` is `success`** (observed 2026-12-21; see §7). Workspace count, legacy static checks, decision records, ADR files, the `cargo xtask` gates, `cargo fmt`, `cargo clippy`, `vectors`, `gen`, migration-chain validation, the mobile check and `ENF-01` 35/35 proofs are `PASS` locally; the Linux CI run confirms stages 1, 2, 4, 6, 8, the Rust unit tests, the web workspace, the mobile rules, `ENF-01` and `ENF-02`. Migrations against a real database (CI stage 5), DB-dependent legacy checks and legacy integration tests remain `BLOCKED` / `NOT RUN` (the `database` and `legacy` CI jobs were skipped by the path filter on this docs-only push); see §5 and §7. `EN-01..EN-07` are met (recorded; sources re-inspected). `STOP-A` not triggered. |
| Evidence records | `docs/where_we_are/others/engineering_records/phase-pf/pf-evidence.jsonl` (`EV-PF-T00-001`..`EV-PF-T00-018`; see also §7) |

## 1. Deliverables of `PF-T00`

| Deliverable (plan §9.5) | File / location | State |
|---|---|---|
| Entry report under the PF records path | `docs/where_we_are/others/engineering_records/phase-pf/pf-entry-report.md` (this file) | Written 2026-12-21 |
| Evidence records (§13.1 format) | `docs/where_we_are/others/engineering_records/phase-pf/pf-evidence.jsonl` | Written 2026-12-21 |
| Decisions-log entries for every §2.2 and §2.3 item | `docs/where_we_are/others/decisions/pf-decisions-log.md` — §3 holds `DEC-PF-01..16`; §1, §2, §4 hold entry conditions, conflicts and signatures; **§5 (new at `PF-T00`)** indexes every §2.2 inherited decision | Done |
| ADR files for the PF decisions at their allocated numbers, status Approved | `docs/where_we_are/others/decisions/adr/ADR-39..ADR-52` — 14 files | Written 2026-12-21 |
| ADR index update (same change, `adr-process.md` rule 3) | `docs/how_to_build/policies/adr-process.md` — "File present" filled for all 14 | Done |

No file under `legacy/ts-kernel/` was modified. The `legacy/ts-kernel/node_modules/` directory created by
`npm ci` is gitignored and is not part of the tree (`git status` shows no `legacy/` change).

## 2. Entry conditions `EN-01..EN-07` (re-inspected 2026-12-21)

| # | Condition | Source inspected | Observed | State |
|---|---|---|---|---|
| `EN-01` | `G0-EXIT` opened and signed; `EC-01..EC-26` with evidence; `VER-01` green | `docs/where_we_are/others/engineering_records/phase-0/g0-exit-report.md` | GAT-01 signed and `G0-EXIT` opened 2026-12-16; CI `49907983032`, Nightly `49907982584` SUCCESS at `059a02b3`; final docs checkpoint `6da583a1` CI `49909169476` / Nightly `49909429426` SUCCESS | **Met** (recorded) |
| `EN-02` | `CF-01` resolved: `SAD-OI-13` closed (BRD signature) | `pf-decisions-log.md` §1 (`EN-02`); `phase1-scope-decision-2026-12-19.md` §1 item 4 | BRD signed 2026-09-28; SAD §0.6 item 9 and `SAD-OI-13` closed 2026-12-18; no separate signed CR file | **Met** (recorded 2026-12-18) |
| `EN-03` | `SAD-OI-19` (team readiness) resolved or accepted in writing | `pf-decisions-log.md` §1 (`EN-03`); `phase1-scope-decision-2026-12-19.md` §1 item 5 | Owner written decision 2026-12-18; `SAD-OI-19` closed in the SAD | **Met** (recorded 2026-12-18) |
| `EN-04` | `AD-01` and the written Phase 1 scope decision | `docs/where_we_are/others/decisions/phase1-scope-decision-2026-12-19.md`; `pf-decisions-log.md` §4 (`EN-04`) | Document exists, status `APPROVED` in writing 2026-12-19; `AD-01` approved; scope = PF plan §1.2/§1.3; verification environment = Linux GitHub Actions | **Met** (recorded 2026-12-19) |
| `EN-05` | `P-1` resolved: push to `origin main` works and a CI run is observed | `g0-exit-report.md` (latest runs table); `git status --branch`; `git rev-parse origin/main` | Recorded runs listed in the exit report; local `main` is ahead 1 of `origin/main` (`d85f3d2c`), so the `PF-T00` documentation commit has not been pushed and **no new CI run was observed at `PF-T00`** | **Met** (recorded; new run NOT RUN — see gap G-2) |
| `EN-06` | Stage 7 green: `RUSTSEC-2026-0649/0650`, the 49 unlicensed crates, 46 wildcard violations closed | `g0-exit-report.md` (EC-08, EC-23, EC-26); `plan` §2.1 | Nightly `49907982584` SUCCESS at `059a02b3` includes the stage 7 job | **Met** (recorded; re-run in `PF-T00` **NOT RUN** on this host — BLOCKED/see G-1) |
| `EN-07` | `SIG-EP-PF` | PF plan Approval table (`plan.md` line 2057 onward) | `SIG-EP-PF` signed 2026-12-19: Product Owner `Ramez` / `cyborg1101` | **Met** (recorded 2026-12-19) |

**`STOP-A` evaluation:** no §3 item produced a `FAIL` attributable to the repository. Items that could not be
re-executed on this Windows host are recorded `BLOCKED` / `NOT RUN` (see §5), not `PASS`. `STOP-A` is not
triggered; the local re-execution is incomplete and must be completed on the Linux verification environment.

## 3. Baseline inherited from Phase 0 — §3 items re-verified

Environment observed on this host (2026-12-21, UTC window `2026-12-20T22:00Z`–`2026-12-20T22:15Z`):
`cargo 1.100.1`, `rustc 1.100.1 (x86_64-pc-windows-msvc)`, `node v26.15.0`, `npm 11.21.3`, `python 3.15.3`,
`git` present. **Not present:** `just`, `docker`, `psql`, `gh`, and any MSVC C/C++ toolchain (BuildTools
2022 has `Common7` only — no `VC`, no `link.exe`/`cl.exe`, no Windows SDK `Lib`).

| §3 item | Plan verification command | Executed locally | Observed result | Result | Evidence record |
|---|---|---|---|---|---|
| Workspace | `cargo metadata --no-deps --format-version 1 \| jq '.workspace_members\|length'` | `cargo metadata --no-deps --format-version 1` from `server/` | `workspace_members` = 49, `packages` = 49 | **PASS** | `EV-PF-T00-001` |
| Gates | `just check` and `just prove` | Tool probes; `just` absent; prebuilt `server/target/debug/xtask.exe` inspected (stale) | `just` not installed; Rust build needs a linker and none exists on this host; the prebuilt `xtask.exe` was built 2026-12-19 20:23 and predates the `d85f3d2c` changes to `check_doc.rs`/`contracts.rs`, so it was **not** used as evidence | **BLOCKED** | `EV-PF-T00-002` |
| Migrations | `cargo xtask migrate` on an empty database; CI stage 5 | Directory listing only | `db/migrations/` holds 7 files (`V202612061010`..`V202612061100`): 6 `_platform` + 1 `tenancy`; execution blocked (no Rust build, no PostgreSQL) | **BLOCKED** (runtime) — static count matches plan | `EV-PF-T00-003` |
| Contracts | `cargo xtask vectors`, `cargo xtask gen --check` | Static inspection of `contracts/test-vectors/README.md` and `server/xtask/src/main.rs` | 4 families implemented (`money`, `time`, `bigint`, `public-id`), 5 declared not implemented (`cbor-deterministic`, `cose-sign1`, `ble-rotating-token`, `kek-off`, `close-code`); xtask `gen` has `--write` but **no `--check` flag** (default is the check) | **BLOCKED** (runtime) — static facts confirmed | `EV-PF-T00-004` |
| Legacy | `npm ci && npm run check` in `legacy/ts-kernel/` | `npm ci`, then each script separately | `npm ci` PASS (348 packages, 52 s). `typecheck` PASS; `lint` PASS; `check:boundaries` PASS (84 modules, 178 deps); `check:agent-config` PASS (10 agents); `check:contracts` OK (3 contracts); `check:money` PASS; `check:traceability` OK (31 IDs, 5 exclusions, 2 partial-evidence WARNs); `check:dev-auth` OK (13 files). `check:grants/rls/indexes/pools` BLOCKED (`ECONNREFUSED 127.0.0.1:5432`). `test:unit`: **158/159 PASS**, 1 failure (`tests/unit/module-generator.spec.ts` "real CLI exits 1 for an invalid name" — `spawnSync` of the extensionless `node_modules/.bin/tsx` on Windows returns `status: null`; Windows-environment failure, not fixed because `legacy/` is read-only). `test:integration`: **NOT RUN** (needs PostgreSQL/Docker) | **PARTIAL** (see detail §3.5) | `EV-PF-T00-005`..`008` |
| CI | CI run ID | No `gh` CLI / no API query | Recorded runs only: CI `49907983032`, Nightly `49907982584` (`059a02b3`), `49909169476`/`49909429426` (`6da583a1`); no run observed for the current head | **NOT RUN** (recorded runs inspected) | `EV-PF-T00-009` |
| Spikes | Read the two reports | Read `spikes/SP-01.md` and `spikes/SP-08.md` | `SP-01` **PASS** (measured on GitHub Actions 2026-12-16; runs `49905563520`, `49907689274`, `49907982584`); `SP-08` TypeScript **PASS**, Dart **NOT VERIFIED** (SP-08.md §4) | **PASS** (documents read; SP-08 Dart leg remains open for `PF-T23`) | `EV-PF-T00-010` |
| Known red gates | `just check-blocked` prints "no decision-blocked gates remain" | Read `justfile` lines 97–100 | Recipe prints `check-blocked: PASS (no decision-blocked gates remain)`; not executed because `just` is absent | **PASS** (static inspection; not executed) | `EV-PF-T00-011` |
| Decisions | §2.2 statuses match the decisions log | Read `pf-decisions-log.md` (§1–§5), `phase0-decisions-log.md`, PF plan §2.2/§2.3 | All §2.2 items `APPROVED` or recorded PF working value (`EC-03`); all `DEC-PF-01..16` `APPROVED`; no `PENDING-CONFIRM` | **PASS** | `EV-PF-T00-012` |

### 3.1 Workspace
`cargo metadata --no-deps --format-version 1` run from `server/` returned `workspace_members` length 49 and
`packages` length 49 at `24600dbb` (`EV-PF-T00-001`). This is the one §3 item fully re-observed locally.

### 3.2 Gates
`just` is not installed on this host (`just => MISSING`). Rust compilation is blocked because no C linker is
installed (`link => MISSING`, `cl => MISSING`; `C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools`
contains `Common7` only; `Windows Kits` absent). A prebuilt `server/target/debug/xtask.exe` exists (last
written 2026-12-19 20:23), but `server/xtask/src/check_doc.rs` and `contracts.rs` were modified 2026-12-20
23:43 in `d85f3d2c`, so the binary is **stale** and is not evidence for the current tree. Executing
`just check`, `just prove` and every `cargo xtask <gate>` on the Linux CI runner remains required
(`EV-PF-T00-002`).

### 3.3 Migrations
Runtime execution (`cargo xtask migrate` on an empty database, stage 5) was **BLOCKED** by the absent Rust
build and the absent PostgreSQL/Docker. Static check: 7 migration files in `db/migrations/` — the six
`_platform` files (`V202612061010`..`V202612061050`, `V202612061100`) and the one `tenancy` file
(`V202612061035`), matching the plan's "seven files" (`EV-PF-T00-003`).

### 3.4 Contracts
Runtime execution (`cargo xtask vectors`, `cargo xtask gen`) was **BLOCKED** by the absent Rust build.
Static inspection confirmed the four implemented vector families (`money/`, `time/`, `bigint/`,
`public-id/`) and the five declared-not-implemented families in `contracts/test-vectors/README.md`.
Static inspection of `server/xtask/src/main.rs` confirmed the subcommand list and that `gen` takes
`--write` and has **no `--check` flag**; the plan's §3 wording `cargo xtask gen --check` does not match the
tool (`EV-PF-T00-004`; disclosed as gap G-3).

### 3.5 Legacy oracle
- **PASS locally (static/JS checks):** `npm ci` (348 packages, 51 s); `npm run typecheck` exit 0;
  `npm run lint` exit 0; `npm run check:boundaries` — "no dependency violations found (84 modules, 178
  dependencies cruised)"; `node tools/ci/check-agent-config.mjs` with `UCS_REPO_ROOT=../..` — "OpenCode V1
  permission maps validated for 10 agents."; `npx tsx tools/ci/check-contracts.ts` — "check:contracts OK
  (3 contracts)"; `npx eslint --rulesdir tools/eslint-rules libs --ext .ts` exit 0; `npx tsx
  tools/ci/check-traceability.ts` — "check:traceability OK — 31 required Phase 0 IDs covered, 5 documented
  exclusions"; `npx tsx tools/ci/check-dev-auth.ts` — "check:dev-auth OK — scanned 13 config/source files".
  (`EV-PF-T00-005`)
- **FAIL locally (one test, environment):** `npm run test:unit` — `Test Files 1 failed | 17 passed (18)`,
  `Tests 1 failed | 158 passed (159)`. The failing test is `tests/unit/module-generator.spec.ts` "real CLI
  exits 1 for an invalid name and 0 for a valid dry-run": it runs `spawnSync(join(REPO_ROOT,
  'node_modules/.bin/tsx'), ...)` and on Windows the extensionless shim cannot be spawned without a shell,
  so `status` is `null`. The total of 159 matches the recorded unit count. Not modified (`legacy/` is
  read-only). (`EV-PF-T00-006`)
- **BLOCKED locally (DB-dependent checks):** `check-grants`, `check-rls`, `check-indexes`, `check-pools`
  exit 1 with `connect ECONNREFUSED 127.0.0.1:5432`; no PostgreSQL/Docker on this host. (`EV-PF-T00-007`)
- **NOT RUN locally:** `npm run test:integration` needs PostgreSQL and Docker; recorded Phase 0 count is
  220 integration tests (`EC-03`, `EC-06`; legacy job in Nightly `49907982584`). (`EV-PF-T00-008`)

### 3.6 CI
No `gh` CLI and no API query was made. The recorded Phase 0 run IDs above were inspected in
`g0-exit-report.md`. The local `main` is 1 commit ahead of `origin/main` (`d85f3d2c`), and the `PF-T00`
documentation commit is not pushed yet, so no CI run exists for the `PF-T00` head (`EV-PF-T00-009`;
gap G-2).

### 3.7 Spikes and known red gates
`SP-01.md` confirms PASS (PgBouncer 1.23.1 honours per-user `[users] pool_size`; `SP-01` job wired into
Nightly); `SP-08.md` confirms TypeScript PASS and Dart NOT VERIFIED. `justfile` `check-blocked` prints
"PASS (no decision-blocked gates remain)" by inspection (`EV-PF-T00-010`, `EV-PF-T00-011`).

## 4. Decisions recorded at `PF-T00`

- **§2.2 inherited decisions:** indexed in `pf-decisions-log.md` §5 (new): `DEC-05`, `DEC-07`, `DEC-08`,
  `DEC-09`, `DEC-11`, `DEC-12`, `DEC-13`, `DEC-16`, `DEC-17`, `EC-03`, `ADR-0001` — each with accepted value,
  status, date, recording file and blocked task, matching plan §2.2. No decision was changed.
- **§2.3 PF decision register:** `DEC-PF-01..16` all `APPROVED` in `pf-decisions-log.md` §3 and re-stated
  in plan §2.3; no open PF decision.
- **ADR files:** `ADR-39..ADR-52` written 2026-12-21, one per allocated decision (`DEC-PF-09` and
  `DEC-PF-14` have no ADR number in the register and none was invented), each with status `Approved`
  (owner decisions already logged). `docs/how_to_build/policies/adr-process.md` updated in the same change.
- **`[TBC]` items resolved at `PF-T00`:**
  - PF successor decisions log (plan §9.5): `docs/where_we_are/others/decisions/pf-decisions-log.md`,
    alongside the Phase 0 file.
  - Evidence records location (plan §13.1): `docs/where_we_are/others/engineering_records/phase-pf/pf-evidence.jsonl`.
  - Mobile spike prototypes folder (plan `PF-T24`): `mobile/spikes/` — under `mobile/`, outside
    `mobile/app/`, never shipped.
- **`[TBC]` items intentionally left open (not resolvable at `PF-T00`):** evidence `retention` (per
  `SAD-OI-26` / CI platform); named workstream owners (plan header says assigned at `SIG-EP-PF`, the
  signature table carries only the Product Owner); the Envelope error-code `[TBC]` in `PF-T12`; the
  `PF-T21` convention `[TBC]`.

## 5. Limitations, deviations and remaining gaps

- **G-1 (partially closed locally 2026-12-21):** the Rust gates, `vectors`, `gen`, migration-chain validation, `fmt`, `clippy`, the mobile check and `ENF-01` were re-executed locally on the Windows host through the GNU Rust toolchain (`1.100.1-x86_64-pc-windows-gnu`) and are `PASS` (§7). Still **NOT RUN locally**: migrations against a real PostgreSQL (`--apply`), legacy DB checks (`check:grants/rls/indexes/pools`), legacy integration tests, and the web workspace (`pnpm` missing). These need PostgreSQL/Docker or the Linux GitHub Actions platform (`DEC-17`).
- **G-2 (resolved 2026-12-21):** the four PF-T00/PF-T01 documentation commits were pushed to `origin/main` (`d85f3d2c..7d6cea7b`). CI run #40 (`50929490606`, head `7d6cea7bb0e44c52fa4d7608f10b3d09e88684e2`, event `push`) completed `success`, observed 2026-12-21 (`EV-PF-T00-018`). Jobs succeeded: `Affected paths`, `Stage 1: Rust format + Clippy`, `Stage 2/4/6: arch, pools, contracts, vectors, gen, migrate`, `Blocked gates: pinned baseline (check-sql/trace)`, `Stage 3: Rust unit tests`, `Stage 2/3: web workspace (DR-W1..W3)`, `Stage 2: mobile rules + analysis availability`, `Stage 8: document consistency`, and the aggregate `CI` job. Jobs `Stage 5: migrate, hardening, invariants, seeds` and `Legacy TS kernel` were `skipped` by the path filter: the push changed `tools/*` and documentation only, so `database` and `legacy` stayed false; stage 5 on real PostgreSQL is therefore still covered only by the recorded Phase 0 run. Nightly did not run for the push (Nightly is `schedule` + `workflow_dispatch` only).
- **G-3 (resolved 2026-12-21):** plan §3 wrote `cargo xtask gen --check`; the tool takes no `--check` flag — `cargo xtask gen` checks and `cargo xtask gen --write` regenerates. On the owner's instruction of 2026-12-21 the plan §3 wording was corrected to `cargo xtask gen`; `cargo xtask gen` was then executed locally and passed (7 generated artefacts match). `EV-PF-T00-004` remains the historical `PF-T00` record.
- **G-4 (resolved 2026-12-21):** the ADR naming discrepancy between SAD v3.2 §10.2 (`ADR-<NN>-<topic>.md`) and the older `docs/README.md` note (`adr-NNNN-<topic>.md`) was resolved in favour of the binding SAD §10.2 for new files. The 14 PF files already follow `ADR-<NN>-...`; `adr-0001-timer-recurrence-semantics.md` is kept as a grandfathered exception (referenced by tests and reports, no SAD number). `docs/README.md`, `docs/how_to_build/standards/naming-conventions.md`, `docs/how_to_build/templates/adr-template.md`, `docs/how_to_build/policies/adr-process.md` and `docs/where_we_are/others/decisions/README.md` were updated to record the resolution.
- **G-5 (legacy on Windows):** one unit test fails on Windows because an extensionless `.bin/tsx` cannot be
  spawned; `legacy/` is read-only and was not changed. This is expected under `DEC-17` (Linux verification).
- **`PF-T00` done-when:** every §3 item has a command, an observed output or a recorded state, and an
  evidence record; `EN-01..EN-07` are met; `STOP-A` not triggered. Full verification is pending the Linux
  re-run (G-1/G-2). Do not claim `PF-M0` complete.

## 6. Evidence records index

| Evidence ID | Covers | Command (summary) | Result |
|---|---|---|---|
| `EV-PF-T00-001` | Workspace (49 members) | `cargo metadata --no-deps --format-version 1` (cwd `server/`) | `PASS` (49/49) |
| `EV-PF-T00-002` | Gates (`just check`, `just prove`, `cargo xtask <gate>`) | tool probes; stale prebuilt `xtask.exe` inspected | `BLOCKED` |
| `EV-PF-T00-003` | Migrations | `cargo xtask migrate` (not executable locally); directory listing | `BLOCKED` |
| `EV-PF-T00-004` | Contracts vectors/snapshots | `cargo xtask vectors`, `cargo xtask gen` (not executable locally); static inspection | `BLOCKED` |
| `EV-PF-T00-005` | Legacy static/JS checks | `npm ci`, `typecheck`, `lint`, `check:boundaries`, `check-agent-config`, `check-contracts`, `check:money`, `check:traceability`, `check:dev-auth` | `PASS` |
| `EV-PF-T00-006` | Legacy unit tests | `npm run test:unit` | `FAIL` (158/159; 1 Windows-environment failure) |
| `EV-PF-T00-007` | Legacy DB-dependent checks | `check:grants`, `check:rls`, `check:indexes`, `check:pools` | `BLOCKED` (`ECONNREFUSED 127.0.0.1:5432`) |
| `EV-PF-T00-008` | Legacy integration tests | `npm run test:integration` | `NOT RUN` |
| `EV-PF-T00-009` | CI baseline | recorded run IDs inspected in `g0-exit-report.md` | `NOT RUN` (recorded) |
| `EV-PF-T00-010` | Spikes `SP-01`, `SP-08` | read both reports | `PASS` (SP-08 Dart NOT VERIFIED) |
| `EV-PF-T00-011` | Known red gates | read `justfile` `check-blocked` | `PASS` (static) |
| `EV-PF-T00-012` | Decisions §2.2/§2.3 + `EN-01..EN-07` | read decisions logs, exit report, Phase 1 decision, plan approval table | `PASS` (recorded) |
| `EV-PF-T00-013` | ADR-39..ADR-52 files + index | 14 files written, `adr-process.md` updated | `PASS` (documentation) |
| `EV-PF-T00-014` | `[TBC]` resolutions recorded | `pf-decisions-log.md` §5, this report | `PASS` (documentation) |

**Next action:** push the `PF-T00` documentation commits, observe a Linux CI run that re-executes the
remaining DB/container items and adds the CI evidence records (G-2); then continue with `PF-T01`.

## 7. Follow-up on the Windows host (2026-12-21, after `PF-T00` commit `fe81d3fe`)

Because no MSVC C linker exists on this host, the GNU Rust toolchain
`1.100.1-x86_64-pc-windows-gnu` was installed with `rustup` and used explicitly
(`cargo +1.100.1-x86_64-pc-windows-gnu ...`). `cargo fmt`/`clippy` components were added to that
toolchain. `xtask` requires `--root <repo root>` when invoked from `server/` (without it,
`resolve_root` resolves `server/server`). This is a local workaround; `server/rust-toolchain.toml`
is still `1.100.1` (host MSVC), and `DEC-17` still names Linux GitHub Actions as the verification
environment.

Observed locally on 2026-12-21 (the tree includes the G-3/G-4 documentation fixes below):

| Check | Command (from `server/` unless stated) | Observed | Result | Evidence |
|---|---|---|---|---|
| Architecture gate | `cargo +gnu xtask check-arch --root <root>` | `PASS (0 violations)` | **PASS** | `EV-PF-T00-015` |
| Pool gate | `cargo +gnu xtask check-pools --root <root>` | `PASS (0 violations)` | **PASS** | `EV-PF-T00-015` |
| SQL policy gate | `cargo +gnu xtask check-sql --root <root>` | `PASS (0 violations)` | **PASS** | `EV-PF-T00-015` |
| Doc gate | `cargo +gnu xtask check-doc --root <root>` | `PASS (0 unrecorded violations, 15 recorded exception(s))` | **PASS** | `EV-PF-T00-015` |
| Legacy isolation | `cargo +gnu xtask check-legacy --root <root>` | `PASS (0 violations)` | **PASS** | `EV-PF-T00-015` |
| Runtime gate | `cargo +gnu xtask check-runtime --root <root>` | `PASS (0 violations)` | **PASS** | `EV-PF-T00-015` |
| Trace gate | `cargo +gnu xtask check-trace --root <root>` | `PASS (0 violations)` | **PASS** | `EV-PF-T00-015` |
| Contracts gate | `cargo +gnu xtask check-contracts --root <root>` | `PASS (0 violations); PASS (8 envelope field(s), 16 module producer(s) checked)` | **PASS** | `EV-PF-T00-015` |
| Test vectors | `cargo +gnu xtask vectors --root <root>` | `4 implemented, 5 declared not implemented, 41 case(s) executed; PASS` (bigint 9, money 16, public-id 8, time 8) | **PASS** | `EV-PF-T00-015` |
| Generated artefacts | `cargo +gnu xtask gen --root <root>` | `PASS (0 violations); PASS (7 generated artefact(s) match the contracts)` | **PASS** | `EV-PF-T00-015` |
| Migration chain validation | `cargo +gnu xtask migrate --root <root>` and `--status` | 7 migrations ordered by stamp (`expand`), `validation clean; pass --apply with DATABASE_URL to execute`; status all `[pending]` | **PASS** (validation); execution **BLOCKED** (no PostgreSQL) | `EV-PF-T00-015` |
| Formatting | `cargo +gnu fmt --all -- --check` | exit 0 | **PASS** | `EV-PF-T00-016` |
| Lint | `cargo +gnu clippy --workspace --all-targets -- -D warnings` | exit 0 | **PASS** | `EV-PF-T00-016` |
| Mobile rules | `node tools/dev/check-mobile.mjs` (repo root) | `PASS (real tree clean, 4/4 fixtures as predicted)` | **PASS** | `EV-PF-T00-016` |
| Gate negative proofs (`ENF-01`) | `python tools/dev/prove_gates.py` (with a temporary `rustup override` to the GNU toolchain for `server/`, removed afterwards) | `ENF-01: 35/35 proofs hold`, exit 0 | **PASS** | `EV-PF-T00-016` |
| Known red gates | read `justfile` `check-blocked` | `PASS (no decision-blocked gates remain)` (static) | **PASS** (static) | `EV-PF-T00-014` |
| Web workspace | `pnpm -s check` in `web/` | `pnpm` not installed; `web/node_modules` absent; corepack absent | **NOT RUN** | `EV-PF-T00-016` |
| Legacy DB checks / integration tests | `npm run check:grants/rls/indexes/pools`, `test:integration` | Still no PostgreSQL/Docker on this host | **BLOCKED / NOT RUN** | `EV-PF-T00-007`, `008` |
| Migrations applied, CI stage 5 | `cargo xtask migrate --apply` with a database | no database on this host | **BLOCKED** | `EV-PF-T00-003` |
| CI for the head | GitHub Actions `CI` run #40 (`50929490606`) on head `7d6cea7b`, event `push`, labels `ubuntu-latest` | `conclusion: success`; 9 jobs `success` (see G-2 for names), 2 jobs `skipped` by path filter (`Stage 5: migrate…`, `Legacy TS kernel`); no Nightly run for this head (schedule/workflow_dispatch only) | **PASS** | `EV-PF-T00-018` |
| CI for the later heads (`PF-T23` + context refresh) | GitHub Actions `CI` run `50930540844` on head `948dc9a5` and run `50930787843` on head `8814b968`, event `push`, observed 2026-12-22 via GitHub API | Both `completed` / `conclusion: success`; on `8814b968` (docs + `.opencode/context` only) the affected-path jobs were `skipped` and `Affected paths`, `Stage 8: document consistency` and `CI` were `success` | **PASS** | `EV-PF-T00-019` |

Documentation fixes on 2026-12-21 (owner instruction):
- **G-3:** `plan.md` §3 Contracts row corrected from `cargo xtask gen --check` to `cargo xtask gen`.
- **G-4:** ADR naming resolved in favour of SAD v3.2 §10.2; see §5 G-4 and `EV-PF-T00-017`.

Local `just` remains unavailable; the equivalent commands above were run directly, which is the same
command set `justfile` recipes execute (plus `just check` would add the web workspace, not runnable here).
`cargo build` of the whole workspace and `cargo test --workspace` were not run locally in this follow-up.

**Linux CI confirmation (2026-12-21):** CI run #40 (`50929490606`) on head `7d6cea7b` completed `success`.
It ran the pinned Linux toolchain: stage 1 (`fmt` + `clippy`), stage 2/4/6 (`rust-gates` incl. `check-doc`, `vectors`,
`gen`, migrate-chain validation, `just prove` ENF-01, `just legacy-check` ENF-02), the pinned blocked-gates job,
stage 3 Rust unit tests, the web workspace (`pnpm` frozen lockfile), mobile rules and stage 8. Stage 5 (`database`)
and `legacy` were skipped by the path filter (docs + `tools/*` only), so they gain no new evidence from this run.
The Linux run remains the authoritative verification (`DEC-17`).
