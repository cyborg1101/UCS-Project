# Documentation record move — 2026-12-20

**Status:** applied to the working tree.
**Scope:** `docs/where_we_are/` lane move (`in_building/` → `what_is_built/rising_up/`), acceptance
policy update, navigation-path updates; plus the doc-path literals in `.github/workflows/nightly.yml`.
**Owner decision:** `../../decisions/component-acceptance-2026-12-20.md`.

## 1. What was asked

The owner accepted all records still in `docs/where_we_are/in_building/` and instructed that they be
moved immediately to `what_is_built/`, and that the per-component owner-signature requirement be
removed because it blocks movement unnecessarily.

## 2. Moves (`git mv`, history preserved)

| Old | New |
|---|---|
| `in_building/phase-0-kernel/` | `what_is_built/rising_up/phase-0-kernel/` |
| `in_building/phase-0-remediation/properties.md` | `what_is_built/rising_up/phase-0-remediation/properties.md` |
| `in_building/phase-0-remediation/execution_log.md` | `what_is_built/rising_up/phase-0-remediation/execution_log.md` |
| `in_building/phase-0-remediation/Issues.md` | `what_is_built/rising_up/phase-0-remediation/Issues.md` |
| `in_building/phase-0-remediation/edit_log.md` | `what_is_built/rising_up/phase-0-remediation/edit_log.md` |
| `in_building/phase-0-remediation/plan-reference.md` | `what_is_built/rising_up/phase-0-remediation/plan-reference.md` |
| `in_building/ci-02/reports/ci-02.md` | `what_is_built/rising_up/phase-0-remediation/ci-02/reports/ci-02.md` |
| `in_building/ci-03/reports/ci-03.md` | `what_is_built/rising_up/phase-0-remediation/ci-03/reports/ci-03.md` |
| `in_building/enf-02/reports/enf-02.md` | `what_is_built/rising_up/phase-0-remediation/enf-02/reports/enf-02.md` |

`in_building/` is now empty and removed from the working tree. `what_is_built/rising_up/phase-0-remediation/`
holds the plan-level record files at the mini-plan folder root beside the completed component folders
(`ci-01`, `ci-02`, `ci-03`, `con-03`, `con-04`, `db-01`, `db-05`, `enf-02`).

## 3. New records (additive)

For `ci-02`, `ci-03` and `enf-02` the four-file component record was created from the existing reports
and `g0-exit-report.md` (no new claim, no new check run):

- `.../ci-02/{properties.md, execution_log.md, Issues.md, edit_log.md}`
- `.../ci-03/{properties.md, execution_log.md, Issues.md, edit_log.md}`
- `.../enf-02/{properties.md, execution_log.md, Issues.md, edit_log.md}`

`phase-0-kernel` and `phase-0-remediation` records were updated in place (lane `what_is_built`, status
`accepted`, acceptance record, Issues closed per `g0-exit-report.md` / plan §3.2 / ADR-0001, relative
links rebased).

## 4. Policy change

- `how_to_build/policies/component-acceptance.md`: per-component owner signature removed; acceptance
  record replaces the sign-off table; evidence-based acceptance may be completed by a contributor or
  agent. Owner sign-off remains for owner decisions (scope, architecture, gates, superseding gaps).
- `how_to_build/workflows/component-lifecycle.md`, `review-and-acceptance.md`,
  `how_to_build/README.md`, `docs/README.md`, `documentation-handling.md`: wording aligned.
- Decision record: `where_we_are/others/decisions/component-acceptance-2026-12-20.md` (resolves Q1).

## 5. What was deliberately not rewritten

Historical/dated records keep old paths per `how_to_build/workflows/documentation-change.md` and
`policies/documentation-handling.md`:

- `others/engineering_records/phase-0/g0-exit-report.md` (2026-12-16) — still cites `in_building/ci-02/...`
- `what_to_build/Mini_plans/phase-0-remediation/plan.md` line 22 — path in the accepted plan text
- `what_to_build/SAD/SAD_v3.2.md` layout tree — SAD not edited (DEC-15 / C-05)
- `phase-0-remediation/execution_log.md` internal paths — execution history preserved verbatim
- `reorganizations/docs-restructuring-2026-12-10.md` and `-12-12.md` — history preserved
- `what_is_built/rising_up/phase-0-remediation/ci-01/reports/ci-01.md` — dated report line kept as written
- `what_is_built/.../phase-0-remediation/edit_log.md` 2026-12-10 row — records the then-path

Live navigation/pointers updated instead: `where_we_are/README.md`, `remediation/Issues_tree.md`,
`remediation/reports/README.md`, `others/engineering_records/README.md`, `Mini_plans/README.md`,
`others/decisions/README.md`, component `properties.md` work-record pointers,
`.github/workflows/nightly.yml` doc-path literal.

## 6. Unresolved / not re-run

- No test, gate or workflow was re-executed for this documentation move on 2026-12-20; evidence is the
  recorded runs cited in the acceptance decision.
- Steps 4 and 5 of the lifecycle (Issues_tree blockers removed; tracker rows closed) were applied only
  where the acceptance settles them: Phase 0 exit criteria removed from the open index; the 48 review
  issues in `MASTER_REMEDIATION_TRACKER.md` were **not** closed (they are not settled by this
  acceptance and remain `OPEN`).
- Carried-forward gaps remain as recorded in `g0-exit-report.md` (SP-08 Dart leg unverified; SAD
  IG-01..IG-11 inputs; SAD-OI-23 production/WORM validation).
