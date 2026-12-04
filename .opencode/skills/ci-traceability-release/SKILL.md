---
name: ci-traceability-release
description: Maintains UCS executable checks, requirement traceability and evidence-based release validation.
compatibility: opencode
metadata:
  project: UCS
  version: "2.0"
---

# CI, Traceability and Release

- Inspect the live `package.json`, CI configuration and `legacy/ts-kernel/tools/ci/` tree before referring to a check, workflow or traceability file. Do not assume a script or `docs/traceability.json` exists.
- Use the existing scripts that are present. In the current snapshot, `check:grants`, `check:rls`, `check:indexes`, `check:contracts`, `check:money` and `check:agent-config` are available; re-check before relying on this list.
- `npm run check` currently covers typecheck, lint, dependency boundaries, the agent-configuration checker and Vitest tests. It does not automatically prove specialist DB/security checks passed.
- Map BR/FR/AC/technical IDs to observable tests using the repository's actual convention. Create or modify a traceability artifact only when the owner/task and an implemented checker establish its format and maintenance responsibility.
- Distinguish PASS, FAIL, BLOCKED and NOT RUN. Record exact command and observed output. A missing script is NOT RUN, not PASS.
- Release readiness requires relevant tests, migration/contract validation, independent review and implementation verification. Do not deploy or run destructive migration commands without explicit approval.
