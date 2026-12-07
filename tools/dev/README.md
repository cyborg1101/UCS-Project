# tools/dev/

Developer bootstrap and local-environment helpers. **Owner task:** ENV-01 (justfile /
bootstrap, M3) and ENF-01 (negative proofs, M7).

**Status:** the `justfile` and the mobile rule check exist; `bootstrap` and
`deploy/compose/` do not. ENV-01 is therefore **partially** met and is recorded as such.

| Path | Role | State |
| --- | --- | --- |
| `../../justfile` | The unified entry point SAD §10.2 rule 2 names: `check`, `test`, `gen`, `dev-up`. | present |
| `check-mobile.mjs` | Enforces DR-M1, DR-M2, DR-M3 over `mobile/` with one violating fixture per rule plus a clean control. | passing, 4/4 |
| `prove_gates.py` | ENF-01: every gate must fail on its planted violation, for the expected rule. | passing, 26/26 |
| `make_gate_fixtures.py` | Regenerates the violating fixture trees that `prove_gates.py` consumes. | present |

## `just` is not vendored

`just` (verified with 1.38.0) is a single static binary and is **not** checked into the
repository, so any environment that runs `just check` must install it first. CI must do
the same before calling the recipes (plan CI-01, M7).

## What is NOT verified here

| Command | Why not |
| --- | --- |
| `just dev-up` | `docker` is absent, so the recipe exits 69 with an explicit message instead of pretending. ENV-01's "dev-up on a clean clone" is **not** verified. |
| `just gen-clients` (Dart leg) | `dart` is absent; `tools/codegen/gen-client.sh` exits 47 rather than claiming a build. |

Neither is a silent gap: both fail loudly, and both are recorded in the mobile/web
READMEs and the execution log.
