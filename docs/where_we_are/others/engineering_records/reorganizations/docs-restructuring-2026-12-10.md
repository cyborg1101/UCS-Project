# Documentation restructuring report — 2026-12-10

| Field | Value |
|---|---|
| Date | 2026-12-10 |
| Baseline commit | `4af1473` (branch `main`, tree clean) |
| Scope | **Documentation paths, navigation, provenance and duplicate cleanup only.** No requirement, architecture, MVP scope, implementation state, issue state or code behaviour changed. |
| Authorisation | Owner instruction: "نفذ هذه الخطة كاملة" against `docs_restructuring_plan_v2.md` |
| Plan followed | §1–§13 of that plan, including the mandatory legacy-directory purge (§9.12) |

## 1. Before → after

**Before** — 8 immediate child directories:

```text
docs/
├── BRD Document/     SAD Document/     Implementation Plan/
├── architecture/     engineering/      remediation/
├── adr/              runbooks/
├── README.md   traceability.json
```

**After** — exactly 3 immediate child directories, plus the two permitted root files:

```text
docs/
├── README.md
├── traceability.json
├── what_to_build/     BRD/ SAD/ General_plans/ Mini_plans/
├── how_to_build/      workflows/ templates/ standards/ guidelines/ checklists/
└── where_we_are/      what_is_built/ in_building/ engineering_records/
                       remediation/ audits/ decisions/ evidence/
```

Verified: `ls -A docs` → `README.md how_to_build traceability.json what_to_build where_we_are`.

## 2. Moves and renames (all via `git mv`, history preserved)

| From | To |
|---|---|
| `BRD Document/BRD.md` | `what_to_build/BRD/BRD.md` |
| `BRD Document/Resources/MD/*.md` (8) | `what_to_build/BRD/resources/source-md/` |
| `BRD Document/Resources/TXT/*.txt` (7 kept) | `what_to_build/BRD/resources/source-txt/` |
| `SAD Document/HLD/SAD_v2-1.md` | `what_to_build/SAD/historical/SAD_v2-1.md` |
| `SAD Document/Resource/UCS_305_…md` | `what_to_build/SAD/resources/UCS_305_Functions_Layer_Classification.md` |
| `SAD Document/Resource/UCS_All_…md` | `what_to_build/SAD/resources/UCS_All_Functions_By_Module.md` |
| `SAD Document/Resource/UCS_Project_Handoff_Brief.md` | `where_we_are/evidence/handoff/UCS_Project_Handoff_Brief.md` |
| `SAD Document/Resource/مراجعة SSD.txt` | `where_we_are/audits/مراجعة-SSD.txt` |
| `architecture/SAD_v3.2.md` | `what_to_build/SAD/SAD_v3.2.md` |
| `architecture/Migration_Remediation_Plan_Phase0.md` | `what_to_build/Mini_plans/phase-0-remediation/plan.md` |
| `Implementation Plan/MVP_Implementation_Plan.md` | `what_to_build/General_plans/MVP_Implementation_Plan.md` |
| `Implementation Plan/Phase0_Kernel_TDD_Plan.md` | `what_to_build/Mini_plans/phase-0-kernel/plan.md` |
| `architecture/baseline/*` (6 files) | `where_we_are/evidence/phase-0/baseline/` |
| `architecture/spikes/SP-08.md` | `where_we_are/engineering_records/spikes/SP-08.md` |
| `architecture/decisions-log.md` | `where_we_are/decisions/phase0-decisions-log.md` |
| `architecture/phase0-execution-log.md` | `where_we_are/in_building/phase-0-remediation/execution_log.md` (**byte-identical**, SHA-256 `88e6210a…`) |
| `architecture/ci-01.md`, `ci-02.md`, `ci-03.md`, `db-01-role-inventory.md`, `db-parity-report.md`, `enf-02.md`, `m5-exit-audit.md` | `where_we_are/engineering_records/phase-0/` |
| `architecture/legacy-issue-register.md` | `where_we_are/remediation/legacy-issue-register.md` |
| `remediation/MASTER_REMEDIATION_TRACKER.md` | `where_we_are/remediation/` |
| `remediation/phase0/issues.md` | `where_we_are/remediation/phase0/issues.md` |
| `remediation/audits/review-2026-11-18.md` | `where_we_are/audits/review-2026-11-18.md` |
| `engineering/adr-0001-timer-recurrence-semantics.md` | `where_we_are/decisions/adr/` |
| `engineering/rls-threat-model.md` | `where_we_are/engineering_records/security/` |
| `engineering/phase0-hardening-and-repository-hygiene-report.md` | `where_we_are/engineering_records/phase-0/` |
| `engineering/documentation-reorganization-report.md` | `where_we_are/engineering_records/reorganizations/` |
| `engineering/agent-environment-v2-changelog.md` | `where_we_are/engineering_records/agent-environment/` |
| `engineering/agent-environment.md` | `how_to_build/guidelines/` |
| `engineering/agent-evaluation.md` | `how_to_build/guidelines/` |
| `engineering/README.md` | `where_we_are/engineering_records/reorganizations/legacy-indexes/engineering-README.md` |
| `remediation/README.md` | `where_we_are/engineering_records/reorganizations/legacy-indexes/remediation-README.md` |
| `adr/TEMPLATE.md` | `how_to_build/templates/adr-template.md` |
| `adr/README.md` | `how_to_build/guidelines/adr-process.md` |
| `runbooks/README.md` | `how_to_build/guidelines/runbook-index.md` |
| `BRD Document/How to write BRD.txt` | `how_to_build/guidelines/brd-authoring.md` (content unchanged, extension changed) |

**62 files at baseline → 61 retained + new READMEs/templates/records.** No file content was rewritten except the two relocation notes in `adr-process.md` and `runbook-index.md` (path statements only), the path line in `agent-environment.md`, and the reference updates listed in §5.

## 3. Merges

None. No document's content was merged into another. The former `docs/engineering/README.md` and
`docs/remediation/README.md` were **preserved as historical files** and their *rules* restated in the
new `where_we_are/remediation/README.md` and `where_we_are/engineering_records/README.md`; the originals
were not deleted.

## 4. Deletions (exact byte-identical duplicates only)

| Deleted path | SHA-256 | Identical to | Reference scan |
|---|---|---|---|
| `docs/BRD Document/Resources/TXT/General Features.txt` | `9b53566303178f7c643b64e3423564146db9f6052ea138a00d51027a79ddf1e5` | `what_to_build/BRD/resources/source-md/General Features.md` | Repository-wide grep: **zero** references outside the resource archive |
| `docs/BRD Document/Resources/TXT/General Features v2.txt` | `37ed3d30db8f1a26e0f2708603c88c4e44a4a917ab5a580084add88d11bb573e` | `what_to_build/BRD/resources/source-md/General Features v2.md` | Same: **zero** references |

Verified with `cmp`: both pairs are byte-identical. Markdown kept as canonical (richer representation;
no provenance evidence made TXT the original).

**Nothing else was deleted.** In particular all of these were retained, per the plan's
"not approved for deletion" list: every historical SAD/BRD version, every audit, report, decision log,
execution log, tracker and baseline artifact, the Admin v3 / Lecturer v2 MD-TXT pairs (they differ), the
Student V2 pair (differs substantially), `SAD_v2-1.md`, `legacy-issue-register.md`, and the ADR/runbook
indexes.

## 5. Reference updates (active references only)

| File | Change |
|---|---|
| `server/xtask/src/check_doc.rs` | SAD path → `docs/what_to_build/SAD/SAD_v3.2.md` (gate input + 2 in-crate tests) |
| `server/xtask/src/check_trace.rs` | matrix path → `docs/what_to_build/SAD/sad-0.8-status.md` |
| `legacy/ts-kernel/tools/ci/traceability/required-ids.ts` | `PHASE0_PLAN_PATH` → `docs/what_to_build/Mini_plans/phase-0-kernel/plan.md` |
| `tools/dev/make_gate_fixtures.py` | fixture SAD path (4 sites) |
| `.github/workflows/ci.yml` | stage-8 SAD glob → `docs/what_to_build/SAD/SAD_v*.md` |
| `.github/workflows/nightly.yml`, `contracts/*`, `db/*`, `tools/codegen/*`, `legacy/README.md`, `legacy/…/k05,k12 tests`, `mobile/…/ums_api.dart`, `server/xtask/sql-policy.toml` | path literals updated |
| `.gitattributes`, `.gitignore`, `.github/CODEOWNERS` | baseline/CODEOWNERS paths updated |
| `README.md`, `AGENTS.md`, `CONTRIBUTING.md`, `SECURITY.md`, `justfile`, `.github/pull_request_template.md` | authoritative-document tables and path literals updated |
| `.opencode/README.md`, `.opencode/context/{source-map,repository-map,known-missing-paths,handoff-protocol}`, `.opencode/agents/*`, `.opencode/commands/*`, `.opencode/skills/*` | navigation maps and source references updated to the three-domain tree |

`docs/traceability.json` was **kept at its existing path** and not relocated: its two consumers
(`check-traceability.ts`, `required-ids.ts`) resolve it by path, and moving it needs its own consumer
audit. Only the plan path *inside* the JSON was updated.

**Historical records inside `docs/` were deliberately not rewritten.** Their old paths describe what was
true when they were written; this report is the mapping they need.

## 6. Component ledger created

| Lane | Component | Basis |
|---|---|---|
| `what_is_built/` | `ci-01` | Accepted on observed run `48109686742` (execution log §19.9) |
| `what_is_built/` | `db-01` | M4 role/policy inventory complete (execution log §12.2) |
| `what_is_built/` | `db-05` | EC-16 parity report complete (execution log §13.2) |
| `what_is_built/` | `con-03` | `cargo xtask vectors` PASS, 41 cases (M5 audit §6) |
| `what_is_built/` | `con-04` | `cargo xtask gen` PASS, 7 artefacts (M5 audit §6) |
| `in_building/` | `phase-0-kernel` | Plan-level record; K-01..K-15 transcribed, no component accepted |
| `in_building/` | `phase-0-remediation` | Plan work record; M0..M8 + open EC |

Plus `in_building/Issues_tree.md` (48 review issues + 8 open exit criteria, blockers first).

**Deliberately not created:** folders for plan tasks that have evidence but no owner-accepted acceptance
decision (DB-02/03/04/06/07/08, CON-01/02, CI-02/03, DOC-01/02/03, ENF-01/02, WEB-*, MOB-*). The plan
forbids empty/placeholder folders and forbids calling a task accepted without an acceptance decision.
This is an owner decision (Q1 in `where_we_are/README.md`), not an omission.

## 7. Unresolved owner decisions

| # | Question | Blocking? |
|---|---|---|
| Q1 | Is documentation-level evidence enough to accept the remaining executed tasks, or does each need its own acceptance decision? | No — no move depends on it |
| Q2 | Does `legacy-issue-register.md` hold state not in the Master Tracker? | No — retained unchanged |
| Q3 | Which BRD MD/TXT variant is authoritative where content differs? | No — both retained |
| Q4 | Is `brd-authoring.md` still a live standard or historical guidance? | No — retained as guidance |
| Q5 | Is the remediation plan a canonical mini plan or a work plan? | **Resolved by this restructuring as a canonical mini plan** with a separate work record; confirm or reverse |
| — | `CI-01..CI-06` review-issue prefix vs `CI-01..CI-03` plan-task prefix | No — both retained, collision documented |
| — | ADR filename format: SAD `ADR-05-…` vs existing `adr-0001-…` | No — existing file not renamed |

## 8. Verification

| Check | Result |
|---|---|
| `ls -A docs` immediate children | `{README.md, how_to_build, traceability.json, what_to_build, where_we_are}` — invariant met |
| Legacy directories remaining | none (`BRD Document`, `SAD Document`, `Implementation Plan`, `architecture`, `engineering`, `remediation`, `adr`, `runbooks` all removed) |
| `git diff --stat -M` | renames only for documents; new files are the READMEs/templates/records |
| Execution log integrity | SHA-256 identical to the pre-move blob (`88e6210a…`), 1,189 lines before and after |
| Duplicate deletions | `cmp` verified byte-identical; hashes recorded in §4 |
| Old-path scan (active files) | zero hits for `docs/(BRD Document\|SAD Document\|Implementation Plan\|architecture/\|engineering/\|remediation/\|adr/\|runbooks/)` outside `docs/` |
| Code/config/test/migration changed? | only doc-path literals listed in §5 — no behaviour change |
| Component in two lanes? | no (`git status` shows each record in one lane) |
| `cargo xtask check-doc` | see the commit message / follow-up note — the gate reads the SAD at its new path |
| Documentation-validation CI added? | **none** — deliberately, per plan §1.2 |

**Not done, deliberately:** no commit or push was implied by the plan; this change was committed and
pushed only because the owner instructed full execution of the plan in a repository whose workflow
commits documentation changes.
