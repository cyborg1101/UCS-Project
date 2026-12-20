# ENF-02 — legacy isolation (M7)

**Task:** ENF-02 — enforce that nothing in the new trees depends on `legacy/`, per
`docs/what_to_build/Mini_plans/phase-0-remediation/plan.md` §7.4.
**Authority:** SAD v3.2 §10.2 (repository layout), R-10 (dual maintenance), DEC-04 (legacy quarantine).
**Date:** 2026-12-08. **Status: implemented, wired into CI/nightly, and observed green (2026-12-16)** — `just legacy-check` runs in CI runs `49903950133` and `49906124242`, and in nightly `49907982584`; the historical "not wired" text in §5 is superseded by this line.

---

## 1. Scope, and what it deliberately excludes

The plan states two halves:

| Half (plan §7.4) | This gate |
|---|---|
| "no dependency from the new trees into `legacy/`" | **Enforced** — the direction that can be checked structurally |
| "legacy does not enter the new build paths" | **Enforced** for every build-path declaration (workspace membership, dep tables, globs) |

The gate inspects **dependency-declaring configuration**, not prose:

| File | Inspected |
|---|---|
| `Cargo.toml` | `[dependencies]`, `[dev-dependencies]`, `[build-dependencies]`, `[target.*.*]`, and `[workspace]` `members` / `dependencies` / `patch` / `replace` |
| `package.json` | `dependencies`, `devDependencies`, `peerDependencies`, `optionalDependencies`, `resolutions`, `overrides`, `pnpm.overrides`, `workspaces` |
| `pnpm-workspace.yaml` | `packages:` globs |
| `pubspec.yaml` | `path:` / `git:` / `url:` / `ref:` dependency edges |

**Why comments are out of scope, on purpose.** Several files are *required* by the
migration records to cite `legacy/` as provenance — for example
`contracts/events/kernel/job_due.v1.schema.json` carries
`"x-migrated-from": "legacy/ts-kernel/db/schemas-contract/kernel.job_due.v1.json"`,
the ported migrations carry `-- Ported from legacy/...` headers, and
`server/xtask/src/contracts.rs` compares against the legacy oracle by design.
A gate that flagged those would punish exactly the traceability the plan asks for.
The distinction drawn is: **a path in a dependency table is a dependency; a path in
a comment is a citation.**

**Why `fixtures/` is skipped.** The repository keeps intentionally violating trees for
the ENF-01 proof suites (`tests/fixtures/gates/**`, `web/fixtures/**`,
`mobile/fixtures/**`). Grading those as real build configuration would make the gate
fail on its own negative proofs.

## 2. Implementation

- `server/xtask/src/check_legacy.rs` — the gate, `Gate` trait, exit code **52**.
- `server/xtask/src/lib.rs` — `pub mod check_legacy;`
- `server/xtask/src/main.rs` — `check-legacy` in the dispatcher, in the usage string,
  and in the `xtask all` aggregate.
- `tools/dev/make_gate_fixtures.py` — `legacy_fixtures()` generating the six trees.
- `tools/dev/prove_gates.py` — five ENF-02 negative cases + one positive control.
- `justfile` — a standalone `legacy-check` recipe (**not** part of `check`, §5).

**Exit code 52 was chosen because it is free.** In use: 41 arch, 42 pools, 43 sql, 44
migrate, 45 doc, 46 trace, 47 gen, 48 new-module refusal, 50 vectors, 51 contracts,
64 usage. 49 and 52 are unused; 52 is taken so the sequence stays contiguous with the
gate block.

**Rule ids:** `LEGACY-CARGO-DEP`, `LEGACY-CARGO-WORKSPACE`, `LEGACY-NPM-DEP`,
`LEGACY-NPM-WORKSPACE`, `LEGACY-PUB-DEP`, plus `LEGACY-UNREADABLE` and
`LEGACY-MALFORMED` so that "I could not look" is a violation, never a pass.

## 3. Positive and negative proofs

`is_legacy_reference` is an exact **path-segment** match, so `@ums/legacy-api` and
`legacy-shared` are not mistaken for the quarantined directory:

| Input | Result |
|---|---|
| `../../legacy/ts-kernel/libs/shared` | reference |
| `file:../legacy/ts-kernel/libs/shared` | reference |
| `/srv/repo/legacy/ts-kernel` | reference |
| `workspace:*`, `../packages/ums_core` | clean |
| `@ums/legacy-api`, `legacy-shared` | clean |

### Unit tests (in the crate; run by `just rust-test` / CI stage 3)

`cargo test -p xtask check_legacy` → **8 passed, 0 failed**:

```
declares_the_documented_identity          ok   (name == "check-legacy", exit == 52)
recognises_only_the_legacy_directory      ok
clean_tree_passes                         ok   (positive control)
planted_cargo_path_dependency_fails       ok   (LEGACY-CARGO-DEP)
planted_cargo_workspace_member_fails      ok   (LEGACY-CARGO-WORKSPACE)
planted_npm_dependency_fails              ok   (LEGACY-NPM-DEP)
planted_pnpm_workspace_glob_fails         ok   (LEGACY-NPM-WORKSPACE)
planted_pubspec_path_dependency_fails     ok   (LEGACY-PUB-DEP)
```

### ENF-01 proof runner (cross-process: exit code **and** rule id)

`python3 tools/dev/prove_gates.py` → **32/32 proofs hold** (was 26/26; +5 negative,
+1 positive). ENF-02 lines observed:

```
[PASS] check-legacy on legacy/cargo-dep:        exit=52 (want 52), rule LEGACY-CARGO-DEP seen
[PASS] check-legacy on legacy/cargo-workspace:  exit=52 (want 52), rule LEGACY-CARGO-WORKSPACE seen
[PASS] check-legacy on legacy/npm-dep:          exit=52 (want 52), rule LEGACY-NPM-DEP seen
[PASS] check-legacy on legacy/pnpm-workspace:   exit=52 (want 52), rule LEGACY-NPM-WORKSPACE seen
[PASS] check-legacy on legacy/pubspec:          exit=52 (want 52), rule LEGACY-PUB-DEP seen
[PASS] check-legacy on legacy/clean:            exit=0  (want 0)
```

### The real repository

`just legacy-check` → `check-legacy: PASS (0 violations)`, exit 0. The current tree has
no dependency edge into `legacy/`; the citations found earlier are comments only.

## 4. Validation observed

| Command | Result |
|---|---|
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy -p xtask --all-targets -- -D warnings` | exit 0, 0 warnings |
| `cargo test -p xtask check_legacy` | 8 passed |
| `just rust-lint` | exit 0 |
| `just rust-test` (whole workspace) | exit 0 |
| `just rust-check` | exit 0 (arch, pools, contracts, vectors 41 cases, gen, migrate) |
| `just legacy-check` | exit 0 |
| `python3 tools/dev/prove_gates.py` | 32/32 |
| `just check-blocked` | PASS — 43/45/46 still exactly as documented |
| `just web-check` | PASS (7/7 boundary proofs) |
| `just mobile-check` | PASS (4/4 fixtures) |

**Pinned contracts preserved.** `check-sql` 43, `check-doc` 45, `check-trace` 46 are
untouched. The new gate does not displace, relax or reorder them.

## 5. Integration dependency — why CI is NOT wired (deliberate)

The instruction was explicit: do not wire ENF-02 into `just check` or a CI job if doing
so changes existing behaviour or needs unauthorised scope. It does change behaviour:

- `just check` is the **green-required set** (plan WEB-03). Adding a recipe to it widens
  that set, which is a reviewed change, not an implementation detail.
- `.github/workflows/ci.yml` stages are mapped to SAD §23.1. A new step changes what the
  pipeline runs, and `ci.yml` was accepted (locally, pending an observed run) under
  CI-01. Editing it inside ENF-02 would blur two task records.

So the gate is implemented, proven, and green — and **one line** from being enforced:

```yaml
# in the rust-gates job of .github/workflows/ci.yml, after `just rust-check`
- name: just legacy-check (ENF-02)
  run: just legacy-check
```

That step would **pass on the current tree today** (`just legacy-check` exit 0). The
change is deliberately left to review, together with the `just check` membership
question. Until then ENF-02's **EC status is not verified as a CI stage**, and this
record does not claim otherwise.

## 6. What this does NOT claim

1. **ENF-02 is not a CI stage, so no CI run can exist for it.** Verified, not
   assumed: `grep -rn "legacy-check" .github/` returns **nothing**, and the recipes
   `ci.yml` invokes are `check`, `check-blocked`, `mobile-check`, `prove`,
   `rust-check`, `rust-lint`, `rust-test`, `web-check` — `legacy-check` is absent.
   This is the deliberate integration decision recorded in §5, not a defect. The
   gate therefore has no run ID and **ENF-02 is not accepted as a CI stage**;
   CI-01's green run (`48109686742`) does **not** include it and must not be cited
   as evidence for ENF-02. What *is* evidenced is local execution: `just
   legacy-check` → exit 0, 0 violations, plus the 32/32 negative proofs.
2. **YAML is scanned line-by-line.** `pnpm-workspace.yaml` and `pubspec.yaml` are not
   parsed as YAML: this crate has no YAML parser, and adding one edits
   `server/Cargo.toml`, which ENF-02 may not do. Limitation stated, not hidden. Every
   other format is parsed structurally. Consequence: a YAML *comment* naming `legacy/`
   inside those two file types would be reported; reword the comment.
3. **`deploy/` is not a dependency format the gate understands** (YAML compose files).
   It has no `legacy/` edge today; that is an observation, not coverage.
4. **The reverse direction is not attempted.** Detecting "legacy code imported into the
   new system at runtime without a manifest edge" would need a source-level import
   analysis; the plan scopes ENF-02 to dependency edges and build paths.

## 7. Next action

1. Review and (if approved) add the single `just legacy-check` step to `rust-gates` in
   `ci.yml`, recording it as the ENF-02 acceptance change.
2. Decide separately whether `legacy-check` joins `just check`.
3. The M7 acceptance blockers are otherwise unchanged: CI-01/02/03 need observed runs;
   stage 7 is non-compliant (RUSTSEC-2026-0649/0650, DEC-14, RST-01); DOC-05 owns the
   §0.8 row. DOC-03 no longer waits on DEC-15 — DEC-15 was approved on 2026-12-09 for
   the recorded-allowlist option and `check-doc` now passes with 15 recorded SD-02
   exceptions (see `docs/where_we_are/what_is_built/rising_up/phase-0-remediation/execution_log.md` §20).
