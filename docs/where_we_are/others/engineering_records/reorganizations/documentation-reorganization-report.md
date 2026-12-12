# Documentation Reorganization Report

**Date:** 2026-11-19
**Scope:** Documentation structure and references only. No application code, database migration, test, requirement, MVP scope or architecture decision was changed.
**Status:** Executed and verified in the local working tree. Not committed or pushed.

## 1. Before

```text
docs/
├── BRD Document/                    (BRD.md, writing guide, Resources/MD, Resources/TXT)
├── SAD Document/                    (HLD/SAD_v2-1.md, Resource/)
├── Implementation Plan/             (MVP plan, Phase 0 plan)
├── engineering/                     (ADRs, environment, evaluation, hardening report, RLS threat model)
├── audits/
│   └── review-2026-11-18.md
├── issues/
│   └── phase0/
│       └── issues.md
├── remediation/                     (untracked Master Tracker only)
└── traceability.json
```

The working tree already contained untracked user changes: `docs/audits/review-2026-11-18.md` and `docs/remediation/MASTER_REMEDIATION_TRACKER.md`. They were preserved; no content was reverted.

## 2. After

```text
docs/
├── README.md                        (new navigation guide)
├── BRD Document/
│   ├── BRD.md
│   ├── How to write BRD.txt
│   └── Resources/{MD,TXT}/
├── SAD Document/
│   ├── HLD/SAD_v2-1.md
│   └── Resource/
├── Implementation Plan/
│   ├── MVP_Implementation_Plan.md
│   └── Phase0_Kernel_TDD_Plan.md
├── engineering/
│   ├── README.md                    (new)
│   ├── agent-environment.md
│   ├── agent-environment-v2-changelog.md
│   ├── agent-evaluation.md
│   ├── adr-0001-timer-recurrence-semantics.md
│   ├── phase0-hardening-and-repository-hygiene-report.md
│   ├── rls-threat-model.md
│   └── documentation-reorganization-report.md
├── remediation/
│   ├── README.md                    (new)
│   ├── MASTER_REMEDIATION_TRACKER.md
│   ├── audits/
│   │   └── review-2026-11-18.md
│   └── phase0/
│       └── issues.md
└── traceability.json
```

## 3. Files moved

| From | To | Method / note |
|---|---|---|
| `docs/issues/phase0/issues.md` | `docs/remediation/phase0/issues.md` | `git mv`; content unchanged (0 insertions/deletions in the staged rename) |
| `docs/audits/review-2026-11-18.md` | `docs/remediation/audits/review-2026-11-18.md` | `mv`; historical body preserved, a dated relocation note was added at the top |
| `docs/remediation/MASTER_REMEDIATION_TRACKER.md` | unchanged location | Already present as an untracked user file; only stale internal path references were updated |

Empty `docs/issues/` (including `phase0/`) and `docs/audits/` were removed after all files were moved.

## 4. Files updated

| File | Change |
|---|---|
| `AGENTS.md` | Source-of-truth table updated; added decision precedence, remediation/audit/engineering rows, tracker rules and `docs/README.md` navigation. |
| `README.md` | Authoritative-document table, tree description and remediation references updated to the new paths. |
| `.opencode/context/source-map.md` | Reworked into a task-to-authoritative-source table; added remediation, audit and engineering sources, conflict rules and tracker/audit rules. |
| `.opencode/context/repository-map.md` | Docs map updated; added `docs/README.md`, `docs/remediation/`, `audits/`, `phase0/`; recorded the reorganization. |
| `.opencode/context/known-missing-paths.json` | Snapshot date updated; recorded the absent reconciliation audit without inventing content. |
| `.opencode/context/handoff-protocol.md` | Added reference-file reading, new-issue recording, Master Tracker update, evidence and owner-decision rules. |
| `.opencode/agents/ucs-orchestrator.md` | Phase 0 issue path updated; tracker, audit and engineering sources added. |
| `.opencode/skills/ucs-project-context/SKILL.md` | Remediation path updated; tracker/audit/engineering sources added. |
| `docs/engineering/phase0-hardening-and-repository-hygiene-report.md` | Stale `docs/issues/phase0/issues.md` references updated to the new path. |
| `docs/remediation/MASTER_REMEDIATION_TRACKER.md` | Internal table and execution-order references updated to the new audit/tracker paths. |
| `docs/README.md` | New: directory ownership, source by question, document classes, naming, plan/report/audit distinctions and conflict rule. |
| `docs/remediation/README.md` | New: central tracker rules, audits, phase specifications, unique IDs and closure evidence rules. |
| `docs/engineering/README.md` | New: engineering record classes, ADR status rule and evidence rules. |

No BRD, SAD, MVP plan, Phase 0 plan or `traceability.json` content was modified.

## 5. Old references resolved

Searched the repository (excluding `node_modules` and `.git`) for `docs/issues`, `docs/audits`, `MASTER_REMEDIATION_TRACKER`, `review-2026-11-18` and `reconciliation-audit`.

Active instructions and navigation references now point to:

- `docs/remediation/MASTER_REMEDIATION_TRACKER.md`
- `docs/remediation/phase0/issues.md`
- `docs/remediation/audits/review-2026-11-18.md`
- `docs/engineering/`

Intentional historical references remain only in:

- `docs/remediation/audits/review-2026-11-18.md` — the original audit body instructs copying the report to the old path. The body is preserved as history, with a dated relocation note at the top.
- `.opencode/context/repository-map.md` — a historical sentence records that the old `docs/issues/`/`docs/audits/` paths no longer exist.

## 6. Files that could not be moved or found

- `docs/remediation/audits/reconciliation-audit-2026-11-19.md` is listed in the target layout but does not exist in the repository. No content was invented. Its absence is recorded in `.opencode/context/known-missing-paths.json`. When a real reconciliation audit exists, add it under `docs/remediation/audits/`.
- No other source file was missing. The BRD resources, SAD resources, both plans, engineering reports and `traceability.json` were present and were left in place.

## 7. Conflicts and owner decisions

None. This task changed documentation organization and navigation only. It did not change accepted MVP scope, requirements, architecture, security behavior or implementation status.

The existing `MASTER_REMEDIATION_TRACKER.md` remains a recorded status source, not proof of closure. Its own open owner decisions were left untouched.

## 8. Verification

| Check | Result |
|---|---|
| `node tools/ci/check-agent-config.mjs` | **PASS** — `check:agent-config OK — OpenCode V1 permission maps validated for 10 agents.` |
| `node node_modules/tsx/dist/cli.mjs tools/ci/check-traceability.ts` | **PASS** — `31 required Phase 0 IDs covered, 5 documented exclusions.` Existing warnings for partial K-11, E-06 and G2 remain; this task did not change them. |
| Static existence check of all `docs/...` targets referenced by AGENTS, context, Skills, agents, README and engineering docs | **PASS** for existing targets; the only missing target detected was the intentionally documented `docs/kernel-guide.md`, plus the historical old-path sentence in `repository-map.md`. |
| Re-grep for old paths | Only the intentional historical references described in §5 remain. |
| `git status` / `git diff` scope | No `apps/`, `libs/`, `db/`, `tests/`, `tools/`, `package.json`, migration or test file changed. |
| Dedicated documentation-link checker | **NOT RUN** — no such checker exists in the repository. The static existence check above was used instead. |
| Full `npm run check` | **NOT RUN** — this documentation-only change did not modify executable code; the relevant documentation gates above were run. |
| `git commit` / `git push` | **NOT RUN** by instruction. |

## 9. Git diff summary (observed)

Tracked changes:

```text
 .opencode/agents/ucs-orchestrator.md                         |  4 +-
 .opencode/context/handoff-protocol.md                        | 42 +++++++++++
 .opencode/context/known-missing-paths.json                   |  5 ++-
 .opencode/context/repository-map.md                          | 12 +++--
 .opencode/context/source-map.md                              | 49 +++++++++++----
 .opencode/skills/ucs-project-context/SKILL.md                | 11 +++--
 AGENTS.md                                                    | 31 ++++++++++--
 README.md                                                    | 17 +++++--
 docs/engineering/phase0-hardening-and-repository-hygiene-report.md | 8 ++--
 9 files changed, 137 insertions(+), 42 deletions(-)
```

Staged rename:

```text
 docs/{issues => remediation}/phase0/issues.md | 0
```

Untracked (new or pre-existing user work):

```text
 docs/README.md
 docs/engineering/README.md
 docs/engineering/documentation-reorganization-report.md
 docs/remediation/MASTER_REMEDIATION_TRACKER.md   (pre-existing user work)
 docs/remediation/README.md
 docs/remediation/audits/                          (moved review)
```

## 10. Remaining risks / next action

- The Master Tracker and audit were untracked user work at the start. They were preserved and only path references were edited; the owner should review and commit them together with this reorganization.
- The reconciliation audit expected by the target layout is genuinely absent. Add it only from real reconciliation evidence.
- Run the repository's normal review/commit workflow when ready. No commit or push was performed.
