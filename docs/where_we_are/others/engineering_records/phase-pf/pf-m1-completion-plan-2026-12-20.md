# PF-M1 completion plan (working plan, 2026-12-20)

**Status:** working plan derived from the approved PF plan (`docs/what_to_build/Mini_plans/phase-pf-platform-foundations/plan.md`, v1.5, `SIG-EP-PF` signed 2026-12-19). It adds no scope and does not replace the approved plan; where they differ, the approved plan wins. It exists to sequence the remaining steps to complete milestone `PF-M1` (`PF-T03`) from the repository state at `d85f3d2c` (2026-12-20).

**Why it exists:** `PF-T03` was executed before its prerequisites. `PF-T00`, `PF-T01`, `PF-T02` and `PF-T23` have no commits, `PF-M1` is not entered, and the delivered `PF-T03` part did not follow `PFP-01` (red-first commit order). This plan restores the approved order.

## 0. Target, order and gates

**Milestone:** `PF-M1` = "Layer 1" = `PF-T03` (`ums-problem`, `ums-config`, `ums-observability`).
**Gate to start `PF-M1`:** `PF-T02` complete (plan §9.2).
**Dependency facts (plan §9.3):** `T01 → T00`; `T23 → T00`; `T02 → T00` and `T23` `SP-01` (the Phase 0 evidence closing `SP-01` exists: PASS); `T03 → T02`.

**Execution order (prerequisites first, then `PF-M1`):**

| Step | Task | Milestone | Depends on | Blocks |
|---|---|---|---|---|
| 1 | `PF-T00` Baseline verification and entry | `PF-M0` | `EN-01..EN-07` (met) | T01, T23, T02 |
| 2 | `PF-T01` Parity matrix extraction | `PF-M0` | T00 | T25 (later) |
| 3 | `PF-T23` Spikes — link `SP-01` PASS, close `SP-08` Dart leg | `PF-M0` | T00 | T02 |
| 4 | `PF-T02` `ums-test-kit`, seeds, test infrastructure | `PF-M0` | T00, T23 (`SP-01`) | T03 |
| 5 | `PF-T03` `ums-problem`, `ums-config`, `ums-observability` | `PF-M1` | T02 | PF-M2 (T04, T05) |

**Current state at `d85f3d2c` (verified 2026-12-20):**

- `PF-T00`, `PF-T01`, `PF-T02`, `PF-T23`: **not started** — no commits in `git log`.
- `PF-T03`: **partially delivered** — `ums-problem` implemented (`PRB-01..PRB-05`, recorded passing; `contracts/generated/rust/error_codes.rs` drift fixed in `b550b892`); `ums-config` and `ums-observability` **not implemented** (14-line skeletons).
- Evidence: `docs/where_we_are/others/engineering_records/phase-pf/pf-t03-progress-2026-12-20.md`.

## 1. Rules that bind every step

- **`PFP-01` red-first:** a failing-test commit (`test(<task>): red — <what>`) precedes the production-code commit (`feat(<task>): <what> green`) for the same task. A migration is preceded by its `DBM-04` RLS test commit (plan §7.3). Do not land red and green in one commit. `PF-T21` enables the stage-2 commit-order check from `PF-M1`; do not wait for it to follow the rule.
- **`PFP-02` / `PFP-03`:** real dependencies in containers (PostgreSQL 17, PgBouncer in transaction mode, Valkey, OpenBao sealed, SeaweedFS, OTLP collector); mocks only at module boundaries; PgBouncer in the path for `tenant_tx()`/locks/settings tests.
- **`PFP-06` no gate weakening:** no longer timeouts, no retries to hide failures, no skipped tests, no weakened allowlists.
- **`PFP-09` evidence:** every acceptance claim carries an evidence record in the plan §13.1 format (command, output, date, commit). Use `PASS` / `FAIL` / `BLOCKED` / `NOT RUN`; never infer `PASS`.
- **Verification environment:** Linux GitHub Actions `ubuntu-latest` (`DEC-17`). A Windows host without MSVC Build Tools is `BLOCKED` for Rust builds (`linker link.exe not found`); use WSL/Linux or CI to observe results.
- **Never modify `legacy/ts-kernel/`** (`MP-08`, `PFP-04`; guarded by `check-legacy`).
- **Paths (plan `CF-PF-01`):** PF reports under `docs/where_we_are/others/engineering_records/phase-pf/`; spike reports under `docs/where_we_are/others/engineering_records/spikes/`; ADR files under `docs/where_we_are/others/decisions/adr/`.
- **Stop rule:** if a `PF-T00` baseline item fails, `STOP-A` (do not proceed to `PF-T01`/`PF-T02`).
- **Scope guard:** do not implement `PF-T04` (`ums-crypto`), `PF-T05` (`ums-public-id`), `PF-T06`+ here. They follow `PF-M2`/`PF-M3`.

---

## 2. Step 1 — `PF-T00` Baseline verification and entry (size S, WS-1)

**Goal:** prove the Phase 0 baseline (plan §3) on a fresh clone and record `EN-01..EN-07`.
**Depends on:** `EN-01..EN-07` (met 2026-12-19).
**Red-first:** not applicable (verification task).

### Deliverables
1. `pf-entry-report.md` under `docs/where_we_are/others/engineering_records/phase-pf/`.
2. Decisions-log entries for every §2.2 and §2.3 item (status read back from the logs).
3. ADR files for the PF decisions at their allocated numbers `ADR-39..ADR-52` (currently **not written**; only `adr-0001-timer-recurrence-semantics.md` exists), each with status **Approved**.

### Steps (on a fresh clone of `main` at the current head, on Linux)
1. Fresh clone; record the commit hash.
2. Run every plan §3 command and store its output:

| §3 item | Command | Expected at 2026-12-20 |
|---|---|---|
| Workspace | `cargo metadata --no-deps --format-version 1 \| jq '.workspace_members\|length'` | 49 |
| Gates | `just check` and `just prove` (`tools/dev/prove_gates.py`) | `just check` green; ENF-01 35/35 |
| Migrations | `cargo xtask migrate` on an empty database; CI `database` job (stage 5) | green |
| Contracts | `cargo xtask vectors`, `cargo xtask gen` (check mode; `--write` regenerates) | green; 4 implemented families, 5 declared not implemented |
| Legacy | `npm ci && npm run check` inside `legacy/ts-kernel` | recorded Phase 0 counts: 159 unit, 220 integration |
| CI | CI run ID / Nightly run ID | last recorded green: CI `49907983032`, Nightly `49907982584` at `059a02b3` (2026-12-16) — re-run if a newer run is required |
| Spikes | read `spikes/SP-01.md` and `spikes/SP-08.md` | SP-01 PASS; SP-08 TS PASS, Dart NOT VERIFIED |
| Known red gates | `just check-blocked` | "no decision-blocked gates remain" |
| Decisions | read `phase0-decisions-log.md` and `pf-decisions-log.md` | §2.2 statuses match the log |

3. Record `EN-01..EN-07` statuses with the observed evidence.
4. Write the ADR files `ADR-39..ADR-52` from the approved `DEC-PF-01..16` (plan §2.3 table: decision, options, working value, rationale, source).
5. Record `SKIP`/blockers honestly: container-dependent commands not runnable on a host without Docker are `BLOCKED`, not `PASS`.

### Done when
Every §3 item has a command, an output and an evidence record; `EN-01..EN-07` are all met, otherwise `STOP-A`.

---

## 3. Step 2 — `PF-T01` Parity matrix extraction (size M, WS-1)

**Goal:** inventory all `K-03..K-12` behaviour before any Rust code.
**Depends on:** `PF-T00` complete.

### Deliverables
- `parity-matrix.md` under the PF records path with columns: `Legacy-ID | K | Given/When/Then | Source (file:line) | Rust-Test-ID | Status | Decision`.
- The count script and its output.

### Steps
1. List `legacy/ts-kernel/tests/{unit,integration}` files for `K-03..K-12`.
2. One row per `it(...)`.
3. Read consumer, relay, idempotency and timer code to extract untested behaviour, including:
   - the actual backoff schedule (feeds `DEC-PF-04`, already approved: base 1 s, ×2, jitter ±30 %, cap 5 min after jitter, DLQ after 10 attempts),
   - `DEFAULT_TTL_HOURS` (`DEC-11` approved: 24 h; legacy 48 h),
   - the legacy Envelope fields (`DEC-09` eight fields; `CF-PF-11` ordering gap).
4. Pre-tag known differences `D-01..D-08` (plan §11) as `DIFF-D`.
5. Never modify any file under `legacy/`.

### Done when
Every legacy `K-03..K-12` test has a row; the row count equals the automated `it` count.

---

## 4. Step 3 — `PF-T23` Spikes: link `SP-01`, close `SP-08` Dart leg (size S each, WS-1)

**Goal:** satisfy the `SP-01` prerequisite of `PF-T02` and close the `SP-08` Dart leg or record its fallback.
**Depends on:** `PF-T00`.

### Deliverables
- `spikes/SP-01.md` link to the recorded Phase 0 PASS: PgBouncer 1.23.1 per-user `pool_size` (`db/tests/sp-01-pgbouncer-users.sh`, Nightly `49907982584`). No new measurement is required by the card.
- `spikes/SP-08.md`: TypeScript leg PASS (recorded); Dart leg either closed with evidence or recorded as fallback without inventing a tool.
- Reports in the `XC-PF-07` format (same location as the Phase 0 spike reports).

### Done when
A `spikes/SP-0x.md` report per spike exists and `SP-01` is linked before `PF-T02` starts.
**Note:** the approved order has `SP-01` complete before `T02` starts; the Phase 0 evidence already closes it — the remaining work is the record link.

---

## 5. Step 4 — `PF-T02` `ums-test-kit`, seeds, test infrastructure (size M, WS-1)

**Goal:** everything in plan §7.2.
**Depends on:** `PF-T00`, `PF-T23` (`SP-01`).
**Blocking decisions:** none (`DEC-PF-09` SeaweedFS approved; `DEC-PF-13` failpoints approved).

### Deliverables
- `server/crates/platform/test-kit/` (currently a 14-line skeleton).
- `server/tests/{integration,events,security,vectors}/` (currently only `src/lib.rs` + `Cargo.toml`).
- `db/seeds/dev/` (exists with two tenants; extend only with test users/keys if needed).
- `server/.config/nextest.toml` profiles `ci` and `nightly` (currently `default` only).
- Shared migrate library extracted from `xtask` into an internal crate used by both `xtask` and `ums-server`.
- Test containers: PostgreSQL 17, PgBouncer with `[users]` per `SP-01`, Valkey, OpenBao in **sealed** mode (not dev mode), SeaweedFS (`DEC-PF-09`), OTLP collector — all images pinned by digest.
- `TestDb::fresh()`, `Tenants::aa_bb()`, `TestIssuer` (valid/malformed ES256 + DPoP), injected `Clock`, failpoints for `E-01`, `E-02`, `E-07` behind cargo feature `failpoints` (`DEC-PF-13`, test builds only; CI checks the release build excludes the feature), OpenBao counting decorator, fixture refresh store and test write route.
- `ums-test-kit` stays a dev-dependency only (enforced by `check-arch`).

### Red-first (`TK-01..TK-06`, each with a `trace:` tag)
| ID | Test |
|---|---|
| `TK-01` | `TestDb::fresh()` returns a database with the chain checksum applied |
| `TK-02` | Connecting as `app_kernel` through PgBouncer succeeds; a nonexistent role fails |
| `TK-03` | Sealed OpenBao unseals with 3 of 5 shares inside the container (SAD §15.4) |
| `TK-04` | `TestIssuer` tokens verify with the independent JOSE reference (`DEC-PF-01`) |
| `TK-05` | The injected clock advances without sleep |
| `TK-06` | The OpenBao counting decorator records calls |

### Steps
1. **Red commit:** add failing `TK-01..TK-06` tests.
2. Implement `ums-test-kit` and container definitions (digests pinned in `deploy/compose` / test-kit).
3. Add `nextest` profiles `ci` and `nightly`.
4. Extract the shared migrate library from `xtask`; wire `xtask` and `ums-server` to it.
5. Extract test directories `server/tests/{integration,events,security,vectors}`.
6. Record test-environment boot time as a reference only, not a criterion.

### Done when
`TK-01..TK-06` green; container images pinned by digest; boot time recorded.
**Blocked on:** Docker/Linux runner for container tests (`DEC-17`). A host without Docker reports the container tests `BLOCKED`.

---

## 6. Step 5 — `PF-T03` `ums-problem`, `ums-config`, `ums-observability` (size M, WS-1) → completes `PF-M1`

**Goal:** all three layer-1 crates implemented and tested; `PF-T03` complete.
**Depends on:** `PF-T02`.
**Blocking decisions:** `DEC-PF-10` (`OBS-03` only — approved: `ucs_` prefix, single constants module).

**Already delivered (2026-12-20):** `ums-problem` — `Problem` (seven RFC 9457 fields), `PROBLEM_JSON` content type, `DomainError` trait, `ErrorCode` from the generated snapshot, `CorrelationId` (ULID shape), `PRB-01..PRB-05` (recorded passing, 6 tests), clippy clean; `rustfmt::skip` on generated `CODES`; `xtask gen` passes. **Do not rebuild it.** Note: the red-first commit order (`PFP-01`) was not observed for that part — record it as a finding in the evidence; do not rewrite history.

### Remaining work — A. `ums-config` (plan §5.2)

Deliverables:
- `Secret<T>` with `Zeroize` + `ZeroizeOnDrop`: no `Debug`, `Display`, `Serialize` or `Clone`; shared as `Arc<Secret<T>>`; no `String`/`format!` conversion; `expose()` restricted by allowlist.
- `Settings { role: Role, pools_file: PathBuf, db: DbSettings, … }`, `load(role, src: &dyn SecretSource)`.
- `SecretSource` trait with an OpenBao adapter (KV and Transit).
- `secret-handling.md` inventory: every place a secret is exposed to a third-party API, each non-zeroizable copy recorded as an accepted residual risk.
- `CFG-10` static expose-allowlist check + its `ENF-01` negative fixture.

Red-first tests:
| ID | Test (type) |
|---|---|
| `CFG-01` | Missing configuration fails startup with a non-zero exit code and a message naming the key (Unit) |
| `CFG-02` | A secret never appears in tracing output at any level (canary; captured subscriber output searched) (Unit) |
| `CFG-03` | A real secret is fetched from sealed-then-unsealed OpenBao (Testcontainer) with AppRole or token credentials (Integration) |
| `CFG-04` | OpenBao unavailable at startup: fast failure, no partial start, readiness never green (Integration) |
| `CFG-05` | OpenBao stops after startup: loaded secrets keep working; no OpenBao call on the request path (Integration) |
| `CFG-06` | Compile-time assertion: `Secret<T>` and every key type in `ums-crypto`, `ums-authn`, `ums-realtime` satisfy `ZeroizeOnDrop` |
| `CFG-07` | `trybuild` compile-fail: `{:?}`, `{}`, `serde::Serialize`, `.clone()` on `Secret<T>` do not compile (Compile-fail) |
| `CFG-08` | Deterministic zeroize: (a) `zeroize()` on `Secret<Vec<u8>>` leaves the owned buffer all-zero; (b) an instrumented test type records `zeroize()` runs exactly once on drop (Unit) |
| `CFG-09` | Exposure paths: canary absent from captured logs, panic payloads, `Problem` bodies, error `Display` chains, metric labels after forced failures in every adapter handling secrets |
| `CFG-10` | Static check: `Secret::expose` call sites outside the allowlist in `secret-handling.md` fail CI stage 2 (negative fixture added to `ENF-01`) |

### Remaining work — B. `ums-observability` (plan §5.3)

Deliverables:
- JSON tracing with `correlation_id` in every record; OpenTelemetry export (to Tempo); Prometheus `/metrics` with metric names from a single constants module (`DEC-PF-10`: `ucs_` prefix).
- Minimum metrics: request latency p95 per route group; in-flight requests versus quota; borrow time per module pool; `outbox_lag`; DLQ size per subscription; consumer lag; captured panics; `P-05` violations in production; OpenBao-dependent operations rejected during outage.

Red-first tests:
| ID | Test (type) |
|---|---|
| `OBS-01` | Every log record inside a request span carries `correlation_id` (Unit) |
| `OBS-02` | A valid incoming ULID Correlation-ID is reused; an invalid one is replaced (Unit) |
| `OBS-03` | `/metrics` exposes the minimum metrics under the names in the single constants module (Integration) |
| `OBS-04` | A trace is exported to an OTLP collector container and received (Integration) |

### Steps (order inside `PF-T03`)
1. **Red commit:** add failing `CFG-01..CFG-10` tests.
2. Implement `ums-config` (Secret, Settings, SecretSource, OpenBao adapter, `secret-handling.md`), then the `CFG-10` static gate + `ENF-01` fixture.
3. **Red commit:** add failing `OBS-01..OBS-04` tests.
4. Implement `ums-observability` (JSON tracing, correlation id, OTLP exporter, metrics constants module).
5. Direct `cargo test` for the new crates; `cargo clippy -p ums-config -p ums-observability --all-targets -- -D warnings`.
6. Run `cargo xtask check-arch --root .` to confirm the three crates depend on no higher crate.
7. Sign the zeroization review checklist (plan Appendix B item 9) in the PR.

### Done when
All `PRB-01..PRB-05`, `CFG-01..CFG-10`, `OBS-01..OBS-04` green; `check-arch` confirms the three crates depend on no higher crate; the zeroization review checklist is signed in the PR. **Then `PF-T03` and `PF-M1` are complete** — record it with the evidence, and do not declare `PF-M1` complete before this.

**Blocked on:** container tests (`CFG-03`, `CFG-04`, `CFG-05`, `OBS-04`) need Docker on Linux (`DEC-17`); record `BLOCKED` where the environment cannot run them.
**Open item:** Arabic message for `Problem::internal` — the registry holds only the `EXAM-012` format exemplar; no internal code is invented (`DR-01`). `PRB-05` stays a recorded-empty registry until P1 assigns real codes (`NOT RUN`, not vacuous pass).
**Not added:** `proptest` for `PRB-02` (dependency not added; currently a deterministic pseudo-random sweep — decide explicitly whether to add the dependency or keep the sweep and record the choice).

---

## 7. Sequencing summary (commit-level)

| # | Task | Commit(s) expected | Gate before next |
|---|---|---|---|
| 1 | `PF-T00` | `docs(pf-t00): entry report`, `docs(pf): ADR-39..ADR-52` | §3 items verified; `EN-01..EN-07` met; no `STOP-A` |
| 2 | `PF-T01` | `docs(pf-t01): parity matrix` + count script | row count = automated `it` count |
| 3 | `PF-T23` | `docs(pf-t23): SP-01 link, SP-08 Dart leg` | `SP-01` linked before T02 |
| 4 | `PF-T02` | `test(pf-t02): red — TK-01..TK-06` → `feat(pf-t02): test-kit green` (+ profiles, migrate lib) | `TK-01..TK-06` green; images pinned |
| 5 | `PF-T03` | `test(pf-t03): red — CFG-01..10` → `feat(pf-t03): ums-config green`; `test(pf-t03): red — OBS-01..04` → `feat(pf-t03): ums-observability green` | all `PRB`/`CFG`/`OBS` green; `check-arch`; checklist signed |

**Milestone close:** after step 5, record `PF-M1` complete with the evidence; then `PF-M2` (`PF-T04`, `PF-T05`) may start.

## 8. Risks and blockers

| Risk / blocker | Effect | Handling |
|---|---|---|
| No Linux/Docker on the working host | Container tests (`TK-01..03`, `CFG-03..05`, `OBS-04`) `BLOCKED` | Run on GitHub Actions `ubuntu-latest` (`DEC-17`) or WSL with Docker; record `BLOCKED` locally, never `PASS` |
| Windows without MSVC linker | Rust compile/test `BLOCKED` | Use WSL/Linux or CI; do not report PASS |
| `PF-T03` delivered out of order | `PFP-01` deviation recorded | Leave history; record finding; all new commits follow red-first |
| ADR-39..ADR-52 not written yet | `PF-T00` deliverable incomplete | Write them from §2.3 before T01/T02 |
| OpenBao/dev container boot time | Test environment slow | Record boot time as reference only, not a criterion |
| Scope pressure | Temptation to start `PF-T04`/`PF-T05` early | Not in `PF-M1`; wait for `PF-T03` completion |
