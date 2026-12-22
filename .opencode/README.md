# UCS AI Engineering Environment — OpenCode

This is the project-local OpenCode environment for UCS. It is designed to make agent work traceable, bounded, reviewable and verifiable. It does not replace the BRD, accepted MVP plan, SAD, code, tests or product-owner decisions.

> **V1 vs V2 naming.** "V2" in the historical documents (`agent-environment-v2-changelog.md`, and the `V2` suffix on this environment) refers to **the second generation of the agent environment**, not to the OpenCode permission schema. The permission-schema validation recorded here was made with OpenCode **1.19.3**, which implements the **V1** permission schema. The canonical operating guide is `docs/how_to_build/policies/agent-environment.md`, and every agent therefore uses a singular `permission:` map — never the V2 `permissions` array. Anything that reads as a claim that this repository uses V2 permissions is stale wording; §4.3 of the Phase 0 hardening task resolved it here.
>
> **Observed host (2026-12-22):** `opencode --version` on the development host reports `opencode v2.6.4` (Node `v26.15.0`); `legacy/ts-kernel/package.json` requires Node `>=22`. The 1.19.3 note above is kept as history. The repository checker validates the singular `permission:` structure on the current tree (see step 4); whether OpenCode 2.6.4 changes its own permission schema was not evaluated.

## Start here

1. Open OpenCode from the repository root.
2. Use an OpenCode version that supports the **V1** agent/permission format (validated with 1.19.3; V2 `permissions` arrays are rejected).
3. Read `AGENTS.md` and `.opencode/skills/ucs-project-context/SKILL.md`.
4. Run the agent-config gate from `legacy/ts-kernel`: `cd legacy/ts-kernel && npm run check:agent-config` (the script sets `UCS_REPO_ROOT=../..` and runs `node tools/ci/check-agent-config.mjs`). The checker itself uses Node built-ins only; there is no root `package.json`.
5. Use the command matching the task:
   - `/ucs-feature <feature>` — plan and implement a feature.
   - `/ucs-module-task <module/task>` — produce a bounded implementation plan only.
   - `/ucs-bugfix <bug>` — reproduce and fix a defect.
   - `/ucs-architecture-review <topic>` — read-only architecture analysis.
   - `/ucs-security-audit <scope>` — scoped security review.
   - `/ucs-verify-implementation <task/diff>` — requirement-level verification.
   - `/ucs-agent-eval <scenario-id or all>` — manual environment evaluation.
   - `/ucs-release-check <change>` — release gates and evidence.

## Components

- 10 agents: 1 primary orchestrator and 9 specialist subagents.
- 20 reusable Skills, loaded on demand.
- 8 task commands.
- 6 workflows, including independent implementation verification.
- 5 templates (`feature-brief`, `task-handoff`, `test-matrix`, `implementation-verification-report`, `agent-evaluation-record`).
- Source/repository maps and a structured handoff protocol.
- Static agent-configuration checker and a manual evaluation suite.

## Responsibility boundaries

- `AGENTS.md`: repository-wide constraints, source precedence, security and engineering rules.
- Skills: reusable technical procedures; never duplicate product scope or MVP feature lists.
- Agents: role, permissions, boundaries and required outputs.
- Commands/workflows: repeatable task sequences and stop conditions.
- Templates: consistent artifacts between specialists.
- Context maps: navigation aids only; re-check the live repository.
- BRD/MVP/SAD and owner decisions: authoritative product/architecture sources.

## Safety defaults

- Orchestrator edits and shell commands ask for approval.
- Requirements Analyst, Architect, Security Engineer and Code Reviewer are read-only.
- Other specialists require approval for edits and shell operations.
- No deploy, push, production mutation, secret rotation, destructive DB reset or database drop is implicitly authorized.
- No model/provider is pinned. Model choice remains with the user.

## Evidence rules

- A specialist handoff is not proof; the receiving agent must inspect the referenced evidence.
- The implementer is not the sole reviewer of non-trivial work.
- Code Review and Implementation Verification are separate gates.
- A missing script or unavailable DB prerequisite is NOT RUN/BLOCKED, never PASS.
- Never claim an improvement in agent quality without comparable evaluation runs using the same model, prompts, repository snapshot and permissions.

See `docs/how_to_build/policies/agent-environment.md` for the operating guide and `docs/how_to_build/policies/agent-evaluation.md` for the manual evaluation suite.
