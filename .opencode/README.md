# UCS AI Engineering Environment — OpenCode

This is the project-local OpenCode environment for UCS. It makes agent work traceable, bounded,
reviewable and verifiable. It does not replace the BRD, the accepted general plan (`rising_up.md`), SAD, code, tests or
product-owner decisions.

- **Canonical operating guide:** `docs/how_to_build/policies/agent-environment.md`
- **Canonical engineering method:** `docs/how_to_build/`
- **Global repository rules:** `AGENTS.md`
- **Runtime configuration:** `opencode.json` at the repository root
- **Static validator:** `legacy/ts-kernel/tools/ci/check-agent-config.mjs`

## Environment version

Observed on the development host (2026-12-22): `opencode --version` → `opencode v2.6.4`, Node
`v26.15.0` (`legacy/ts-kernel/package.json` requires Node `>=22`). The repository uses the **native
OpenCode V2 schema**:

- top-level `permissions` is an ordered array of `{ action, resource, effect }` rules (last matching
  rule wins);
- agent frontmatter uses a `permissions:` list;
- `experimental.subagent_depth` and `experimental.todo` are the supported keys;
- V2 actions are `shell` and `subagent` (not V1 `bash` / `task`).

OpenCode 2.6.4 still translates supported V1 fields, but V1 shapes are deprecated here. The checker
rejects V1-only configuration; see `docs/how_to_build/policies/agent-environment.md` for the full
permission and security model.

## Start here

1. Open OpenCode from the repository root.
2. Read `AGENTS.md` and `.opencode/skills/ucs-project-context/SKILL.md`.
3. Run the agent-config gate from `legacy/ts-kernel`: `npm run check:agent-config` (runs
   `node tools/ci/check-agent-config.mjs`; the checker resolves the repository root automatically and
   accepts `UCS_REPO_ROOT` as an override). The checker uses Node built-ins only; there is no root
   `package.json`.
4. Use the command matching the task:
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
- 5 operational templates: `feature-brief`, `task-handoff`, `test-matrix`,
  `implementation-verification-report`, `agent-evaluation-record`. These are operational artifacts;
  they do **not** create or replace the four mandatory component records
  (`properties.md`, `execution_log.md`, `Issues.md`, `edit_log.md`) defined in
  `docs/how_to_build/policies/component-records.md`.
- Source/repository maps and the agent-operational handoff view
  (`.opencode/context/handoff-protocol.md`, which references the canonical handoff policy in
  `docs/how_to_build/workflows/handoff.md`).
- Static agent-configuration checker and a manual evaluation suite.

## Responsibility boundaries

| Concern | Canonical owner |
|---|---|
| Global constraints, source precedence, security and engineering rules | `AGENTS.md` |
| Engineering policies, standards, lifecycle procedures and reusable templates | `docs/how_to_build/` |
| Agent roles, permissions, boundaries and required outputs | `.opencode/agents/` |
| Agent execution sequences and stop conditions | `.opencode/workflows/` |
| User-invoked task entry points | `.opencode/commands/` |
| Reusable technical procedures | `.opencode/skills/` |
| Repository navigation and agent handoff context | `.opencode/context/` |
| Operational report/handoff artifacts | `.opencode/templates/` |
| Runtime configuration and static validation | `opencode.json`, `legacy/ts-kernel/tools/ci/check-agent-config.mjs` |
| Product requirements, architecture and plans | `docs/what_to_build/` |
| Current status, evidence and decisions | `docs/where_we_are/` |

## Safety defaults

The full model is in `docs/how_to_build/policies/agent-environment.md` and enforced statically by
`legacy/ts-kernel/tools/ci/check-agent-config.mjs`:

- Requirements Analyst, Architect, Security Engineer and Code Reviewer are read-only: `edit` denied,
  `subagent` denied, `shell` defaults to `ask` with mutating commands denied.
- Writer specialists may edit but deny `subagent` delegation.
- The Orchestrator denies wildcard `subagent` delegation and allows only the nine named specialists.
- Global guards deny or require approval for destructive Git, shell, database, publish and `sudo`
  operations; sensitive file reads and external directories default to `ask`; the existing Termux
  paths remain explicitly allowed.
- No deploy, push, production mutation, secret rotation, destructive DB reset or database drop is
  implicitly authorized. No model/provider is pinned.

## Evidence rules

The canonical rules are `docs/how_to_build/standards/evidence-standard.md`,
`docs/how_to_build/standards/terminology.md` and `docs/how_to_build/workflows/handoff.md`. In short: a
specialist handoff is not proof; the implementer is not the sole reviewer of non-trivial work; Code
Review and Implementation Verification are separate gates; a missing script or unavailable DB
prerequisite is `NOT RUN`/`BLOCKED`, never `PASS`; never claim an improvement without comparable
evaluation runs using the same model, prompts, repository snapshot and permissions.

See `docs/how_to_build/policies/agent-evaluation.md` for the manual evaluation suite.
