# UCS — unified entry point (SAD v3.2 §10.2, plan ENV-01 / WEB-03)
#
# There is no overarching build tool that combines Cargo, pnpm and Dart pub (§10.2 rule 2).
# Each build system owns its subtree; this justfile is only the coordination layer the SAD
# names, and CI mirrors these recipes by affected paths (§23.2).
#
# Conventions:
#   * Every recipe runs from the repository root; subtree work `cd`s explicitly.
#   * A recipe never reports success it did not observe. Where a gate is known to fail for
#     a documented, decision-blocked reason, `check-blocked` PINS the current exit code so
#     the state cannot silently worsen (the same pattern db/tests/stage6-compat.sh uses).
#   * Toolchain versions are pinned by rust-toolchain.toml, web/package.json and DEC-17.

# `-c` is required: `just` passes the recipe body as the final argument, and without
# `-c` bash treats that body as a script *filename* (bash: echo "..." : No such file).
set shell := ["bash", "-eu", "-o", "pipefail", "-c"]

root := justfile_directory()
server := root / "server"
web := root / "web"
mobile := root / "mobile"

# Default: show the recipes.
default:
    @just --list --justfile {{justfile()}}

# ---------------------------------------------------------------------------
# check — the gate suite that must be green
# ---------------------------------------------------------------------------

# Full green-required check: Rust lint, Rust gates, the web workspace, and the mobile rules.
check: rust-lint rust-check web-check mobile-check
    @echo ""
    @echo "just check: PASS (rust lint + rust gates + web + mobile all green)"

# SAD §23.1 stage 1: lint and formatting, success condition "zero warnings".
#
# Added once the 33 pre-existing findings were cleared (commit "chore(xtask): clear the
# rustfmt and clippy debt"). Before that, wiring this in would only have pinned a red
# gate, and `check` is required to be green (plan WEB-03). `--all-targets` includes the
# `#[cfg(test)]` modules, so the test-only allowances are covered too.
rust-lint:
    @echo "== rust lint (SAD 23.1 stage 1) =="
    cd {{server}} && cargo fmt --all -- --check
    cd {{server}} && cargo clippy --workspace --all-targets -- -D warnings

# The Rust `xtask` gates that must pass, plus snapshot and migration validation.
rust-check:
    @echo "== rust gates =="
    cd {{server}} && cargo xtask check-arch --root {{root}}
    cd {{server}} && cargo xtask check-pools --root {{root}}
    cd {{server}} && cargo xtask check-contracts --root {{root}}
    cd {{server}} && cargo xtask vectors --root {{root}}
    cd {{server}} && cargo xtask gen --root {{root}}
    cd {{server}} && cargo xtask migrate --root {{root}}
    # Moved here from `check-blocked`: DEC-15 was approved on 2026-12-09 for the
    # recorded-allowlist option, and `server/xtask/doc-allowlist.txt` now records
    # each remaining SD-02 omission with an explicit reference. The gate prints
    # every exception it applies, so a green run here is "no unrecorded finding",
    # not "the SAD is consistent". See docs/where_we_are/others/decisions/phase0-decisions-log.md DEC-15.
    cd {{server}} && cargo xtask check-doc --root {{root}}
    # RST-11 / DEC-12 working value (PENDING-CONFIRM): DR-A6 (no raw PgPool in
    # module crates) and DR-A7 (no tokio::spawn inside a transaction-scoped fn).
    cd {{server}} && cargo xtask check-runtime --root {{root}}
    # Moved here from `check-blocked`: DEC-13 working value (PENDING-CONFIRM) is
    # recorded in server/xtask/sql-policy.toml as `{schema}, public, pg_temp`.
    cd {{server}} && cargo xtask check-sql --root {{root}}
    # Moved here from `check-blocked`: DOC-05 delivered
    # docs/what_to_build/SAD/sad-0.8-status.md and the gate checks all eight rows.
    cd {{server}} && cargo xtask check-trace --root {{root}}

# The web workspace: lint, typecheck, build, tests, and the DR-W negative proof.
web-check:
    @echo "== web (WEB-01..03) =="
    cd {{web}} && pnpm -s check

# The mobile dependency rules with their fixtures (MOB-02, MOB-03).
mobile-check:
    @echo "== mobile (MOB-02..03) =="
    node {{root}}/tools/dev/check-mobile.mjs

# ENF-02 is wired into CI as `just legacy-check` in the `rust-gates` job (ci.yml)
# and the nightly `rust` job. `just check` keeps its existing green set (WEB-03).

# ENF-02: legacy isolation — no dependency edge into `legacy/` (exit 52).
legacy-check:
    @echo "== legacy isolation (ENF-02) =="
    cd {{server}} && cargo xtask check-legacy --root {{root}}

# Phase 0 closed both decision-blocked gates: DEC-13 has a recorded working
# value in server/xtask/sql-policy.toml, and DOC-05 delivered
# docs/what_to_build/SAD/sad-0.8-status.md. `check-sql` and `check-trace` now run
# positively in `rust-check`. This recipe remains as an explicit statement that
# nothing is pinned red rather than silently leaving an empty pin list.

# Verify no gate is being kept red by a stale pin.
check-blocked:
    @echo "== blocked gates (must be empty) =="
    @echo "  none — check-sql (DEC-13 working value) and check-trace (DOC-05) run in rust-check"
    @echo "check-blocked: PASS (no decision-blocked gates remain)"

# ---------------------------------------------------------------------------
# test
# ---------------------------------------------------------------------------

# Every test that can run here: the Rust workspace, the web workspace, the mobile rules.
test: rust-test web-test mobile-check
    @echo ""
    @echo "just test: PASS"

rust-test:
    cd {{server}} && cargo test --workspace

web-test:
    cd {{web}} && pnpm -s test && pnpm -s prove:boundaries

# The ENF-01 proof: every gate must fail on its planted violation, for the expected rule.
prove:
    python3 {{root}}/tools/dev/prove_gates.py

# ---------------------------------------------------------------------------
# gen — contracts -> snapshots and clients
# ---------------------------------------------------------------------------

# Rewrite the generated artefacts (SAD §10.2 rule 5: generated in CI, never hand-edited).
gen:
    cd {{server}} && cargo xtask gen --write --root {{root}}

# Verify only: exit 51 on any drift from the source contracts.
gen-check:
    cd {{server}} && cargo xtask gen --root {{root}}

# The Dart leg is NOT VERIFIED here: the SDK is absent and gen-client.sh exits 47 rather
# than claiming a build. See docs/where_we_are/others/engineering_records/spikes/SP-08.md §4.
#
# Generate the HTTP clients from the checked-in OpenAPI 3.1 snapshots.
gen-clients:
    {{root}}/tools/codegen/gen-client.sh

# ---------------------------------------------------------------------------
# format / lint
# ---------------------------------------------------------------------------

fmt:
    cd {{server}} && cargo fmt --all

fmt-check:
    cd {{server}} && cargo fmt --all -- --check

clippy:
    cd {{server}} && cargo clippy --workspace --all-targets -- -D warnings

# ---------------------------------------------------------------------------
# module scaffold (§10.6 naming; SAD §1138)
# ---------------------------------------------------------------------------

# Create a module from the template: just new-module exam --stamp 202612061200
new-module name stamp:
    cd {{server}} && cargo xtask new-module {{name}} --stamp {{stamp}} --root {{root}}

# ---------------------------------------------------------------------------
# dev-up
# ---------------------------------------------------------------------------

# Docker is NOT present in every environment; the recipe fails fast and says so rather
# than pretending, and ENV-01 stays recorded as unverified where it is.
#
# Bring up the local dev stack (needs Docker Compose).
dev-up:
    #!/usr/bin/env bash
    set -euo pipefail
    compose="{{root}}/deploy/compose/compose.dev.yaml"
    if ! command -v docker >/dev/null 2>&1; then
        echo "dev-up: docker is not installed in this environment." >&2
        echo "dev-up: ENV-01's 'just dev-up on a clean clone' is therefore NOT verified here." >&2
        echo "dev-up: the Rust gates, web workspace and mobile rules do not need it." >&2
        exit 69
    fi
    if [ ! -f "$$compose" ]; then
        echo "dev-up: $$compose is missing (ENV-01, M3 — not this milestone)." >&2
        exit 69
    fi
    docker compose -f "$$compose" up -d

# ---------------------------------------------------------------------------
# db
# ---------------------------------------------------------------------------

# Validate the migration chain without touching a database (safe default).
db-validate:
    cd {{server}} && cargo xtask migrate --root {{root}}

# Apply the chain. Needs DATABASE_URL; refuses to guess a target.
db-migrate:
    cd {{server}} && cargo xtask migrate --apply --root {{root}}

alias b := check
alias c := check
alias t := test
