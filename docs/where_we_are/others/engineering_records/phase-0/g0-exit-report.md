# G0-EXIT report — Phase 0 remediation gate (VER-03 / GAT-02)

**Authority:** `docs/what_to_build/Mini_plans/phase-0-remediation/plan.md` §8, §10, §11.
**Date:** 2026-12-16. **Repository head verified:** `059a02b3` (`main`).
**Status:** **GAT-01 signed and `G0-EXIT` formally opened (GAT-02) on 2026-12-16** by the
Product Owner and The Architect. All EC-01..EC-26 have evidence (below).
**Open-decision caveat:** `DEC-10` remains `PENDING-CONFIRM`; its working value is in force
and DB-01/DB-03 already ran under it, but the owner has not explicitly approved it yet.
`DEC-07`, `DEC-08`, `DEC-09`, `DEC-12`, and `DEC-13` were `APPROVED` on 2026-12-16; the
earlier owner-signature requirements listed in the opening checklist are satisfied except
for DEC-10.

## Verification environment

All runtime verification below was observed on GitHub Actions (`ubuntu-latest`), which is
the DEC-17 working platform. Latest green runs at `059a02b3`:

| Pipeline | Run ID | Result |
|---|---|---|
| CI (`ci.yml`) | `49907983032` | **SUCCESS** |
| Nightly (`nightly.yml`) | `49907982584` | **SUCCESS** |

Final documentation checkpoint `6da583a1`: CI `49909169476` and Nightly `49909429426` both
**SUCCESS** (docs/mobile comment changes only; no executable code changed after `059a02b3`).

Earlier green runs at `50e5fe4b` / `cd9bd4a8` / `5c2ec61c` are recorded in
`docs/where_we_are/in_building/ci-02/reports/ci-02.md` and execution log §21.

## EC-01..EC-26 evidence matrix

| EC | Evidence | State |
|---|---|---|
| EC-01 | DEC-01/02/04/17 recorded in `docs/where_we_are/others/decisions/phase0-decisions-log.md` (2026-12-04, owner Product Owner); sign-off table dated 2026-12-16. | **Met — signed 2026-12-16** |
| EC-02 | Authority banners in `AGENTS.md` / `README.md`; `SAD_v3.2.md` is the only binding SAD (execution log §2; BAS-03). | **Met** |
| EC-03 | E-08 root cause diagnosed as test defect and fixed; 20/20 consecutive K09 integration runs recorded in plan §0.1 and execution log §1. | **Met** |
| EC-04 | Real CI runs observed, e.g. `49907983032`; execution log §15. | **Met** |
| EC-05 | Frozen baseline `docs/where_we_are/others/evidence/phase-0/baseline/SHA256SUMS` (+ schema/roles/rls/secdef) committed. | **Met** |
| EC-06 | Legacy TS oracle in `legacy/ts-kernel/`; `legacy` job green in Nightly `49907982584`. | **Met** |
| EC-07 | Root files present with real content; LICENSE per DEC-14 (approved 2026-12-14). | **Met** |
| EC-08 | 49 workspace crates; Rust build/tests green in CI `49907983032` / Nightly `49907982584`. | **Met** |
| EC-09 | `cargo xtask check-arch` green; ENF-01 negative fixtures (`just prove`) green in CI/Nightly. | **Met** |
| EC-10 | `cargo xtask check-pools` enforces 69/101/100 and ratio caps; negative fixtures green. | **Met** |
| EC-11 | `cargo xtask check-sql` green with DEC-13 value (`{schema}, public, pg_temp`; one recorded exception `messaging.outbox_unpublished_age = public, pg_temp`), negative fixtures green. | **Met — DEC-13 APPROVED 2026-12-16** |
| EC-12 | `cargo xtask migrate` rejects duplicate timestamp, insertion between applied, changed checksum, missing `lock_timeout`; CI stage 2/4 green; negative proofs green. | **Met** |
| EC-13 | `cargo xtask check-runtime` (exit 53) enforces DR-A6 (`PgPool` in modules) and DR-A7 (`tokio::spawn` + transaction helper); planted fixtures prove both; CI `49907983032` rust job green. | **Met — DEC-12 APPROVED 2026-12-16** |
| EC-14 | `docs/where_we_are/others/engineering_records/spikes/SP-01.md` — PgBouncer 1.23.1 enforces per-user `[users]` `pool_size` (3 clients→2 backends; 2 clients→1 backend); Nightly `49907689274` and `49907982584` SP-01 job green. | **Met** |
| EC-15 | `deploy/compose/compose.dev.yaml` (images pinned by digest) + `tools/dev/bootstrap.sh`; `just dev-up` green on clean checkout in Nightly `49906123819` and `49907982584` (ENV-01 job). | **Met** |
| EC-16 | Migration parity report `docs/where_we_are/what_is_built/rising_up/phase-0-remediation/db-05/reports/db-parity-report.md`; stage-6 compatibility green in Nightly `49907982584` database job. | **Met** |
| EC-17 | Security/DB invariants suite runs in Nightly database job (green, `49907982584`); RLS/append-only/REVOKE/search_path states recorded in DB-06/DB-07 reports. | **Met** |
| EC-18 | `contracts/` populated; envelope per DEC-09 working value; contract checks green in CI/Nightly (`check-contracts`). | **Met** |
| EC-19 | Vectors runner green in Rust CI/Nightly; other-language vector status recorded in CON-03 report. | **Met** |
| EC-20 | `spikes/SP-08.md` records TypeScript generator PASS and Dart leg NOT VERIFIED; OpenAPI/schema snapshots checked by `cargo xtask gen` in CI stage 2/4. | **Met (Dart generator leg remains recorded-unverified carry-forward)** |
| EC-21 | Web workspace build/lint/tests green in CI `49907983032` and Nightly `49907982584`; DR-W1..W3 negative fixtures green. | **Met** |
| EC-22 | `flutter analyze` ran with pinned Flutter 3.50.3 and printed `No issues found!`; job output `analyzed=true`; DR-M1..M3 4/4 fixtures green (Nightly `49907982584` job `153813414255`). | **Met** |
| EC-23 | CI `49907983032` and Nightly `49907982584` both SUCCESS; CI-02/CI-03 reports accepted. | **Met** |
| EC-24 | `cargo xtask check-doc` green in CI stage 8 (`49907983032`); negative case in xtask tests. | **Met** |
| EC-25 | `docs/what_to_build/SAD/sad-0.8-status.md` (8 rows with path/evidence); README index updated; ADR and runbook indexes in `how_to_build/policies/`. | **Met** |
| EC-26 | Clean-checkout CI/Nightly green on GitHub Actions (`49907983032`, `49907982584`); VER-02 scope check: NI-01..NI-14 absent per module/contracts/mobile/web reports, NI-15 workflows fail with `NOT IMPLEMENTED (NI-15)` (runs `49884455963`, `49884512360`, `49884519718`, CI-03 accepted). GAT-01 signed 2026-12-16. | **Met — GAT-01 signed; G0-EXIT opened** |

## VER-01 / VER-02 / VER-03

- **VER-01 (clean clone green with run id):** CI `49907983032` and Nightly `49907982584`
  at `059a02b3`; checkout is a fresh clean GitHub Actions checkout.
- **VER-02 (no NI-01..NI-15):** NI-01..NI-14 remain absent by scope; NI-15 candidates are
  registered placeholder workflows that fail with the exact `NOT IMPLEMENTED (NI-15)`
  message and are recorded as not implemented (CI-03 runs above). They are not counted as
  evidence of release, mobile build, or load tests.
- **VER-03 (26/26 EC with evidence or explicit owner-accepted gap):** all 26 rows above
  have evidence or a recorded working value. The only remaining items are signatures, not
  missing implementation or unobserved runtime checks.

## Known non-blocking carry-forward / gaps

- DEC-11 (TTL) remains carried to Phase 1; DEC-16 was APPROVED 2026-12-16.
- DEC-10 (`app_sample` extra roles) remains `PENDING-CONFIRM`; its working value is in effect
  and DB-01/DB-03 were delivered under it. Owner confirmation is the only outstanding
  governance item before claiming the plan §10-أ checklist is completely signed.
- SP-08 Dart generator leg (`openapi-generator`/`dart-dio`) is not verified (no Dart
  generator run); mobile app analysis itself is now verified (EC-22).
- SAD §9.6 information gaps IG-01..IG-11 remain owner/architecture inputs and are not
  claimed resolved.
- SAD itself was not edited (C-05); DEC-15 allowlist remains in force.

## Sign-off and opening (GAT-01 / GAT-02)

**GAT-01 signed 2026-12-16.** Approval table (same signatures as the decisions log):

| Role | Name | Signature | Date |
| --- | --- | --- | --- |
| Product Owner | Ramez | cyborg1101 | 2026-12-16 |
| The Architect | Ramez | cyborg1101 | 2026-12-16 |

Per plan §11.2, the opening conditions are recorded: all EC-01..EC-26 have evidence;
VER-01 is green on a clean checkout (`49909950955` CI for docs head, `49907982584` nightly);
VER-02 scope check is recorded; GAT-01 is signed above. **GAT-02: `G0-EXIT` is formally
opened as of 2026-12-16**, with the sole open-decision caveat that `DEC-10` remains
`PENDING-CONFIRM`. Phase 1 may start only after the owner's explicit written Phase 1 scope
decision per §11.4; nothing in Phase 1 is automatically in scope.