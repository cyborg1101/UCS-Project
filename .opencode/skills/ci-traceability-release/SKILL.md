---
name: ci-traceability-release
description: Maintains UCS executable checks, requirement traceability and evidence-based release validation.
compatibility: opencode
metadata:
  project: UCS
  version: "2.0"
---

# CI, Traceability and Release

- Inspect the live `legacy/ts-kernel/package.json`, the Rust workspace gates (`server/xtask/`, `justfile`), CI configuration and `legacy/ts-kernel/tools/ci/` tree before referring to a check, workflow or traceability file. Do not assume a script or `docs/traceability.json` exists.
- Use the existing scripts that are present. In the current snapshot `legacy/ts-kernel/package.json` defines `check:boundaries`, `check:grants`, `check:rls`, `check:indexes`, `check:pools`, `check:contracts`, `check:money`, `check:traceability`, `check:dev-auth` and `check:agent-config`; re-check before relying on this list. Rust target gates are the `cargo xtask` subcommands under `server/xtask/`.
- `npm run check` (in `legacy/ts-kernel/`) currently chains typecheck, lint, check:boundaries, check:agent-config, check:contracts, check:money, check:grants, check:rls, check:indexes, check:pools, check:traceability, check:dev-auth and test. Passing it does not replace real-PostgreSQL integration tests or prove database/security guarantees.
- Map BR/FR/AC/technical IDs to observable tests using the repository's actual convention. Create or modify a traceability artifact only when the owner/task and an implemented checker establish its format and maintenance responsibility.
- Distinguish PASS, FAIL, BLOCKED and NOT RUN. Record exact command and observed output. A missing script is NOT RUN, not PASS.
- Release readiness requires relevant tests, migration/contract validation, independent review and implementation verification. Do not deploy or run destructive migration commands without explicit approval.
