# UCS AI Engineering Environment V2 — Change Log

## Scope

This change upgrades the repository-local OpenCode engineering environment. It does not implement business modules or alter the production database schema.

## Main changes

- Reconciled repository-wide agent instructions with the actual `docs/` source layout and removed reliance on deleted historical architecture files.
- Added source and repository navigation maps plus a dated known-missing-target manifest.
- Strengthened the Orchestrator's task routing, evidence discipline, stop conditions, named delegation and implementation-verification gate.
- Refined the nine specialist roles with bounded responsibilities, source requirements, permission expectations and structured handoffs.
- Kept the existing 20 Skills; refined context, architecture, CI/release, PostgreSQL/Kysely and test skills to avoid stale paths and nonexistent-script assumptions. Skills remain engineering knowledge, not MVP scope documents.
- Added implementation-verification and agent-evaluation commands.
- Added the implementation-verification workflow and updated feature, bug-fix, architecture, security and release workflows.
- Added reusable task-handoff, test-matrix, implementation-verification and evaluation-record templates.
- Added a manual evaluation suite with fixed scenarios and a scoring rubric. This is not an automated benchmark and does not claim a model-quality improvement without comparable runs.
- Added `tools/ci/check-agent-config.mjs` and `npm run check:agent-config`; included the static gate in `npm run check`.
- Added ordered project-level safety permissions and explicit per-agent permissions. The Orchestrator may delegate only to the named specialists; specialist agents cannot spawn nested agents; reviewer roles are read-only.

## Validation performed

- `node --check tools/ci/check-agent-config.mjs` — PASS.
- JSON parsing of `opencode.json` and `package.json` — PASS.
- `npm run check:agent-config` — PASS. It reports warnings for targets explicitly listed in `.opencode/context/known-missing-paths.json`; those warnings are intentional snapshot-gap notices, not successful implementation claims.

## Not run

- Full `npm run check`, unit tests, integration tests and database checks were not run in this packaging environment because `node_modules` is absent and no OpenCode CLI is installed.
- Runtime loading/permission behavior inside the user's installed OpenCode version remains to be verified after installation/update.

## Safety boundary

No business-module implementation, SQL migration, production data, secret or deployment configuration was changed as part of this environment upgrade. `package.json` was changed only to add the static agent-config check and include it in the aggregate check.
