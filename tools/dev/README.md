# tools/dev/

Developer bootstrap and local-environment helpers. **Owner task:** ENV-01 (justfile /
bootstrap, M3) and ENF-01 (negative proofs, M7).

**Status:** implemented and verified. `justfile`, `deploy/compose/compose.dev.yaml` and
`bootstrap.sh` exist; `just dev-up` was run on a clean GitHub Actions checkout (Nightly
`49906123819`, job `153806290781`) and passed its readiness check.

| Path | Role | State |
| --- | --- | --- |
| `../../justfile` | The unified entry point SAD §10.2 rule 2 names: `check`, `test`, `gen`, `dev-up`. | present |
| `bootstrap.sh` | Brings up the pinned compose stack and waits for Postgres reachability through PgBouncer. Exits 69 when Docker is absent. | verified in Nightly |
| `../../deploy/compose/compose.dev.yaml` | Postgres 17 + PgBouncer 1.23.1 dev stack, images pinned by digest. | verified in Nightly |
| `check-mobile.mjs` | Enforces DR-M1, DR-M2, DR-M3 over `mobile/` with one violating fixture per rule plus a clean control. | passing, 4/4 |
| `prove_gates.py` | ENF-01: every gate must fail on its planted violation, for the expected rule. | passing (includes runtime DR-A6/A7) |
| `make_gate_fixtures.py` | Regenerates the violating fixture trees that `prove_gates.py` consumes. | present |

## `just` is not vendored

`just` (verified with 1.38.0) is a single static binary and is **not** checked into the
repository, so any environment that runs `just check` must install it first. CI installs it
through `.github/scripts/install-just.sh`.

## What is NOT verified here

| Command | Why not |
| --- | --- |
| `just gen-clients` (Dart leg) | `dart` is absent from the local environment; `tools/codegen/gen-client.sh` exits 47 rather than claiming a build. |
