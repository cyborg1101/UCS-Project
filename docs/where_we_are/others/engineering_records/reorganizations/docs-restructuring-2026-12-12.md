# Documentation restructuring — 2026-12-12

**Status:** applied to the working tree, committed as one restructuring commit.
**Scope:** `docs/` only, plus the doc-path literals in root/config/tooling files that point into it.
**Predecessor:** `docs-restructuring-2026-12-10.md` (the pass that created the current three-domain
layout). This pass changes the `docs/` **internal** shape; it does not re-open any decision recorded
there.

## 1. What was asked

Restructure the whole `docs/` tree into:

```text
docs/
├── what_to_build/
│   ├── BRD/
│   ├── SAD/
│   ├── General_plans/
│   │   └── rising_up/
│   └── Mini_plans/
├── how_to_build/
│   ├── workflows/
│   ├── templates/
│   ├── standards/
│   └── policies/
└── where_we_are/
    ├── what_is_built/
    │   └── rising_up/
    │       └── [Mini Plan]/
    │           └── [Completed Component]/
    │               ├── properties.md
    │               ├── execution_log.md
    │               ├── Issues.md
    │               ├── edit_log.md
    │               └── reports/
    ├── in_building/
    │   └── [Active Components]/
    │       ├── properties.md
    │       ├── execution_log.md
    │       ├── Issues.md
    │       ├── edit_log.md
    │       └── reports/
    ├── remediation/
    │   ├── Issues_tree.md
    │   └── reports/
    └── others/
```

with the explicit constraint: **preserve every document, lose no content, duplicate nothing**, and
declare any ambiguity rather than deciding it silently.

## 2. Content-loss proof

| Check | Result |
|---|---|
| Files under `docs/` before the pass | **124** |
| Files under `docs/` after the pass | **126** |
| Difference | **+2** — two new `reports/README.md` placeholders (`con-03`, `con-04`); nothing removed |
| `git status --porcelain -M` entries with status `D` | **0** |
| Staged renames (`R`) | **62** — every one a `git mv`, so file history follows the file |
| Files whose bytes changed | only where a path literal had to be rewritten; line counts unchanged for all index files |

The +2 files are additive-only. No document was deleted, merged away or truncated. Nothing was copied
into two locations: every document has exactly one home in the new tree.

## 3. Moves

### 3.1 `what_to_build/` — plan nesting (step 3 + step 7)

| Old | New |
|---|---|
| `General_plans/MVP_Implementation_Plan.md` | `General_plans/rising_up/MVP_Implementation_Plan.md` |
| `General_plans/README.md` | `General_plans/rising_up/README.md` |

After the move, `General_plans/` contains **only** `rising_up/`. The old contents were not deleted and
not duplicated: they are the two files above, at their new path.

`BRD/`, `SAD/` (including `SAD/historical/` and `SAD/resources/`) and `Mini_plans/` were left exactly
where they were, byte-identical except for rewritten path literals. `Mini_plans/<phase>/plan.md` stayed
a kebab-case sibling of `General_plans/`, because the requested shape draws them as siblings.

`check_doc` reads `docs/what_to_build/SAD/SAD_v3.2.md`; that path did not change, so the SAD gate is
unaffected by this pass.

### 3.2 `how_to_build/` — `guidelines/` + `checklists/` → `policies/` (step 3)

| Old | New |
|---|---|
| `guidelines/adr-process.md` | `policies/adr-process.md` |
| `guidelines/agent-environment.md` | `policies/agent-environment.md` |
| `guidelines/agent-evaluation.md` | `policies/agent-evaluation.md` |
| `guidelines/brd-authoring.md` | `policies/brd-authoring.md` |
| `guidelines/documentation-handling.md` | `policies/documentation-handling.md` |
| `guidelines/runbook-index.md` | `policies/runbook-index.md` |
| `checklists/component-acceptance.md` | `policies/component-acceptance.md` |
| `checklists/documentation-review.md` | `policies/documentation-review.md` |
| `checklists/issue-closure.md` | `policies/issue-closure.md` |

`guidelines/` and `checklists/` no longer exist. The nine documents were **not** edited to fit the new
folder — only files that referenced the old folder by path were updated. The rationale for the merge is
stated in `docs/how_to_build/README.md` §"Why `policies/`".

`workflows/` (6 files), `templates/` (10 files) and `standards/` (3 files) were left untouched as
folders; only their internal references to `guidelines/`/`checklists/`/`in_building/Issues_tree.md`
were updated.

### 3.3 `where_we_are/what_is_built/` — General Plan → Mini Plan → Completed Component (step 4)

All five accepted components were wrapped in the missing two levels:

| Old | New |
|---|---|
| `what_is_built/ci-01/` | `what_is_built/rising_up/phase-0-remediation/ci-01/` |
| `what_is_built/db-01/` | `what_is_built/rising_up/phase-0-remediation/db-01/` |
| `what_is_built/db-05/` | `what_is_built/rising_up/phase-0-remediation/db-05/` |
| `what_is_built/con-03/` | `what_is_built/rising_up/phase-0-remediation/con-03/` |
| `what_is_built/con-04/` | `what_is_built/rising_up/phase-0-remediation/con-04/` |

Each component folder keeps its four records (`properties.md`, `execution_log.md`, `Issues.md`,
`edit_log.md`) verbatim and gained a `reports/` subfolder:

| Component | Report now in `reports/` |
|---|---|
| `ci-01` | `ci-01.md` (was `engineering_records/phase-0/ci-01.md`) |
| `db-01` | `db-01-role-inventory.md` (was `engineering_records/phase-0/db-01-role-inventory.md`) |
| `db-05` | `db-parity-report.md` (was `engineering_records/phase-0/db-parity-report.md`) |
| `con-03` | `README.md` — new; states that no standalone report exists (see §5, ambiguity A4) |
| `con-04` | `README.md` — new; same |

`rising_up` is the accepted general plan and `phase-0-remediation` is the mini plan that owns these five
components. No `what_is_built/rising_up/phase-0-kernel/` folder was created: that mini plan is active,
not completed, so it has no completed components to hold — creating an empty folder would violate the
"no empty placeholder documents" rule in `docs/README.md`.

### 3.4 Completed vs in progress (step 5)

Nothing changed lane. The five accepted components stayed accepted; the two plan-level records stayed
active. What changed is that three task reports for `CI-02`, `CI-03` and `ENF-02` — previously filed
under `engineering_records/phase-0/` with no status at all — were moved into the active lane so their
lane is explicit rather than implied:

| Old | New |
|---|---|
| `engineering_records/phase-0/ci-02.md` | `in_building/ci-02/reports/ci-02.md` |
| `engineering_records/phase-0/ci-03.md` | `in_building/ci-03/reports/ci-03.md` |
| `engineering_records/phase-0/enf-02.md` | `in_building/enf-02/reports/enf-02.md` |

These three have **no** owner-accepted acceptance decision on record, so they stay in `in_building/`.
They also have no `properties.md` / `execution_log.md` / `Issues.md` / `edit_log.md` — none was
fabricated (ambiguity A2).

The two plan-level four-file records were left at `in_building/<plan>/`:

- `in_building/phase-0-kernel/`
- `in_building/phase-0-remediation/` (plus `plan-reference.md`)

### 3.5 `remediation/` — issue index and reports (step 6)

| Old | New |
|---|---|
| `in_building/Issues_tree.md` | `remediation/Issues_tree.md` |
| `engineering_records/phase-0/m5-exit-audit.md` | `remediation/reports/m5-exit-audit.md` |

`remediation/reports/` is new. Only one cross-component report exists (`m5-exit-audit.md`, spanning
`CON-01..CON-04`), so it was placed once rather than duplicated into four per-component folders
(ambiguity A3). `remediation/reports/README.md` records that organisation rule.

`MASTER_REMEDIATION_TRACKER.md`, `README.md`, `legacy-issue-register.md` and `phase0/issues.md` did not
move.

### 3.6 `others/` — record families gathered (step 8)

Four sibling directories were moved under one container:

| Old | New |
|---|---|
| `where_we_are/audits/` | `where_we_are/others/audits/` |
| `where_we_are/decisions/` | `where_we_are/others/decisions/` |
| `where_we_are/engineering_records/` | `where_we_are/others/engineering_records/` |
| `where_we_are/evidence/` | `where_we_are/others/evidence/` |

The move was whole-directory; every child file kept its relative place inside its family, including:

- `others/audits/مراجعة-SSD.txt` (filename preserved byte-for-byte, Arabic name intact)
- `others/decisions/adr/adr-0001-timer-recurrence-semantics.md`
- `others/engineering_records/reorganizations/legacy-indexes/*`
- `others/evidence/phase-0/baseline/*` — the immutable frozen snapshot; **not edited**, only relocated

### 3.7 Reference rewrite (step 9)

Three rewrite passes, all mechanical, none rewriting prose beyond the path literal:

| Pass | Files touched | What it did |
|---|---|---|
| 1 | 61 | Rewrote relative links inside moved files so they resolve from the new directory |
| 2 | 28 | Mapped pre-2026-12-10 paths (`docs/architecture/*`, `docs/engineering/*`, `docs/adr/*`, `docs/runbooks*`, `docs/issues/*`, `docs/remediation/*`) to their live targets, skipping historical dirs |
| 3 | 13 + 14 | Removed stale `docs/`-prefixed strings and fixed remaining `General_plans/`, `Issues_tree.md`, `guidelines/`/`checklists/` references |

Total files with a path-literal change: **48 modified + 13 rename-with-modification**. The full
repo-wide sweep also updated doc paths in `AGENTS.md`, `README.md`, `CONTRIBUTING.md`, `SECURITY.md`,
`justfile`, `.gitattributes`, `.gitignore`, `.github/` (CODEOWNERS, PR template, ci.yml, nightly.yml),
`.opencode/` (README, 4 agents, commands, context, skills), `contracts/` (README, envelope schema, three
OpenAPI files, test-vector notes), `db/` (README, two migrations, parity catalogue, stage6 script),
`tools/codegen/*`, `legacy/` (README, two integration specs, one runtime spec), `mobile/` (one Dart
file) and `server/xtask/sql-policy.toml`.

**Corruption found and repaired during pass 1.** The link rewriter treated two table rows in
`in_building/enf-02/reports/enf-02.md` as links and mangled them. Both are **test input data**, not
paths in this repository:

```text
| `../../legacy/ts-kernel/libs/shared` | reference |
| `workspace:*`, `../packages/ums_core` | clean |
```

They were restored verbatim and verified against the pre-pass blob. A second self-inflicted defect —
`repository-map.md` had been given a circular pointer to itself as "prior history" — was rewritten as
plain prose history.

## 4. Verification (step 10)

| Check | Command | Result |
|---|---|---|
| File count | `find docs -type f \| wc -l` | 126 (was 124; +2 new placeholders) |
| No deletions | `git status --porcelain -M \| grep -c '^D'` | `0` |
| Renames tracked as renames | `git status --porcelain -M \| grep -c '^R'` | `62` |
| Relative links resolve | custom walker over every `docs/**/*.md` | 3 remaining, all accounted for — see below |
| SAD doc gate | `cargo xtask check-doc --root .` | see the commit message / run log; the gate reads `what_to_build/SAD/SAD_v3.2.md`, whose path is unchanged |

### The three remaining unresolved relative references

All three are **pre-existing**, proven absent at the previous HEAD (`git cat-file -e HEAD:<path>` →
ABSENT). This pass did not create them and could not honestly repair them by inventing a target:

| Reference | Where | Why it is unresolved |
|---|---|---|
| `sad-0.8-status.md` (DOC-05) | `in_building/phase-0-remediation/Issues.md` | This is the DOC-05 deliverable. It has never existed; its absence is exactly why `check_trace` exits 46 by design |
| two table rows in the ENF-02 report | `in_building/enf-02/reports/enf-02.md` | **Test input data**, not links. Deliberately left verbatim |

The literal strings, quoted as data so they are not mistaken for live links in this file:

```text
../../../what_to_build/SAD/sad-0.8-status.md
../../legacy/ts-kernel/libs/shared
../packages/ums_core
```

## 5. Ambiguities and how they were handled

The request says to declare ambiguity before deciding anything that affects content. Five points were
ambiguous; each was resolved in the way that loses no content and invents nothing, and each is recorded
in `where_we_are/README.md` §"Ambiguities resolved in this restructure".

| # | Ambiguity | Resolution |
|---|---|---|
| **A1** | `what_is_built/` is drawn with a `rising_up/` level; `in_building/` is drawn **without** one | `what_is_built/` got the full `rising_up/<mini-plan>/<component>/` chain. `in_building/` was left flat, exactly as drawn. Symmetry was **not** invented |
| **A2** | `in_building/[Active Components]/` implies four records per active component, but the repo has two *plan-level* four-file records and three component *reports* | The two plan records keep their four files at `in_building/<plan>/`. `ci-02`, `ci-03`, `enf-02` have only `reports/` because that is all that exists. No `properties.md` was fabricated |
| **A3** | `remediation/reports/` "organised by component", but the only report spans four components | `m5-exit-audit.md` sits once at `remediation/reports/`. Per-component reports live in each component's `reports/`. Duplicating it into four copies would have created the duplicates the request forbids |
| **A4** | `con-03` and `con-04` have four records and no report file | A `reports/README.md` in each states that no separate report exists and points at `execution_log.md` and the M5 audit. This makes the absence explicit instead of looking like a lost file |
| **A5** | Step 7 says to remove the old `General_plans` contents; step 3 says to move plans into `what_to_build` | Both are satisfied by moving, not deleting: `General_plans/` now holds only `rising_up/`, which holds the two plan files. Nothing was destroyed |

## 6. What this pass deliberately did **not** do

- It did not re-execute any verification and did not change any status label. Phase 0 is still
  **partially complete — NOT READY**.
- It did not approve the SAD, the BRD or any plan. Moving a document never changes its approval state.
- It did not resolve owner decisions Q1–Q5. They are carried forward in `where_we_are/README.md`.
- It did not touch `docs/traceability.json`; its two consumers resolve it at that exact path.
- It did not re-open or rewrite the 2026-12-10 restructuring record. This file is additive to it.
- It added no documentation link-checker, CI gate or automation, per the standing non-goal.

## 7. Where to look next

- Current status and lane assignment: `../../../README.md`
- Method, templates and the `policies/` rationale: `../../../../how_to_build/README.md`
- Plan hierarchy and identifier ownership: `../../../../what_to_build/README.md` and
  `../../../../what_to_build/Mini_plans/README.md`
- The earlier pass this one builds on: `./docs-restructuring-2026-12-10.md`
