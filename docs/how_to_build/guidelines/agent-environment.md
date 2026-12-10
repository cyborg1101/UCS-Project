# UCS AI Engineering Environment (OpenCode V1)

## Purpose

This environment helps OpenCode agents work within UCS requirements and architecture while producing verifiable code. It is not a replacement for the BRD, SAD, implementation plans, tests, or product-owner decisions.

## Components

| Component | Location | Responsibility |
|---|---|---|
| Repository rules | `AGENTS.md` | Global constraints, source precedence, security rules and Definition of Done. |
| OpenCode config | `opencode.json` | Default primary agent, subagent depth and ordered project-level permission rules. |
| Primary orchestrator | `.opencode/agents/ucs-orchestrator.md` | Task decomposition, specialist routing, integration and evidence-based completion. |
| Specialist agents | `.opencode/agents/` | Requirements, architecture, backend, frontend, database, QA, security, review, DevOps/docs. |
| Skills | `.opencode/skills/` | On-demand engineering procedures. They do not own product scope. |
| Commands | `.opencode/commands/` | Repeatable entry points such as feature, bugfix, security audit and verification. |
| Workflows | `.opencode/workflows/` | Ordered multi-role task procedures and stop conditions. |
| Templates | `.opencode/templates/` | Consistent briefs, ADRs, handoffs, test matrices and verification reports. |
| Context maps | `.opencode/context/` | Source navigation and current repository orientation. These are navigation aids, not requirements. |
| Config checker | `tools/ci/check-agent-config.mjs` | Static validation of local agent, command, skill and source references. |
| Evaluation suite | `docs/how_to_build/guidelines/agent-evaluation.md` | Repeatable manual evaluation scenarios and scoring rubric. |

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

## Permission model (OpenCode V1)

The installed OpenCode is 1.19.3, which implements the **V1** permission schema. It rejects the V2 `permissions` array with `V2 permissions are not supported by OpenCode V1. Use V1 "permission" rules or run opencode2.` Therefore every agent uses a singular `permission:` map.

- V1 keys: `read`, `edit`, `glob`, `grep`, `list`, `bash`, `task`, `external_directory`, `todowrite`, `question`, `webfetch`, `websearch`, `lsp`, `doom_loop`, `skill`.
- A value is `"allow" | "ask" | "deny"` or a pattern map such as `{"*": "ask", "git status*": "allow"}`.
- `todowrite`, `question`, `webfetch`, `websearch` and `doom_loop` accept only a scalar action.
- `subagent_depth` is a **top-level** config key. `experimental.subagent_depth` is V2-era and must not be used.
- The Orchestrator uses an explicit `task` map: `"*": "deny"` plus `"allow"` for the nine named specialists. It cannot delegate to arbitrary agents.
- Requirements Analyst, Architect, Security Engineer and Code Reviewer are read-only: `edit: deny`, `task: {"*": "deny"}`, and no unrestricted shell.
- Implementers may edit, but shell defaults to `ask`; common read-only/build/test commands are allowed, while destructive database, Git rewrite, publish and recursive-delete commands are denied or require approval.
- Permission rules are guardrails, not a substitute for reviewing the command and its target. `tools/ci/check-agent-config.mjs` statically validates this V1 shape and the safety rules above.

## Termux runtime

Termux has no `/usr/bin/env`, while the packaged `npm`/`npx` launchers use `#!/usr/bin/env node`. Direct `npm` therefore fails with `bad interpreter: No such file or directory`.

Working launchers are installed outside the repository at `/data/data/com.termux/files/home/.local/bin/npm` and `.../npx`:

```sh
#!/data/data/com.termux/files/usr/bin/sh
exec node /data/data/com.termux/files/usr/lib/node_modules/npm/bin/npm-cli.js "$@"
```

`npx` uses `npx-cli.js`. Verify with `npm --version` (12.2.2) and `npm run check:agent-config`. Repository scripts remain unchanged, so CI and non-Termux environments keep using their normal Node/npm installation.

## Quality rules

- Use the exact package scripts that exist in the current checkout. The checker does not prove application correctness.
- Do not treat an unavailable command as a passing check.
- Do not run integration tests against production or a shared database.
- Real PostgreSQL and real application roles are required to prove RLS/grant behavior.
- Do not parallelize writes to overlapping files or migrations.
- A Code Review and an Implementation Verification answer different questions; use both for substantial work.
- Keep the selected model/provider under the user's control. This repository does not pin a model.

## Updating the environment

When changing this environment:

1. Update the source map if authoritative file locations change.
2. Update only the Skills/agents/workflows affected by the engineering change.
3. Run `npm run check:agent-config`.
4. Run the applicable repository checks and report unavailable checks accurately.
5. Run relevant scenarios from the evaluation suite and compare scores with the previous baseline.
6. Update this guide only when the actual environment changes.
