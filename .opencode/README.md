# UCS AI Engineering Kit for OpenCode

This directory adds project-local OpenCode agents, skills, commands and workflows. It is designed around the supplied UCS repository and its accepted MVP/architecture decisions.

## Quick start
1. Keep `AGENTS.md`, `opencode.json` and `.opencode/` at the repository root.
2. Start OpenCode from the UCS repository root: `opencode`.
3. The configured primary agent is `ucs-orchestrator`. The kit uses the current OpenCode V2 Markdown agent format and `permissions` rules; no model/provider is hard-coded.
4. Try `/ucs-feature <feature>`, `/ucs-bugfix <bug>`, `/ucs-architecture-review <topic>`, `/ucs-security-audit <scope>`, or `/ucs-release-check <change>`.
5. Skills are loaded on demand by the agent. You can also invoke a skill as a slash command, e.g. `/multi-tenancy-rls`.
6. Invoke specialists with `@ucs-architect`, `@ucs-qa-engineer`, `@ucs-database-engineer`, etc.

## Included
- 1 primary orchestrator + 9 specialist subagents.
- 20 UCS-specific skills.
- 6 commands.
- 5 workflow specifications.
- ADR and feature brief templates.

## Safety defaults
- Orchestrator edit/bash permissions ask for approval.
- Architect, Requirements Analyst, Security Engineer and Code Reviewer are read-only.
- No model/provider is hard-coded; subagents inherit the selected primary model unless you configure per-agent models.
- No deploy, push, destructive DB reset or production mutation is authorized by this kit.

## Important project-specific source rulings
- The MVP plan says SAD v2.1 is authoritative and SAD_v3.md is old/non-authoritative.
- The MVP includes nine business/platform modules as detailed in the MVP plan, plus React administration web, Flutter Android, Notifications and Files-lite scope.
- Do not shrink the owner's approved MVP scope. Do not assume all BRD features are MVP: use the MVP plan's in-scope/deferred table.
- Existing package scripts and code are the evidence of implementation status; documentation alone is not proof.

## Updating the kit
When requirements or architecture change, update `AGENTS.md`, relevant skills and workflows. Keep agent prompts short and point to source docs rather than duplicating the entire BRD/SAD into every agent. Review permissions before granting broader write access.
