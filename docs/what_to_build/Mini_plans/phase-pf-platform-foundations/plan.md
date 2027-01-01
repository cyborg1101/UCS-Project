# EP-PF / TTP-PF — Platform Foundations Plan

| Field | Value |
|---|---|
| Plan ID | `PF` (`EP-PF` / `TTP-PF`) — version **1.5** |
| Document type | Execution Plan (EP-PF) and Technical TDD Plan (TTP-PF) in one document |
| Parent plan | `rising_up` v2.0 §5 (phase `PF`) — `../../General_plans/rising_up/rising_up.md` |
| Derived from | `rising_up` v2.0 · Migration Remediation Plan Phase 0 v1.1 (§3.2, §9.5, §11.4) — `../phase-0-remediation/plan.md` · SAD v3.2 — `../../SAD/SAD_v3.2.md` |
| Status | **Approved — `SIG-EP-PF` signed 2026-12-19.** Entry conditions `EN-01..EN-07` are all met (§2.1); the written Phase 1 scope decision (`EN-04`) is recorded in `docs/where_we_are/others/decisions/phase1-scope-decision-2026-12-19.md`. Signature table: Approval. This file is a plan, never evidence that anything is built. |
| Owner | Product Owner (approving authority). Workstream owners are roles; names are assigned at `SIG-EP-PF` [TBC] |
| Supersedes | v1.3 (owner decisions 2026-12-18), v1.2 (reconciled 2026-12-17), v1.1 (English, reviewed outside the repository) and v1.0 (Arabic, in git history). None is deleted |
| State verified against | repository head `a681a5e` on `main`, 2026-12-17 (see §0.7 and the reconciliation record, §0.8); owner decision statuses updated 2026-12-18 and 2026-12-19 (see §2.3 and `docs/where_we_are/others/decisions/pf-decisions-log.md`); `SIG-EP-PF` signed and `EN-04`/`EN-07` met 2026-12-19 |
| Language | English (v1.1 translated v1.0; kept) |

---

## Reading guide for agents

Read this block first. It is the shortest correct way to use the document.

### What this document is

The plan for the phase after Phase 0: re-implement the kernel/platform behaviour in Rust with proven
parity against the legacy oracle (`legacy/ts-kernel/`), turn the fourteen platform crates from
skeletons into tested libraries, build the composition root, and delete the legacy code once parity
is signed. It contains the design of each crate (§5), the database work (§6), the TDD method (§7),
the task cards (§9), CI changes (§10), exit criteria (§13) and risks (§14).

### Rules that bind every agent working from this plan

1. **Status first.** Check §0.7 before trusting any statement about what exists. Anything not listed
   there as present was not found in the repository on 2026-12-17.
2. **Do not start a task early.** No `PF-Txx` starts before `SIG-EP-PF` and entry conditions
   `EN-01..EN-07` (§2.1). All are met as of 2026-12-19 (`SIG-EP-PF` signed; `EN-04` written Phase 1
   scope decision); begin with `PF-T00` and follow §9.3 dependencies.
3. **Do not decide open items.** Every `[O]` item in §2.2/§2.3 has an owner. All `DEC-PF-01..16` are
   approved (latest 2026-12-19). Use the working value where still indicated, cite the decision ID in the
   code, and continue (`PENDING-CONFIRM`). Stop rules are in §0.5.
4. **Red first.** A failing test commit precedes every production-code commit (§7.3, `PFP-01`).
5. **Real dependencies.** PostgreSQL, PgBouncer (transaction mode), Valkey, OpenBao and S3 run in
   containers; mocks only at module boundaries (`PFP-02`, `PFP-03`).
6. **Never infer PASS.** Use `PASS` / `FAIL` / `BLOCKED` / `NOT RUN` with command, output, date and
   commit (`docs/how_to_build/standards/evidence-standard.md`, §13.1).
7. **Never renumber or reuse an identifier.** Where two schemes collide, record the collision
   (§0.9, `docs/how_to_build/standards/identifier-conventions.md`).
8. **Code signatures here are sketches.** Interface blocks show intent, not final signatures. Their
   generic parameters were restored in v1.2 after being lost in transit and are marked as sketches.

### How to find things

| I need… | Go to |
|---|---|
| What exists today / what changed since v1.1 | §0.7, §0.8 |
| What blocks me (decisions, entry conditions) | §2 |
| The design and tests of crate X | §5.1–§5.16 (one subsection per crate) |
| Which task owns a table, function or migration | §6.1 |
| My task's dependencies and decisions | §9.3 (table), §9.5 (cards) |
| The definition of done | Appendix B |
| What "done" means for the whole phase | §13 (`XC-PF-01..15`) and §13.1 (evidence format) |
| An unfamiliar identifier | Appendix C (identifier index) |
| Open owner decisions, consolidated | Appendix D |

### Table of contents

0. Document control (data, precedence, derivation rules, status vocabulary, stop rules, revisions, verified state, reconciliation, identifier notes)
1. Purpose and boundaries (objective, in scope, out of scope)
2. Entry conditions, inherited decisions, PF decision register
3. Baseline inherited from Phase 0
4. Governing principles (`PFP-01..09`)
5. Technical design, crate by crate (5.1 problem · 5.2 config · 5.3 observability · 5.4 crypto · 5.5 public-id · 5.6 db · 5.7 cache · 5.8 object-store · 5.9 idempotency · 5.10 audit · 5.11 messaging · 5.12 authn · 5.13 realtime · 5.14 Kernel and middleware · 5.15 composition root · 5.16 S-07 continuity)
6. Database in PF
7. TDD strategy
8. Mapping of SAD named tests to PF
9. Execution plan (workstreams, milestones, dependencies, critical path, task cards)
10. CI changes
11. Intentional differences from the oracle
12. Traceability
13. Exit criteria
14. Risk register
15. Carried over at PF exit
16. Conflicts found by PF
Appendices A (test card) · B (definition of done) · C (identifier index) · D (open owner decisions)

---

## 0. Document Control

### 0.1 Data

| Item | Value |
|---|---|
| Phase | PF — Platform Foundations. Corresponds to "Phase 1" of the Remediation Plan (`NI-04`, `NI-05`, `NI-06`, `K-03..K-12`); resolves `CF-03` |
| Previous phase | Phase 0 (`P0`). `G0-EXIT` was formally opened on 2026-12-16 (`g0-exit-report.md`) |
| Next phase | `P1` (BRD M1). `P6` runs in parallel starting from PF |
| Approving authority | Product Owner |
| Repository | `cyborg1101/UCS-Project`, branch `main`, no force-push (`C-04`) |

### 0.2 Precedence

`rising_up` §0.1 applies unchanged: ANX → Product Owner decisions → BRD → SAD v3.2 → Remediation
Plan v1.1 → `rising_up` → this plan. This plan resolves no conflict between higher levels. Every
conflict encountered is recorded in §16 with its named resolver.

### 0.3 Binding derivation rules (`rising_up` §9.3)

| ID | Rule |
|---|---|
| `DR-01` | Every numeric value comes from SAD or the Remediation Plan, with its section cited. A value absent from the sources is tagged `[TBC]`, referred to the decisions log, and never invented. |
| `DR-02` | A task blocked by an `[O]` item of category "Start of implementation" gets no production code. Only its red tests may be written. |
| `DR-03` | Every deviation from `rising_up` is handled as a change request `CR-MIP`. |
| `DR-04` | PF exit is measured only by the criteria in §13. |
| `DR-05` | No time estimates: `OI-01` (launch date and budget) is open. Tasks are sized relatively only (S/M/L). |

### 0.4 Status vocabulary

| Tag | Meaning in this plan |
|---|---|
| `[A]` | Approved: ratified BRD decision, or SAD item tagged [Approved]. Not reopened here. |
| `[P]` | SAD item tagged [Proposed]. May be built on "at project risk" until `SIG-SAD` (`rising_up` §0.2). |
| `[O]` | Open decision. Has an owner; never resolved by this plan. |
| `PENDING-CONFIRM` | A working value used to unblock work. It is not a decision; code built on it must be traceable to the decision ID so it can be changed. |
| `[TBC]` | Information absent from the sources. Never invented. |
| `Not verified` | An exit criterion that could not be executed. Never reported as passed (§13). |

Evidence labels follow `docs/how_to_build/standards/evidence-standard.md`: `PASS`, `FAIL`, `BLOCKED`,
`NOT RUN`. A capability is Specified, Implemented, Tested, Verified and Released as five separate
states; this plan never rounds one up to another.

### 0.5 Stop rules

v1.0 referred to "permitted stop (b)" without defining it. The Remediation Plan §0 item 2 allows
stopping only for (a) authority outside the repository, (b) a direct conflict with SAD text that no
working value can resolve, or (c) reaching the gate. The categories below make that operational for
PF; the alignment is tracked as `CF-PF-07`.

| Stop | Trigger | Effect |
|---|---|---|
| `STOP-A` | A baseline item in §3 or an entry condition in §2.1 fails | PF returns to Phase 0. Nothing is fixed inside PF without a `CR-MIP`. |
| `STOP-B` | A blocking decision (§2.2, §2.3) has neither a resolution nor a working value | The affected task stops after its red tests (`DR-02`). Unaffected tasks continue. The linked exit criterion is reported Not verified. |
| `STOP-C` | An external prerequisite is unavailable (real devices, OpenBao shares, CI platform access) | The task records the result as Not verified with the cause. Exit then requires the §13 owner-waiver rule. |

### 0.6 Revision history

| Version | Change |
|---|---|
| 1.0 | Initial plan (Arabic). Stored in this repository. |
| 1.6 (amendment 2027-01-01) | **Owner decision 2027-01-01 applied** (`DEC-PF-22`, `docs/where_we_are/others/decisions/pf-t16-ensure-job-schedule-ownership-2027-01-01.md`): §6.1.2 records `kernel.ensure_job_schedule` (insert-if-absent maintenance schedule registration, `KRN-09`, migration `kernel/V202701011020`) as owned by `PF-T16`, and the §6.1.2 paragraph repeats that `PF-T16` owns it and the corrective expand migrations for migrated Kernel objects it consumes. Ownership clarification only; no task card, criterion, decision or product scope changed. |
| 1.5 | **Signed 2026-12-19.** `SIG-EP-PF` signed on the Product Owner's behalf under explicit owner instruction of 2026-12-19 (`EN-07` met). The written Phase 1 scope decision required by Remediation §11.4 is recorded in `docs/where_we_are/others/decisions/phase1-scope-decision-2026-12-19.md`: `AD-01` approved (PF as a standalone phase), Phase 1 scope = PF §1.2/§1.3, `SAD-OI-13`/`SAD-OI-19` confirmed closed 2026-12-18, verification environment = Linux GitHub Actions `ubuntu-latest` with real container dependencies (`DEC-17`). `EN-04`/`EN-07` met; `EN-01..EN-06` already recorded. No product scope changed. |
| 1.1 | Translated to English. Full S-07 continuity specification (§5.16); migration ownership resolving the PF-T08/PF-T16 conflict (§6.1); deterministic zeroization verification (`CFG-06..CFG-10`); decision register with status, rationale and impact (§2.3); workstreams and per-task dependency table (§9); evidence record format (§13.1); corrected dependencies; retention and partition tests; conflicts `CF-PF-07..CF-PF-10`. Reviewed outside the repository. |
| 1.4 | **Owner decisions of 2026-12-19 applied.** Recorded in `docs/where_we_are/others/decisions/pf-decisions-log.md`: `DEC-PF-02` approved (`redis` crate 1.8.x with `tokio-comp`, `aio`, `sentinel`, `connection-manager`); `CR-02` signed and `DEC-PF-09` resolved (SeaweedFS as the PF development/test S3 container and primary `SAD-OI-23` candidate; Ceph RGW as production WORM fallback; Garage not chosen; MinIO remains withdrawn). `SAD-OI-23` remains open for production/WORM validation. No product scope changed. |
| 1.3 | **Owner decisions of 2026-12-18 applied.** Recorded in `docs/where_we_are/others/decisions/pf-decisions-log.md`: `EN-02` resolved (SAD/BRD signed), `EN-03` resolved (team readiness confirmed in writing), `DEC-11` approved (24 h), `ADR-0001` approved (Option A replay-all), `CF-PF-11` resolved (nullable `aggregate_id`/`aggregate_seq` in a new schema_version), `CF-PF-12` resolved (sequential ADR allocation after ADR-38), and `DEC-PF-01/03/04/05/06/07/08/09/10/11/12/13/14/15/16` approved. `DEC-PF-02` remains `[O]`. No product scope changed. |
| 1.2 | **Reconciled with the repository at `a681a5e` (2026-12-17) and restructured for agent use.** (1) Layout: chat preamble/epilogue removed; headings, code fences and generic type parameters restored; reading guide, verified-state snapshot (§0.7), identifier index (Appendix C) and consolidated open decisions (Appendix D) added; section numbers unchanged. (2) Content: Phase 0 closure and approved decisions applied (§2.1, §2.2); baseline rewritten against what exists (§3); §6.1 split into objects that already exist and objects PF creates; `kernel.*` timer/outbox SQL, audit and messaging functions found already migrated; `DBM-02`, `DBM-06`, `SRV-01`, `PF-T02`, `PF-T05`, `PF-T16`, `PF-T23`, `XC-PF-05`, `XC-PF-11` corrected; documentation paths settled (`CF-PF-01`); new conflicts `CF-PF-11..CF-PF-13`; `XC-nn` renamed `XC-PF-nn` (same numbers) to match `identifier-conventions.md`. Every change and its evidence is in the reconciliation record (§0.8). No decision was made by this revision. |

### 0.7 Verified state at 2026-12-17 (head `a681a5e`)

This table is a snapshot, not a guarantee. `PF-T00` re-executes every item (§3). Evidence cells are
what was read or run while preparing v1.2; "recorded" means taken from a repository document, not
re-run.

| Area | State found | Evidence |
|---|---|---|
| Phase 0 gate | `GAT-01` signed and `G0-EXIT` opened 2026-12-16; `EC-01..EC-26` all have evidence | `docs/where_we_are/others/engineering_records/phase-0/g0-exit-report.md` (CI `49907983032`, Nightly `49907982584` at `059a02b3`, recorded) |
| Decisions | All `DEC-01..DEC-17` approved; `DEC-11` approved 2026-12-18 (24 h). PF decisions: `DEC-PF-01..16` approved (2026-12-18, plus `DEC-PF-02` and `DEC-PF-09` on 2026-12-19) | `docs/where_we_are/others/decisions/phase0-decisions-log.md`, `docs/where_we_are/others/decisions/pf-decisions-log.md` |
| SAD | Document status "Approved" (signature table 2026-12-12); title line updated to Approved 2026-12-18. `SAD-OI-13` (BRD signed 2026-09-28) and `SAD-OI-19` (team ready) closed 2026-12-18. `CR-02` signed 2026-12-19 (MinIO/KES withdrawn; SeaweedFS chosen for PF development/test and as primary `SAD-OI-23` candidate; Ceph RGW production WORM fallback; Garage not chosen); `SAD-OI-23` remains open for production/WORM validation. Other item-level `[Proposed]` tags remain as written | `SAD_v3.2.md` §0.1, §0.3, §0.4, §0.6, §3.4, §18.7, §28.1, §28.2, Appendix D |
| Workspace | 49 members: 16 module crates, 16 `-api` crates, 14 platform crates (incl. `test-kit`), `ums-server`, `xtask`, `ums-system-tests` | `.opencode/context/repository-map.md`, `g0-exit-report.md` EC-08 (recorded) |
| Platform crates | Skeletons. Example: `ums-problem/src/lib.rs` is 16 lines. `server/tests` (`ums-system-tests`) has a manifest only | Read 2026-12-17 |
| `ums-server` | Six roles (`api`, `jobs`, `scheduler`, `relay`, `realtime`, `migrate`) all return NOT IMPLEMENTED (exit 78); unknown role exits 64. `pools/{api,jobs,relay,scheduler}.toml` exist; none for `realtime` or `migrate` | `server/bin/ums-server/src/main.rs`, `pools/` |
| Gates | `cargo xtask`: `check-arch` 41, `check-pools` 42, `check-sql` 43, `migrate` 44, `check-doc` 45, `check-trace` 46, `vectors` 50, contracts 51, `check-legacy` 52, `check-runtime` 53, `gen`, `new-module`. None is pinned red; `just check-blocked` reports none | `server/xtask/src/main.rs`, `justfile` |
| Negative proofs (ENF-01) | `python3 tools/dev/prove_gates.py` → "ENF-01: 35/35 proofs hold", exit 0 | Run 2026-12-17 on `a681a5e` (`PASS`) |
| `check-trace` scope | Verifies only the SAD §0.8 status matrix (`sad-0.8-status.md`). The test-tag traceability of §7.6 is **not** implemented | `server/xtask/src/check_trace.rs` |
| Migrations | 7 files: `_platform/` six (`V202612061010..V202612061100`), `tenancy/` one (`V202612061035`). No `kernel/`, `identity/` or module folders. Roles: `db/bootstrap/0001_roles.sql`; hardening `db/hardening/`; tests `db/tests/` | `db/` (object list in §6.1) |
| Stage 6 | `db/tests/stage6-compat.sh` asserts the recorded result that the chain does **not** apply to the R0 snapshot (rebuild, not delta) | script header; `CF-08`, `AD-09` |
| Contracts / vectors | Vector families: `money` (16 cases), `bigint` (9), `public-id` (8), `time` (8) implemented; `cbor-deterministic`, `cose-sign1` (blocked by SP-03), `ble-rotating-token`, `kek-off` (SP-04), `close-code` declared not implemented. The runner is `cargo xtask vectors`; it does not call platform crates. Envelope schema has eight fields; `error-codes.json` has one format-exemplar entry | `contracts/test-vectors/*`, `contracts/events/envelope.schema.json`, `contracts/errors/error-codes.json` |
| Deployment | `deploy/compose/compose.dev.yaml`: PostgreSQL 17 and PgBouncer 1.23.1, images pinned by digest. No Valkey, OpenBao, S3, observability, or `ums-server` services. `just dev-up` exists | `deploy/compose/compose.dev.yaml`, `justfile` |
| CI | `ci.yml` stages 1–8 (jobs `rust-lint`, `rust-gates`, `rust-test`, `web`, `mobile`, `database`, `docs`, `legacy`); `nightly.yml` full suite + stage 7. No stage 9. `release.yml`, `mobile-release.yml`, `load-tests.yml` are placeholders failing "NOT IMPLEMENTED (NI-15)" | `.github/workflows/`, `g0-exit-report.md` EC-26 |
| Spikes | `SP-01`: PASS (PgBouncer 1.23.1 enforces per-user `[users]` `pool_size`). `SP-08`: TypeScript leg PASS; Dart leg NOT VERIFIED. `SP-03..SP-07`: not started. `SP-02`: reserved. There is no top-level `spikes/` folder and SAD §10.2 defines none | `docs/where_we_are/others/engineering_records/spikes/` |
| Legacy oracle | `legacy/ts-kernel/` present, isolated by `check-legacy`; counts 159 unit and 220 integration tests recorded in the Remediation Plan | `legacy/`, remediation plan (recorded) |
| ADR files | Zero SAD-numbered ADR files written yet. One engineering ADR (`adr-0001-timer-recurrence-semantics.md`) approved by owner 2026-12-18 (Option A). CF-PF-12 resolved: sequential allocation after ADR-38; PF numbers ADR-39..ADR-52 allocated, files not yet written | `docs/where_we_are/others/decisions/adr/`, `docs/how_to_build/policies/adr-process.md` |
| Toolchain | Rust `1.100.1` (`server/rust-toolchain.toml`); PostgreSQL 17; PgBouncer 1.23.1 | repository files |

Entry conditions: all `EN-01..EN-07` are **met** as of 2026-12-19 (`EN-02`/`EN-03` resolved 2026-12-18; `EN-04`/`EN-07` resolved 2026-12-19; §2.1).

### 0.8 Reconciliation record

Every v1.2 content change, with the claim checked, the evidence and any owner decision needed, is
listed in `docs/where_we_are/others/engineering_records/phase-pf/pf-plan-reconciliation-2026-12-17.md`.
A claim is never recorded there as verified unless it was observed.

### 0.9 Identifier notes

- Identifiers are inherited and never renumbered. `XC-PF-01..XC-PF-15` were written `XC-01..XC-15` in
  v1.0/v1.1; the numbers are unchanged and the prefix now matches `identifier-conventions.md`.
- **Collision:** `D-01..D-08` (§11) collide with owner decisions `D-1..D-10` (MVP plan, `D-02` =
  unified runtime). Cite this plan's entries as "PF §11 D-nn". The collision is recorded, not
  resolved by renaming.
- Test-ID prefixes (`PRB`, `CFG`, `OBS`, `CRY`, `PID`, `DB-T`, `CCH`, `OBJ`, `IDM`, `AUD`, `MSG`,
  `ATH`, `RT`, `KRN`, `SRV`, `DBM`, `TK`, `IMG`) belong to this plan. `DB-T01..17` are unrelated to
  Remediation tasks `DB-01..08`.

---

## 1. Purpose and Boundaries

### 1.1 Objective

Re-implement the kernel behaviour in Rust with proven parity against the oracle in
`legacy/ts-kernel/`, and turn the fourteen platform crates from skeletons into tested libraries with
real dependencies. This covers the operational adapters (PostgreSQL, PgBouncer, Valkey, OpenBao,
S3-compatible storage), the composition root with its five permanent roles plus the one-shot
`migrate` task (SAD §7.1), and CI stage 9 (images, SBOM, signing). When parity is proven, the legacy
code is deleted (`MP-08`, `NI-06`).

Starting point (§0.7): the SQL side of K-02, K-05, K-07, K-08 and part of K-12 was migrated in Phase 0
and is **reused, not rewritten**; the Rust side of every platform crate is a skeleton.

### 1.2 In scope

| # | Item | Source |
|---|---|---|
| `IN-01` | K-03: request context and authentication contract | Remediation §3.2, SAD §7.4.3 |
| `IN-02` | K-04: `tenant_tx()` and the P-05 guard | SAD §11.3, §12.3, §13.2 |
| `IN-03` | K-05: RLS coverage and AC-039 at platform level (Rust tests over the migrated SQL) | SAD §12.3 |
| `IN-04` | K-06: shared concepts (IDs, public identifier, money, time, errors) in Rust, matching the vectors | SAD §6.5, §11.6 |
| `IN-05` | K-07: audit (append, hash chain, WORM anchor through an interface) — Rust side over the migrated `audit.*` functions | SAD §15.5 |
| `IN-06` | K-08: Outbox and single-writer Relay (ADR-05) — Rust side over the migrated `messaging.*` functions | SAD §17.1–17.2 |
| `IN-07` | K-09: consumers (inbox, offset, per-aggregate ordering, backoff, DLQ) | SAD §17.4–17.5 |
| `IN-08` | K-10: in-transaction Idempotency (`DEC-11`) | SAD §10.9, §11.1 |
| `IN-09` | K-12: kernel timers and the `kernel.job_due` event — Rust leader and scheduling over the migrated `kernel.publish_due_jobs` | SAD §7.6 |
| `IN-10` | `ums-authn`: ES256 JWT verification, in-memory token signing library, DPoP, Nonce, in-memory revocation list | SAD §15.1 |
| `IN-11` | `ums-cache`: Valkey, local LRU, revocation pulse | SAD §14 |
| `IN-12` | `ums-config` with OpenBao | SAD §12.2, §15.4, §15.9 |
| `IN-13` | `ums-object-store`: S3 interface, DEK/KEK encryption (ADR-32) | SAD §15.4 |
| `IN-14` | `ums-realtime` and tickets (ADR-33) | SAD §15.3 |
| `IN-15` | `ums-observability` | SAD §24.1 |
| `IN-16` | `ums-server` composition root (roles `api`, `jobs`, `scheduler`, `relay`, `realtime`, plus the `migrate` task), kernel middleware, concurrency quota, panic capture, graceful shutdown | SAD §7.1, §7.3, §7.5 |
| `IN-17` | Spikes: `SP-03..SP-07`; `SP-08` Dart leg (the TypeScript leg is PASS). `SP-01` is closed in Phase 0 (PASS) and only linked. `SP-02` is reserved | SAD §22.4 |
| `IN-18` | CI stage 9 (images, SBOM, signing) | SAD §23.1, §15.7 |
| `IN-19` | Development Compose with real dependencies (extends the existing PostgreSQL + PgBouncer file) | SAD §10.2, `rising_up` PF |
| `IN-20` | Server-side module templates (7 of the 9 in SAD §10.9) and the `xtask new-module` generator (today it writes a crate pair and a migration skeleton only) | SAD §10.9 |
| `IN-21` | Deletion of `legacy/ts-kernel/` after parity | `NI-06`, `MP-08` |
| `IN-22` | Platform part of S-07 (OpenBao outage continuity, §5.16) | SAD §15.9, §15.12 |

### 1.3 Out of scope (prohibited in PF)

| # | Item | Delivered in |
|---|---|---|
| `OUT-01` | Domain logic in the fifteen non-Kernel modules | P1+ |
| `OUT-02` | Any business endpoint. PF allows only `/health/live`, `/health/ready`, `/metrics`, and technical test routes that live inside `ums-system-tests` | P1+ |
| `OUT-03` | Business tables. PF allows platform tables, technical Kernel tables, and the three identity security tables per `DEC-PF-03` | P1+ |
| `OUT-04` | Token issuance endpoints (`POST /auth/token`), Google verification, refresh rotation and `identity.refresh_token`. These are Identity logic. PF builds token verification and the in-memory signing library only | P1 |
| `OUT-05` | The WS ticket issuer as an endpoint (Kernel, P1). PF builds the ticket signing library and the verifying gateway | P1 |
| `OUT-06` | The Saga engine (`kernel.saga_*`). Built with `SAGA-01` | P1 |
| `OUT-07` | Flutter features. Spikes are isolated prototypes outside `mobile/app` | P1+ |
| `OUT-08` | Deployment to staging (stage 10) and later stages | P6/P7 |
| `OUT-09` | Selection of the storage product (`SAD-OI-23`) and the WORM product. PF tests on an S3-compatible container (SeaweedFS per `DEC-PF-09`) without this being a decision | Launch |
| `OUT-10` | Actual operation of Patroni, a three-node Sentinel, OpenBao Raft ×3 | P6 |
| `OUT-11` | `X-App-Version` / HTTP 426 enforcement (SAD §9.7). No mobile client exists in PF | P1 |

Scope note (`AD-01` confirmed in the written Phase 1 scope decision, 2026-12-19): Kernel is one of
the sixteen modules. What PF builds of it is technical only: timers, middleware, `leader_lease`, and
Kernel copies of the platform templates. No business logic (SAD §7.4.2).

---

## 2. Entry Conditions, Blockers, and Decisions

### 2.1 Entry conditions (no `PF-Txx` starts before all are met)

Status column: state on 2026-12-19. "Met (recorded)" means a repository document records it; `PF-T00`
re-verifies. "Unmet" means no evidence was found in the repository, not that it is false.

| # | Condition | Evidence required | Source | Status 2026-12-19 |
|---|---|---|---|---|
| `EN-01` | `G0-EXIT` opened and signed: `EC-01..EC-26` with evidence, `VER-01` green | `g0-exit-report.md` | `rising_up` PF | **Met (recorded)** — `GAT-01` signed, `G0-EXIT` opened 2026-12-16; CI `49907983032`, Nightly `49907982584` |
| `EN-02` | `CF-01` resolved: `SAD-OI-13` (BRD signature) closed by a signed CR on SAD | Signed CR or written owner confirmation | `rising_up` §7 | **Met (recorded 2026-12-18)** — BRD is signed by the Product Owner on 2026-09-28; SAD §0.6 item 9 and `SAD-OI-13` closed 2026-12-18; owner written confirmation recorded in `pf-decisions-log.md`. No separate signed CR file was created |
| `EN-03` | `SAD-OI-19` (team readiness) resolved or accepted in writing | Written decision | SAD §0.6 item 30 | **Met (recorded 2026-12-18)** — owner written decision: team is fully ready; SAD §0.6 item 30 and `SAD-OI-19` closed; recorded in `pf-decisions-log.md` |
| `EN-04` | `AD-01` (PF approved as a standalone phase) **and** the explicit written Phase 1 scope decision required by Remediation §11.4 | Written decision | `rising_up` §8.2, Remediation §11.4 | **Met (recorded 2026-12-19)** — `AD-01` approved and the written Phase 1 scope decision recorded in `docs/where_we_are/others/decisions/phase1-scope-decision-2026-12-19.md` (`SAD-OI-13`/`SAD-OI-19` confirmed closed; verification environment = `DEC-17` Linux GitHub Actions) |
| `EN-05` | `P-1` resolved: push to `origin main` works and a CI run is observed | CI run ID | `rising_up` §3 | **Met (recorded)** — runs listed in `g0-exit-report.md` |
| `EN-06` | Stage 7 green: `RUSTSEC-2026-0649/0650`, the 49 unlicensed crates and the 46 wildcard violations closed | `nightly.yml` run ID | `rising_up` §3 | **Met (recorded)** — Nightly `49907982584` SUCCESS (includes the stage 7 job); re-run in `PF-T00` |
| `EN-07` | `SIG-EP-PF` | Signature | `rising_up` §0.5 | **Met (recorded 2026-12-19)** — signed 2026-12-19 (Approval; `pf-decisions-log.md`) |

### 2.2 Inherited decisions

Source of truth: `docs/where_we_are/others/decisions/phase0-decisions-log.md`. "Blocks" lists the PF
tasks that depend on the decision.

| DEC | Question | Status 2026-12-17 | Value to use | Blocks |
|---|---|---|---|---|
| `DEC-05` | Technical tenant table | `APPROVED` (date not recorded) | `tenancy.tenant` — **already migrated** (`V202612061035`) | `PF-T16` (tenant-list trait) |
| `DEC-07` | Pinned tool versions | `APPROVED` 2026-12-16 | PostgreSQL 17, PgBouncer 1.23.1, Rust 1.100.1 as pinned in the repository | `PF-T02` |
| `DEC-08` | MAC width in the public identifier | `APPROVED` 2026-12-16 | `hmac8` = first 8 bytes (SAD AC-039) | none (was `PF-T05`) |
| `DEC-09` | Envelope fields | `APPROVED` 2026-12-16 | The eight fields of SAD §17.3 — see `CF-PF-11` for the aggregate-ordering gap | none (was `PF-T12`) |
| `DEC-11` | Idempotency key TTL | `APPROVED` 2026-12-18 | 24 h (SAD §11.1; legacy 48 h) | `PF-T10` (no longer blocking as a working value) |
| `DEC-12` | DR-A7 enforcement mechanism | `APPROVED` 2026-12-16 | `cargo xtask check-runtime` (source gate; exit 53): DR-A6 `PgPool` in module crates, DR-A7 `tokio::spawn` in a function holding a transaction helper | none (was `PF-T07`) |
| `DEC-13` | `search_path` in SECURITY DEFINER | `APPROVED` 2026-12-16 | `{schema}, public, pg_temp`; one recorded exception `messaging.outbox_unpublished_age` = `public, pg_temp`; policy in `server/xtask/sql-policy.toml`. SAD §12.2 text (`pg_catalog, {schema}`) is not amended (`CF-06`) | none (was the biggest blocker) |
| `DEC-16` | MVP scope | `APPROVED` (full SAD scope) | — | none |
| `DEC-17` | Verification environment | `APPROVED` 2026-12-04 | Linux: GitHub Actions `ubuntu-latest`. Container tests are verified there | `PF-T02`, `PF-T21` |
| `EC-03` | Repetition count N for concurrency tests | PF working value | N = 20 (the Phase 0 evidence for E-08 was 20/20) | §7.5 |
| `ADR-0001` | Timer recurrence semantics (engineering ADR) | `APPROVED` 2026-12-18 (Option A) | Current behaviour kept: `publish_due_jobs` advances `due_at` by one interval (replay-all) | `PF-T16` (`KRN-01`, `KRN-03`) |

Effects of the Phase 0 closure and the 2026-12-18 owner decisions on this plan: `STOP-B` no longer
applies to new SQL functions (`DEC-13` approved); `DEC-08`, `DEC-09`, `DEC-12` are no longer working
values; `DEC-11` (24 h) and `ADR-0001` (Option A) are approved; no inherited decision remains a
working value.

### 2.3 PF decision register

Owner decisions of 2026-12-18 resolved `DEC-PF-01` and `DEC-PF-03..DEC-PF-16`, and the owner
decisions of 2026-12-19 resolved `DEC-PF-02` (Rust Valkey client) and `DEC-PF-09` (SeaweedFS; `CR-02`
signed) (logged in `docs/where_we_are/others/decisions/pf-decisions-log.md`). No PF decision remains
open. Libraries named in SAD §3.4 are `[P]` (SAD §0.6 item 13); with the SAD Approved at document
level the item-level tags still read [Proposed], so this plan keeps treating them as `[P]` where the
owner decision has not fixed a library. ADR numbers below are allocated sequentially after ADR-38
per the 2026-12-18 `CF-PF-12` resolution and `adr-process.md`; the files are not written yet.

| ID | Question | Status | Known options / working value | Rationale and source | Implementation impact | Owner | Blocks | ADR (allocated) |
|---|---|---|---|---|---|---|---|---|
| `DEC-PF-01` | Rust JOSE (JWT/JWS) library; COSE/CBOR libraries; independent reference implementation for vectors | `APPROVED` 2026-12-18 | `ciborium` + `coset`; JOSE: Rust verify-only library, `alg=ES256` pinned, no `jku`/`x5u`, manual claims validation (`jsonwebtoken`/`josekit` pinned, or RustCrypto `p256`); independent reference: RFC vectors + Node `jose`, Python `cryptography`, `pycose`, recorded in `ums-test-kit` | SAD §3.4 names only COSE/CBOR; owner decision `pf-decisions-log.md` 2026-12-18 | T04, T18, TK-04; T14 | Product Owner | T04, T14, T18 | ADR-39 |
| `DEC-PF-02` | Rust Valkey client | `APPROVED` 2026-12-19 | `redis` crate 1.8.x (latest stable 1.8.5; pin `1.8`, not `2.0.0-rc`), features `tokio-comp`, `aio`, `sentinel`, `connection-manager`. Supports Sentinel, async Pub/Sub (separate connection), `SET NX EX`, and reconnection; the Pub/Sub connection uses an explicit reconnect loop in `RevocationPulse`. BSD-3-Clause; add `tokio-rustls-comp` only if TLS is enforced. | SAD §14.4 (Sentinel + Pub/Sub); owner decision `pf-decisions-log.md` 2026-12-19 | T09 adapter; CCH-07/08 | Product Owner | T09 | ADR-40 |
| `DEC-PF-03` | Location of the identity security tables required by `ums-authn` (`token_revocation`, `dpop_jti_used`, `signing_key_ref`) | `APPROVED` 2026-12-18 (option b) | (b) Test fixtures now; the real identity security tables are created in P1. PF creates no `identity/` migration. | SAD §6.1 assigns them to Identity (P1 scope); `CF-PF-05`; owner decision `pf-decisions-log.md` 2026-12-18 | T14 uses fixtures; ATH-08/09/10 run on fixture tables | Product Owner | T14 | ADR-41 |
| `DEC-PF-04` | Consumer backoff schedule | `APPROVED` 2026-12-18 | Base 1 s, exponential ×2, jitter ±30%, cap 5 min after jitter; DLQ after 10 attempts (SAD §17.5 E-11). `BackoffPolicy` stays configurable. | SAD specifies only the 10-attempt DLQ (`CF-PF-04`); owner decision `pf-decisions-log.md` 2026-12-18 | T13 `BackoffPolicy` | Product Owner | T13 | ADR-42 |
| `DEC-PF-05` | Idempotency table placement | `APPROVED` 2026-12-18 | (a) One idempotency table per schema (`{module}.idempotency_key`), from the SAD §10.9 template; Kernel copy first. | P-02: no cross-module GRANT; owner decision `pf-decisions-log.md` 2026-12-18 | Template SQL in T10; Kernel copy | Product Owner | T10 | ADR-43 |
| `DEC-PF-06` | Whether to accept the previous Nonce window | `APPROVED` 2026-12-18 | (a) Current window only. | SAD §15.1: "HMAC for a 5-minute window" only; owner decision `pf-decisions-log.md` 2026-12-18 | ATH-06 deterministic; affects S-07 nonce rollover (§5.16) | Product Owner | T14 (ATH-06 only) | ADR-44 |
| `DEC-PF-07` | `aws-sdk-s3` or `object_store` | `APPROVED` 2026-12-18 | `aws-sdk-s3` | P-15: no product dependency; owner decision `pf-decisions-log.md` 2026-12-18 | T15 adapter | Product Owner | T15 | ADR-45 |
| `DEC-PF-08` | SBOM tool (CycloneDX) and CI image registry | `APPROVED` 2026-12-18 | CycloneDX: `cargo-cyclonedx` (Rust) and `cyclonedx-npm`/`cyclonedx-pnpm` (JavaScript). GHCR as temporary CI registry only — explicitly not a decision on `SAD-OI-26`. | SAD §15.7, §23.1; owner decision `pf-decisions-log.md` 2026-12-18 | T22 | Product Owner | T22 | ADR-46 |
| `DEC-PF-09` | S3-compatible container for development and test | `APPROVED` 2026-12-19 (Path A; conflict resolved by signed `CR-02`) | SeaweedFS is the S3-compatible container for PF development and test (`PF-T02`, `PF-T15`, `PF-T20`) and the primary candidate for `SAD-OI-23`. Ceph RGW is the production WORM fallback if the SeaweedFS Object Lock test fails; Garage is not chosen (AGPL-3.0; no bucket versioning or Object Lock); MinIO remains withdrawn. `SAD-OI-23` remains open for production/WORM validation and the final product decision. | SAD §0.6 item 12c `[CR]`; SAD §28.2 `CR-02` signed 2026-12-19; `SAD-OI-23`; owner decision `pf-decisions-log.md` 2026-12-19 | T02 test-kit, T15, T20 | Product Owner | T02, T15 | — |
| `DEC-PF-10` | Metric names | `APPROVED` 2026-12-18 | Prometheus metric names use the `ucs_` prefix; a single constants module owns the canonical list. | SAD §24.1, §13.6; owner decision `pf-decisions-log.md` 2026-12-18 | OBS-03 asserts names from one constants module | Product Owner | T03 (OBS-03 only) | ADR-47 |
| `DEC-PF-11` | How running instances pick up a rotated signing or ticket key (SAD: keys are unwrapped at startup, rotated every 90 days, previous key valid 24 h) | `APPROVED` 2026-12-18 | PF provides an atomic `VerificationKeys::replace()` API and tests it; the propagation trigger is deferred to P1 with Identity rotation. | SAD §15.1 is silent on propagation; restart-only would break the 24 h overlap; owner decision `pf-decisions-log.md` 2026-12-18 | ATH-07; ATH-12.6 and ATH-12.9 (§5.16) | Product Owner | ATH-12.9 propagation part | ADR-48 |
| `DEC-PF-12` | Lease mechanism for the audit chainer (`app_audit_chainer` holds EXECUTE on `audit.chain_pending()` and `audit.verify_chain()` only, SAD §12.2) | `APPROVED` 2026-12-18 | Lease held in `kernel.leader_lease` via the scheduler's `app_kernel` pool (SAD §13.4), with `chain_pending()` called on the `app_audit_chainer` pool. The migrated `chain_pending(p_tenant, p_limit)` already serialises per chain with `pg_advisory_xact_lock`, so the lease remains an efficiency and single-writer measure (AUD-05 still proves it). | Prevents an undocumented GRANT that would violate SAD §12.2; owner decision `pf-decisions-log.md` 2026-12-18 | T11 Chainer (iterates tenants); AUD-05 | Product Owner | T11 (AUD-05) | ADR-49 |
| `DEC-PF-13` | Failpoint mechanism for E-01/E-02/E-07 | `APPROVED` 2026-12-18 | Cargo feature flag `failpoints`, enabled in test builds only; no external library. CI checks that the release build does not include the feature. | v1.0 §7.2; owner decision `pf-decisions-log.md` 2026-12-18 | T02, T12, T13 | Product Owner | MSG-E01/E02/E07 | ADR-50 |
| `DEC-PF-14` | S-07 execution schedule and load profile | `APPROVED` 2026-12-18 | Weekly `nightly.yml` plus manual `workflow_dispatch`. Load initial value `PENDING-CONFIRM` (e.g. 1 rps per `api` instance) pending `SAD-OI-05` measurement. | SAD gives duration (4 h) and outcome only; owner decision `pf-decisions-log.md` 2026-12-18 | T20, T21 nightly/weekly configuration | Product Owner / Team | ATH-12.1 scheduling | — |
| `DEC-PF-15` | Behaviour of object operations needing OpenBao Transit (wrap/unwrap DEK) during an OpenBao outage | `APPROVED` 2026-12-18 | Fail fast with a classified error mapped to 503 and `Retry-After`; no partial write; no effect on authentication or session paths. | SAD §15.9 guarantees token continuity only. §15.4 places the KEK in Transit; owner decision `pf-decisions-log.md` 2026-12-18 | OBJ-07, ATH-12.10 | Product Owner | — | ADR-51 |
| `DEC-PF-16` | Middleware order: placement of the concurrency quota relative to authentication | `APPROVED` 2026-12-18 | Quota before authentication (load shedding before crypto cost); 512 in-flight, 256 reserved for the exam group per §5.14. | SAD §5.2 step 3 and §7.3 list the quota after the rate limit without stating a strict order; owner decision `pf-decisions-log.md` 2026-12-18 | KRN-04, KRN-06 | Product Owner | — | ADR-52 |

ADR numbers are allocated sequentially after ADR-38 per the 2026-12-18 `CF-PF-12` resolution (`adr-process.md`); the ADR files are not written yet. No PF decision remains open.

---

## 3. Baseline Inherited from Phase 0 (re-verified in `PF-T00`)

Each item is re-executed, never assumed. "Recorded" is what a repository document states; "observed"
is what was run while preparing v1.2.

| Item | Expected state | Verification command | State at 2026-12-17 |
|---|---|---|---|
| Workspace | 49 members, builds | `cargo metadata --no-deps --format-version 1 \| jq '.workspace_members\|length'` | 49 (recorded, `g0-exit-report.md` EC-08) |
| Gates | `check-arch`, `check-pools`, `check-sql`, `migrate`, `check-doc`, `check-trace`, `check-runtime`, `check-legacy`, `vectors`, `gen` all green; all negative proofs fail as expected | `just check` and `just prove` (`tools/dev/prove_gates.py`) | ENF-01 35/35 proofs (observed, `PASS`); `just check` not re-run |
| Migrations | `db/migrations/{_platform,tenancy}` per ADR-38 (seven files); invariants green; parity report with zero unexplained differences | `cargo xtask migrate` on an empty database; CI `database` job (stage 5) | Recorded green (Nightly `49907982584`) |
| Contracts | `contracts/events/envelope.schema.json`, `contracts/errors/error-codes.json`, vectors for money, time, bigint, public-id | `cargo xtask vectors`, `cargo xtask gen` | Recorded green; four families implemented, five declared not implemented |
| Legacy | `legacy/ts-kernel/` green with the recorded counts (159 unit, 220 integration) | `npm ci && npm run check` (inside `legacy/ts-kernel`) | Recorded (`EC-03`, `EC-06`) |
| CI | Stages 1–8 green and observed | CI run ID | CI `49907983032`, Nightly `49907982584` (recorded) |
| Spikes | `SP-01` PASS; `SP-08` TypeScript PASS, Dart NOT VERIFIED | Read the two reports | Confirmed present |
| Known red gates | None. `check-sql`, `check-doc`, `check-trace` left the pinned-red set in Phase 0 | `just check-blocked` prints "no decision-blocked gates remain" | Read in `justfile` |
| Decisions | §2.2 statuses match the decisions log | Read the log | Matches |

Rule: any item that fails triggers `STOP-A`.

---

## 4. Governing Principles

| ID | Principle | What it means in practice |
|---|---|---|
| `PFP-01` | Red-first | No production-code commit before an earlier commit containing a test that fails for the expected reason. Commit order in the PR proves it (§7.3). |
| `PFP-02` | Real dependencies, not mocks | PostgreSQL, PgBouncer, Valkey, OpenBao and S3 integrations are tested on Testcontainers or Compose. Mocks are allowed only at module boundaries (interface traits). |
| `PFP-03` | PgBouncer in the path | Every test touching `tenant_tx()`, locks or settings goes through PgBouncer in transaction mode (SAD §13.2). |
| `PFP-04` | Parity before deletion | No legacy file is deleted before the parity report is signed (`MP-08`). |
| `PFP-05` | Intentional differences are documented | Each deliberate deviation from the oracle has a parity-matrix row and a named decision (§11). |
| `PFP-06` | No weakening of gates | No longer timeouts and no retries to hide failures (`R-01`, `R-07`). The N-consecutive-runs criterion runs in full (Remediation §0.2). Long tests (S-07) are never shortened. |
| `PFP-07` | Layer boundaries | SAD §10.3 order: problem, config, observability → crypto, public-id → db, cache, object-store → idempotency, audit, messaging, authn → realtime. Enforced by `check-arch`. |
| `PFP-08` | Automated traceability | Every test carries a `trace:` tag read by `check-trace` (SAD §29, `rising_up` §6). Today `check-trace` reads only the §0.8 status matrix; extending it is part of `PF-T21`. |
| `PFP-09` | Reproducible evidence | Every acceptance claim is backed by an evidence record in the §13.1 format. Claims without a record do not count. |

---

## 5. Technical Design (TTP-PF), Crate by Crate

Each subsection gives: responsibility, public interface (a **sketch**, not a final signature),
binding behaviour with references, red-first tests, and the oracle reference. Layers follow `PFP-07`.

Test naming: `<crate>::<module>::<id>_<behaviour>`. Every test carries `// trace: PF-Txx, <SAD-ID>, K-xx`
(§7.6).

"Today" lines record what already exists in the repository on 2026-12-17 (§0.7), so an agent does not
rebuild it.

### 5.1 `ums-problem` (layer 1)

**Responsibility.** Convert errors into `application/problem+json` (RFC 9457) with the fields `type`,
`title`, `status`, `detail`, `instance`, `code`, `correlation_id`, with an Arabic message
(SAD §11.1, §7.5). Field semantics are already fixed in `contracts/errors/error-codes.json`
(`problem_json`).

**Today.** `server/crates/platform/problem/src/lib.rs` is a 16-line skeleton. `error-codes.json` defines
the code format (`{MODULE}-{nnn}`, pattern `^[A-Z][A-Z0-9]{2,15}-[0-9]{3}$`, sixteen module prefixes,
retirement rules) and holds a single `format-exemplar` entry (`EXAM-012`) with no status or message.
No real codes exist yet; they arrive with module work (P1+).

```rust
// Sketch only.
pub trait DomainError: std::error::Error + Send + Sync + 'static {
    fn code(&self) -> ErrorCode;          // generated from contracts/errors/error-codes.json
    fn status(&self) -> http::StatusCode;
}
pub struct Problem { /* the seven fields */ }
impl Problem {
    pub fn from_error<E: DomainError>(e: &E, cid: CorrelationId) -> Self;
}
pub fn internal(cid: CorrelationId) -> Problem; // 500 with no internal detail
```

**Behaviour.** `{MODULE}-{nnn}` codes are generated as constants from `error-codes.json`
(SAD §11.6). Deleted codes are never reused. SQL and internal messages never leak (platform part of
S-09). `anyhow` is allowed only in the composition root and tools (SAD §7.5).

| ID | Test (red-first) | Type |
|---|---|---|
| `PRB-01` | Every error serializes with the seven fields and `Content-Type: application/problem+json` | Unit |
| `PRB-02` | A wrapped `sqlx` error never exposes its text or a table name in `detail` (proptest on random strings) | Property |
| `PRB-03` | Every Rust `ErrorCode` has an entry in `error-codes.json` and vice versa | Contract |
| `PRB-04` | A duplicated, or deleted-and-reused, code in `error-codes.json` fails generation (negative proof) | Contract |
| `PRB-05` | `title` is Arabic and non-empty for every code. With only a format exemplar registered today, the test is vacuous until real codes exist; it must assert the registry is non-empty only after P1 adds codes (record as `NOT RUN` rather than pass vacuously) | Contract |

**Oracle.** Legacy error shape `{code,message,correlation_id}` (`GAP-06`). Intentional difference `D-05`.

### 5.2 `ums-config` (layer 1)

**Responsibility.** Load configuration from file and environment, fetch secrets from OpenBao at startup
only, and keep them in memory (SAD §12.2, §15.9). Pool files come from
`server/bin/ums-server/pools/{role}.toml` (exist today for `api`, `jobs`, `relay`, `scheduler`;
`realtime` opens no database and `migrate` uses the migrator role, so neither has one).

```rust
// Sketch only. Secret<T> has no Debug, Display, Serialize or Clone.
pub struct Secret<T: zeroize::Zeroize>(/* private */ T);
impl<T: zeroize::Zeroize> Secret<T> {
    pub fn new(v: T) -> Self;
    pub fn expose(&self) -> &T;            // call sites restricted by CFG-10
}
// impl<T: zeroize::Zeroize> ZeroizeOnDrop for Secret<T> {}

pub struct Settings { pub role: Role, pub pools_file: PathBuf, pub db: DbSettings /* ... */ }

pub async fn load(role: Role, src: &dyn SecretSource) -> Result<Settings, ConfigError>;

#[async_trait]
pub trait SecretSource {
    async fn read(&self, path: &str) -> Result<Option<Secret<Vec<u8>>>, ConfigError>;
}
```

**Zeroization design rules** (verified by `CFG-06..CFG-10` and the review checklist):

1. All secret material (OpenBao tokens, DB credentials, signing keys, Nonce root secret, DEKs, ticket
   keys, platform public-ID key) is held only in `Secret<T>` or a type that implements `Zeroize` +
   `ZeroizeOnDrop` (the `zeroize` crate).
2. Secrets are shared by `Arc<Secret<T>>`, never cloned. Duplication requires an explicit, reviewed function.
3. No conversion of secrets to `String`, `format!`, or error messages. Byte buffers come from
   zeroize-aware containers.
4. A `secret-handling.md` inventory lists every place a secret is exposed to a third-party API
   (DB connect options, the OpenBao client token, HKDF input). Each third-party copy that cannot be
   zeroized is recorded as an accepted residual risk, with the library and the reason.
5. Memory is not inspected after drop. That behaviour is not deterministic (optimizer, allocator
   reuse) and is not an acceptance test.

| ID | Test | Type |
|---|---|---|
| `CFG-01` | Missing configuration fails startup with a non-zero exit code and a message naming the key | Unit |
| `CFG-02` | A secret never appears in tracing output at any level (canary value; captured subscriber output is searched) | Unit |
| `CFG-03` | A real secret is fetched from sealed-then-unsealed OpenBao (Testcontainer) with AppRole or token credentials | Integration |
| `CFG-04` | OpenBao unavailable at startup: fast failure, no partial start, readiness never green (SAD §15.9 "no startup for new instances") | Integration |
| `CFG-05` | OpenBao stops after startup: loaded secrets keep working, and no OpenBao call is attempted on the request path | Integration |
| `CFG-06` | Compile-time assertion: `Secret<T>` and every key type in `ums-crypto`, `ums-authn`, `ums-realtime` satisfy `ZeroizeOnDrop` (generic bound function compiled in the test crate) | Compile-time |
| `CFG-07` | `trybuild` compile-fail: `{:?}`, `{}`, `serde::Serialize`, and `.clone()` on `Secret<T>` do not compile | Compile-fail |
| `CFG-08` | Deterministic zeroize behaviour: (a) calling `zeroize()` on a `Secret<Vec<u8>>` leaves the owned buffer all-zero, checked through a `#[cfg(test)]` accessor before drop; (b) an instrumented test type records that its `zeroize()` runs exactly once when its `Secret` drops | Unit |
| `CFG-09` | Exposure paths: a canary secret is absent from captured logs, panic payloads, `Problem` bodies, error `Display` chains, and metric labels after forced failures in every adapter that handles secrets | Unit / integration |
| `CFG-10` | Static check: `Secret::expose` call sites outside the allowlist in `secret-handling.md` fail CI stage 2 (negative fixture added to ENF-01) | Negative gate |

### 5.3 `ums-observability` (layer 1)

**Responsibility.** JSON tracing with `correlation_id` in every record, OpenTelemetry export (to Tempo),
Prometheus metrics (SAD §24.1, §13.6).

Minimum metrics (names per `DEC-PF-10`): request latency p95 per route group; in-flight requests versus
quota; borrow time per module pool; `outbox_lag`; DLQ size per subscription; consumer lag; captured
panics; P-05 violations in production; OpenBao-dependent operations rejected during outage (§5.16).

| ID | Test | Type |
|---|---|---|
| `OBS-01` | Every log record inside a request span carries `correlation_id` | Unit |
| `OBS-02` | A valid incoming ULID Correlation-ID is reused; an invalid one is replaced | Unit |
| `OBS-03` | `/metrics` exposes the minimum metrics under the names in the single constants module | Integration |
| `OBS-04` | A trace is exported to an OTLP collector container and received | Integration |

### 5.4 `ums-crypto` (layer 2)

**Responsibility.** Deterministic CBOR (RFC 8949 §4.2), `COSE_Sign1` verification with ES256, HKDF,
HMAC-SHA256, AES-256-GCM in DEK/KEK form, zeroize (SAD §6.5, §15.4).

**Today.** Vector families `cbor-deterministic` and `cose-sign1` exist as declarations with zero cases
(`implemented: false`, `blocked_by: SP-03`); the runner forbids fabricated values.

```rust
// Sketch only.
pub fn cbor_deterministic_encode<T: serde::Serialize>(v: &T) -> Result<Vec<u8>, CryptoError>;
pub fn cose_sign1_verify(msg: &[u8], pubkey: &P256PublicKey, expected_kid: &[u8])
    -> Result<VerifiedPayload, CryptoError>;
pub fn hkdf_sha256(ikm: &Secret<Vec<u8>>, info: &[u8]) -> Secret<[u8; 32]>;
pub fn hmac_sha256(key: &Secret<Vec<u8>>, data: &[u8]) -> [u8; 32];
pub fn hmac_sha256_verify(key: &Secret<Vec<u8>>, data: &[u8], tag: &[u8]) -> bool; // constant time
pub struct Dek(Secret<[u8; 32]>);
pub fn aead_seal(dek: &Dek, aad: &[u8], pt: &[u8]) -> Sealed;
pub fn aead_open(dek: &Dek, aad: &[u8], s: &Sealed) -> Result<Vec<u8>, CryptoError>;
```

| ID | Test | Type |
|---|---|---|
| `CRY-01` | `cbor-deterministic/` vectors match byte for byte | Vectors |
| `CRY-02` | Encoding the same map with different key insertion order gives identical bytes | Property |
| `CRY-03` | `cose-sign1/` vectors: valid signature accepted; one modified byte, a wrong `kid`, or a non-ES256 `alg` rejected | Vectors |
| `CRY-04` | AEAD: a different AAD fails to open | Unit |
| `CRY-05` | HKDF and HMAC match the RFC 5869 and RFC 4231 vectors | Vectors |
| `CRY-06` | Dart matches Rust for CBOR and COSE (coordinated with `SP-03`, `M-15`) | Cross-language vectors |
| `CRY-07` | `CFG-06`/`CFG-07` apply to `Dek` and all key types | Compile-time |

**Note.** The CBOR and COSE vectors that Phase 0 declared "not implemented" are generated here from an
independent reference implementation, chosen under `DEC-PF-01` and different from the library under
test, so the code is never checked against itself. The `blocked_by: SP-03` field in the two
`cases.json` files must be reconciled when the vectors are written (`CF-PF-13`).

### 5.5 `ums-public-id` (layer 2)

**Responsibility.** Format `{tenantCode}{base32(UUIDv7)}{hmac8}`, where `hmac8` = first 8 bytes of
`HMAC-SHA256(platform_key, tenant_id ‖ id)` (SAD §12.3, AC-039; `DEC-08` approved 2026-12-16). The key
is not rotatable (TD-07).

**Today.** `contracts/test-vectors/public-id/cases.json` has 8 implemented cases, evaluated by a
pure-Rust implementation inside `server/xtask/src/vectors.rs` (`public_id_case`), not by this crate.
`contracts/test-vectors/public-id/NOTES.md` records the three-way disagreement with the legacy
`public-id.ts` (MAC width, input, encoding).

```rust
// Sketch only.
pub struct PublicIdCodec { key: Secret<Vec<u8>> }
impl PublicIdCodec {
    pub fn encode(&self, tenant: &TenantRef, id: Uuid) -> PublicId;
    pub fn decode(&self, tenant: &TenantRef, s: &str) -> Result<Uuid, PublicIdError>; // failure → 403
}
```

| ID | Test | Type |
|---|---|---|
| `PID-01` | `public-id/` vectors match when evaluated by this crate (the xtask runner is switched to call it, `PF-T05`) | Vectors |
| `PID-02` | `decode(encode(x)) == x` | Property |
| `PID-03` | An identifier of another tenant returns `CrossTenant`; the upper layer maps it to 403 and emits `SECURITY.CROSS_TENANT_ACCESS` | Unit |
| `PID-04` | Non-canonical encodings (case, padding, length) are rejected. Closes `ISSUE-014` if `BAS-05` classified it as "carried" (legacy register: partial, padding check not run) | Property |
| `PID-05` | MAC comparison is constant time (uses `hmac_sha256_verify`) | Review + unit |

**Oracle.** `public-id.ts` with a 16-byte MAC (`IG-09`). Intentional difference `D-02` (`DEC-08`).

### 5.6 `ums-db` (layer 3): the core of K-04

**Responsibility.** One pool per module; `tenant_tx()` as the only transaction path; a task-local flag
for the P-05 guard; timeouts; epoch-fenced leases; transaction-level locks only (SAD §11.3, §12.3,
§13.1–13.3).

```rust
// Sketch only.
pub struct ModulePool { /* pub(crate) sqlx::PgPool — never exposed (DR-A6) */ }
pub struct PoolSpec {
    module: ModuleName, size: u32,
    acquire_timeout: Duration, idle: Duration, max_lifetime: Duration,
}
pub struct TxContext {
    pub tenant_id: Uuid,
    pub user_id: Option<Uuid>,
    pub correlation_id: CorrelationId,
    pub profile: TxProfile,
}
pub enum TxProfile { Interactive, Background } // timeouts per SAD §13.3

pub async fn tenant_tx<F, T>(pool: &ModulePool, ctx: &TxContext, f: F) -> Result<T, DbError>
where
    F: for<'t> AsyncFnOnce(&'t mut TenantTx) -> Result<T, DbError>;

pub fn assert_outside_tx(op: &'static str); // called by S3, AI, SMTP, FCM adapters

pub mod lease {
    pub async fn acquire(pool: &ModulePool, name: &LeaseName, holder: &HolderId, ttl: Duration)
        -> Result<Option<Lease>, DbError>;
    pub async fn renew(lease: &mut Lease) -> Result<(), DbError>;
    pub async fn release(lease: Lease) -> Result<(), DbError>;
}
```

**Binding behaviour.**

1. Inside the transaction: `set_config('app.tenant_id',$1,true)`, `app.user_id`, `app.correlation_id`
   (SAD §12.3). Session-level `SET` is prohibited.
2. Timeouts are set locally in the transaction (SAD §13.3). Interactive: `statement_timeout` 5 s
   (raisable per query up to 30 s), `idle_in_transaction_session_timeout` 10 s, `lock_timeout` 2 s.
   Background: 300 s, 60 s, 10 s. (SAD §13.3 table; `statement_timeout` and `lock_timeout` rows were
   re-read on 2026-12-17, the idle row was carried from v1.1.)
3. Pools: minimum 0, idle timeout 30 s, borrow timeout 1,000 ms (interactive) / 30 s (background), max
   connection lifetime 30 min. Sizes come from `pools/{role}.toml`; pools exist only for modules listed
   in the role file (SAD §13.1).
4. The task-local flag is raised on entry and lowered on exit, including on panic or cancellation.
   `assert_outside_tx` panics in development and test, and records a metric and alert in production
   (SAD §11.3).
5. Cancelling the future (request timeout) rolls the transaction back entirely (SAD §7.5).
6. Locks are `pg_advisory_xact_lock` / `pg_try_advisory_xact_lock` only. Session locks and
   `LISTEN/NOTIFY` are prohibited (SAD §13.2).
7. Epoch leases: `kernel.leader_lease` for Kernel timers (and the audit chainer per `DEC-PF-12`);
   `messaging.acquire_lease / renew_lease / release_lease` for the Relay. The migrated function names
   differ from the SAD text `messaging.writer_lease_*()` (`CF-PF-13`).
8. PgBouncer `max_prepared_statements = 200`; `sqlx` uses the extended protocol (SAD §13.2).
9. The static guards for DR-A6 and DR-A7 already exist as `cargo xtask check-runtime` (`DEC-12`
   approved). PF adds the runtime guard and keeps the gate's fixtures.

| ID | Test (through PgBouncer transaction mode unless stated otherwise) | Type |
|---|---|---|
| `DB-T01` | `tenant_tx` sets the three settings, readable inside the transaction | Integration |
| `DB-T02` | Context leakage: two consecutive transactions for different tenants on one backend connection (PgBouncer `default_pool_size=1` to force sharing); the second does not see the first's `app.tenant_id`. First test written in PF | Integration |
| `DB-T03` | Without `app.tenant_id`, a FORCE RLS table returns zero rows and inserts are rejected (`NULLIF`) | Integration |
| `DB-T04` | Tenant AA neither sees nor writes BB rows (`WITH CHECK`) | Integration |
| `DB-T05` | An error inside the closure rolls back | Integration |
| `DB-T06` | Cancelling the future mid-transaction: no effect, connection returns healthy to the pool | Integration |
| `DB-T07` | Panic inside the closure: rollback, task-local flag lowered | Integration |
| `DB-T08` | `assert_outside_tx` inside a transaction panics in test mode (P-05) | Unit |
| `DB-T09` | `tokio::spawn` inside a transaction is rejected by the `DEC-12` mechanism (`check-runtime`, violating fixture) | Negative gate |
| `DB-T10` | `trybuild`: a module accessing a raw `PgPool` fails to compile (DR-A6) | Compile-fail |
| `DB-T11` | Interactive `statement_timeout`: a `pg_sleep` longer than 5 s is cancelled with a classified error | Integration |
| `DB-T12` | Pool exhaustion: an excess request fails after 1,000 ms with an error mapped to 503 + `Retry-After` (SAD §7.1) | Integration |
| `DB-T13` | `pg_advisory_xact_lock` is released on commit and on rollback | Integration |
| `DB-T14` | Lease: two instances compete; one wins; the other obtains a higher epoch after expiry; a write with a stale epoch is rejected | Integration |
| `DB-T15` | Session-level `SET` in any SQL or Rust file is caught by `check-sql` (inherited; Rust fixtures added) | Negative gate |
| `DB-T16` | Pools exist only for modules in the role file; requesting an unregistered pool fails | Unit |
| `DB-T17` | 500 distinct prepared statements through PgBouncer without "prepared statement does not exist" | Integration |

**Oracle.** `withTenantTx` and the P-05 guard (K-04). Every legacy K-04 test is extracted and matched in `PF-T01`.

### 5.7 `ums-cache` (layer 3)

**Responsibility.** Valkey for cache-aside, Pub/Sub, non-critical rate limits, `SET NX` tickets, and the
first `jti` layer, with a local LRU and the revocation pulse. Valkey is never a source of truth (P-03,
SAD §14.1).

```rust
// Sketch only.
#[async_trait]
pub trait Cache {
    async fn get(&self, k: &str) -> Result<Option<Vec<u8>>, CacheError>;
    async fn set_nx_ex(&self, k: &str, v: &[u8], ttl: Duration) -> Result<bool, CacheError>;
    /* ... */
}
pub struct LocalLru { ttl: Duration /* 60 s for permission_scope, SAD §7.4.1 */ }
pub struct RateLimiter { remote: Option<Arc<dyn Cache>>, local: LocalBuckets } // local fallback when Valkey fails
pub struct RevocationPulse; // Pub/Sub subscription + periodic PostgreSQL sync every 5 s (SAD §14.3)
```

**Default rate limits** (SAD §11.2, configurable per tenant, NFR-SCL-002): `/sync/v1` 12/min per
(tenant, device), with delivery and the return event always allowed; `/bff` and `/api` 120/min per
(tenant, user); payment notification upload 10/h; WS tickets 30/min; hall and closing codes 600/min.
Login and portal (unauthenticated) limits of 600/min (allowlisted NAT) and 30/min (others) are enforced
at Nginx. When Valkey fails, a local per-instance limit applies, strict for login and portal. Key
format `{env}:{module}:{tenant_id}:{entity}:{id}:v{n}` with a mandatory TTL (SAD §14.2).

| ID | Test | Type |
|---|---|---|
| `CCH-01` | Cache-aside: a miss reads from the source and stores; a hit does not read the source | Integration |
| `CCH-02` | `set_nx_ex` twice on one key: first `true`, second `false` | Integration |
| `CCH-03` | Valkey stopped: `get` returns a classified error within a short timeout; the caller continues without cache | Integration |
| `CCH-04` | Request 121 within one minute for (tenant, user) gets 429 + `Retry-After` | Integration |
| `CCH-05` | With Valkey stopped, the limiter switches to the local limit and never becomes unlimited | Integration |
| `CCH-06` | LRU: 60 s TTL expiry with an injected clock (no sleep) | Unit |
| `CCH-07` | Revocation pulse: a Pub/Sub message invalidates the local entry; if the message is lost, the periodic sync catches it within 5 s | Integration |
| `CCH-08` | Restarting the Valkey primary in Compose: automatic reconnect, no panic | Integration (Compose) |
| `CCH-09` | Every key written carries a TTL (wrapper rejects TTL-less writes) | Unit |

### 5.8 `ums-object-store` (layer 3)

**Responsibility.** S3 interface only in code (ADR-32); presigned URLs; DEK/KEK encryption with a
per-tenant KEK in OpenBao Transit; crypto-shredding at tenant termination (SAD §15.4, §25.2).

```rust
// Sketch only.
#[async_trait]
pub trait ObjectStore {
    async fn put(&self, b: &Bucket, k: &Key, body: Sealed) -> Result<(), StoreError>;
    async fn get(&self, b: &Bucket, k: &Key) -> Result<Sealed, StoreError>;
    async fn presign_get(&self, b: &Bucket, k: &Key, ttl: Duration) -> Result<Url, StoreError>;
    async fn presign_put(&self, b: &Bucket, k: &Key, ttl: Duration) -> Result<Url, StoreError>;
}
#[async_trait]
pub trait KeyWrapper { // OpenBao Transit
    async fn wrap(&self, tenant: &Uuid, dek: &Dek) -> Result<Wrapped, WrapError>;
    async fn unwrap(&self, tenant: &Uuid, w: &Wrapped) -> Result<Dek, WrapError>;
}
// every operation calls ums_db::assert_outside_tx (P-05)
```

| ID | Test | Type |
|---|---|---|
| `OBJ-01` | `put` then `get` with decryption returns the same content; the stored object does not contain the plaintext | Integration (S3 + OpenBao) |
| `OBJ-02` | Another tenant's KEK cannot unwrap this tenant's DEK | Integration |
| `OBJ-03` | Destroying the tenant KEK in OpenBao makes all its objects unreadable (crypto-shredding) | Integration |
| `OBJ-04` | A presigned URL expires after its TTL | Integration |
| `OBJ-05` | `put` inside `tenant_tx` panics in test mode (P-05) | Integration |
| `OBJ-06` | Optional: the same suite runs on two `SAD-OI-23` candidates (no product-specific API) | Integration |
| `OBJ-07` | OpenBao down: wrap/unwrap fails fast with a classified error (503 + `Retry-After` per `DEC-PF-15` working value), no partial object written | Integration |

### 5.9 `ums-idempotency` (layer 4): K-10

**Responsibility.** The key is persisted inside the same write transaction (P-07); a repeated request
with the same key returns the same response (SAD §11.1). TTL per `DEC-11` (working value 24 h).

**Design** (`DEC-PF-05` working value (a)): table `{schema}.idempotency_key(tenant_id, key, request_hash,
status, response_status, response_body, created_at, expires_at)`, primary key `(tenant_id, key)`, FORCE
RLS. Template SQL lives in the xtask `new-module` template set (§6.1). **No idempotency table exists in
the current migrations.**

```rust
// Sketch only.
pub enum Claim {
    Fresh(ClaimToken),
    Replay(StoredResponse),
    Conflict, // same key, different body
}
pub async fn claim(tx: &mut TenantTx, key: &IdemKey, req_hash: [u8; 32]) -> Result<Claim, IdemError>;
pub async fn complete(tx: &mut TenantTx, token: ClaimToken, resp: &StoredResponse) -> Result<(), IdemError>;
pub async fn purge_expired(pool: &ModulePool, now: DateTime<Utc>, batch: usize) -> Result<usize, IdemError>; // scheduled by PF-T16
```

**Algorithm.** `INSERT ... ON CONFLICT DO NOTHING RETURNING`. If nothing was inserted:
`SELECT ... FOR UPDATE`. Same `request_hash` and completed → `Replay`. Different hash → `Conflict` with an
error code `[TBC: added to error-codes.json per the oracle]`.

| ID | Test | Type |
|---|---|---|
| `IDM-01` | The first request executes and stores; the second with the same key returns the identical response byte for byte without re-executing | Integration |
| `IDM-02` | Same key with a different body returns a classified conflict | Integration |
| `IDM-03` | 20 parallel requests with one key produce one effect and 19 replays (or wait-then-replay); repeated 20 consecutive times (`PFP-06`) | Integration |
| `IDM-04` | A rolled-back business transaction also rolls back the key; a retry executes again | Integration |
| `IDM-05` | The same key from another tenant is fully independent (RLS) | Integration |
| `IDM-06` | `purge_expired` deletes rows past TTL (`DEC-11`) using an injected clock; invoked directly (scheduling is `KRN-09`) | Integration |
| `IDM-07` | `POST`, `PATCH`, or `DELETE` without `Idempotency-Key` is rejected with `problem+json` by middleware (wired in `PF-T17`) | Integration |

**Oracle.** In-transaction idempotency with `DEFAULT_TTL_HOURS = 48`. Intentional difference `D-03` (`DEC-11`).

---

### 5.10 `ums-audit` (layer 4): K-07

**Responsibility.** `audit.append()` runs in the same transaction as the operation. Hash chaining is done
by `audit.chain_pending()` every 2 s from the `scheduler` role. A WORM anchor is written every hour to
bucket `audit-anchor`. Entries carry no personal data (SAD §15.5, §7.6, §12.5, `X-29`).

**Already migrated (do not recreate).** Table `audit.audit_entry` (partitioned), functions
`audit.append(text,text,uuid,text,jsonb,text)`, `audit.chain_pending(uuid,int)` (advisory transaction lock
per chain), `audit.verify_chain(uuid,bigint,bigint)`, `audit.ensure_month_partition`, `audit.canonical*`,
and the mutation/truncate guards (migrations `V202612061020`, `V202612061050`, `V202612061100`). PF adds
the Rust library, the chainer and anchorer processes, and the tests. See §6.1.

```rust
// Sketch only.
pub async fn append(tx: &mut TenantTx<'_>, e: &AuditEntry) -> Result<(), AuditError>; // EXECUTE audit.append only
pub struct Chainer { lease: Lease /* DEC-PF-12 */ }
pub async fn verify_chain(ro: &ReadOnlyPool, from: i64, to: i64) -> Result<ChainReport, AuditError>;
pub struct Anchorer; // WORM through ObjectStore; product per SAD-OI-23
```

`verify_chain` is a library function exercised by tests in PF. The operator-facing export and verification
CLI belongs to P5 (audit export, `rising_up` P5) and is **not** built here.

| ID | Test | Type |
|---|---|---|
| `AUD-01` | `append` inside a rolled-back transaction leaves no entry | Integration |
| `AUD-02` | `UPDATE` or `DELETE` on `audit.audit_entry` is rejected for every application role (append-only) | Integration |
| `AUD-03` | `chain_pending` links entries and `verify_chain` succeeds | Integration |
| `AUD-04` | Tampering with a chained entry (superuser in test) is detected by `verify_chain`, which reports the position | Integration |
| `AUD-05` | Two chainer instances: one active, one idle (epoch); concurrent `chain_pending` invocation leaves a valid chain (`DEC-PF-12`) | Integration |
| `AUD-06` | `AuditEntry` rejects undefined fields; a static check confirms the type has no content fields (`X-29`) | Unit |
| `AUD-07` | The anchor is written to a bucket through `ObjectStore` and carries the latest hash | Integration |
| `AUD-08` | `ISSUE-005`: a non-superuser owner cannot disable the audit trigger, or the constraint is recorded as `BAS-05` classified it | Integration |
| `AUD-09` | Monthly partitions of `audit.audit_entry` are pre-created by a callable function; failure to create raises the alert metric (SAD §12.5). Scheduling is `KRN-10` | Integration |

---

### 5.11 `ums-messaging` (layer 4): K-08 and K-09 — highest risk

**Responsibility.** Outbox in the module schema; Relay with a single writer and an epoch-fenced lease;
`messaging.event_log` ordered by `log_seq`; consumers with inbox and offset in the consumer schema;
per-aggregate ordering; DLQ after 10 attempts (SAD §17, `E-11`).

**Already migrated (do not recreate).** `kernel.outbox`, `kernel.aggregate_sequence`,
`kernel.next_aggregate_seq`, `kernel.outbox_fetch`, `kernel.outbox_ack`; `messaging.event_log`
(partitioned), `messaging.event_dedup`, `messaging.log_counter`, `messaging.subscription`,
`messaging.writer_lease`, and functions `messaging.acquire_lease`, `renew_lease`, `release_lease`,
`current_epoch`, `relay_batch`, `read_subscribed`, `subscribe`, `max_log_seq`, `outbox_unpublished_age`,
`ensure_month_partition`. **Not yet present:** consumer `inbox`, consumer `offset`, `dead_letter` and
`dlq_*()` functions, `purge_retention`. Naming drift against the SAD is recorded as `CF-PF-13` (§16).

#### 5.11.1 Interfaces

```rust
// Sketch only.
// called inside the producing module's tenant_tx
pub async fn outbox_write(tx: &mut TenantTx<'_>, ev: Envelope) -> Result<(), MsgError>;

pub struct Relay { lease: WriterLease, schemas: Vec<SchemaName>, batch: usize }
impl Relay { pub async fn run_once(&mut self) -> Result<RelayOutcome, MsgError>; }

#[async_trait]
pub trait Handler {
    async fn handle(&self, tx: &mut TenantTx<'_>, ev: &RawEnvelope) -> Result<(), HandlerError>;
}
pub enum PollOutcome {
    Processed { n: usize },
    Idle,
    LostLock,
    Halted { aggregate: AggregateKey },
}
pub struct Consumer<H: Handler> {
    sub: SubscriptionId,
    schema: SchemaName,
    handler: H,
    backoff: BackoffPolicy, // DEC-PF-04, configurable
}
impl<H: Handler> Consumer<H> {
    pub async fn poll_once(&self) -> Result<PollOutcome, MsgError>;
}
pub async fn purge_retention(pool: &ModulePool, now: DateTime<Utc>) -> Result<PurgeReport, MsgError>; // scheduled by PF-T16
```

#### 5.11.2 Relay algorithm (ADR-05)

1. The writer-lease acquire function returns an epoch (migrated as `messaging.acquire_lease`; SAD text says
   `writer_lease_acquire()`, see `CF-PF-13`). Renewal is periodic. Losing the lease stops writing immediately.
2. In one transaction under role `app_relay`: `{schema}.outbox_fetch(limit)` per schema, then
   `messaging.relay_batch(epoch, events)`, which rejects stale epochs, assigns `log_seq`, and deduplicates via
   `event_dedup`, then `{schema}.outbox_ack(ids)`.
3. Commit, then optionally publish `relay:wake` to Valkey. A Valkey failure does not affect correctness (`E-10`).
4. Retention (SAD §12.5, `[P]`): sent outbox rows deleted after 7 days; `event_dedup` after 30 days;
   `event_log` after 90 days, then archived (archival is P6/P5 operations); `dead_letter` kept until
   resolved, then 90 days.

#### 5.11.3 Consumer algorithm

1. Transaction in the consumer schema: `pg_try_advisory_xact_lock(hash(sub))`. Failure → `LostLock`. A
   **transaction** lock, not a session lock (`D-01`; session locks are unsafe behind PgBouncer transaction pooling).
2. Read the offset, then `messaging.read_subscribed(sub, after=offset)`. Empty → `Idle`.
3. Per event, inside a `SAVEPOINT`:
   - `INSERT inbox(event_id) ON CONFLICT DO NOTHING`. Already present → skip (`G2`).
   - Set `app.tenant_id` from `envelope.tenant_id` (SAD §12.3).
   - Check `aggregate_seq`. A gap halts **that aggregate only** (`E-09`).
   - Call the handler. On failure: `ROLLBACK TO SAVEPOINT`, increment attempts, schedule a retry per backoff.
     On attempt 10 the event moves to `{schema}.dead_letter` and that aggregate alone halts (`E-11`).
4. Advance the offset to the lowest unprocessed event among halted aggregates, then commit.

#### 5.11.4 Event tests (SAD `E-01..E-11`, locally automatable)

| ID | Case (SAD §17.5) | PF test | Environment |
|---|---|---|---|
| `MSG-E01` | Relay crashes before appending | Failpoint (`DEC-PF-13`) after `outbox_fetch`, before `relay_batch`. Rows move in the next cycle without loss | Testcontainers |
| `MSG-E02` | Crash after append, before commit | Failpoint before commit, then connection killed. Full rollback, re-transfer, zero duplicates in `event_log` | Testcontainers |
| `MSG-E03` | Lease lost during the batch | A second instance steals the lease mid-batch. Epoch rejection, rollback, new leader completes | Testcontainers |
| `MSG-E04` | Frozen old leader (SIGSTOP/SIGCONT) | A relay process frozen past lease expiry, then resumed. All its writes rejected. Runs in `PF-T12` against `relay-harness` (a test binary in `ums-system-tests`), re-run in `PF-T19` against `ums-server` with `UMS_ROLE=relay` | Testcontainers (process) |
| `MSG-E05` | Database outage | PostgreSQL restart (pilot-profile variant, SAD §17.5). No partial batch; resumption | Compose |
| `MSG-E06` | Concurrent commit from 16 modules at 500 events/s | 16 test schemas (`fx_m01..fx_m16`) from the template, plus a load generator. `G1` and `G2` by automated comparison (each produced `event_id` appears exactly once) | Compose (nightly) |
| `MSG-E07` | Consumer crashes before commit | Failpoint after handler, before commit. Retry without double effect | Testcontainers |
| `MSG-E08` | Two consumer instances | A held `pg_advisory_xact_lock` gives deterministic `LostLock`; a free race gives `{Processed, LostLock\|Idle}` with a single effect. 20 consecutive runs (`BAS-01` lesson) | Testcontainers |
| `MSG-E09` | `aggregate_seq` ahead | Event 3 injected before 2. The aggregate halts, another aggregate advances; arrival of 2 releases both | Testcontainers |
| `MSG-E10` | Valkey down throughout | No effect on correctness; lag within 5 s via polling | Compose |
| `MSG-E11` | Poison event | Handler always fails for one event. DLQ after 10 attempts, that aggregate alone halts, successful reprocessing after the fix via `{schema}.dlq_*()` under `ops_operator` | Testcontainers |

**Additional tests**

| ID | Test |
|---|---|
| `MSG-T01` | `outbox_write` in a rolled-back transaction leaves no row |
| `MSG-T02` | The written `Envelope` validates against `envelope.schema.json` (`DEC-09`; see `CF-PF-11` for the aggregate-ordering fields) |
| `MSG-T03` | `app_relay` holds no table privilege, only `EXECUTE` (SAD §12.2) |
| `MSG-T04` | The consumer sets the tenant context from the Envelope; a forged tenant header cannot write to another tenant |
| `MSG-T05` | Property (`proptest`): any sequence of events and injected crashes preserves `G1`, `G2`, `G3` |
| `MSG-T06` | A new `schema_version`: the consumer still reads the previous version (SAD §11.6) |
| `MSG-T07` | `outbox_lag` reflects the age of the oldest unsent row |
| `MSG-T08` | `purge_retention` applies the §5.11.2 step 4 windows with an injected clock and never deletes unsent outbox rows or unresolved DLQ rows |
| `MSG-T09` | Monthly partitions of `messaging.event_log` are pre-created; failure raises the alert metric (SAD §12.5) |

**Oracle.** K-09 consumer and the cases in `k09-consumer.int.spec.ts` (including `K09-T04` and the
deterministic test added in `BAS-01`); K-08 relay.

---

### 5.12 `ums-authn` (layer 4)

**Responsibility.** Verify ES256 access tokens bound to `cnf.jkt`, DPoP proofs (RFC 9449), Nonce, and
in-memory revocation, and build `RequestContext` (SAD §15.1, §7.4.1, §7.4.3). Also provide the in-memory
token signing library that Identity will call in P1. It does **not** verify Google and exposes no issuance
endpoint (`OUT-04`).

```rust
// Sketch only.
pub struct VerificationKeys {
    current: P256PublicKey,
    previous: Option<(P256PublicKey, DateTime<Utc>)>, // previous valid 24 h
}
impl VerificationKeys { pub fn replace(&self, next: KeySet); } // atomic swap; trigger per DEC-PF-11

#[async_trait]
pub trait SigningKeySource { async fn load_unwrapped(&self) -> Result<KeySet, KeyError>; } // OpenBao Transit, startup only

pub struct TokenSigner { keys: Arc<KeySet> } // in-memory ES256; no OpenBao call after construction
impl TokenSigner { pub fn sign_access(&self, claims: &AccessClaims) -> Result<String, SignError>; }

pub struct NonceIssuer {
    root: Secret<Vec<u8>>, // startup secret; HKDF-derived per Y-10
    window: Duration,      // 5 min
}

#[async_trait]
pub trait JtiStore { async fn first_use(&self, jti: &str, ttl: Duration) -> Result<bool, JtiError>; } // Valkey, then identity.dpop_jti_used

pub struct RevocationList { /* in memory; synced every 5 s plus Pub/Sub pulse */ }

#[async_trait]
pub trait PermissionScopeSource { async fn scope(&self, user: &Uuid) -> Result<PermissionScope, ScopeError>; } // Valkey → LRU 60 s → Identity interface

pub async fn authenticate(req: &RequestParts, deps: &AuthnDeps) -> Result<RequestContext, AuthnError>;
pub async fn purge_security_tables(pool: &ModulePool, now: DateTime<Utc>) -> Result<PurgeReport, AuthnError>; // scheduled by PF-T16
```

**Verification rules (SAD §15.1).**

- Access token: ES256, lifetime 15 min, `cnf.jkt` equal to the DPoP key thumbprint.
- DPoP proof: `typ=dpop+jwt`, `alg=ES256`, `htm`/`htu` match the request, `iat` within ±300 s, `ath` = hash of
  the access token, `jti` accepted once and purged after 10 min, valid nonce.
- Missing or expired Nonce → 401 with a fresh `DPoP-Nonce` header.
- Revocation source: `identity.token_revocation` (`DEC-PF-03`). Retention 24 h after `revoked_at` (SAD §12.5).
  **The `identity` schema and these tables do not exist yet** — see §6.1 for the owning task.
- Signing keys: wrapped by OpenBao Transit, unwrapped at startup, kept in memory; rotated every 90 days; the
  previous key verifies for 24 h.

| ID | Test | Type |
|---|---|---|
| `ATH-01` | Valid token and proof produce a complete `RequestContext` with the SAD §7.4.3 fields | Unit + integration |
| `ATH-02` | Expired token, wrong signature, `alg=none`, `alg=HS256` (confusion attack): all 401 | Unit |
| `ATH-03` | `S-03`: replayed proof, proof without Nonce, proof with wrong `ath`: all rejected; automatic retry with the new Nonce accepted | Integration |
| `ATH-04` | `cnf.jkt` mismatch (stolen token): 401 | Unit |
| `ATH-05` | `iat` outside ±300 s rejected; exact boundaries tested with an injected clock | Unit |
| `ATH-06` | Nonce from the previous window: expectation per `DEC-PF-06` (parameterized; red until resolved) | Unit |
| `ATH-07` | Key rotation: a token signed with the previous key is accepted for 24 h, then rejected; `VerificationKeys::replace` is atomic under concurrent verification | Unit |
| `ATH-08` | A reused `jti` with Valkey stopped is caught through `identity.dpop_jti_used` (SAD §14.4) | Integration |
| `ATH-09` | `S-01` (platform part): Valkey stopped under load; revocation 100% correct, no revoked token accepted | Compose |
| `ATH-10` | `S-08` (platform part): a revocation during a Valkey outage is enforced within 5 s on all three `api` instances | Compose |
| `ATH-11` | `permission_scope`: `identity.permissions_changed` invalidates the cache within seconds (SAD §7.4.3, §14.3) | Integration |
| `ATH-12` | `S-07` (platform part): OpenBao outage continuity suite, specified in §5.16 (`ATH-12.1..ATH-12.10`) | Unit / integration / Compose (long) |
| `ATH-13` | `purge_security_tables` deletes `token_revocation` rows 24 h after `revoked_at` and `dpop_jti_used` rows after 10 min (injected clock); scheduling is `KRN-09` | Integration |
| `ATH-14` | `TokenSigner` output verifies with `VerificationKeys` and with the independent JOSE reference (`DEC-PF-01`) | Unit |

---

### 5.13 `ums-realtime` (layer 5)

**Responsibility.** A WS gateway with no database, on Valkey Pub/Sub, accepting connections only with a
signed ticket (ADR-33, SAD §15.3).

**Behaviour.** The ticket is a JWS ES256 with `exp` 30 s. The verification key is loaded at startup.
`SET NX jti` in Valkey makes the ticket single-use. Connections close with code `4001` after 15 min; an
unauthorized channel request closes with `4003`. Ping every 25 s (Nginx `proxy_read_timeout 75s`). The
library provides `TicketSigner` for Kernel to use in P1.

| ID | Test | Type |
|---|---|---|
| `RT-01` | A valid ticket opens the connection and subscribes to authorized channels | Integration |
| `RT-02` | `S-06`: expired, duplicated, other-exam, or other-tenant ticket: all rejected | Integration |
| `RT-03` | An unauthorized channel closes with `4003` | Integration |
| `RT-04` | After 15 min (injected clock) the connection closes with `4001` | Integration |
| `RT-05` | Session revocation closes the connection within 5 s (`S-06`) | Integration |
| `RT-06` | The `realtime` role opens no database connection: static check in `compose.rs` plus an operational test with no DB variables | Unit + integration |
| `RT-07` | Valkey stopped: new connections rejected (no `SET NX`), no panic | Integration |

---

### 5.14 Kernel (technical only): K-12 and Middleware

**Timers.** `kernel.job_schedule`, a single leader holding an epoch lease in `kernel.leader_lease`, and one
`kernel.job_due` event per (job, tenant), written to the Kernel outbox (SAD §7.6, §12.3). The tenant list
comes from a trait in `tenancy-api`, read outside any transaction. In PF it is implemented by reading the
technical `tenancy.tenant` table (`DEC-05`) and is replaced by the real interface in P1.

**Already migrated:** `kernel.job_schedule`, `kernel.schedule_job`, `kernel.cancel_job`,
`kernel.publish_due_jobs`, plus the outbox objects listed in §5.11. **Not yet present:**
`kernel.leader_lease` and its acquire/renew/release functions. Whether Kernel code is a crate or part of
`ums-server` follows the §1.3 scope note: Kernel is one of the sixteen module crates (SAD §10.2), and PF builds only its technical pieces plus the `ums-server` middleware (§5.15).

**Platform maintenance jobs** scheduled by the timer (built in `PF-T16`): idempotency purge (`IDM-06`),
messaging retention (`MSG-T08`), authn security-table purge (`ATH-13`), and partition pre-creation
(`AUD-09`, `MSG-T09`). The functions are owned by their crates. `PF-T16` owns only the scheduling.

**Middleware** (layer order; `DEC-PF-16` for the quota position):

1. Correlation-ID.
2. Body size limit: 1 MB for `/api` and `/sync`, 256 KB for `/bff`, 25 MB for upload (second line of defense
   behind Nginx, SAD §5.2).
3. Panic capture → 500 plus metric (requires `panic = "unwind"`).
4. Concurrency quota: 512 in-flight per instance, 256 reserved for the "exam" group (route prefixes from
   configuration: `/sync/v1`, `/bff/v1/exam/*`, unlock key, delivery), the rest sharing 256. When full,
   503 + `Retry-After` (SAD §7.1).
5. Authentication via `ums-authn`.
6. Tenant.
7. Rate limit.
8. `Idempotency-Key` mandatory for `POST`, `PATCH`, `DELETE`.
9. Request timeout and cancellation.

| ID | Test | Type |
|---|---|---|
| `KRN-01` | Two timer leaders: exactly one `job_due` per (job, tenant, due time) | Integration |
| `KRN-02` | A frozen leader resuming after lease expiry: its writes are rejected by epoch | Integration |
| `KRN-03` | Two tenants produce two events, each with the correct `tenant_id` | Integration |
| `KRN-04` | Quota: 257 concurrent requests on a non-exam route; the last gets 503 + `Retry-After` while an exam route is still served | Integration |
| `KRN-05` | A panic in a test handler returns 500 and increments the metric; the process survives | Integration |
| `KRN-06` | Middleware order: an unauthenticated request consumes nothing from the user's rate limit | Integration |
| `KRN-07` | `S-09` (platform part): RLS bypass attempt, `search_path` hijack (temp table shadowing a real table, then calling a `SECURITY DEFINER` function), and session-level `SET` are all rejected, and CI checks pass. Depends on `DEC-13` (approved) | Integration |
| `KRN-08` | A body over the limit is rejected with 413 `problem+json` | Integration |
| `KRN-09` | Maintenance jobs (`IDM-06`, `MSG-T08`, `ATH-13` purges) are emitted as `job_due` per tenant and executed by the `jobs`-role runner | Integration |
| `KRN-10` | The partition pre-creation job runs on schedule; a forced failure raises the alert metric | Integration |

---

### 5.15 Composition root `ums-server`

**Current state.** `server/bin/ums-server` exists as a skeleton: role parsing and pool configuration only;
any real role exits with code **78 (NOT IMPLEMENTED)**, usage errors exit **64** (§0.7). PF turns it into the
real composition root.

**Structure** (SAD §7.3): constructor injection with `Arc`, no DI framework. Each module exposes
`fn register(deps) -> ModuleRegistration { facade, router, consumers, jobs, pool_name }`.

| Role | Loads | Does not load |
|---|---|---|
| `api` | Routes (in PF: health, readiness, metrics only) and middleware; signing and verification keys | Consumers |
| `jobs` | Consumer runner and maintenance job executors | Routes |
| `scheduler` | Timers, audit chainer, audit anchor | Routes |
| `relay` | The Relay | Modules |
| `realtime` | The WS gateway; ticket verification key | Modules, database |
| `migrate` (one-shot task) | Migration runner (library shared with `xtask migrate`), then exit | Everything else |

**Readiness.** `/health/ready` is green only if the role's pools are healthy and its keys are loaded
(SAD §7.1). **Graceful shutdown:** on `SIGTERM`, stop accepting, finish in-flight requests within 25 s,
release leadership leases, zeroize keys (SAD §7.5).

| ID | Test | Type |
|---|---|---|
| `SRV-01` | An invalid `UMS_ROLE` exits non-zero (inherited from `RST-04`) | Integration |
| `SRV-02` | Each role loads exactly what the table lists (inspection of loaded `ModuleRegistration`s) | Unit |
| `SRV-03` | Readiness is red before keys load and green after | Integration |
| `SRV-04` | `SIGTERM` during a 10 s request: the request completes, new requests are rejected, the lease is released, exit before 25 s | Integration |
| `SRV-05` | `migrate` and `xtask migrate` give the same result on an empty database (tracking-table checksum) | Integration |
| `SRV-06` | `[profile.release] panic="unwind"`: inherited CI check | Gate |
| `SRV-07` | `SIGTERM` drops every key holder: instrumented test key types record exactly one `zeroize()` each before exit (`CFG-08` technique) | Integration |
| `SRV-08` | A module generated by `xtask new-module` into a fixture directory passes `check-arch`, `check-sql`, `check-pools`, and its generated RLS positive and negative tests | Integration |

---

### 5.16 Cross-cutting: OpenBao outage continuity (`S-07`, platform part)

**Requirement** (SAD §15.9, §15.12). While OpenBao is down, tokens continue because keys are in memory; no
new instances start; no rotation happens; zero forced logouts within 4 hours. `S-07` success criterion:
*"Stopping OpenBao for 4 hours inside an exam window — zero forced logouts, and refresh and delivery continue."*

**Scope split (no scope added).**

| Element of `S-07` | Verified in PF | Completed in |
|---|---|---|
| Verification of existing sessions | Full (`ATH-12.1`) | Staging re-run (P7, G-SEC) |
| Token signing (the issuance capability) | In-memory `TokenSigner` keeps working; exercised by a test-only issuance harness in `ums-system-tests` (`ATH-12.2`) | Identity issuance endpoint: P1. End to end: P7 |
| Refresh | The platform dependencies of refresh (PostgreSQL, `TokenSigner`, revocation, `jti`) are shown not to touch OpenBao, through a test-only refresh harness backed by a fixture store in `ums-test-kit` (not `db/migrations`) (`ATH-12.3`) | Real refresh with `identity.refresh_token` rotation: P1 (`S-04` plus an `S-07` re-run). Staging: P7 |
| Delivery | The platform write pipeline (`tenant_tx` → idempotency → outbox → audit → relay → consumer) keeps working, via a test-only write route (`ATH-12.4`) | Exam delivery: P4. Staging: P7 |
| No new instance start; no rotation | Full (`ATH-12.6`, `ATH-12.7`) | — |
| Recovery without inconsistency or regression | Full at platform level (`ATH-12.9`) | Propagation trigger per `DEC-PF-11` (P1) |

**Design invariant.** After startup, no code on the request path of the `api`, `jobs`, `relay`, or `realtime`
roles calls OpenBao. The only permitted runtime OpenBao calls are Transit operations in `ums-object-store`
(`DEC-PF-15`). The OpenBao client is wrapped by a counting decorator (test builds) so the invariant can be
asserted.

| ID | Test | Type | Environment |
|---|---|---|---|
| `ATH-12.1` | Four-hour outage, **real wall clock**. Compose with three `api` instances plus `jobs`, `relay`, `scheduler`, `realtime`. OpenBao is stopped for at least 4 h 00 min (never compressed, `PFP-06`). Continuous authenticated traffic from every `api` instance (load per `DEC-PF-14`). **Pass:** zero 401/403 for valid, unrevoked tokens, except Nonce challenges that are followed by a successful automatic retry; zero forced logouts; readiness stays green on running instances; revocations issued during the outage are enforced within 5 s on all instances; zero database authentication failures although connections recycle (30 min max lifetime, SAD §13.3) using in-memory credentials; zero OpenBao calls on request paths (counter) | Compose (long) | Per `DEC-PF-14` |
| `ATH-12.2` | Token signing continuity: throughout `ATH-12.1` the issuance harness signs new access tokens with `TokenSigner` at a fixed interval; every token verifies on all three `api` instances | Compose (long) | Inside `ATH-12.1` |
| `ATH-12.3` | Refresh continuity (platform part): throughout `ATH-12.1` the refresh harness performs refresh cycles (read state from the fixture store in PostgreSQL, sign a new access token, check revocation); zero failures; zero OpenBao calls | Compose (long) | Inside `ATH-12.1` |
| `ATH-12.4` | Delivery continuity (platform part): throughout `ATH-12.1` the test write route performs idempotent writes; each produced `event_id` reaches the consumer exactly once (`G1`, `G2`); idempotent replays return identical responses | Compose (long) | Inside `ATH-12.1` |
| `ATH-12.5` | Nonce continuity: Nonce windows roll over with no OpenBao dependency (`Y-10`). Unit level with an injected clock across window boundaries and a 24 h derivation boundary; at Compose level, the ~48 natural 5-minute rollovers inside `ATH-12.1` produce no failure other than `DEC-PF-06`-conformant challenge-and-retry | Unit + Compose | `T14` + inside `ATH-12.1` |
| `ATH-12.6` | No rotation during outage: a rotation attempted while OpenBao is down is deferred, never partially applied; current and previous keys keep verifying; a metric/alert is raised | Integration | Testcontainers |
| `ATH-12.7` | No new instance start during outage: a fourth `api` instance started mid-outage fails fast with a non-zero exit (or never becomes ready), and existing instances are unaffected (extends `CFG-04`) | Compose | Inside `ATH-12.1` |
| `ATH-12.8` | Realtime continuity: tickets signed with the in-memory `TicketSigner` are accepted by the gateway during the outage; single-use is still enforced | Integration | Testcontainers |
| `ATH-12.9` | Recovery. OpenBao restarted and unsealed with 3 of 5 shares (SAD §15.4). **Pass:** a new `api` instance starts and loads the same key set (kids equal) as running instances; tokens signed during the outage verify on the new instance; revocations and `jti` entries recorded during the outage stay enforced (no replay across the boundary); no secret material was written to disk or logs during the outage (canary search of container filesystems and log streams); a deferred rotation is not applied twice; after recovery, key-set replacement through `VerificationKeys::replace` reaches all instances (trigger per `DEC-PF-11`; the test calls the API directly until then) | Compose | After `ATH-12.1` |
| `ATH-12.10` | Object operations during outage: behaviour per `DEC-PF-15` (`OBJ-07`); authentication and session paths unaffected | Integration | Testcontainers |

**Evidence.** `ATH-12.1..ATH-12.4` produce a single evidence record that includes the start and end UTC
timestamps showing duration ≥ 4 h, the OpenBao container stop/start events, and SHA-256 hashes of the
archived logs (§13.1).

---

## 6. Database in PF

### 6.1 Migrations and ownership

All new migrations are expand-only and named per the pattern Phase 0 adopted in `DB-02`:
`V<yyyymmddHHMM>__<expand|contract>_<name>.sql` (double underscore; see `CF-12`: SAD §10.2 shows a single
underscore, §10.6 a double one; Phase 0's choice is kept). Folders under `db/migrations/` are per owner:
`_platform/`, `tenancy/`, and one per module. Today only `_platform/` and `tenancy/` exist.

**Ownership rule.** Exactly one task owns each table or SQL function. Only the owning task creates it. Other
tasks consume it and never redefine it. Later changes are new expand migrations owned by the same
workstream. This resolved the v1.0 conflict, where `PF-T08` needed `kernel.leader_lease` while `PF-T16` owned
all Kernel migrations.

#### 6.1.1 Already migrated by Phase 0 (do not recreate)

PF consumes these. A task that "needs" one of them writes Rust code and tests only. If a test shows a defect,
the fix is a **new** expand migration owned by the task named in the last column.

| Migration | Objects present | PF task that tests/consumes |
|---|---|---|
| `_platform/V202612061010` | Schemas (incl. `platform`, `audit`, `messaging`, `kernel`, `identity`, `tenancy` and the module schemas), base grants | `PF-T06`, `PF-T08` |
| `_platform/V202612061020` | `audit.audit_entry` (partitioned), `audit.append`, `audit.canonical`, `audit.canonical_entry`, `audit.chain_pending`, `audit.verify_chain`, `audit.ensure_month_partition` | `PF-T11` |
| `_platform/V202612061030` | `messaging.event_log` (partitioned), `event_dedup`, `log_counter`, `subscription`, `writer_lease`; functions `acquire_lease`, `renew_lease`, `release_lease`, `current_epoch`, `relay_batch`, `read_subscribed`, `subscribe`, `max_log_seq`, `outbox_unpublished_age`, `ensure_month_partition` | `PF-T12`, `PF-T13` |
| `_platform/V202612061040` | `kernel.outbox`, `kernel.aggregate_sequence`, `kernel.job_schedule`; functions `next_aggregate_seq`, `outbox_fetch`, `outbox_ack`, `schedule_job`, `cancel_job`, `publish_due_jobs` | `PF-T12`, `PF-T16` |
| `_platform/V202612061050`, `V202612061100` | Audit mutation/truncate guards, partition guards | `PF-T11` (`AUD-02`, `AUD-08`, `AUD-09`) |
| `tenancy/V202612061035` | `tenancy.tenant` (technical registry, `DEC-05`); asserts the registry is empty after migration | `PF-T16` |
| `db/bootstrap/0001_roles.sql` | Roles including `app_relay`, `app_audit_chainer`, `ops_operator`, per-module `owner_*`/`app_*` | all |
| `db/hardening/0001`, `0002` | Audit event-trigger hardening and guard repair (non-chain scripts) | `PF-T11` |
| `db/seeds/dev/V202612061000` | Two development tenants (outside the migration chain) | `PF-T02` |

#### 6.1.2 Created by PF (ownership)

| Folder | Object | Owner task | Consumers | Notes |
|---|---|---|---|---|
| `kernel/` | `kernel.leader_lease` + lease SQL functions | `PF-T08` | `PF-T11` (`DEC-PF-12`), `PF-T16` | Created by `T08` because the lease library (`DB-T14`) needs it. **Not present today** |
| `kernel/` | `idempotency_key` (per `DEC-PF-05` (a): one per schema; Kernel copy first) | `PF-T10` | `PF-T16`, `PF-T17` | Generated from the idempotency template. **Not present today** |
| `kernel/` | `inbox`, `consumer_offset`, `dead_letter` + `dlq_*()` functions (+ `ops_operator` grants) | `PF-T13` | `PF-T16` | Generated from the consumer template. **Not present today** |
| `_platform/` | Retention/purge SQL needed by `purge_retention` (only if the existing functions cannot express it) | `PF-T12` | `PF-T16` | Check first against §6.1.1; create only what is missing |
| `_platform/` or `kernel/` | Any missing partition pre-creation wrapper | `PF-T11` (audit), `PF-T12` (event_log) | `PF-T16` | `ensure_month_partition` already exists for both; create nothing if it is sufficient |
| `kernel/` | `kernel.ensure_job_schedule` (insert-if-absent maintenance schedule registration) | `PF-T16` | `PF-T19` | Added by owner decision 2027-01-01 (`DEC-PF-22`, `docs/where_we_are/others/decisions/pf-t16-ensure-job-schedule-ownership-2027-01-01.md`); created in `PF-T16` (`KRN-09`) |
| `identity/` | `token_revocation`, `dpop_jti_used`, `signing_key_ref` | `PF-T14` | `PF-T17`, `PF-T19`, `PF-T20` | Per `DEC-PF-03` working value (a); requires `AD-01`. Under (b) these become fixtures and no migration is created. **No `identity/` folder exists today** |
| Test fixtures | `fx_m01..fx_m16` for `E-06`; refresh fixture store for `ATH-12.3` | `PF-T13` / `PF-T14` | — | Created inside `ums-test-kit` only; never in `db/migrations` |

`kernel.job_schedule` is **no longer** created by `PF-T16` (v1.1 said it was): it is already migrated
(§6.1.1). `PF-T16` owns the scheduling code, the lease consumer, the `kernel.ensure_job_schedule`
helper (owner decision 2027-01-01, `DEC-PF-22`) and the corrective expand migrations for the migrated
objects it consumes, following the §6.1.1 defect-fix rule. If `ADR-0001` (timer recurrence)
changes behaviour, the change is a new expand migration owned by `PF-T16`.

**Ordering.** Owner tasks merge in dependency order (§9.3): `T08 → T10 → T12 → T13 → T14 → T16`.
`xtask migrate` (ADR-38) rejects duplicated timestamps and insertions between applied migrations, so a
migration's timestamp is regenerated when its branch is rebased, before merge.

**Templates.** The current `xtask new-module` writes the crate pair, an empty `db/migrations/<module>/`
folder and a printed migration *skeleton*; it does not yet have template fragments for idempotency, outbox
or consumers. `PF-T10`, `PF-T12` and `PF-T13` own those SQL template fragments under the `new-module`
template set, each with its own tests. `PF-T19` owns the generator that assembles the seven server-side
templates (SAD §10.9) into a module skeleton (`SRV-08`). Today the generator refuses any name outside the
sixteen modules; a fixture directory is needed for `SRV-08` (see §5.15).

### 6.2 Mandatory rules for every new SQL file

- `REVOKE ALL ... FROM PUBLIC`; no `BYPASSRLS`; `ENABLE` plus `FORCE` RLS on every table; every index starts
  with `tenant_id` (SAD §12.2–12.3).
- Every `SECURITY DEFINER` function pins `search_path` per **`DEC-13`**: `{schema}, public, pg_temp`, with
  `EXECUTE` revoked from `PUBLIC`. The accepted spelling and the single recorded exception
  (`messaging.outbox_unpublished_age` = `public, pg_temp`) live in `server/xtask/sql-policy.toml` and are
  enforced by `check-sql` (exit 43). SAD §12.2 text (`pg_catalog, {schema}`) is not amended (`CF-06`,
  `CF-PF-13`). `DEC-13` is approved, so `STOP-B` no longer applies to new `SECURITY DEFINER` functions.
- `CONNECTION LIMIT` per role equals `pool_size` in SAD §13.4. Any change goes through `check-pools`
  (exit 42): `Σpool_size = 69`, `ΣClients = 101`, `max_connections = 100`.
- Every migration in a schema reapplies `GRANT`/`REVOKE` for its role (SAD §12.9).

### 6.3 Database tests

| ID | Test |
|---|---|
| `DBM-01` | The full chain applies to an empty database without error |
| `DBM-02` | Stage 6 (**corrected in v1.2**): Phase 0 recorded that the chain is a rebuild, not a delta, and does **not** apply to the R0 snapshot (`CF-08`, `AD-09`); `db/tests/stage6-compat.sh` asserts that recorded result. For PF the test is: the new PF migrations apply on top of the current chain without error, **and** the stage 6 script still reproduces the recorded outcome. A delta-compatibility claim against R0 is not made |
| `DBM-03` | `check-sql` is green on all new files; a violating fixture per rule fails |
| `DBM-04` | Each new table has a positive and a negative RLS test (generated from the template) |
| `DBM-05` | No seed data in `db/migrations` (inherited grep check; `tenancy` migration also asserts the registry is empty) |
| `DBM-06` | Each table and function created by PF (§6.1.2) is created by exactly one migration file in the chain, **and** none of the §6.1.1 objects is re-created (automated scan of `CREATE TABLE` / `CREATE [OR REPLACE] FUNCTION` identifiers). Note that `CREATE OR REPLACE FUNCTION` in a later file for an object owned elsewhere is a violation unless it is a documented expand change by the owning task |

---

## 7. TDD Strategy

### 7.1 Test pyramid and locations (SAD §22.1, §10.1)

| Level | Location | Tool | Runs |
|---|---|---|---|
| Unit | Next to code (`#[cfg(test)]`) | nextest | Every PR (stage 3) |
| Property | Inside the crate | `proptest` | Every PR (stage 3) |
| Compile-fail | `crate/tests/ui/` | `trybuild` (candidate) | Every PR (stage 3) |
| Vectors | `server/tests/vectors/` | Runner (`cargo xtask vectors`) | Every PR (stage 4) |
| Integration and DB | `crate/tests/`, `server/tests/integration/` | Testcontainers via `ums-test-kit` | Every PR (stage 5) |
| Events | `server/tests/events/` | Testcontainers and processes | Every PR; `E-06` nightly |
| Security | `server/tests/security/` | Testcontainers | Every PR |
| Resilience | `tests/resilience/` | Compose | Nightly / manual |
| Long resilience (`S-07`) | `tests/resilience/s07/` | Compose | Per `DEC-PF-14` |
| Negative gates | Fixtures per gate (`ENF-01`) | xtask / `tools/dev/prove_gates.py` | Every PR (stage 2) |

v1.0 placed compile-fail in stage 2. It belongs in stage 3, because it is a test. Stage 2 keeps the boundary
gates and their negative fixtures (SAD §23.1). Today `server/tests` is a manifest-only crate and the nextest
config (`server/.config/nextest.toml`) has only the `default` profile; `PF-T02` adds profiles `ci` and `nightly`.

### 7.2 `ums-test-kit` (built first, `PF-T02`)

- Containers: PostgreSQL (version pinned per `DEC-07`), PgBouncer with `[users]` configured per `SP-01`, Valkey,
  OpenBao (real sealed mode, not dev mode, so `S-07` is meaningful), S3 (SeaweedFS per `DEC-PF-09`), and an OTLP collector.
  All images pinned by digest (SAD §15.7).
- `TestDb::fresh()`: a new database per test, with the chain applied through the shared migrate library and
  real roles.
- `Tenants::aa_bb()`, and `TestIssuer` signing valid or malformed ES256 tokens and DPoP proofs.
- An injected clock (`Clock` trait), so time-based tests never sleep.
- Failpoints for `E-01`, `E-02`, `E-07` per `DEC-PF-13`, enabled in test builds only.
- A counting decorator around the OpenBao client (§5.16 invariant).
- The fixture refresh store and the test write route used by `ATH-12.3`/`12.4`.
- Rule: `ums-test-kit` is a dev-dependency only, enforced by `check-arch` (SAD §10.3).

### 7.3 Red → Green → Refactor, proven in Git

1. **Red commit:** `test(<task>): red — <what>`. The test fails. The PR description includes the failure
   output, which shows the cause is the missing behaviour and not an accidental compile error.
2. **Green commit:** `feat(<task>): <what> green` with the minimum code needed to pass.
3. **Refactor commit (optional):** `refactor(<task>): ...`, everything still green.
4. **CI check** (`PF-T21`, stage 2): each new production source file (`src/**/*.rs`, excluding generated files
   listed in `.gitattributes` as `linguist-generated`) must be preceded in the PR's commit history by a commit
   adding a test with a `trace:` tag for the same task. Violations fail stage 2. Exemptions (Cargo manifests,
   configuration, documentation) are listed in the check's configuration and reviewed.
5. Migrations follow the same rule: the `DBM-04` RLS test (red) precedes the migration file.

> Placeholders `<task>` / `<what>` replace text lost in v1.1; the exact commit-message grammar is a
> convention to confirm at `PF-T21` (`[TBC]`).

### 7.4 Oracle parity method

1. **Extraction** (`PF-T01`): inventory every test in `legacy/ts-kernel/tests` for `K-03..K-12`, with its ID
   (`K0x-Tyy`) and Given/When/Then, in `parity-matrix.md`.
2. **Classification:** each row gets one status.

| Status | Meaning | Condition |
|---|---|---|
| `EQ` | Equivalent behaviour | A named, linked Rust test that is green |
| `DIFF-D` | Intentional difference | A named decision (`DEC`, `ADR`, or SAD text) |
| `N/A` | Not applicable | Written reason (e.g. sample, NestJS, Express) |
| `GAP` | Not covered | Blocks exit |

3. **Untested legacy behaviour:** legacy code is read; discovered behaviour is added as a new row and classified.
4. **Dual SQL verification:** where both sides use the same SQL functions (messaging, audit), boundary
   scenarios run on the new schema with the legacy runner if possible without modifying `legacy/`.
   Otherwise `EQ` via the Rust test is sufficient.
5. **Approval:** the parity report is signed (`PF-T25`) before deletion (`PF-T26`).

### 7.5 Non-deterministic test policy

- Each concurrency test (`DB-T02`, `DB-T14`, `IDM-03`, `MSG-E03`, `MSG-E04`, `MSG-E08`, `KRN-01`, `AUD-05`)
  runs N = 20 consecutive times in nightly (`EC-03` working value).
- A test that fails even once is quarantined with a diagnosis ticket. Its linked exit criterion stays unmet
  until the root cause is found. Fixing by longer timeouts or retries is prohibited (`R-01`).
- Temporary diagnostic edits to test files are reverted before commit, verified with `git diff`
  (Migration §0.2).

### 7.6 Traceability tags

```rust
#[test] // trace: PF-T13, E-08, K-09, SAD-17.4
fn msg_e08_two_replicas_single_effect() { /* ... */ }
```

`check-trace` (`DOC-05`) must be **extended** to read `PF-Txx`, `K-xx` and SAD IDs. Today it verifies only
the SAD §0.8 status matrix (§0.7). The extension produces the PF section of `R-TM` and the test manifest
(`pf-test-manifest.json`: test ID → crate/test path → CI stage or schedule) used by `XC-PF-03`. Owner of the
extension: `PF-T21`. This gap is recorded in §0.7 and in the reconciliation record; it is not a new conflict identifier.

---

## 8. Mapping of SAD Named Tests to PF

| SAD test | Status in PF | PF tests | Remaining for later |
|---|---|---|---|
| `E-01..E-04`, `E-07..E-09`, `E-11` | Full, local | `MSG-E01..E04`, `E07..E09`, `E11` | Re-run on staging (`G-EVT`, P7) |
| `E-05` | Pilot variant (PostgreSQL restart) | `MSG-E05` | Real Patroni failover (P7) |
| `E-06` | Local on Compose with 16 test schemas | `MSG-E06` | 16 real modules on staging |
| `E-10` | Compose | `MSG-E10` | Staging |
| `S-01` | Platform part | `ATH-09` | Staging |
| `S-02` | Structure only (`PID-03`, `DB-T04`); the new authenticated-path template registers routes into the `S-02` matrix | — | Full matrix with business endpoints (P1+) |
| `S-03` | Full at platform level | `ATH-03` | Staging |
| `S-04` | Out of PF (requires Identity refresh rotation) | — | P1 |
| `S-05` | Rate limit only (`CCH-04`, `CCH-05`); portal lockout out of PF | — | P1/P4 |
| `S-06` | Full at gateway level | `RT-02`, `RT-05` | Staging (proctor tickets, P4) |
| `S-07` | Platform part: verification, signing, refresh and delivery platform dependencies, no start/rotation, recovery, 4 h real duration | `ATH-12.1..ATH-12.10` | Real refresh (P1), real delivery (P4), staging (P7) |
| `S-08` | Platform part | `ATH-10` | Staging |
| `S-09` | Full at platform level (depends on `DEC-13`, approved); see `CF-15` | `KRN-07`, `PRB-02` | Staging |
| `S-10` | Out of PF (`SP-04` only) | — | P1 |
| `S-11` | Full in stage 9; see `CF-15` | `IMG-03`, `IMG-04` | Staging |

> Fix applied in v1.2: the `S-02` row previously cited the "`S-02` matrix" without saying that no business
> endpoint exists in PF; the row now states that explicitly.

---

## 9. Execution Plan (EP-PF)

> Nothing in §9 may start before `SIG-EP-PF` and entry conditions `EN-01..EN-07` (§2.1). All are met:
> `SIG-EP-PF` was signed 2026-12-19 and all entry conditions are recorded met (§2.1, Approval).

### 9.1 Workstreams

Workstreams organise execution only. They do not change the phase structure or the scope. Owners are roles;
named people are assigned at `SIG-EP-PF` `[TBC]`.

| WS | Name | Tasks | Accountable role | Primary deliverables |
|---|---|---|---|---|
| `WS-1` | Core Infrastructure | T00, T01, T02, T03, T04, T05, T23 | Platform lead | Entry report, parity matrix, test-kit, layer 1–2 crates, server spikes |
| `WS-2` | Database & Transaction Safety | T06, T07, T08, T10 | Database lead | `ums-db`, P-05 guard, leases, `ums-idempotency`, `kernel.leader_lease`, `kernel.idempotency_key` |
| `WS-3` | Messaging & Audit | T11, T12, T13 | Messaging lead | `ums-audit`, `ums-messaging`, E-tests, Kernel inbox/offset/DLQ migrations |
| `WS-4` | Security & Authentication | T14, T15 (+ owns the `S-07` suite executed in T20) | Security lead | `ums-authn`, `ums-object-store`, identity security tables, `S-07` specification |
| `WS-5` | Runtime & Realtime | T09, T16, T17, T18, T19 | Runtime lead | `ums-cache`, Kernel timers, middleware, `ums-realtime`, composition root, generator |
| `WS-6` | Integration & Supply Chain | T20, T21, T22, T24, T25, T26, T27 | Integration lead | Compose and resilience, CI, stage 9, mobile spikes, parity sign-off, legacy deletion, exit report |

### 9.2 Internal milestones

| Milestone | Name | Tasks | Gate to start |
|---|---|---|---|
| `PF-M0` | Entry and preparation | T00, T23 (`SP-01` first), T01, T02 | `EN-01..EN-07` |
| `PF-M1` | Layer 1 | T03 | T02 |
| `PF-M2` | Layer 2 | T04, T05 | T03 |
| `PF-M3` | Layer 3 | T06, T07, T08, T09, T15 | Per-task dependencies in §9.3 |
| `PF-M4` | Layer 4 | T10, T11, T12, T13, T14 | Per-task dependencies |
| `PF-M5` | Layer 5 and composition | T16, T17, T18, T19 | Per-task dependencies |
| `PF-M6` | Environment and resilience | T20 | T19 |
| `PF-M7` | CI and stage 9 | T21 (incremental from M1), T22 | T19 for T22 |
| `PF-M8` | Mobile spikes (parallel) | T24 | T00 (`SP-03` also needs T04) |
| `PF-M9` | Parity, deletion, exit | T25, T26, T27 | §9.3 |

Milestones are a reporting grouping. A task may start as soon as its §9.3 dependencies are met.

### 9.3 Dependency table

"Blocking decisions" lists only decisions that are **still open or on a working value** at 2026-12-17 as
the primary entry; decisions approved by Phase 0 are shown in *italics* for traceability and no longer block
(`DEC-08`, `DEC-09`, `DEC-12`, `DEC-13`). `DEC-11` is carried and keeps a working value. PF decisions
`DEC-PF-01..16` were approved on 2026-12-18/19 and no longer block; they are kept in the rows for traceability.

| Task | Depends on (tasks) | Blocking decisions | WS |
|---|---|---|---|
| T00 | `EN-01..EN-07` | — | 1 |
| T01 | T00 | — | 1 |
| T23 | T00 | — | 1 |
| T02 | T00; T23 `SP-01` result (or the Phase 0 evidence closing `SP-01`, which exists: PASS) | *`DEC-PF-09` (approved)*, `DEC-PF-13` (failpoint part only) | 1 |
| T03 | T02 | `DEC-PF-10` (`OBS-03` only) | 1 |
| T04 | T03 | `DEC-PF-01` | 1 |
| T05 | T03 to start; T04 (`hmac_sha256_verify`) to finish | *`DEC-08` (approved)* | 1 |
| T06 | T03 | — | 2 |
| T07 | T06 | *`DEC-12` (approved)* | 2 |
| T08 | T06, T07 | *`DEC-13` (approved)* | 2 |
| T09 | T03 | *`DEC-PF-02` (approved)* | 5 |
| T15 | T03, T04, T07 | *`DEC-PF-07`, `DEC-PF-09`, `DEC-PF-15` (approved)* (`OBJ-07`) | 4 |
| T10 | T08 | `DEC-11` (carried; working value 24 h), `DEC-PF-05` | 2 |
| T11 | T08; T15 (`AUD-07` only) | `DEC-PF-12` (`AUD-05`) | 3 |
| T12 | T08; T09 (`relay:wake` only) | `DEC-PF-13`; see `CF-PF-11` for the Envelope/aggregate fields | 3 |
| T13 | T12 | `DEC-PF-04`, `DEC-PF-13` | 3 |
| T14 | T03, T04, T08, T09 | `DEC-PF-01`, `DEC-PF-03`, `DEC-PF-06` (`ATH-06`), `DEC-PF-11` (`ATH-07` trigger) | 4 |
| T16 | T08, T10, T11 (`AUD-09` function), T12, T13 (jobs runner for `KRN-09`), T14 (`ATH-13` function) | `ADR-0001` (timer recurrence; working value: current behaviour) | 5 |
| T17 | T03, T05, T09, T10, T14 | `DEC-PF-16` | 5 |
| T18 | T03, T04, T09 | `DEC-PF-01` | 5 |
| T19 | T06–T18 | — | 5 |
| T20 | T19 | `DEC-PF-14` | 6 |
| T21 | Incremental: stage additions follow each milestone; Red-first check from M1 | `DEC-PF-14` (schedule) | 6 |
| T22 | T19 | `DEC-PF-08` | 6 |
| T24 | T00; `SP-03` also T04 | `SAD-OI-08` (`SP-04` category C) | 6 |
| T25 | T01, T03, T05, T08, T10–T14, T16, T17, T20 | — | 6 |
| T26 | T25 signed | — | 6 |
| T27 | All tasks | — | 6 |

Cycles removed in v1.1 (kept for history): `T08 ↔ T16` (leader-lease migration now owned by T08);
`T10 ↔ T16` (T10 builds `purge_expired`, T16 schedules it); `T02 → T23` (`SP-01` now precedes T02 inside M0);
`MSG-E04 → T19` (a harness binary is used in T12).

### 9.4 Critical path and parallelism

**Critical path:** T00 → T23 (`SP-01`) → T02 → T03 → T06 → T07 → T08 → T12 → T13 → T16 → T19 → T20 (includes
the ≥ 4 h `S-07` run) → T25 → T26 → T27.

**Parallel work:** T01 with T23/T02. T04 and T05 with T06/T07. T09 from T03. T15 after T07. T10, T11 and T14
after T08, alongside T12/T13. T18 after T04 and T09. T22 after T19, alongside T20. T24 from T00.

---

### 9.5 Task cards

**Card format:** Goal · WS / Owner · Depends on · Blocking decisions · Deliverables · Red-first · Steps ·
Done when · Evidence · Size. Every card also satisfies the Definition of Done (Appendix B). "Evidence" always
means records in the §13.1 format. Sizes: S / M / L.

**Path convention used by cards** (`CF-PF-01`, resolved in v1.2): PF reports live under
`docs/where_we_are/others/engineering_records/phase-pf/`; ADR files under
`docs/where_we_are/others/decisions/adr/`; spike reports under
`docs/where_we_are/others/engineering_records/spikes/`. These are the locations the repository actually
uses today (§0.7). Where a card says "decisions log" it means the existing
`docs/where_we_are/others/decisions/phase0-decisions-log.md` **or** a PF successor file whose name is `[TBC]`
at `PF-T00`.

#### PF-T00 — Baseline verification and entry (S)

- **Goal:** prove the Phase 0 baseline (§3) on a fresh clone and record `EN-01..EN-07`.
- **WS / Owner:** WS-1 / Platform lead.
- **Depends on:** `EN-01..EN-07` (all met 2026-12-19, §2.1).
- **Deliverables:** `pf-entry-report.md` under the PF records path; decisions-log entries for every §2.2 and
  §2.3 item; ADR files for the PF decisions at their allocated numbers (ADR-39..ADR-52), all with status
  Approved (no PF decision remains open; `DEC-PF-02` and `DEC-PF-09` were approved on 2026-12-19).
- **Red-first:** not applicable (verification task).
- **Steps:** (1) fresh clone; (2) run every §3 command and store its output; (3) record decision statuses;
  (4) open the ADR files once numbers are allocated.
- **Done when:** every §3 item has a command, an output and an evidence record; `EN-01..EN-07` are all met,
  otherwise `STOP-A`.

#### PF-T01 — Parity matrix extraction (M)

- **Goal:** inventory all `K-03..K-12` behaviour before any Rust code.
- **WS / Owner:** WS-1 / Platform lead.
- **Depends on:** T00.
- **Deliverables:** `parity-matrix.md` (columns: Legacy-ID | K | Given/When/Then | Source (file:line) | Rust-Test-ID | Status | Decision); count script and its output.
- **Steps:** (1) list `legacy/ts-kernel/tests/{unit,integration}` files for `K-03..K-12`; (2) one row per
  `it(...)`; (3) read consumer, relay, idempotency and timer code to extract untested behaviour, including the
  actual backoff schedule (feeds `DEC-PF-04`), `DEFAULT_TTL_HOURS`, and the legacy Envelope fields; (4) pre-tag
  known differences `D-01..D-08` (§11) as `DIFF-D`; (5) no file under `legacy/` is modified.
- **Done when:** every legacy `K-03..K-12` test has a row; the row count equals the automated `it` count.

#### PF-T02 — `ums-test-kit`, seeds, test infrastructure (M)

- **Goal:** everything in §7.2.
- **WS / Owner:** WS-1 / Platform lead.
- **Depends on:** T00, T23 (`SP-01`; recorded PASS in Phase 0).
- **Blocking decisions:** none (`DEC-PF-09` approved 2026-12-19: SeaweedFS; `DEC-PF-13` approved).
- **Deliverables:** `server/crates/platform/test-kit/`; `server/tests/{integration,events,security,vectors}/`;
  `db/seeds/dev/` (exists: two tenants; extend only with test users/keys if needed);
  `server/.config/nextest.toml` profiles `ci` and `nightly` (file exists with `default` only); shared migrate
  library extracted from `xtask` into an internal crate used by both `xtask` and `ums-server`.
- **Red-first:**
  - `TK-01` `TestDb::fresh()` returns a database with the chain checksum applied.
  - `TK-02` connecting as `app_kernel` through PgBouncer succeeds; a nonexistent role fails.
  - `TK-03` sealed OpenBao unseals with 3 of 5 shares inside the container (SAD §15.4).
  - `TK-04` `TestIssuer` tokens verify with the independent JOSE reference (`DEC-PF-01`).
  - `TK-05` the injected clock advances without sleep.
  - `TK-06` the OpenBao counting decorator records calls.
- **Done when:** `TK-01..TK-06` green; container images pinned by digest; test-environment boot time recorded
  as a reference only, not a criterion.

#### PF-T03 — `ums-problem`, `ums-config`, `ums-observability` (M)

- **WS / Owner:** WS-1 / Platform lead. **Depends on:** T02. **Blocking:** `DEC-PF-10` (`OBS-03` only).
- **Red-first:** `PRB-01..05`, `CFG-01..10`, `OBS-01..04`.
- **Steps:** (1) `ErrorCode` constants generator from `error-codes.json` inside `xtask gen`, with a snapshot
  check; (2) `Secret<T>` per the §5.2 zeroization rules; `secret-handling.md` inventory; `CFG-10` allowlist
  check; (3) `SecretSource` with an OpenBao adapter (KV and Transit); (4) JSON tracing, OTLP exporter,
  `/metrics` (names per `DEC-PF-10`).
- **Done when:** all tests green; `check-arch` confirms these three crates depend on no higher crate; the
  zeroization review checklist (Appendix B item 9) is signed in the PR.

#### PF-T04 — `ums-crypto` (M)

- **WS / Owner:** WS-1 / Security lead (review). **Depends on:** T03. **Blocking:** `DEC-PF-01`.
- **Red-first:** `CRY-01..05`, `CRY-07` (`CRY-06` with T24/`SP-03`).
- **Steps:** (1) generate `cbor-deterministic/` and `cose-sign1/` vectors from the independent reference;
  update `contracts/test-vectors/README.md` (both families are declared, not implemented today; `cose-sign1`
  is marked blocked by `SP-03`); (2) implement with `ciborium` and `coset` (SAD §3.4, `[P]`); (3) AES-256-GCM,
  HKDF, HMAC (including constant-time verify) with reviewed libraries and `zeroize`.
- **Done when:** exact vector match in stage 4; `proptest` passes with default settings.

#### PF-T05 — `ums-public-id` and K-06 vectors in Rust (S)

- **WS / Owner:** WS-1 / Platform lead. **Depends on:** T03 (start), T04 (finish).
  **Blocking:** none (`DEC-08` approved: `hmac8`).
- **Red-first:** `PID-01..05`; `money/`, `time/`, `bigint/` vectors on Rust types (`rust_decimal`, `i64` as
  string, `timestamptz` UTC with microsecond precision, SAD §6.5).
- **Steps:** implement; connect the existing Phase 0 vector runner (`cargo xtask vectors`) to the real types
  instead of its stub.
- **Done when:** all K-06 vectors match in Rust; TypeScript money/time matching (from Phase 0) still green;
  Dart per `SP-03` (`XC-PF-05`).

#### PF-T06 — `ums-db` part A: pools and timeouts (M)

- **WS / Owner:** WS-2 / Database lead. **Depends on:** T03.
- **Red-first:** `DB-T11`, `DB-T12`, `DB-T16`, `DB-T17`.
- **Steps:** (1) read `pools/{role}.toml` (exist today for `api`, `jobs`, `relay`, `scheduler`; none for
  `realtime`, `migrate`, see §5.15); (2) `ModulePool` with a `pub(crate)` `PgPool`; (3) `TxProfile` applying
  SAD §13.3; (4) per-module borrow-time metric.
- **Done when:** tests green through PgBouncer; `check-pools` green.

#### PF-T07 — P-05 guard and DR-A6/A7 at runtime (S)

- **WS / Owner:** WS-2 / Database lead. **Depends on:** T06. **Blocking:** none (`DEC-12` approved: static
  gate `check-runtime`, exit 53).
- **Red-first:** `DB-T08`, `DB-T09`, `DB-T10`.
- **Steps:** task-local flag via `tokio::task_local!`; `assert_outside_tx` (panic in test, metric and alert in
  production via configuration); negative fixtures in `ENF-01` (`tools/dev/prove_gates.py`).
- **Done when:** all three green; the violating fixture fails for the expected reason.

#### PF-T08 — `ums-db` part B: `tenant_tx()`, leases, locks (L)

- **WS / Owner:** WS-2 / Database lead. **Depends on:** T06, T07. **Blocking:** none (`DEC-13` approved).
- **Deliverables:** `tenant_tx`; lease module; migration creating `kernel.leader_lease` and its lease
  functions (§6.1.2 owner).
- **Red-first:** `DB-T01..T07`, `DB-T13`, `DB-T14`, `DB-T15`, `DBM-04` for `kernel.leader_lease`. `DB-T02` first.
- **Steps:** (1) `tenant_tx` with `set_config(...,true)` ×3 and local timeouts; (2) rollback on error, panic,
  cancellation; (3) `kernel.leader_lease` migration plus `lease::{acquire,renew,release}`; (4) transaction-level
  lock helpers only.
- **Done when:** all tests green; concurrency tests 20/20; `K-04` parity rows are all `EQ` or `DIFF-D`; `DBM-06`
  shows `kernel.leader_lease` created once.

#### PF-T09 — `ums-cache` (M)

- **WS / Owner:** WS-5 / Runtime lead. **Depends on:** T03. **Blocking:** none (`DEC-PF-02` approved 2026-12-19: `redis` 1.8.x).
- **Red-first:** `CCH-01..07`, `CCH-09` (`CCH-08` in T20).
- **Steps:** adapter; LRU with injected clock; `RateLimiter` with per-tenant configuration and SAD §11.2
  defaults (`NFR-SCL-002`); revocation pulse.
- **Done when:** tests green; no code treats Valkey as a source of truth (every failed `get` has a fallback
  path, confirmed by review and `CCH-03`).

#### PF-T10 — `ums-idempotency` (M)

- **WS / Owner:** WS-2 / Database lead. **Depends on:** T08.
  **Blocking:** `DEC-11` (carried; working value 24 h), `DEC-PF-05`.
- **Deliverables:** crate; idempotency SQL template fragment; `kernel.idempotency_key` migration (§6.1.2
  owner); `purge_expired`.
- **Red-first:** `IDM-01..06` (`IDM-07` is wired in T17), `DBM-04` for the new table.
- **Steps:** template; apply it to `kernel` and a test schema; `claim` / `complete`; `purge_expired` (called
  directly in tests; scheduled in T16).
- **Done when:** tests green; `IDM-03` 20/20; `K-10` parity rows closed.

#### PF-T11 — `ums-audit` (M)

- **WS / Owner:** WS-3 / Messaging lead. **Depends on:** T08; T15 for `AUD-07`. **Blocking:** `DEC-PF-12` (`AUD-05`).
- **Red-first:** `AUD-01..09`.
- **Steps:** Rust `append` over the **existing** `audit.append`; `Chainer` with lease per `DEC-PF-12` and a 2 s
  loop (wired into the scheduler in T19); `verify_chain` as a library function over the existing SQL;
  `Anchorer` through `ObjectStore` (after T15). The partition function exists
  (`audit.ensure_month_partition`); T11 adds a scheduler-callable wrapper only if `AUD-09` shows it is needed.
- **Done when:** tests green; `K-07` parity rows closed; `ISSUE-005` classified and tested per `BAS-05`.

#### PF-T12 — `ums-messaging` part A: Outbox, Envelope, Relay (L)

- **WS / Owner:** WS-3 / Messaging lead. **Depends on:** T08; T09 (`relay:wake`).
  **Blocking:** `DEC-PF-13`; resolution of `CF-PF-11` (Envelope vs per-aggregate ordering fields) before the
  Envelope types are generated.
- **Deliverables:** Envelope types generated from `envelope.schema.json` (`CON-04`); outbox SQL template
  fragment; Rust `outbox_write`; `Relay`; `relay-harness` test binary; `purge_retention`; any **missing**
  `_platform` retention SQL (§6.1.2). **Not deliverables:** `kernel.outbox`, `outbox_fetch`, `outbox_ack`,
  `relay_batch`, lease functions, `event_log` partition function (all already migrated, §6.1.1).
- **Red-first:** `MSG-T01`, `T02`, `T03`, `T06`, `T07`, `T08`, `T09`; `MSG-E01..E04`.
- **Steps:** (1) generated Envelope types; (2) `outbox_write`; (3) outbox template fragment for module
  schemas; (4) `Relay::run_once` per §5.11.2; (5) failpoints; (6) publish `relay:wake`.
- **Done when:** tests green; `E-03` and `E-04` 20/20; `K-08` parity rows closed.

#### PF-T13 — `ums-messaging` part B: consumers and DLQ (L)

- **WS / Owner:** WS-3 / Messaging lead. **Depends on:** T12. **Blocking:** `DEC-PF-04`, `DEC-PF-13`.
- **Deliverables:** `Consumer`; consumer SQL template fragment (inbox, offset, dead_letter); `inbox`,
  `consumer_offset`, `dead_letter` migrations and `dlq_*()` (§6.1.2 owner); consumer runner library (wired into
  the `jobs` role in T19); `fx_m01..fx_m16` fixtures in test-kit.
- **Red-first:** `MSG-E07`, `E08`, `E09`, `E11`; `MSG-T04`, `T05`.
- **Steps:** (1) `Consumer::poll_once` per §5.11.3; (2) configurable `BackoffPolicy` per `DEC-PF-04`; (3) DLQ
  and `dlq_*` for `ops_operator`; (4) runner with polling and optional `relay:wake`.
- **Done when:** tests green; `E-08` 20/20 (including the deterministic variant); `K-09` parity rows closed
  (including `K09-T04` and `D-01`).

#### PF-T14 — `ums-authn` (L)

- **WS / Owner:** WS-4 / Security lead. **Depends on:** T03, T04, T08, T09.
  **Blocking:** `DEC-PF-01`, `DEC-PF-03`, `DEC-PF-06` (`ATH-06`), `DEC-PF-11` (propagation trigger).
- **Deliverables:** identity security-table migrations per `DEC-PF-03` (§6.1.2 owner; the `identity/`
  migration folder is created here); `SigningKeySource`; `TokenSigner`; `VerificationKeys` with atomic
  `replace`; `NonceIssuer`; `JtiStore` (two levels); `RevocationList`; `PermissionScopeSource` (three levels);
  `authenticate()`; `purge_security_tables`; `S-07` harnesses (issuance, refresh fixture store, test write
  route) in `ums-system-tests` / `ums-test-kit`.
- **Red-first:** `ATH-01..08`, `ATH-11`, `ATH-13`, `ATH-14`, `ATH-12.5` (unit), `ATH-12.6`, `ATH-12.8` (with
  T18), `ATH-12.10` (with T15). `ATH-09`, `ATH-10`, `ATH-12.1..12.4`, `12.7`, `12.9` run in T20.
- **Done when:** tests green; `K-03` parity rows closed; the §5.16 design invariant holds (no OpenBao call
  after startup outside `ums-object-store`, confirmed by the counter and by review).

#### PF-T15 — `ums-object-store` (M)

- **WS / Owner:** WS-4 / Security lead. **Depends on:** T03, T04, T07.
  **Blocking:** none (`DEC-PF-07`, `DEC-PF-09`, `DEC-PF-15` approved).
- **Red-first:** `OBJ-01..05`, `OBJ-07` (`OBJ-06` optional).
- **Steps:** adapter; `KeyWrapper` via Transit; presigned URLs; then connect T11's `Anchorer`.
- **Done when:** tests green; no product name in production code (grep check).

#### PF-T16 — Technical Kernel: timers and maintenance scheduling (M)

- **WS / Owner:** WS-5 / Runtime lead. **Depends on:** T08, T10, T11, T12, T13, T14.
  **Blocking:** `ADR-0001` (working value: current behaviour).
- **Deliverables:** timer leader on `kernel.leader_lease` (consumes T08); `job_due` to the Kernel outbox through
  the existing `kernel.publish_due_jobs` (consumes T12); tenant-list trait over `tenancy.tenant` (`DEC-05`);
  schedules for `IDM-06`, `MSG-T08`, `ATH-13`, `AUD-09`, `MSG-T09`. **Not a deliverable:** the
  `kernel.job_schedule` table (already migrated).
- **Red-first:** `KRN-01`, `KRN-02`, `KRN-03`, `KRN-09`, `KRN-10`.
- **Done when:** tests green; `K-12` parity rows closed; `DBM-06` green (no Kernel object redefined).

#### PF-T17 — Middleware and concurrency quota (M)

- **WS / Owner:** WS-5 / Runtime lead. **Depends on:** T03, T05, T09, T10, T14. **Blocking:** `DEC-PF-16`.
- **Red-first:** `KRN-04..08`, `IDM-07`.
- **Steps:** `tower` layers in the §5.14 order; exam-group classification from configuration; panic capture.
- **Done when:** tests green including `KRN-07` (`DEC-13` is approved; no `STOP-B` path remains for it).

#### PF-T18 — `ums-realtime` (M)

- **WS / Owner:** WS-5 / Runtime lead. **Depends on:** T03, T04, T09. **Blocking:** `DEC-PF-01`.
- **Red-first:** `RT-01..07`.
- **Steps:** `TicketSigner` / `TicketVerifier`; axum WS gateway; `SET NX`; close codes; ping.
- **Done when:** tests green; `RT-06` proves no database.

#### PF-T19 — Composition root, roles, and module generator (M)

- **WS / Owner:** WS-5 / Runtime lead. **Depends on:** T06–T18.
- **Red-first:** `SRV-01..05`, `SRV-07`, `SRV-08`; `MSG-E04` re-run against `ums-server` with
  `UMS_ROLE=relay`; `AUD-05` and `KRN-02` re-run against the `scheduler` role.
- **Steps:** (1) `compose.rs` and `ModuleRegistration`; (2) `roles/*.rs` per §5.15 (the skeleton's exit-78
  placeholders are replaced); (3) readiness and graceful shutdown with zeroization; (4) `migrate` via the
  shared library; (5) `xtask new-module` assembles the seven server-side SAD §10.9 templates (write command,
  event consumer, background task, public interface, role pools file, migration, new authenticated path) from
  the fragments owned by T10/T12/T13.
- **Done when:** tests green; a generated fixture module passes `SRV-08`.

#### PF-T20 — Compose with real dependencies and resilience tests (L)

- **WS / Owner:** WS-6 / Integration lead (the `S-07` suite is specified and reviewed by WS-4).
  **Depends on:** T19. **Blocking:** `DEC-PF-14`.
- **Deliverables:** `deploy/compose/compose.dev.yaml` (**extended**: it has PostgreSQL 17 and PgBouncer 1.23.1
  only today); `deploy/config/{pgbouncer,valkey,openbao,ums-server}/`; `tests/resilience/**` including
  `tests/resilience/s07/`.
- **Red-first:** `CCH-08`, `MSG-E05`, `MSG-E06`, `MSG-E10`, `ATH-09`, `ATH-10`, `ATH-12.1`, `ATH-12.2`,
  `ATH-12.3`, `ATH-12.4`, `ATH-12.5` (Compose part), `ATH-12.7`, `ATH-12.9`.
- **Steps:** (1) Compose with PostgreSQL, PgBouncer, Valkey (with Sentinel where locally feasible), OpenBao
  sealed with Shamir, S3 (SeaweedFS per `DEC-PF-09`), three `api`, `jobs`, `scheduler`, `relay`, `realtime`, observability;
  (2) `just dev-up` brings everything up (recipe exists; it starts the current two services); (3) resilience
  scripts, including the `S-07` runner that records the timestamps, the OpenBao stop/start events, and log hashes.
- **Done when:** all listed tests green, each with an evidence record; `ATH-12.1` duration ≥ 4 h 00 min proven
  by the record.

#### PF-T21 — CI updates (M, incremental from M1)

- **WS / Owner:** WS-6 / Integration lead. **Depends on:** incremental (see §9.3). **Blocking:** `DEC-PF-14`
  (`S-07` schedule).
- **Deliverables:** `.github/workflows/ci.yml` (stages 1–8 exist), `nightly.yml` (exists); a scheduled or
  manual `S-07` workflow; evidence-record emission (§13.1) as a CI artifact for every stage; the `check-trace`
  extension (§7.6).
- **Steps:** (1) stage 3: unit, property, compile-fail; (2) stage 4: new vectors; (3) stage 5: Testcontainers
  (Docker on the runner); (4) nightly: concurrency ×20, `E-06`, resilience suite; `S-07` per `DEC-PF-14`;
  (5) stage 2: Red-first commit-order check (§7.3) and `CFG-10`; (6) remove the `legacy` job in T26.
- **Done when:** stages 1–8 green and observed after each milestone; every run publishes its evidence records.

#### PF-T22 — Stage 9: images, SBOM, signing (M)

- **WS / Owner:** WS-6 / Integration lead. **Depends on:** T19. **Blocking:** `DEC-PF-08`.
- **Deliverables:** `deploy/images/ums-server.Dockerfile`, `ums-web.Dockerfile`; stage-9 job in `ci.yml`.
- **Red-first:**
  - `IMG-01` the image runs as non-root.
  - `IMG-02` Typst, libvips and 7zz are present and respond to `--version`.
  - `IMG-03` (`S-11`) deploying an unsigned image is rejected by `cosign verify` (SAD §15.7).
  - `IMG-04` (`S-11`) a dependency with a prohibited license fails the build (`cargo-deny` fixture).
  - `IMG-05` a CycloneDX SBOM is produced and attached.
  - `IMG-06` base images are pinned by digest.
- **Done when:** stage 9 produces a signed image (SAD §23.1). `NI-07` is lifted for this item only; `NI-15`
  remains for `release.yml`.

#### PF-T23 — Server and contract spikes: `SP-01`, `SP-08` (S each)

- **WS / Owner:** WS-1 / Platform lead. **Depends on:** T00. **Precedence:** `SP-01` completes before T02 starts.
- **`SP-01`:** `[users]` behaviour in PgBouncer ≥ 1.23 (per-user `pool_size`, SAD §13.1). **Recorded PASS in
  Phase 0** (PgBouncer 1.23.1; `db/tests/sp-01-pgbouncer-users.sh`). The card is satisfied by linking that record.
- **`SP-08`:** OpenAPI 3.1 client generators for TypeScript and Dart (SAD §11.6). **Recorded: TypeScript leg
  PASS, Dart leg NOT VERIFIED.** PF closes the Dart leg or records the fallback without inventing a tool.
- **Done when:** a `spikes/SP-0x.md` report per spike in the `XC-PF-07` format (the Phase 0 reports are in
  `docs/where_we_are/others/engineering_records/spikes/`).

#### PF-T24 — Mobile spikes: `SP-03..SP-07` (parallel, L)

- **WS / Owner:** WS-6 / Integration lead with the mobile engineer. **Depends on:** T00; `SP-03` also needs T04.
  **External:** real devices (`R-PF-07`), `SAD-OI-08` for category C.
- Isolated prototypes under a spikes folder **outside** `mobile/app`, never shipped. No top-level `spikes/`
  folder exists today and SAD §10.2 defines none; its location is decided at `PF-T00` `[TBC]`. SAD gives no
  numeric success criteria, so none are invented: success is qualitative, per the question.

| Spike | Question (SAD §22.4) | Method | Success | Blocks |
|---|---|---|---|---|
| `SP-03` | Deterministic CBOR and COSE in Dart | Dart implementation or library run on T04's `cbor-deterministic/` and `cose-sign1/` vectors | Exact match on all vectors; Rust verifies a Dart signature (`M-15`) | Sync; mobile features (SAD §0.6 item 21) |
| `SP-04` | Wrapped import (`WrappedKeyEntry`, API 28+) on categories A, B, C | Test app with Kotlin inside a `ums_native` prototype; real devices of the three categories (SAD §22.3), two brands each | Successful import on A and B; C behaviour documented per `SAD-OI-08` | §15.10; items 21 and 22 |
| `SP-05` | Drift with SQLite3MultipleCiphers via build hooks (Drift 2.32+) | Prototype opens an encrypted DB, checks `PRAGMA cipher`, refuses an unencrypted DB | Encryption confirmed; refusal works | §9.2 |
| `SP-06` | MDM (Headwind) or simple DPC, and Lock Task | Device Owner provisioned by QR | True Lock Task; exit only via `stopLockTask()` | §9.5 (ADR-34) |
| `SP-07` | Mobile crash tool hosted inside Sudan | Evaluation of self-hosted candidates | Tool runs self-hosted with no external service (`P-11`) | §24.1 |

- **Done when:** five reports in the `XC-PF-07` format. Failure is an acceptable result when it comes with an
  alternative or an escalation.

#### PF-T25 — Parity report and sign-off (M)

- **WS / Owner:** WS-6 / Integration lead, with the Product Owner. **Depends on:** see §9.3.
- **Steps:** (1) every row links a green Rust test (`EQ`), a decision (`DIFF-D`), or a reason (`N/A`);
  (2) zero `GAP`; (3) a summary per `K-03..K-12` asset; (4) review with the Product Owner.
- **Done when:** the report is signed and dated.

#### PF-T26 — Legacy deletion (S)

- **WS / Owner:** WS-6 / Integration lead. **Depends on:** T25 signed (`MP-08`).
- **Steps:** (1) `git tag legacy-oracle-final` before deletion; (2) `git rm -r legacy/ts-kernel/`; (3) remove
  the `legacy` CI job; (4) convert `check-legacy` (exit 52) / `ENF-02` into a check that prevents the folder's
  return; (5) update `README`, `AGENTS.md`, `.opencode/`.
- **Done when:** no reference to `legacy/` remains (grep); stages 1–8 green after deletion.

#### PF-T27 — PF exit report (S)

- **WS / Owner:** WS-6 / Integration lead. **Depends on:** all tasks.
- **Deliverables:** `pf-exit-report.md`; `sad-0.8-status.md` (exists; must be brought current: it still
  describes pre-closure state, see the reconciliation record); updated `R-TM`; the carry-over list (§15).
- **Steps:** (1) each §13 criterion with its evidence record IDs; (2) update the SAD §0.8 table (platform
  crates "implemented and tested" with path and evidence); (3) update `R-TM`; (4) list carry-overs to P1.
- **Done when:** `SIG-G-PF`.

---

## 10. CI Changes

Current state (§0.7): `ci.yml` has stages 1–8 (jobs `rust-lint`, `rust-gates`, `rust-test`, `web`, `mobile`,
`database`, `docs`, `legacy`, plus `changes`, `blocked-gates`, `ci`); `nightly.yml` runs the full suite plus
stage 7. There is no stage 9. PF adds:

| Stage (SAD §23.1) | What PF adds | Condition |
|---|---|---|
| 1 | `fmt` and `clippy` on new crates | Zero warnings |
| 2 | New negative fixtures (`DB-T09`, `DB-T10` fixture, `PRB-04`, `CFG-10`, `DBM-06`); Red-first commit-order check | Zero violations |
| 3 | Unit, property, compile-fail tests | Full pass |
| 4 | Vectors: CBOR, COSE, public-id, money, time, bigint in Rust; Dart after `SP-03` | Exact match |
| 5 | Testcontainers: db, idempotency, audit, messaging (local E-tests), authn, object-store, realtime, kernel, `ATH-12.6/12.8/12.10` | Full pass |
| 6 | New migrations on top of the current chain; contract snapshots; the recorded stage-6 outcome still reproduces (`DBM-02`) | No break |
| 7 | `cargo-deny` and `pnpm audit` for all new dependencies | No critical vulnerability, no prohibited license |
| 8 | `check-doc` | Pass |
| 9 (new) | Images, SBOM, signing, verification | Signed image |
| Nightly | Concurrency ×20; `E-06`; resilience suite (`CCH-08`, `MSG-E05`, `MSG-E10`, `ATH-09`, `ATH-10`) | Pass; failures recorded, never hidden |
| `S-07` workflow | `ATH-12.1..12.4`, `12.5` (Compose), `12.7`, `12.9` | Schedule per `DEC-PF-14`; never compressed |

Every stage publishes evidence records (§13.1) as CI artifacts.

---

## 11. Parity: Known Intentional Differences

Cite these as "PF §11 D-nn" (they collide with MVP owner decisions `D-1..D-10`; see §0.9).

| # | Legacy behaviour | Rust behaviour | Authority |
|---|---|---|---|
| `D-01` | `pg_advisory_lock` (session lock) in the consumer and the `BAS-01` test | `pg_try_advisory_xact_lock` | SAD §13.2: session locks prohibited under transaction pooling |
| `D-02` | 16-byte MAC in `public-id.ts` | `hmac8` | SAD §12.3, `DEC-08` (approved) |
| `D-03` | Idempotency TTL 48 h | 24 h per `DEC-11` (approved 2026-12-18) | SAD §11.1 |
| `D-04` | Envelope with `event_version`, `aggregate_*`, `metadata`, `causation_id` | SAD §17.3 eight fields per `DEC-09`, plus nullable `aggregate_id`/`aggregate_seq` in a new `schema_version` per `CF-PF-11` (approved 2026-12-18); `event_version`, `metadata`, `causation_id` stay excluded | `DEC-09`, `CF-PF-11` |
| `D-05` | Errors as `{code,message,correlation_id}` | `problem+json` with `{MODULE}-{nnn}` codes | SAD §11.1, §7.5 |
| `D-06` | `search_path = {schema}, public, pg_temp` | Per `DEC-13`: the same spelling, now approved and enforced by `check-sql` | `SD-01`, `DEC-13` |
| `D-07` | Tenant in `platform.tenant` | `tenancy.tenant` (already migrated) | `DEC-05` |
| `D-08` | `sample` module | No counterpart (`N/A`) | `sample` is not a SAD module |

> v1.2 note on `D-06`: v1.1 described the Rust value as "per `DEC-13`" without a value. `DEC-13` approved the
> legacy spelling, so this row is no longer a behavioural difference in practice. It is kept (identifiers are
> never removed) and may be reclassified `EQ` by `PF-T01`.

---

## 12. Traceability (`R-TM` excerpt for PF)

| PF-T | K | SAD § | SAD tests | PF tests | Exit criterion |
|---|---|---|---|---|---|
| T00, T01 | K-03..K-12 | — | — | Entry report, parity matrix | `XC-PF-01`, `XC-PF-11` |
| T02 | — | 10.2, 15.4, 15.7, 22.1 | — | `TK-01..06` | `XC-PF-03` |
| T03 | K-06 (errors) | 7.5, 11.1, 12.2, 15.9, 24.1 | `S-09` (part) | `PRB`, `CFG`, `OBS` | `XC-PF-03` |
| T04, T05 | K-06 | 6.5, 11.6, 12.3 | `M-15` (with `SP-03`) | `CRY`, `PID` | `XC-PF-03`, `XC-PF-05` |
| T06–T08 | K-04, K-05 | 11.3, 12.3, 13.1–13.3 | `S-09` (part) | `DB-T01..17`, `DBM` | `XC-PF-01`, `XC-PF-02`, `XC-PF-03` |
| T09 | — | 14, 11.2 | `S-01`, `S-05`, `S-08` (part) | `CCH` | `XC-PF-03`, `XC-PF-04` |
| T10 | K-10 | 10.9, 11.1 | — | `IDM` | `XC-PF-01`, `XC-PF-03` |
| T11 | K-07 | 15.5, 7.6, 12.5 | — | `AUD` | `XC-PF-01`, `XC-PF-03` |
| T12, T13 | K-08, K-09 | 17, 12.5 | `E-01..E-11` | `MSG` | `XC-PF-01`, `XC-PF-02` |
| T14 | K-03 | 15.1, 15.9, 7.4, 12.5 | `S-01`, `S-03`, `S-07`, `S-08` | `ATH` (incl. `ATH-12.x`) | `XC-PF-01`, `XC-PF-03`, `XC-PF-04` |
| T15 | — | 15.4, ADR-32 | — | `OBJ` | `XC-PF-03` |
| T16 | K-12 | 7.6, 12.3, 12.5 | — | `KRN-01..03`, `09`, `10` | `XC-PF-01`, `XC-PF-03` |
| T17 | — | 5.2, 7.1, 11.1, 11.2 | `S-09` | `KRN-04..08`, `IDM-07` | `XC-PF-03` |
| T18 | — | 15.3, ADR-33 | `S-06` | `RT` | `XC-PF-03` |
| T19 | — | 7.1, 7.3, 7.5, 10.9, 12.9 | — | `SRV` | `XC-PF-03` |
| T20 | K-08, K-09, K-03 | 14.4, 15.9, 17.5 | `E-05`, `E-06`, `E-10`, `S-01`, `S-07`, `S-08` | `CCH-08`, `MSG-E05/06/10`, `ATH-09/10/12.x` | `XC-PF-02`, `XC-PF-04` |
| T21 | — | 23.1, 23.2 | — | CI stages | `XC-PF-10`, `XC-PF-15` |
| T22 | — | 23.1 (9), 15.7 | `S-11` | `IMG` | `XC-PF-06` |
| T23, T24 | — | 22.4 | `M-15` | `SP` reports | `XC-PF-05`, `XC-PF-07` |
| T25, T26 | K-03..K-12 | — | — | Parity matrix | `XC-PF-01`, `XC-PF-08` |
| T27 | — | 0.8 | — | Exit report | `XC-PF-11..14` |

---

## 13. PF Exit Criteria (`XC-PF`)

`XC-PF-nn` were written `XC-nn` in v1.0/v1.1 (numbers unchanged; see §0.9).

| ID | Criterion | Evidence | Source |
|---|---|---|---|
| `XC-PF-01` | Documented behavioural parity for every asset `K-03..K-12`: zero `GAP`, every `DIFF-D` backed by a decision, report signed | `parity-matrix.md` + signed report + evidence records of every `EQ` test | `rising_up` PF |
| `XC-PF-02` | All locally automatable `E-01..E-11` green on Testcontainers or Compose; concurrency tests 20/20 in consecutive nightly runs | Evidence records (one per test ID; concurrency records show 20/20) | `rising_up` PF |
| `XC-PF-03` | Every test ID defined in §5, §6.3 and §7.2 appears in `pf-test-manifest.json` with its CI stage or schedule, and is green in that stage on the exit commit SHA. Zero manifest entries without a passing record; zero tests marked ignored or quarantined; zero test IDs in this document missing from the manifest (checked by `check-trace`, once extended per §7.6). Compose, nightly and `S-07` tests are counted here only through the records of `XC-PF-02`/`XC-PF-04` | Manifest + `check-trace` output + evidence records referencing the exit SHA | TTP |
| `XC-PF-04` | `S-01` (`ATH-09`), `S-07` (`ATH-12.1..12.10`, with `ATH-12.1` duration ≥ 4 h 00 min of real time) and `S-08` (`ATH-10`) executed on Compose and passed | Evidence records with start/end UTC, OpenBao stop/start events, SHA-256 of archived logs | `rising_up` PF, SAD §15.9 |
| `XC-PF-05` | All K-06 vectors match exactly in Rust. Dart CBOR/COSE match per `SP-03`; if `SP-03` fails, the failure and its alternative/escalation are recorded (this blocks SAD §0.6 item 21 but not server exit) | Stage 4 evidence record; `SP-03` report | SAD §6.5 |
| `XC-PF-06` | Stage 9 green (signed image, SBOM) and `S-11` (`IMG-03`, `IMG-04`) passed | Evidence records | `rising_up` PF |
| `XC-PF-07` | Each of `SP-01`, `SP-03..SP-08` has a report `spikes/SP-0x.md` with: question (SAD §22.4), method, tool/library versions, device list where applicable (model, Android version, category A/B/C, brand), result PASS/FAIL, the alternative or escalation for FAIL, the decision owner notified, and an evidence record. `SP-01`/`SP-08` closed in Phase 0 are satisfied by linking the Phase 0 record (`SP-08` Dart leg is NOT VERIFIED there and must be closed). `SP-02` is reserved and excluded | Reports + evidence records | `rising_up` PF, SAD §22.4 |
| `XC-PF-08` | `legacy/ts-kernel/` deleted after `XC-PF-01`, no reference remains, and a guard prevents its return | grep output + CI evidence record | `NI-06`, `MP-08` |
| `XC-PF-09` | No domain logic, business endpoint, or business table outside what §1.3 allows | Review + automated check inherited from `VER-02` | `rising_up` §2 |
| `XC-PF-10` | Stages 1–9 green on a fresh clone at the exit SHA | Evidence record | SAD §23.1 |
| `XC-PF-11` | The ADR files for the PF decisions exist, each with a recorded decision or Proposed status and its impact (numbers per `CF-PF-12`) | ADR folder (§9.5 path convention) | `rising_up` §9.2 |
| `XC-PF-12` | SAD §0.8 table updated; platform crates "implemented and tested" with path and evidence | `sad-0.8-status.md` | SAD §0.8 |
| `XC-PF-13` | `R-TM` updated for PF; `check-trace` shows no untagged PF test | `check-trace` output | `rising_up` §6 |
| `XC-PF-14` | `SIG-G-PF` signed | `pf-exit-report.md` | `rising_up` §0.5 |
| `XC-PF-15` | Every claim in `pf-exit-report.md` references at least one evidence record in the §13.1 format, and every referenced CI run ID resolves to a run on the stated commit SHA | Evidence register | `PFP-09` |

**Rule.** A criterion that cannot be executed is recorded **Not verified** with the reason and is never shown
as passed. PF does not close with any Not verified criterion unless the Product Owner gives a written
decision naming the risk (as in Migration §11.2).

### 13.1 Evidence record format

Every acceptance claim (task, test, gate, exit criterion) is backed by one record. Records are kept in
`pf-evidence.jsonl` (one JSON object per line) under the PF records path (§9.5 path convention; exact
sub-folder `[TBC]` at `PF-T00`). They are also rendered into reports as the table below. CI emits records
automatically. Manual and long runs (`S-07`, spikes) are recorded by the executor and reviewed.

**Relation to the repository evidence standard.** `docs/how_to_build/standards/evidence-standard.md` defines
four labels: `PASS`, `FAIL`, `BLOCKED`, `NOT RUN`. The `result` field below uses those four labels. The
phrase "Not verified" in §13 is the *criterion-level* status for anything whose record is `BLOCKED` or
`NOT RUN`; it is not a fifth label (v1.1 used `NOT-VERIFIED` as a record value; v1.2 maps it to
`BLOCKED`/`NOT RUN`).

| Field | Content | Required |
|---|---|---|
| `evidence_id` | `EV-PF-<task>-<seq>` — e.g. `EV-PF-T13-001` | Yes |
| `test_ids` | Test IDs and names covered (e.g. `MSG-E08 two_replicas_single_effect`) | Yes |
| `trace` | Trace tags (`PF-Txx`, `K-xx`, SAD IDs) | Yes |
| `command` | Exact command line as executed (e.g. `cargo nextest run -p ums-messaging --profile ci -E 'test(msg_e08)'`) | Yes |
| `environment` | Runner OS and image; toolchain from `rust-toolchain.toml`; container image digests; Compose file SHA-256 (if used); relevant decision working values | Yes |
| `ci_run_id` | CI run ID and URL; `manual` for manual runs, plus executor and witness | Yes |
| `commit_sha` | Full 40-character SHA tested | Yes |
| `started_at` / `finished_at` | UTC ISO-8601 | Yes |
| `result` | `PASS` / `FAIL` / `BLOCKED` / `NOT RUN`, with counts (passed/failed/total; repetitions as 20/20) | Yes |
| `artifacts` | Report and log locations (CI artifact path or repository path) and their SHA-256 | Yes |
| `retention` | Artifact retention period of the location `[TBC: per SAD-OI-26 / CI platform]` | Yes |
| `reviewer` | Reviewer and review date (mandatory for manual runs, spikes, and exit criteria) | Conditional |
| `notes` | Deviations, quarantines, or `BLOCKED`/`NOT RUN` reasons | Conditional |

**Validity rules.** A record is invalid if its `commit_sha` is not an ancestor of, or equal to, the PF exit
SHA, or if its CI run cannot be resolved. Records for `XC-PF` criteria must reference the exit SHA, or a SHA
with no subsequent change to the crates under test (verified by `git diff --stat`).

---

## 14. PF Risk Register

| ID | Risk | Likelihood | Impact | Treatment | Linked |
|---|---|---|---|---|---|
| `R-PF-01` | Limited team experience with Rust | High | High | Templates, mandatory review, lower layers first, no gate weakening | `AR-01`, `SAD-OI-19` |
| `R-PF-02` | Tenant context leakage through PgBouncer | Medium | Critical | `DB-T02` written first; PgBouncer in every relevant test (`PFP-03`) | `AR-08` |
| `R-PF-03` | ~~`DEC-13` unresolved~~ **Superseded in v1.2:** `DEC-13` was approved 2026-12-16 and `check-sql` enforces it. Residual risk: the SAD §12.2 text still says `pg_catalog, {schema}` and is not amended (`CF-06`, `CF-PF-13`), so a reader following the SAD alone writes non-conforming SQL | Low | Medium | `check-sql` fails the non-conforming spelling; plan §6.2 states the approved value. The identifier is kept, not reused | `SD-01`, `R-05` |
| `R-PF-04` | Non-deterministic concurrency tests | High | High | 20 runs, quarantine with diagnosis, no retries | `R-01`, `BAS-01` |
| `R-PF-05` | Ambiguous oracle behaviour where no test exists | Medium | Medium | Code reading in T01, new matrix rows, decisions recorded | `MP-08` |
| `R-PF-06` | Complexity of sealed OpenBao in CI | Medium | Medium | Automated unseal with test-only shares inside test-kit; strict separation from any real secret | SAD §15.4 |
| `R-PF-07` | Real devices for categories A, B, C unavailable | Medium | High (mobile start) | Early request; Not verified blocks SAD §0.6 items 21/22, not server exit | `SP-04`, `SP-06` |
| `R-PF-08` | Maturity of COSE/CBOR libraries | Low–Medium | Medium | Vectors from an independent source; `SP-03` | `AR-05` |
| `R-PF-09` | P1 scope leaking into PF (token issuance, Saga, business endpoints) | Medium | Medium | §1.3, `XC-PF-09`, PR review; `S-07` harnesses confined to `ums-system-tests` / `ums-test-kit` | `R-09` |
| `R-PF-10` | Image registry unresolved (`SAD-OI-26`) | High | Low for PF | Temporary CI registry, explicitly not a decision | `DEC-PF-08` |
| `R-PF-11` | `P-1` (push) recurs | Low | High | `EN-05` (met, recorded); without it there are no observed runs, no evidence records, and no exit | `P-1` |
| `R-PF-12` | `S-07` duration (≥ 4 h) strains CI | Medium | Low | Dedicated scheduled/manual workflow (`DEC-PF-14`); duration never compressed | `PFP-06` |
| `R-PF-13` | Platform-level `S-07` mistaken for full `S-07` | Medium | High | §5.16 scope split; §8 and §15 carry the remainder to P1/P4/P7 | SAD §15.12 |
| `R-PF-14` | Migration timestamp collisions between parallel owner tasks | Medium | Medium | §6.1 ownership and ordering; timestamp regenerated on rebase; `DBM-06` | ADR-38 |
| `R-PF-15` | Third-party copies of secrets cannot be zeroized | Medium | Medium | `secret-handling.md` inventory with accepted residual risks; review | `CFG-06..10` |

---

## 15. Carried Over to P1 and Later at PF Exit

| Item | Reason | Target |
|---|---|---|
| Token issuance, Google verification, refresh rotation with `identity.refresh_token` (`S-04`), `SAGA-03` | Identity logic | P1 |
| `S-07` re-run with real refresh and issuance endpoints | Completes `S-07` beyond platform scope | P1, then P7 |
| `S-07` re-run with real exam delivery | Delivery is P4 | P4, then P7 |
| Signing-key propagation trigger (`DEC-PF-11`) | Tied to Identity rotation | P1 |
| WS ticket issuer endpoint | Kernel in P1 | P1 |
| Saga engine and `kernel.saga_*` | With `SAGA-01` | P1 |
| Full `S-02` matrix on business endpoints | No business endpoints in PF | P1+ |
| `X-App-Version` / 426 enforcement | No mobile client in PF | P1 |
| Mobile features depending on `SP-03`, `SP-04`, `SP-05` | Per their results (SAD §0.6 items 21, 22) | P1+ |
| Audit export and verification CLI | Audit export is P5 | P5 |
| `DEC-11` (idempotency TTL) | Approved 2026-12-18: 24 h; no longer carried | — |
| `DEC-16` | Approved (full SAD scope); recorded for completeness | — |
| Real tenant list via `tenancy-api` | Tenancy in P1 | P1 |
| Web and mobile templates of SAD §10.9 (2 of 9) | Not server-side | P1+ |

---

## 16. Conflicts Found by PF (added to `rising_up` §7)

Identifiers `CF-PF-01..13` and the inherited `CF-15` are never renumbered. `CF-PF-11..13` are new in v1.2.
"Status" is the state on 2026-12-18 (owner decision session; previously 2026-12-17).

| CF | Conflict | Resolver | Impact | Status |
|---|---|---|---|---|
| `CF-PF-01` | Documentation paths: the Remediation Plan used `docs/architecture/` and `docs/adr/`; SAD §10.2 shows `docs/what_to_build/` and `docs/where_we_are/` and no `docs/adr/` | Team, then SAD author (linked to `CF-12`) | Location of PF reports and evidence | **Resolved in practice:** the repository uses `docs/what_to_build/` and `docs/where_we_are/` (ADRs in `where_we_are/others/decisions/adr/`, spikes in `where_we_are/others/engineering_records/spikes/`). v1.2 adopts these (§9.5) |
| `CF-PF-02` | The oracle uses a session lock; SAD §13.2 prohibits it | Resolved by SAD text (`D-01`) | Documentation only | Resolved |
| `CF-PF-03` | SAD §7.6 refers to "17.8" for Sagas; correct is 17.6 (`CF-12`) | SAD author | Editorial | Open |
| `CF-PF-04` | SAD sets DLQ after 10 attempts but no backoff schedule | Architecture (`DEC-PF-04`) | T13 | **Resolved 2026-12-18** (`DEC-PF-04` approved; owner decision in `pf-decisions-log.md`) |
| `CF-PF-05` | Identity security tables needed by `ums-authn` in PF while Identity is P1 scope | Product Owner (`DEC-PF-03`, `AD-01`) | T14 | **Resolved 2026-12-18** (`DEC-PF-03` option (b) approved: fixtures now, real tables in P1); `AD-01`/`EN-04` resolved 2026-12-19 in the written Phase 1 scope decision |
| `CF-PF-06` | The pilot profile (SAD §19.3) has no Patroni, so local `E-05` is a restart, not a failover | Resolved by SAD §17.5 | Full `E-05` stays in P7 | Resolved |
| `CF-PF-07` | v1.0 referenced "permitted stop (b)" without definition; §0.5 defines `STOP-A/B/C` operationally. Alignment with the Remediation Plan's wording is unverified | Team | Editorial / governance | Open |
| `CF-PF-08` | SAD §15.9/§15.12 `S-07` requires refresh and delivery continuity, but refresh (Identity) and delivery (ExamSessions) are outside PF | Resolved by scope split in §5.16; remainder carried (§15) | `XC-PF-04` means the platform part only | Resolved |
| `CF-PF-09` | SAD §15.1 sets 90-day rotation with 24 h previous-key validity, but keys are unwrapped only at startup; propagation to running instances is unspecified | Architecture + Security (`DEC-PF-11`) | `ATH-07`, `ATH-12.9` | **Resolved 2026-12-18** (`DEC-PF-11` approved: atomic `VerificationKeys::replace()` in PF; propagation trigger deferred to P1) |
| `CF-PF-10` | SAD §12.2 grants `app_audit_chainer` only `EXECUTE` on `audit.chain_pending()`, while SAD §7.6 requires a single leader with a lease | Architecture (`DEC-PF-12`) | T11, `AUD-05` | **Resolved 2026-12-18** (`DEC-PF-12` approved: lease in `kernel.leader_lease` via `app_kernel`, `chain_pending()` via `app_audit_chainer`) |
| `CF-PF-11` **(new)** | `DEC-09` fixed the Envelope at the eight fields of SAD §17.3 (`contracts/.../envelope.schema.json`). The migrated Kernel objects (`kernel.aggregate_sequence`, `kernel.next_aggregate_seq`) and the consumer algorithm (§5.11.3, `E-09`) rely on per-aggregate ordering (`aggregate_id`, `aggregate_seq`). Where those values travel (Envelope field, outbox column, or event-log column) is not defined by the eight fields | Architecture / Product Owner | `PF-T12` Envelope generation, `MSG-T02`, `MSG-E09`, `D-04` | **Resolved by owner decision 2026-12-18:** add nullable `aggregate_id` and `aggregate_seq` to the Envelope in a new `schema_version`, and update `envelope.schema.json` through the contract change path in `PF-T12` (including regenerated Rust types). The live schema remains the eight fields until that task |
| `CF-PF-12` **(new)** | There is no allocation process for new ADR numbers. SAD §26.1 lists `ADR-01..ADR-38`; `adr-process.md` defined none. v1.1 proposed `ADR-39..ADR-46` for PF decisions, but no SAD-numbered ADR file exists in the repository and the only ADR file is the engineering `adr-0001-timer-recurrence-semantics.md` | Architecture / Product Owner | `PF-T00`, `XC-PF-11`, §2.3 ADR column | **Resolved 2026-12-18:** sequential allocation after ADR-38; consumed (13, 14, 18, 19, 26, 27) and reserved (35) numbers excluded; process and mapping in `adr-process.md`; PF numbers ADR-39..ADR-52 allocated (files not written yet; Proposed until owner approval) |
| `CF-PF-13` **(new)** | Naming and text drift between SAD and migrated artifacts: (a) SAD names `messaging.writer_lease_acquire()`/`writer_lease_*()`; migrations have `acquire_lease/renew_lease/release_lease`; (b) SAD §12.2 `search_path` text (`pg_catalog, {schema}`) versus `DEC-13` (`{schema}, public, pg_temp`); (c) `contracts/test-vectors` declares `blocked_by: SP-03` fields whose `cases.json` and README must be reconciled when vectors are written | SAD author / Architecture | `PF-T12`, `PF-T04`, §6.2 | Open — plan follows the migrated names and `DEC-13` and flags the difference |
| `CF-15` (inherited) | `S-09`/`S-11` titles differ from their content (`rising_up` §7). The §15.12 short titles ("No leakage of internal messages", "Upload and scanning") differ from the detailed criteria (RLS/`search_path`/`SET`; unsigned image/license). PF follows the detailed criteria | SAD author | `G-SEC` | Open |

---

## Appendix A — Test card template

```text
MSG-E08 — Two consumer instances
- trace:    PF-T13, E-08, K-09, SAD-17.4
- Given:    subscription sub-1 with a batch of 5 events; two Consumer instances on separate pools through PgBouncer
- When:     (a) an outer transaction holds pg_advisory_xact_lock(hash(sub-1)), then poll_once();
            (b) two parallel poll_once() with no interference
- Then:     (a) PollOutcome::LostLock, zero rows in inbox;
            (b) outcome in {Processed{5}} ∪ {LostLock|Idle}, every event_id in inbox exactly once, offset = 5
- Red evidence: fails before implementation with "Consumer::poll_once not implemented"
- Flakiness: 20/20 in nightly
- Parity:   K09-T04 → EQ (+ D-01 transaction lock)
- Evidence: EV-PF-T13-<seq> (§13.1)
```

---

## Appendix B — Definition of Done for each `PF-Txx`

1. Red-first tests committed before the implementation commit (§7.3), with failure output in the PR.
2. All card tests green locally and in CI, each with an evidence record (§13.1).
3. Relevant concurrency tests 20/20.
4. `just check` green; stages 1–8 (and 9 after T22) green.
5. Relevant parity-matrix rows classified.
6. `trace:` tags present; `check-trace` shows no orphan; test IDs present in `pf-test-manifest.json`.
7. No change under `legacy/` (before T26).
8. Decisions used are recorded in the decisions log with their status; code built on `PENDING-CONFIRM`
   values references the decision ID.
9. For crates handling secrets: the zeroization checklist is signed in the PR. It covers secret types
   implementing `ZeroizeOnDrop`, no clones, no `String` or `format!` conversion, expose call sites on the
   allowlist, and third-party copies listed in `secret-handling.md`.
10. Migrations only for objects the task owns (§6.1.2); `DBM-06` green.
11. Deliverables listed on the card exist at the stated paths.

---

## Appendix C — Identifier index

Identifiers are never renumbered or reused. "Defined in" is where the meaning is authoritative.

| Pattern | Meaning | Defined in |
|---|---|---|
| `PF-T00..PF-T27` | Task cards | §9.5 |
| `PF-M0..PF-M9` | Internal milestones | §9.2 |
| `WS-1..WS-6` | Workstreams | §9.1 |
| `EN-01..EN-07` | Entry conditions | §2.1 |
| `IN-01..IN-22`, `OUT-01..OUT-11` | Scope items | §1.2, §1.3 |
| `DEC-nn` | Inherited decisions (Phase 0 log) | §2.2 |
| `DEC-PF-01..16` | PF decision register | §2.3 |
| `PFP-01..09` | Governing principles | §4 |
| `STOP-A/B/C` | Stop rules | §0.5 |
| `XC-PF-01..15` | Exit criteria (formerly `XC-nn`) | §13 |
| `CF-PF-01..13`, `CF-nn` | Conflicts (PF / inherited) | §16 |
| `R-PF-01..15` | PF risks | §14 |
| `D-01..D-08` | Intentional parity differences (collide with MVP `D-1..D-10`) | §11, §0.9 |
| `PRB, CFG, OBS, CRY, PID, CCH, OBJ, IDM, AUD, MSG-E/T, ATH, RT, KRN, SRV` | Crate test IDs | §5.1–§5.16 |
| `DB-T01..17` | `ums-db` tests (unrelated to Remediation `DB-01..08`) | §5.6 |
| `DBM-01..06` | Database migration tests | §6.3 |
| `TK-01..06` | Test-kit tests | §9.5 `PF-T02` |
| `IMG-01..06` | Stage 9 tests | §9.5 `PF-T22` |
| `E-01..E-11`, `S-01..S-11` | SAD named tests | SAD §17.5, §15.12; mapping in §8 |
| `K-03..K-12`, `K09-Tyy` | Legacy kernel assets and oracle tests | `legacy/ts-kernel/`; §7.4 |
| `EV-PF-<task>-<seq>` | Evidence record IDs | §13.1 |
| `SIG-EP-PF`, `SIG-G-PF` | Plan approval / exit signatures | §0.1, §13 |
| `SP-01..SP-08` | Spikes (`SP-02` reserved) | §9.5 `PF-T23`, `PF-T24` |
| `ADR-0001` | Engineering ADR: timer recurrence | §2.2 |
| `ADR-nn` (SAD) | SAD decisions (`ADR-01..38`) | SAD §26.1; PF numbers per `CF-PF-12` |

---

## Appendix D — Open owner decisions (consolidated)

Nothing below is decided by this document. "Working value" is what an agent uses meanwhile, citing the ID in
code (`PENDING-CONFIRM`).

### D.1 Plan activation (entry conditions) — resolved

| ID | Decision | Owner | Resolution |
|---|---|---|---|
| `EN-07` | Approve this plan (`SIG-EP-PF`) | Product Owner | **Resolved 2026-12-19** — signed 2026-12-19 (Approval; `pf-decisions-log.md`) |
| `EN-04` | `AD-01` (PF as a standalone phase) and the written Phase 1 scope decision (Remediation §11.4) | Product Owner | **Resolved 2026-12-19** — written Phase 1 scope decision in `docs/where_we_are/others/decisions/phase1-scope-decision-2026-12-19.md` (`AD-01` approved; `SAD-OI-13`/`SAD-OI-19` confirmed closed; verification environment per `DEC-17`) |

Resolved in writing on 2026-12-18: `EN-02` (BRD signed 2026-09-28; `SAD-OI-13` closed; owner confirmation
in `pf-decisions-log.md`) and `EN-03` (owner confirmed the team is fully ready; `SAD-OI-19` closed).

### D.2 Carried or architectural

| ID | Decision needed | Owner | Status / value |
|---|---|---|---|
| `DEC-11` | Idempotency key TTL | Product Owner | **Approved 2026-12-18:** 24 h |
| `ADR-0001` | Timer recurrence semantics | Product Owner | **Approved 2026-12-18:** Option A, replay-all unchanged |
| `CF-PF-11` | Where aggregate-ordering fields live relative to the eight-field Envelope | Architecture / Product Owner | **Resolved 2026-12-18:** add nullable `aggregate_id`/`aggregate_seq` in a new `schema_version`; update `envelope.schema.json` via the contract change path in `PF-T12` |
| `CF-PF-12` | ADR number allocation process | Architecture / Product Owner | **Resolved 2026-12-18:** sequential after ADR-38; process and mapping in `adr-process.md` |

### D.3 PF decision register (`DEC-PF-01..16`)

All items were **approved on 2026-12-18**; `DEC-PF-02` and `DEC-PF-09` were approved on 2026-12-19.
No PF decision remains open. Full values are in
`docs/where_we_are/others/decisions/pf-decisions-log.md`; the plan register in §2.3 is authoritative.

| ID | Topic | Status (2026-12-19) |
|---|---|---|
| `DEC-PF-01` | JOSE / COSE / CBOR libraries; independent reference | `APPROVED` — `ciborium`, `coset`; ES256 verify-only JOSE; RFC + reference vectors in `ums-test-kit` |
| `DEC-PF-02` | Valkey client | `APPROVED` 2026-12-19 — `redis` crate 1.8.x (`tokio-comp`, `aio`, `sentinel`, `connection-manager`) |
| `DEC-PF-03` | Identity security tables location | `APPROVED` — option (b): fixtures in PF, real tables in P1 |
| `DEC-PF-04` | Consumer backoff schedule | `APPROVED` — base 1 s, ×2, ±30% jitter, cap 5 min, DLQ at 10; configurable |
| `DEC-PF-05` | Idempotency table placement | `APPROVED` — one table per schema; Kernel copy first |
| `DEC-PF-06` | Previous Nonce window accepted? | `APPROVED` — current window only |
| `DEC-PF-07` | `aws-sdk-s3` vs `object_store` | `APPROVED` — `aws-sdk-s3` |
| `DEC-PF-08` | SBOM tool and CI registry | `APPROVED` — `cargo-cyclonedx` + `cyclonedx-npm`/`cyclonedx-pnpm`; GHCR temporary only |
| `DEC-PF-09` | S3-compatible test container | `APPROVED` 2026-12-19 — SeaweedFS for PF dev/test and primary `SAD-OI-23` candidate; Ceph RGW production WORM fallback; Garage not chosen; `CR-02` signed |
| `DEC-PF-10` | Metric names | `APPROVED` — `ucs_` prefix in one constants module |
| `DEC-PF-11` | Key rotation propagation trigger | `APPROVED` — atomic `replace()` in PF; trigger in P1 |
| `DEC-PF-12` | Audit chainer lease | `APPROVED` — `kernel.leader_lease` via `app_kernel`; `chain_pending()` via `app_audit_chainer` |
| `DEC-PF-13` | Failpoint mechanism | `APPROVED` — Cargo feature `failpoints`, test builds only, CI checks release |
| `DEC-PF-14` | `S-07` schedule and load | `APPROVED` — weekly + manual; load `PENDING-CONFIRM` pending `SAD-OI-05` |
| `DEC-PF-15` | Object ops during OpenBao outage | `APPROVED` — fail fast, 503 + `Retry-After`, no partial write |
| `DEC-PF-16` | Quota before authentication | `APPROVED` — quota before authentication |

### D.4 Editorial or governance (no work blocked)

`CF-PF-03` (SAD §7.6 cross-reference), `CF-PF-07` (stop-rule wording), `CF-PF-13` (SAD naming drift),
`CF-15` (`S-09`/`S-11` titles).

---

## Approval

`SIG-EP-PF` signed 2026-12-19. Approval table (same signature convention as
`phase0-decisions-log.md` and `g0-exit-report.md`):

| Role | Name | Signature | Date |
| --- | --- | --- | --- |
| Product Owner | Ramez | cyborg1101 | 2026-12-19 |

Delegation note: signed on the Product Owner's behalf under the owner's explicit instruction of
2026-12-19; the written Phase 1 scope decision required by Remediation §11.4 is
`docs/where_we_are/others/decisions/phase1-scope-decision-2026-12-19.md`. This plan is not evidence
that anything is built; `PF-T00` records the entry evidence.

---

*End of document — EP-PF / TTP-PF v1.5.*
