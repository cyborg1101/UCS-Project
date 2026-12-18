# PF plan reconciliation — v1.1 → v1.2 (2026-12-17)

**Subject:** `docs/what_to_build/Mini_plans/phase-pf-platform-foundations/plan.md`
**Repository head checked:** `a681a5e` on `main` (2026-12-17)
**Input reviewed:** the English v1.1 text supplied outside the repository (1315 lines) and the in-repo
Arabic v1.0 (git history).
**Output:** v1.2, status unchanged: *Draft for approval — unsigned*. Nothing here approves the plan.

This record follows `docs/how_to_build/standards/evidence-standard.md`. "Read" means a repository file was
opened. "Ran" means a command was executed and its output observed. "Recorded" means taken from another
repository document and not re-run.

## 1. What was executed

| Check | Command | Result | Date / commit |
|---|---|---|---|
| ENF-01 negative proofs | `python3 tools/dev/prove_gates.py` | `ENF-01: 35/35 proofs hold`, exit 0 — `PASS` | 2026-12-17, `a681a5e` |
| Documentation gate | `server/target/debug/xtask check-doc --root .` (pre-built binary) | `PASS (0 unrecorded violations, 15 recorded exception(s))`, exit 0 — `PASS` | 2026-12-17, `a681a5e` plus the working-tree edits of this change (re-run after this record was added: see the commit message) |
| Build / tests | not run (docs-only change; ~1 GB RAM sandbox) | `NOT RUN` | — |
| Plan structure | scripted check of the assembled v1.2: code fences balanced (26), no heading-level jumps, every `PF-T00..27`, `XC-PF-01..15`, `DEC-PF-01..16`, `CF-PF-01..13`, `R-PF-01..15`, `PFP-01..09`, `IN-01..22`, `OUT-01..11` and every test ID family listed in Appendix C present | all present — `PASS` (a text check, not a semantic review) | 2026-12-17 |

## 2. Layout defects fixed (no change of meaning)

| Defect in v1.1 | Fix in v1.2 |
|---|---|
| Chat preamble and epilogue (change report, traceability summary, open decisions, limits) inside the file | Removed from the plan. Their substance is in §0.6 (revision history), this record, and Appendix D |
| Headings lost their `#` markers; `rust` fences had no opening/closing markers | Headings and fences restored; heading hierarchy checked |
| Generic type parameters stripped as HTML (`Result;`, `Vec,`, `Arc }`, `Option)>`) | Restored as **sketches** and labelled "Sketch only". They are intent, not final signatures |
| Placeholder text lost (`EV-PF--`, `test(): red — .`) | `EV-PF-<task>-<seq>` restored; commit grammar restored with a `[TBC]` note (§7.3) |
| `XC-nn` ids vs convention `XC-PF-nn` | Renamed in presentation only; numbers unchanged (§0.9) |
| No orientation for readers | "Reading guide for agents", verified-state table (§0.7), identifier index (App. C), consolidated owner decisions (App. D) |

## 3. Claims checked against the repository

| # | v1.1 claim | Evidence | Result | Change in v1.2 |
|---|---|---|---|---|
| 1 | Phase 0 gate open, `EC-01..26` evidenced | Read `phase-0/g0-exit-report.md` (CI `49907983032`, Nightly `49907982584` — recorded, not re-run) | Consistent | `EN-01`, `EN-05`, `EN-06` marked *Met (recorded)* |
| 2 | `DEC-08/09/12/13` are working values; `DEC-13` is the top blocker | Read `phase0-decisions-log.md`: all approved 2026-12-16; only `DEC-11` carried | **Outdated** | §2.2, §9.3, §6.2, §14 (`R-PF-03`) updated; `STOP-B` no longer applies to new SQL functions |
| 3 | SAD is a draft | Read SAD §0.1: `Status: Approved` (commit `e9fd30d`); item tags still `[P]`/`[Open]` | **Outdated** at document level | §0.7 states both; `docs/README.md` and `what_to_build/README.md` corrected |
| 4 | Entry conditions `EN-01..07` | Read sources | `EN-02`, `EN-03`, `EN-04`, `EN-07` have **no evidence** | §2.1 marks them unmet; Appendix D.1 lists the owner decisions |
| 5 | Kernel tables/functions are PF deliverables (`kernel.outbox`, `job_schedule`, lease functions, `relay_batch`, partition functions) | Read `db/migrations/_platform/V202612061010..V202612061100`, `tenancy/V202612061035` | **Already migrated** | §6.1 split into 6.1.1 (migrated) and 6.1.2 (PF-created); cards `T11`, `T12`, `T16` corrected |
| 6 | Objects PF must create | Same migrations | `kernel.leader_lease`, idempotency table, `inbox`, `consumer_offset`, `dead_letter`, `dlq_*()`, `identity/*` **absent** | Kept as PF deliverables |
| 7 | Stage 6 tests new migrations against the R0 snapshot | Read `db/tests/stage6-compat.sh`: it asserts the recorded result that the chain does **not** apply to the snapshot (rebuild, `CF-08`, `AD-09`) | **Conflicts** | `DBM-02` rewritten (§6.3); no delta-compatibility claim |
| 8 | `check-trace` reads test tags | Read `server/xtask/src/check_trace.rs`: only the SAD §0.8 status matrix | **Not implemented** | §7.6 says it must be extended; owner `PF-T21` |
| 9 | `ums-server` skeleton | Read `server/bin/ums-server/src/main.rs`, `pools/` | Six roles exit 78; unknown role exit 64; pools for 4 roles only | §5.15 and §0.7 |
| 10 | Vectors | Read `contracts/test-vectors/*` | `money`, `bigint`, `public-id`, `time` implemented; `cbor-deterministic`, `cose-sign1`, `ble-rotating-token`, `kek-off`, `close-code` declared only | §0.7, `PF-T04`/`T05` |
| 11 | Compose environment | Read `deploy/compose/compose.dev.yaml` | PostgreSQL 17 + PgBouncer 1.23.1 only | `PF-T20` says "extended" |
| 12 | CI stages | Read `.github/workflows/ci.yml` | Stages 1–8 exist; no stage 9; `release.yml` etc. fail NI-15 | §10 |
| 13 | Spikes | Read `engineering_records/spikes/` | `SP-01` PASS; `SP-08` TS PASS, Dart NOT VERIFIED; `SP-03..07` not started; no top-level `spikes/` | `PF-T23`, `PF-T24`, `XC-PF-07` |
| 14 | ADR numbers 39–46 for PF decisions | Read `adr-process.md`, ADR folder | No allocation process; no SAD-numbered ADR file; one engineering ADR (`adr-0001`, proposed) | New `CF-PF-12`; numbers shown as *proposed* |
| 15 | Docs paths `docs/architecture/`, `docs/adr/` | Repository tree | The repo uses `what_to_build/` and `where_we_are/` | `CF-PF-01` resolved in practice |
| 16 | Envelope has the fields needed for ordering | Read `envelope.schema.json` (eight fields) vs `kernel.aggregate_sequence`, `next_aggregate_seq` | Ordering fields not carried by the eight | New `CF-PF-11` |
| 17 | SAD names `writer_lease_*()` | Migrations: `acquire_lease/renew_lease/release_lease` | Name drift | New `CF-PF-13`; plan follows migrated names |
| 18 | `search_path` text | SAD §12.2 vs `DEC-13` / `sql-policy.toml` | SAD text not amended (`CF-06`) | `CF-PF-13`, §6.2 |
| 19 | Evidence labels | Read `evidence-standard.md`: `PASS/FAIL/BLOCKED/NOT RUN` | v1.1 used `NOT-VERIFIED` as a record value | §13.1 maps it; "Not verified" kept only as the criterion-level phrase |

## 4. Not verified (deliberately)

- The test content of the 159 unit and 220 integration legacy tests, and the `K-03..K-12` parity rows: taken from the
  Remediation Plan, not recounted.
- All design statements about Rust crates (§5). They describe intended behaviour; the crates are skeletons.
  Their generic signatures were reconstructed and are sketches.
- Library choices and numeric profiles (`DEC-PF-*`): not decided by this document.
- CI run results in `g0-exit-report.md`: recorded, not re-run.
- No Rust build or test was run in this change.

## 5. Owner decisions this record could not make

Consolidated in the plan's Appendix D. In short: `SIG-EP-PF`; `AD-01` and the Phase 1 scope decision;
`CF-01` / `SAD-OI-13` and `SAD-OI-19` (entry conditions); `DEC-11`; `ADR-0001`; `CF-PF-11` (blocks
`PF-T12` Envelope generation); `CF-PF-12`; and `DEC-PF-01..16`.

## 6. Drift found but intentionally not edited

These are outside the requested file, or historical records that must not be rewritten:

| Item | Where | Why left |
|---|---|---|
| `AGENTS.md` authority notice still names Phase 0 remediation as the execution plan | `AGENTS.md` | Agent-governance file; the owner changes authority statements |
| `sad-0.8-status.md` describes pre-closure state (e.g. deployment and some decisions) | `docs/what_to_build/SAD/sad-0.8-status.md` | `PF-T27` owns its update; `check-trace` reads it |
| SAD title line still says "Draft for Approval" while `§0.1` says Approved | `SAD_v3.2.md` | Binding architecture document; edit requires the SAD author |
| `BRD/BRD.md` status "Draft for Approval" | BRD | Not checked against any approval record |
| Untracked `artifacts/` directory | repository root | Pre-existing, not part of this change |

## 7. Index documents updated

`docs/README.md`, `docs/what_to_build/README.md`, `docs/what_to_build/Mini_plans/README.md`,
`docs/how_to_build/standards/identifier-conventions.md`,
`docs/where_we_are/others/engineering_records/README.md` — PF version and identifier ranges (`IN-22`,
`OUT-11`, `XC-PF-15`, `DEC-PF-16`, `CF-PF-13`, `R-PF-15`, `PFP-09`), SAD status wording, and this folder.
