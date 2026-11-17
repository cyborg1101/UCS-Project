# UCS AI Engineering Environment V2 — OpenCode

This is the project-local OpenCode environment for UCS. It is designed to make agent work traceable, bounded, reviewable and verifiable. It does not replace the BRD, accepted MVP plan, SAD, code, tests or product-owner decisions.

## Start here

1. Open OpenCode from the repository root.
2. Confirm the installed OpenCode version supports the repository's current V2 agent/permission format.
3. Read `AGENTS.md` and `.opencode/skills/ucs-project-context/SKILL.md`.
4. Run `npm run check:agent-config` after installing dependencies (the checker itself uses Node built-ins).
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

- 1 primary orchestrator and 9 specialist subagents.
- 20 reusable Skills, loaded on demand.
- 8 task commands.
- 6 workflows, including independent implementation verification.
- Task, handoff, test-matrix, ADR and verification templates.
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

See `docs/engineering/agent-environment.md` for the operating guide and `docs/engineering/agent-evaluation.md` for the manual evaluation suite.
