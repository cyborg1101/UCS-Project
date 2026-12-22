# UCS AI Engineering Environment (OpenCode V2)

> **Class:** Policy (explanation + gate) · **Obligation:** Mixed — **MUST** = mandatory, **SHOULD** = recommended.
> **Canonical owner:** `docs/how_to_build/policies/agent-environment.md`. The runtime configuration itself is
> `opencode.json` at the repository root; its static validator is
> `legacy/ts-kernel/tools/ci/check-agent-config.mjs` (run via `npm run check:agent-config` from `legacy/ts-kernel`).
> This guide describes the environment, not product requirements and not implementation status. The ownership map is
> in `docs/how_to_build/README.md`.

## Purpose

This environment helps OpenCode agents work within UCS requirements and architecture while producing verifiable code.
It is not a replacement for the BRD, SAD, implementation plans, tests, or product-owner decisions.

## Observed versions (development host, 2026-12-22)

- `opencode --version` → `opencode v2.6.4`.
- `node --version` → `v26.15.0`; `legacy/ts-kernel/package.json` declares `engines.node >=22`.

## Components

| Component | Location | Responsibility |
|---|---|---|
| Repository rules | `AGENTS.md` | Global constraints, source precedence, security rules and Definition of Done. |
| OpenCode config | `opencode.json` | Default primary agent, experimental settings and ordered project-level permission rules (V2 schema). |
| Primary orchestrator | `.opencode/agents/ucs-orchestrator.md` | Task decomposition, specialist routing, integration and evidence-based completion. |
| Specialist agents | `.opencode/agents/` | Requirements, architecture, backend, frontend, database, QA, security, review, DevOps/docs. |
| Skills | `.opencode/skills/` | On-demand engineering procedures. They do not own product scope. |
| Commands | `.opencode/commands/` | Repeatable entry points such as feature, bugfix, security audit and verification. |
| Workflows | `.opencode/workflows/` | Ordered multi-role task procedures and stop conditions. |
| Templates | `.opencode/templates/` | Operational artifacts: feature brief, test matrix, task handoff, implementation verification report, agent evaluation record. They are not component records (`docs/how_to_build/policies/component-records.md`). |
| Context maps | `.opencode/context/` | Source navigation and current repository orientation. These are navigation aids, not requirements. `handoff-protocol.md` is the agent-operational view of `docs/how_to_build/workflows/handoff.md`. |
| Config checker | `legacy/ts-kernel/tools/ci/check-agent-config.mjs` | Static validation of the config structure, permission rules, agent/command/skill/source references, required canonical files and four-record presence (`npm run check:agent-config` from `legacy/ts-kernel`). |
| Evaluation suite | `docs/how_to_build/policies/agent-evaluation.md` | Repeatable manual evaluation scenarios and scoring rubric. |

## Recommended usage

- Start a new feature with `/ucs-feature <feature>`.
- Ask for a plan only with `/ucs-module-task <module/task>`.
- Fix a defect with `/ucs-bugfix <reproduction or issue>`.
- Review architecture with `/ucs-architecture-review <decision/change>`.
- Run a scoped security review with `/ucs-security-audit <scope>`.
- Verify a completed implementation with `/ucs-verify-implementation <task/PR/diff>`.
- Run a manual agent-quality check with `/ucs-agent-eval <scenario-id or all>`.
- Validate release readiness with `/ucs-release-check <change>`.

## Operating model

1. The Orchestrator starts with the project-context Skill and the exact authoritative documents relevant to the task.
2. Requirements Analyst produces a traceable requirement brief for non-trivial product behavior.
3. Architect identifies ownership, dependencies, contracts, decision status and migration impact.
4. QA defines observable acceptance tests before implementation.
5. The relevant engineer implements one bounded task at a time.
6. Security Engineer and Code Reviewer independently review applicable changes.
7. QA/Orchestrator performs implementation verification against acceptance criteria and test evidence.
8. DevOps/Documentation updates only the records that are supported by verified behavior.

## Permission model (OpenCode V2 native)

The repository migrated from the V1 schema to the **native V2 schema** of the installed OpenCode (`v2.6.4`). The V1
`permission:` map and top-level `subagent_depth` are deprecated here: `legacy/ts-kernel/tools/ci/check-agent-config.mjs`
rejects them and requires the V2 shape.

### Config schema

- `opencode.json` uses a top-level **`permissions` ordered array** of rules, each of the form
  `{ "action": ..., "resource": ..., "effect": ... }`.
- `effect` is one of `allow`, `ask`, `deny`. Rules are evaluated in order and the **last matching rule wins** — a
  broad default MUST come first and specific exceptions MUST follow it.
- Actions are tool families, including `read`, `edit`, `glob`, `grep`, `shell`, `subagent`, `skill`, `question`,
  `webfetch`, `websearch` and `external_directory`. The V1 action names `bash` and `task`, and the singular V1
  `permission` map, are not V2.
- `experimental.subagent_depth` (delegation depth) and `experimental.todo` (todo tracking) live under `experimental`
  in `opencode.json`.
- Agent frontmatter uses a **`permissions:` block list** (YAML sequence of the same `{action, resource, effect}`
  rules) instead of the V1 inline `permission:` map.
- OpenCode 2.6.4 still translates the legacy V1 `permission` map, but top-level `subagent_depth` is accepted and
  ignored by V2 (only `experimental.subagent_depth` is effective). This repository MUST use the native V2 schema,
  and the checker MUST reject deprecated V1 keys.

### Security model

| Area | Rule |
|---|---|
| Global shell guards (`opencode.json`) | Destructive shell, Git, database and publish commands MUST be guarded with `ask` or `deny` rather than allowed by default: Git rewrite/reset/clean/restore/push/commit, recursive delete, `sudo`, database reset/template/drop/truncate, package publish and `docker compose down -v`. |
| Sensitive reads and external directories | Reads of `*.env*` (except `*.env.example`, which stays `allow`), `*.pem` and `*.key` MUST default to `ask`; OpenCode's `*` crosses `/`, so these match root and nested files. `external_directory` MUST default to `ask` and MUST allow the Termux paths `/data/data/com.termux/files/home/UCS-Project/**` and `/data/data/com.termux/files/usr/tmp/opencode/**`. |
| No global `edit` / `subagent` rules | `edit` and `subagent` rules MUST be declared per agent (global rules are appended after built-in agent rules in v2.6.4 and would override built-in denials); `opencode.json` MUST NOT define a global `agents`/`commands` map outside the reviewed file-based roster. |
| Read-only agents (`ucs-requirements-analyst`, `ucs-architect`, `ucs-security-engineer`, `ucs-code-reviewer`) | MUST deny `edit`; MUST deny `subagent` for `*`; `shell` MUST default to `ask` with mutating commands denied. |
| Writer agents (`ucs-backend-engineer`, `ucs-database-engineer`, `ucs-frontend-engineer`, `ucs-qa-engineer`, `ucs-devops-documentation`) | MAY `edit` (`edit` allowed); MUST deny `subagent` for `*` so they cannot delegate nested agents. |
| Orchestrator (`ucs-orchestrator`) | MUST deny all `subagent` delegation (`*` → deny) and then allow only the nine named specialists. Because the last matching rule wins, the wildcard deny MUST precede the named allows, so the orchestrator cannot delegate to arbitrary agents. |
| Model/provider | No model or provider is pinned in the repository. Model choice MUST remain under the user's control. |

Permission rules are guardrails, not a substitute for reviewing the command and its target.
`legacy/ts-kernel/tools/ci/check-agent-config.mjs` statically validates this V2 shape and the safety rules above. It
validates **static configuration only**: a `PASS` does not prove runtime enforcement, model behaviour or application
correctness. Optional runtime inspection on the installed version: `opencode debug config` (resolved project
configuration) and `opencode debug agents` (resolved agent roster and permissions) — they supplement, and do not
replace, the checker and a security review.

## Termux runtime

Termux has no `/usr/bin/env`, while the packaged `npm`/`npx` launchers use `#!/usr/bin/env node`. Direct `npm`
therefore fails with `bad interpreter: No such file or directory`.

Working launchers are installed outside the repository at `/data/data/com.termux/files/home/.local/bin/npm` and
`.../npx`:

```sh
#!/data/data/com.termux/files/usr/bin/sh
exec node /data/data/com.termux/files/usr/lib/node_modules/npm/bin/npm-cli.js "$@"
```

`npx` uses `npx-cli.js`. Verify with `npm --version` (12.2.2 on that device) and `npm run check:agent-config`.
Repository scripts remain unchanged, so CI and non-Termux environments keep using their normal Node/npm installation.

## Quality rules

- Use the exact package scripts that exist in the current checkout. The checker does not prove application
  correctness.
- Do not treat an unavailable command as a passing check; report it `NOT RUN` or `BLOCKED`
  (`docs/how_to_build/standards/terminology.md`).
- Do not run integration tests against production or a shared database.
- Real PostgreSQL and real application roles are required to prove RLS/grant behavior.
- Do not parallelize writes to overlapping files or migrations.
- A Code Review and an Implementation Verification answer different questions; use both for substantial work.
- Keep the selected model/provider under the user's control. This repository does not pin a model.
- A static checker `PASS` does not prove runtime permission enforcement or model quality; the manual evaluation suite
  covers behaviour on a fixed snapshot (`docs/how_to_build/policies/agent-evaluation.md`).

## Updating the environment

When changing this environment:

1. Update `docs/how_to_build/policies/agent-environment.md` when the actual environment changes. Update
   `.opencode/context/source-map.md` if authoritative file locations change.
2. Update only the Skills/agents/workflows/commands affected by the engineering change; keep canonical rules in
   `docs/how_to_build/` and reference them from `.opencode/` rather than duplicating them.
3. Run the agent-config gate from `legacy/ts-kernel`: `npm run check:agent-config` (runs
   `node tools/ci/check-agent-config.mjs`; the checker resolves the repository root and accepts `UCS_REPO_ROOT` as an
   override). It validates configuration structure, permission rules, agent/command/Skill references, required
   canonical files, component-record presence and local paths; it does not evaluate model behavior or prove
   application correctness.
4. Run the applicable repository checks and report unavailable checks accurately.
5. Run relevant scenarios from `docs/how_to_build/policies/agent-evaluation.md` and compare scores with the previous
   baseline.
6. Update this guide only when the actual environment changes.
