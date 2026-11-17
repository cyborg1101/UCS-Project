# New session - 2026-11-17T21:26:26.840Z

**Session ID:** ses_e149890e8ffes767n28iePk6lZ
**Created:** 11/17/2026, 9:26:26 PM
**Updated:** 11/17/2026, 9:48:37 PM

---

## User

We are continuing ISSUE-003 security remediation in a new session.

Your first task is REVIEW ONLY. Do not modify any files.

1. Read AGENTS.md and all applicable project instructions.
2. Read the complete ISSUE-003 specification.
3. Inspect tenant-database.ts and its related integration tests.
4. Review SAD v2.1 and the MVP Implementation Plan.
5. Verify the eight previously approved architectural decisions.
6. Check whether ADR-25 already exists.
7. Check the current Git status and identify any existing changes.

Produce a report containing:

- Current implementation status.
- Requirements traceability.
- Verification of all eight decisions.
- Architectural contradictions, if any.
- Proposed public API changes.
- Exact integration test specifications.
- Implementation sequence.
- Risks and backward compatibility implications.

Do not implement anything.

Wait for my approval before proceeding. use multi supagent

---

## Assistant (Ucs-Orchestrator · DeepSeek V4.1 Flash Free · 14.4s)

_Thinking:_

Let me start by reading the required files. The user asks for a review-only task, using multiple subagents. Let me first do the mandatory startup steps myself, then dispatch subagents for parallel read-only analysis.

Let me begin.

I'll start with the mandatory startup reads, then dispatch parallel read-only specialist reviews. No files will be modified.

**Tool: bash**

**Input:**
```json
{
  "command": "git status --short && echo \"---BRANCH---\" && git branch --show-current && echo \"---LOG---\" && git log --oneline -10"
}
```

**Output:**
```
 M .opencode/README.md
 M .opencode/agents/ucs-architect.md
 M .opencode/agents/ucs-backend-engineer.md
 M .opencode/agents/ucs-code-reviewer.md
 M .opencode/agents/ucs-database-engineer.md
 M .opencode/agents/ucs-devops-documentation.md
 M .opencode/agents/ucs-frontend-engineer.md
 M .opencode/agents/ucs-orchestrator.md
 M .opencode/agents/ucs-qa-engineer.md
 M .opencode/agents/ucs-requirements-analyst.md
 M .opencode/agents/ucs-security-engineer.md
 M .opencode/commands/ucs-architecture-review.md
 M .opencode/commands/ucs-bugfix.md
 M .opencode/commands/ucs-feature.md
 M .opencode/commands/ucs-module-task.md
 M .opencode/commands/ucs-release-check.md
 M .opencode/commands/ucs-security-audit.md
 M .opencode/skills/audit-trail/SKILL.md
 M .opencode/skills/ci-traceability-release/SKILL.md
 M .opencode/skills/event-driven-outbox/SKILL.md
 M .opencode/skills/multi-tenancy-rls/SKILL.md
 M .opencode/skills/postgres-integration-testing/SKILL.md
 M .opencode/skills/postgresql-kysely/SKILL.md
 M .opencode/skills/tdd-vitest/SKILL.md
 M .opencode/skills/ucs-architecture-guardrails/SKILL.md
 M .opencode/skills/ucs-project-context/SKILL.md
 M .opencode/workflows/architecture-review.md
 M .opencode/workflows/bug-fixing.md
 M .opencode/workflows/feature-development.md
 M .opencode/workflows/release-validation.md
 M .opencode/workflows/security-audit.md
 M AGENTS.md
 M README.md
 M libs/modules/sample/src/index.ts
 M opencode.json
 M package.json
 M tsconfig.json
 M vitest.config.ts
?? .github/
?? .opencode/commands/ucs-agent-eval.md
?? .opencode/commands/ucs-verify-implementation.md
?? .opencode/context/
?? .opencode/templates/agent-evaluation-record.md
?? .opencode/templates/implementation-verification-report.md
?? .opencode/templates/task-handoff.md
?? .opencode/templates/test-matrix.md
?? .opencode/workflows/implementation-verification.md
?? Ai/
?? apps/api/
?? apps/worker/
?? docs/engineering/
?? docs/traceability.json
?? env-fix.md
?? libs/modules/sample/src/sample.public.ts
?? session-ses_e15c.md
?? tests/unit/
?? tools/ci/check-agent-config.mjs
?? tools/ci/check-dev-auth.ts
?? tools/ci/check-pools.ts
?? tools/ci/check-traceability.ts
?? tools/ci/pool-topology.ts
?? tools/ci/traceability/
?? tools/demo/
?? tools/generators/
?? vitest.workspace.ts
---BRANCH---
main
---LOG---
bd52b41 add Agentic workflow
c63ccd8 docs: record committed remediation batch in README handoff
9dc01ee security: close PUBLIC EXECUTE and audit segment gaps (ISSUE-001/002/006)
0a89d0b docs: drop superseded SAD v3 and SSD drafts
51554ec K-11 (partial): contract registry schemas + check:contracts gate
65cf9a6 AC-039 (K05-T10/T11): cross-tenant access answers 403 and is audited
7d10b17 K-10: idempotency green (9 tests) — key claimed inside the work transaction
379ca89 K-09: consumers green (12 tests) — single-connection design, DLQ replay owner fix
9ed9cf9 K-09 (WIP): consumer inbox/offset/DLQ — 9 of 12 cases green
ece5b32 docs: README reflects Phase 0 state (117 tests green) and remaining work

```

**Tool: bash**

**Input:**
```json
{
  "command": "ls -la && echo \"---PKG---\" && cat package.json"
}
```

**Output:**
```
total 814
drwx------.  13 u0_a380 u0_a380   3452 Nov 17 21:04 .
drwx------.  31 u0_a380 u0_a380   3452 Nov 17 23:24 ..
-rw-------.   1 u0_a380 u0_a380   1588 Nov 13 17:53 .dependency-cruiser.cjs
-rw-------.   1 u0_a380 u0_a380   1229 Nov 13 19:20 .eslintrc.cjs
drwx------.   7 u0_a380 u0_a380   3452 Nov 17 23:26 .git
drwx------.   3 u0_a380 u0_a380   3452 Nov 17 20:49 .github
-rw-------.   1 u0_a380 u0_a380    254 Nov 13 17:53 .gitignore
drwx------.   9 u0_a380 u0_a380   3452 Nov 17 17:28 .opencode
-rw-rw----.   1 u0_a380 u0_a380  19094 Nov 17 20:52 AGENTS.md
drwx------.   3 u0_a380 u0_a380   3452 Nov 17 16:46 Ai
-rw-------.   1 u0_a380 u0_a380  16271 Nov 17 20:55 README.md
drwx------.   4 u0_a380 u0_a380   3452 Nov 17 18:27 apps
drwx------.   4 u0_a380 u0_a380   3452 Nov 13 17:53 db
drwx------.   7 u0_a380 u0_a380   3452 Nov 17 20:43 docs
-rw-rw----.   1 u0_a380 u0_a380  10711 Nov 17 17:57 env-fix.md
drwx------.   6 u0_a380 u0_a380   3452 Nov 13 17:53 libs
drwx------. 287 u0_a380 u0_a380  20480 Nov 13 18:47 node_modules
-rwxrwx---.   1 u0_a380 u0_a380   1336 Nov 17 20:39 opencode.json
-rw-------.   1 u0_a380 u0_a380 200600 Nov 13 17:53 package-lock.json
-rw-------.   1 u0_a380 u0_a380   2585 Nov 17 20:49 package.json
-rw-------.   1 u0_a380 u0_a380 489677 Nov 17 21:04 session-ses_e15c.md
drwx------.   5 u0_a380 u0_a380   3452 Nov 17 18:25 tests
drwx------.   8 u0_a380 u0_a380   3452 Nov 17 18:28 tools
-rw-------.   1 u0_a380 u0_a380   1464 Nov 17 20:55 tsconfig.json
-rw-------.   1 u0_a380 u0_a380   1221 Nov 17 20:34 vitest.config.ts
-rw-------.   1 u0_a380 u0_a380    904 Nov 17 20:34 vitest.workspace.ts
---PKG---
{
  "name": "ums",
  "version": "0.1.0",
  "private": true,
  "description": "Integrated University Management System - Phase 0 Kernel",
  "workspaces": [
    "apps/*",
    "libs/*",
    "libs/platform/*",
    "libs/modules/*",
    "tools"
  ],
  "engines": {
    "node": ">=22"
  },
  "scripts": {
    "typecheck": "tsc --noEmit -p tsconfig.json",
    "lint": "eslint . --rulesdir tools/eslint-rules",
    "test": "vitest run",
    "test:unit": "vitest run --project unit",
    "test:integration": "vitest run --project integration",
    "db:roles": "tsx tools/db/migrate.ts --bootstrap-only",
    "db:migrate": "tsx tools/db/migrate.ts",
    "db:template": "tsx tools/db/migrate.ts --template",
    "db:reset": "tsx tools/db/migrate.ts --reset --template",
    "check:boundaries": "depcruise --config .dependency-cruiser.cjs apps libs tools",
    "check:grants": "tsx tools/ci/check-grants.ts",
    "check:rls": "tsx tools/ci/check-rls.ts",
    "check:indexes": "tsx tools/ci/check-indexes.ts",
    "check:pools": "tsx tools/ci/check-pools.ts",
    "check:money": "eslint --rulesdir tools/eslint-rules libs --ext .ts",
    "check:traceability": "tsx tools/ci/check-traceability.ts",
    "check:dev-auth": "tsx tools/ci/check-dev-auth.ts",
    "check:contracts": "tsx tools/ci/check-contracts.ts",
    "check:agent-config": "node tools/ci/check-agent-config.mjs",
    "check": "npm run typecheck && npm run lint && npm run check:boundaries && npm run check:agent-config && npm run check:contracts && npm run check:money && npm run check:grants && npm run check:rls && npm run check:indexes && npm run check:pools && npm run check:traceability && npm run check:dev-auth && npm test",
    "g:module": "tsx tools/generators/module/generate.ts",
    "demo:phase0": "tsx tools/demo/phase0.ts",
    "api": "tsx apps/api/src/main.ts",
    "worker": "tsx apps/worker/src/main.ts"
  },
  "dependencies": {
    "@nestjs/common": "^11.0.0",
    "@nestjs/core": "^11.0.0",
    "@nestjs/platform-express": "^11.1.6",
    "decimal.js": "^10.4.3",
    "kysely": "^0.27.4",
    "nestjs-cls": "^7.0.2",
    "pg": "^8.13.1",
    "pino": "^9.5.0",
    "reflect-metadata": "^0.2.2",
    "rxjs": "^7.8.1",
    "ulid": "^2.3.0",
    "zod": "^3.23.8"
  },
  "devDependencies": {
    "@types/express": "^5.0.0",
    "@types/node": "^22.10.2",
    "@types/pg": "^8.11.10",
    "dependency-cruiser": "^16.4.2",
    "eslint": "^8.57.1",
    "@typescript-eslint/eslint-plugin": "^8.18.0",
    "@typescript-eslint/parser": "^8.18.0",
    "tsx": "^4.19.2",
    "typescript": "^5.7.2",
    "vitest": "^2.1.8"
  }
}

```

---

## Assistant (Ucs-Orchestrator · DeepSeek V4.1 Flash Free · 7.7s)

_Thinking:_

Let me load the project context skill and find ISSUE-003 spec, tenant-database.ts, ADRs, SAD, MVP plan.

**Tool: skill**

**Input:**
```json
{
  "name": "ucs-project-context"
}
```

**Output:**
```
<skill_content name="ucs-project-context">
# Skill: ucs-project-context

# UCS Project Context

1. Read `AGENTS.md` first.
2. Use `.opencode/context/source-map.md` to locate the authoritative document for the task and `.opencode/context/repository-map.md` as a snapshot navigation aid. Re-check live files before relying on either map.
3. Accepted MVP scope/sequencing: `docs/Implementation Plan/MVP_Implementation_Plan.md`.
4. Business behavior and acceptance criteria: `docs/BRD Document/BRD.md`.
5. Accepted target architecture: `docs/SAD Document/HLD/SAD_v2-1.md`.
6. Phase 0 execution detail: `docs/Implementation Plan/Phase0_Kernel_TDD_Plan.md`.
7. Technical remediation specification: `docs/issues/phase0/issues.md`; verify each issue against current code before calling it open or fixed.
8. `README.md` is a dated status snapshot, not proof of current implementation. Source, migrations, tests, package scripts and executed outputs establish implementation evidence.
9. Former SAD v3 and SSD files are absent from this snapshot. Do not cite or reconstruct them. If needed, report the missing source.
10. Distinguish specified, implemented, tested, verified and released. Do not infer implementation from documentation or file presence.
11. Do not copy product scope into Skills or generic agent prompts. Read the accepted scope source for each task and preserve the owner's approved MVP scope.

Base directory for this skill: /data/data/com.termux/files/home/UCS-Project/.opencode/skills/ucs-project-context
Relative paths in this skill (e.g., scripts/, reference/) are relative to this base directory.
Note: file list is sampled.

<skill_files>

</skill_files>
</skill_content>
```

**Tool: bash**

**Input:**
```json
{
  "command": "ls -R .opencode/context docs 2>/dev/null | head -100"
}
```

**Output:**
```
.opencode/context:
handoff-protocol.md
known-missing-paths.json
repository-map.md
source-map.md

docs:
BRD Document
Implementation Plan
SAD Document
engineering
issues
traceability.json

docs/BRD Document:
BRD.md
How to write BRD.txt
Resources

docs/BRD Document/Resources:
MD
TXT

docs/BRD Document/Resources/MD:
Admin Features v2.md
Admin Features v3.md
General Features v2.md
General Features.md
Lecturer Features v2.md
LecturerFeatures v2.md
Student Features V2.5.md
Student Features v2.md

docs/BRD Document/Resources/TXT:
Admin Features v3.txt
Admin_Features_V1.txt
General Features v2.txt
General Features.txt
Lecturer Features v2.txt
Lecturer_Features_V1.txt
Notification system v1.txt
Studant Features V1.txt
Student Features V2.txt

docs/Implementation Plan:
MVP_Implementation_Plan.md
Phase0_Kernel_TDD_Plan.md

docs/SAD Document:
HLD
Resource

docs/SAD Document/HLD:
SAD_v2-1.md

docs/SAD Document/Resource:
UCS_305_Functions_Layer_Classification.md
UCS_All_Functions_By_Module.md
UCS_Project_Handoff_Brief.md
مراجعة SSD.txt

docs/engineering:
agent-environment-v2-changelog.md
agent-environment.md
agent-evaluation.md

docs/issues:
phase0

docs/issues/phase0:
issues.md

```

---

## Assistant (Ucs-Orchestrator · DeepSeek V4.1 Flash Free · 12.5s)

**Tool: bash**

**Input:**
```json
{
  "command": "cat .opencode/context/source-map.md && echo \"=====REPO MAP=====\" && cat .opencode/context/repository-map.md && echo \"=====MISSING=====\" && cat .opencode/context/known-missing-paths.json"
}
```

**Error:**
```
The user rejected permission to use this specific tool call.
```

**Tool: bash**

**Input:**
```json
{
  "command": "grep -n \"ISSUE-003\" -A 200 docs/issues/phase0/issues.md | head -300"
}
```

**Error:**
```
The user rejected permission to use this specific tool call.
```

---

## User

continue 

---

## Assistant (Ucs-Orchestrator · DeepSeek V4.1 Flash Free · 8.7s)

_Thinking:_

The user rejected the bash calls (maybe because of the `cat`/`grep` usage - the instructions say use Read/Grep tools instead). Let me use the dedicated tools.

**Tool: read**

**Input:**
```json
{
  "filePath": "/data/data/com.termux/files/home/UCS-Project/.opencode/context/source-map.md"
}
```

**Output:**
```
<path>/data/data/com.termux/files/home/UCS-Project/.opencode/context/source-map.md</path>
<type>file</type>
<content>
1: # UCS Source Map — Authority and Navigation
2: 
3: This file is a navigation aid. It does not replace the referenced documents and does not define product scope.
4: 
5: ## Read by task type
6: 
7: | Task | Read first | Then inspect |
8: |---|---|---|
9: | New product feature | `docs/Implementation Plan/MVP_Implementation_Plan.md` | Exact BRD sections/FR/BR/AC in `docs/BRD Document/BRD.md`; relevant SAD sections in `docs/SAD Document/HLD/SAD_v2-1.md` |
10: | Requirement clarification | `docs/BRD Document/BRD.md` | MVP plan scope/decision table; identify open issues and contradictions |
11: | Architecture/module boundary | `docs/SAD Document/HLD/SAD_v2-1.md` | `.dependency-cruiser.cjs`, current module tree, public entry points, tests |
12: | Phase 0 task | `docs/Implementation Plan/Phase0_Kernel_TDD_Plan.md` | `docs/issues/phase0/issues.md`, implementation, tests, package scripts |
13: | Security/database issue | `docs/issues/phase0/issues.md` | Current migrations, DB tools, affected implementation and real-PostgreSQL tests |
14: | API/event contract | Accepted SAD and relevant BRD requirements | `db/schemas-contract/`, `tools/contracts/`, producer/consumer code and tests |
15: | API application | `apps/api/src/main.ts`, `apps/api/src/app.module.ts`, `apps/api/.env.example` | Request-context middleware, auth guard, controller, idempotency adapter, tests |
16: | Worker application | `apps/worker/src/main.ts`, `apps/worker/src/worker.module.ts` | Runtime services, relay/consumer wiring, config, tests |
17: | Test/CI/release task | `package.json`, `vitest.workspace.ts`, `vitest.config.ts`, `.dependency-cruiser.cjs` | `tools/ci/` scripts, `docs/traceability.json`, actual CI files (currently absent) |
18: | Module generation/demo | `tools/generators/module/generate.ts`, `tools/demo/phase0.ts` | `tests/unit/module-generator.spec.ts`, `tools/db/test-db.ts`, current module structure |
19: | OpenCode configuration | `opencode.json`, `.opencode/agents/`, `.opencode/commands/`, `.opencode/skills/`, `.opencode/workflows/` | `.opencode/context/`, `docs/engineering/agent-environment.md`, installed OpenCode version |
20: 
21: ## Authority rules
22: 
23: 1. The accepted MVP plan controls accepted MVP scope and sequencing. Never shrink the owner's accepted scope based on an agent's preference.
24: 2. The BRD controls business behavior and acceptance criteria, subject to explicit later owner decisions recorded in the accepted plan or an approved change.
25: 3. SAD v2.1 is the accepted architecture source.
26: 4. The Phase 0 plan controls Phase 0 execution detail, not product scope outside its remit.
27: 5. The remediation issue file is a diagnostic specification. Verify each issue against the current code before calling it open, fixed, or not applicable.
28: 6. README is a dated status/handoff snapshot. It is not a substitute for code/test evidence.
29: 
30: ## Missing/obsolete source warning
31: 
32: The repository README says the old SAD v3 and the separate SSD file were removed. The MVP plan still contains historical references to SSD. Do not cite either deleted file as if it were present. Do not reconstruct missing SSD details from a similarly named resource or from memory. If a task depends on those details, report the missing source and request the original or an owner decision.
33: 
34: ## Current implementation gaps (navigation only)
35: 
36: - K-11 contract registry/client generation is partial: event schemas and `check:contracts` exist; OpenAPI/TypeScript/Dart client generation does not.
37: - K-12 kernel timers are not implemented.
38: - K-13 files-lite is deferred to Phase 2 by the approved plan.
39: - `.github/workflows/ci.yml` runs the gates with a PostgreSQL 17 service; `npm run check` includes the database/security gates. CI execution has not been observed locally.
40: - `docs/kernel-guide.md` is absent.
41: - `libs/modules/` contains only the `sample` module.
42: 
43: Confirm each statement against the live tree before relying on it.
44: 
45: ## Evidence rule
46: 
47: For any implementation-status statement, identify the exact source/migration/test/script and, where possible, run the relevant check. Keep these states separate:
48: 
49: - **Specified:** appears in an authoritative requirement/design.
50: - **Implemented:** corresponding code/schema exists.
51: - **Tested:** a meaningful test exercises it.
52: - **Verified:** the relevant test/check was run successfully in the current environment.
53: - **Released:** deployment/release evidence exists.
54: 
55: Do not collapse these into a single “done” label.

(End of file - total 55 lines)
</content>
```

**Tool: read**

**Input:**
```json
{
  "filePath": "/data/data/com.termux/files/home/UCS-Project/.opencode/context/repository-map.md"
}
```

**Output:**
```
<path>/data/data/com.termux/files/home/UCS-Project/.opencode/context/repository-map.md</path>
<type>file</type>
<content>
1: # UCS Repository Map — Snapshot Navigation
2: 
3: This map describes the current repository snapshot, not a permanent architecture contract. Re-check the live tree before each task.
4: 
5: ## Top-level areas
6: 
7: | Path | Current role |
8: |---|---|
9: | `apps/api/` | NestJS API application: bootstrap, request-context middleware, dev-auth guard, sample controller, config, idempotency adapter. Includes `.env.example`. |
10: | `apps/worker/` | Worker application: relay loop, consumer registry, audit-chain service, periodic loop and worker runtime. |
11: | `libs/kernel/` | Request context, authentication context and tenant transaction boundary. |
12: | `libs/platform/audit/` | Audit append and verification services. |
13: | `libs/platform/messaging/` | Outbox, relay, consumer and event-envelope logic. |
14: | `libs/modules/sample/` | Sample/demo business module used by Phase 0 tests; exposes `sample.public.ts`. |
15: | `libs/shared/` | Shared primitives: IDs, public IDs, Money, time, errors, i18n and logging. |
16: | `db/migrations/` | PostgreSQL schema, roles, grants, RLS and platform migrations. |
17: | `db/schemas-contract/` | Versioned JSON event schemas currently present in the snapshot. |
18: | `tests/integration/` | Real-PostgreSQL integration suites (10 files). |
19: | `tests/unit/` | Unit suites for the generator, traceability/dev-auth checks and i18n. |
20: | `tools/ci/` | DB/security/contract checks plus `check-pools.ts`, `pool-topology.ts`, `check-traceability.ts` (with `traceability/required-ids.ts`), `check-dev-auth.ts`, and `check-agent-config.mjs`. |
21: | `tools/generators/module/` | Module generator (`generate.ts`). |
22: | `tools/demo/` | Phase 0 exit demo (`phase0.ts`). |
23: | `tools/db/` | Migration and test-database tooling. |
24: | `tools/contracts/` | Contract conversion and compatibility helpers. |
25: | `tools/eslint-rules/` | Local lint rules, including the money-number guard. |
26: | `docs/traceability.json` | Phase 0 requirement-to-implementation-to-test traceability. |
27: | `docs/engineering/` | Agent-environment and evaluation documentation. |
28: | `docs/BRD Document/` | Business requirements and supporting source material. |
29: | `docs/SAD Document/HLD/` | Accepted SAD v2.1 architecture document. |
30: | `docs/Implementation Plan/` | Accepted MVP and Phase 0 execution plans. |
31: | `docs/issues/phase0/` | Technical remediation specification. |
32: | `vitest.workspace.ts` | Defines the named `unit` and `integration` projects; both extend `vitest.config.ts`. |
33: | `.opencode/agents/` | One primary orchestrator and specialist subagents. |
34: | `.opencode/skills/` | Reusable engineering skills, loaded on demand. |
35: | `.opencode/commands/` | User-invoked task entry points. |
36: | `.opencode/workflows/` | Multi-step engineering procedures. |
37: | `.opencode/templates/` | Structured briefs, handoffs and reports. |
38: | `.opencode/context/` | Navigation and agent-operating context; not a source of product requirements. |
39: 
40: ## Important implementation facts to re-check
41: 
42: The README snapshot dated 2026-11-17 reports Phase 0 as partially complete. In the current tree:
43: 
44: - `apps/api` and `apps/worker` source trees exist. Verify their entry points before claiming they are runnable or production-ready.
45: - `tools/ci/check-pools.ts`, `check-traceability.ts`, `check-dev-auth.ts`, the module generator and the Phase 0 demo exist. Verify each command before reporting PASS.
46: - `vitest.workspace.ts` defines named `unit` and `integration` projects. `vitest.config.ts` supplies shared settings and aliases.
47: - `.dependency-cruiser.cjs` still permits `libs/modules/*/src/index.ts` in its module import exception. This is weaker than the intended public-facade-only rule.
48: - The only business module currently present is `sample`; planned academic and other product modules must not be treated as implemented.
49: - `.github/workflows/ci.yml` runs the Phase 0 gates on Ubuntu with a PostgreSQL 17 service. The workflow definition exists; no CI run has been observed locally.
50: - `npm run check` chains typecheck, lint, boundaries, agent config, contracts, money, DB/security gates and both Vitest projects.
51: - `docs/kernel-guide.md` is not present.
52: - K-11 client generation is partial; K-12 timers are not implemented; K-13 files-lite is deferred to Phase 2.
53: 
54: These are snapshot observations. If files or scripts have changed, update this map only after verifying the current tree and tests.
55: 
56: ## Key implementation entry points
57: 
58: - API entry point: `apps/api/src/main.ts`
59: - API bootstrap module: `apps/api/src/app.module.ts`
60: - API config/env example: `apps/api/src/config.ts`, `apps/api/.env.example`
61: - API request context: `apps/api/src/context/request-context.middleware.ts`
62: - API dev auth: `apps/api/src/auth/dev-auth.ts`, `apps/api/src/auth/authn.guard.ts`
63: - API idempotency adapter: `apps/api/src/idempotency/idempotency.adapter.ts`
64: - Worker entry point: `apps/worker/src/main.ts`
65: - Worker module/config: `apps/worker/src/worker.module.ts`, `apps/worker/src/worker-config.service.ts`
66: - Worker runtime: `apps/worker/src/runtime/worker-runtime.service.ts`
67: - Request context: `libs/kernel/src/context/request-context.ts`
68: - Authentication context: `libs/kernel/src/context/authn.ts`
69: - Tenant DB boundary: `libs/kernel/src/db/tenant-database.ts`
70: - Idempotency: `libs/kernel/src/idempotency/`
71: - Audit: `libs/platform/audit/src/audit-service.ts`
72: - Messaging Outbox: `libs/platform/messaging/src/outbox.ts`
73: - Messaging Relay: `libs/platform/messaging/src/relay.ts`
74: - Messaging Consumer: `libs/platform/messaging/src/consumer.ts`
75: - Shared Money: `libs/shared/src/money.ts`
76: - Public IDs: `libs/shared/src/public-id.ts`
77: - Migrations: `db/migrations/`
78: - Integration tests: `tests/integration/`
79: - Unit tests: `tests/unit/`, `libs/**/*.spec.ts`, `apps/**/*.spec.ts`
80: - Migration runner: `tools/db/migrate.ts`
81: - Test DB helper: `tools/db/test-db.ts`
82: - Module generator: `tools/generators/module/generate.ts`
83: - Phase 0 demo: `tools/demo/phase0.ts`
84: - Traceability gate: `tools/ci/check-traceability.ts`, `docs/traceability.json`
85: - Pool topology gate: `tools/ci/check-pools.ts`, `tools/ci/pool-topology.ts`
86: - Dev-auth gate: `tools/ci/check-dev-auth.ts`
87: - Agent config gate: `tools/ci/check-agent-config.mjs`
88: 
89: Do not infer that an entry point is production-ready merely because it exists. Read its implementation and tests.

(End of file - total 89 lines)
</content>
```

**Tool: grep**

**Input:**
```json
{
  "pattern": "ISSUE-003",
  "path": "/data/data/com.termux/files/home/UCS-Project/docs/issues/phase0"
}
```

**Output:**
```
Found 4 matches
/data/data/com.termux/files/home/UCS-Project/docs/issues/phase0/issues.md:
  Line 59: | ISSUE-003 | P1 | مؤكد | تجاوز `tenantId` مؤكد، وكذلك `userId`. التداخل ممنوع أصلاً، والقيمة تأتي من `TxOptions` داخلية لا من مدخل HTTP مباشر. |

  Line 165: ## ISSUE-003: تجاوز Tenant Context

  Line 648: 3.  ISSUE-003

  Line 815: ## ISSUE-003: تجاوز Tenant Context

```

---

## Assistant (Ucs-Orchestrator · DeepSeek V4.1 Flash Free · 14.6s)

_Thinking:_

The ISSUE-003 spec is in Arabic. Let me read that section fully. Also there's a mention of "eight previously approved architectural decisions" — probably in a previous session (session-ses_e15c.md?). Let me search for "ADR-25" and "eight decisions" or decisions list in the repo.

Let me read the issues.md sections.

**Tool: read**

**Input:**
```json
{
  "filePath": "/data/data/com.termux/files/home/UCS-Project/docs/issues/phase0/issues.md",
  "offset": 150,
  "limit": 80
}
```

**Output:**
```
<path>/data/data/com.termux/files/home/UCS-Project/docs/issues/phase0/issues.md</path>
<type>file</type>
<content>
150: ```
151: 
152: دور التقارير يفترض أن يكون للقراءة فقط.
153: 
154: **الحل:**
155: 
156: ``` sql
157: GRANT SELECT ON sample.item TO reporting_reader;
158: ```
159: 
160: راجع كل الجداول والدوال للتأكد من أن Reporting لا يمتلك صلاحيات تعديل.
161: 
162: **الاختبارات:** حاول تنفيذ INSERT وUPDATE وDELETE باستخدام
163: `reporting_reader`، ويجب أن تفشل جميعها.
164: 
165: ## ISSUE-003: تجاوز Tenant Context
166: 
167: **الأولوية: P1 -- High**
168: 
169: **الموقع:** `libs/kernel/src/db/tenant-database.ts` داخل `withTenantTx`.
170: 
171: **الموضع:**
172: 
173: ``` typescript
174: const tenantId = options.tenantId ?? ctx?.tenant_id ?? null;
175: ```
176: 
177: **المشكلة:** يستطيع `options.tenantId` استبدال Tenant الموجود في سياق
178: الطلب. قد يكون الطلب تابعاً للجامعة A، ثم يمرر كود داخلي Tenant B ويفتح
179: Transaction له دون التحقق من تطابق السياق.
180: 
181: **الحل:** - فصل HTTP Request Transactions عن Background Worker
182: Transactions وعن Administrative Cross-Tenant Transactions. - في HTTP،
183: يؤخذ Tenant من السياق المصادق عليه، ويرفض أي Tenant مختلف، ولا يسمح
184: لـTxOptions بتجاوز السياق. - في Workers، يسمح بتحديد Tenant صراحة مع
185: تسجيل هوية المهمة ومصدرها والتحقق من التفويض. - أي وصول إداري عابر
186: للـTenants يجب أن يكون مساراً صريحاً ومحمياً.
187: 
188: **الاختبارات:** طلب من Tenant A مع Tenant B يجب أن يفشل؛ Worker مخول لـB
189: ينجح؛ Worker غير مخول يفشل؛ وتظل Nested Transactions ممنوعة.
190: 
191: ## ISSUE-004: نموذج الثقة في RLS وapp.tenant_id
192: 
193: **الأولوية: P1 -- High**
194: 
195: **المواقع:** `db/migrations/0003_tenants.sql`، `0004_sample_schema.sql`،
196: `libs/kernel/src/db/tenant-database.ts`، `SAD_v2-1.md`.
197: 
198: **المشكلة:** تعتمد RLS على `current_setting('app.tenant_id', true)`،
199: وتُضبط القيمة باستخدام `set_config('app.tenant_id', ..., true)`. هذا يحمي
200: من أخطاء الاستعلامات، لكنه لا يمنع من يستطيع تنفيذ SQL مباشرة بدور
201: التطبيق من تغيير قيمة Tenant Context. لذلك لا يجوز اعتبار GUC وحده حدّاً
202: أمنياً نهائياً ضد اختراق التطبيق.
203: 
204: **الحل:** 1. توثيق نموذج التهديد. 2. توضيح أن RLS تحمي من أخطاء التطبيق
205: والاستعلامات غير المقصودة، ولا تمنع وحدها SQL الاعتباطي بدور التطبيق. 3.
206: منع المستخدمين النهائيين من الوصول المباشر لأدوار قاعدة البيانات. 4. منع
207: تنفيذ SQL اعتباطي عبر واجهات التطبيق. 5. تقليل صلاحيات أدوار التطبيقات.
208: 6. دراسة سياق موثوق أو وسيط تفويض إضافي إذا تطلب نموذج التهديد ذلك. 7.
209: اختبار محاولات تغيير Tenant Context.
210: 
211: لا تدّعِ أن RLS تمنع كل أنواع اختراق عزل الجامعات دون إثبات.
212: 
213: ## ISSUE-005: Audit Hash Chain لا توفر حماية مطلقة ضد Superuser
214: 
215: **الأولوية: P1**
216: 
217: **المواقع:** `db/migrations/0005_audit.sql`،
218: `db/migrations/superuser/0001_audit_guards.sql`.
219: 
220: **المشكلة:** يستطيع مسؤول قاعدة البيانات الذي يمتلك Superuser تعطيل
221: Triggers وإعادة بناء السلسلة. لذلك لا يصح وصف الحماية بأنها غير قابلة
222: للتجاوز حتى بواسطة Superuser.
223: 
224: **الحل:** الحفاظ على Hash Chain، وإضافة External Hash Anchoring، وتخزين
225: Hash دوري خارج قاعدة البيانات، واستخدام WORM Storage عند الحاجة، وتوثيق
226: حدود الحماية وصلاحيات Superuser، والتحقق الدوري من الـAnchors.
227: 
228: **القبول:** اكتشاف التعديل حتى إذا أعيد بناء السلسلة داخل قاعدة
229: البيانات، بمقارنتها بمرساة خارجية موثوقة.

(Showing lines 150-229 of 1287. Use offset=230 to continue.)
</content>
```

**Tool: read**

**Input:**
```json
{
  "filePath": "/data/data/com.termux/files/home/UCS-Project/docs/issues/phase0/issues.md",
  "offset": 800,
  "limit": 120
}
```

**Output:**
```
<path>/data/data/com.termux/files/home/UCS-Project/docs/issues/phase0/issues.md</path>
<type>file</type>
<content>
800: 
801: **الأدلة:**
802: - `db/migrations/0004_sample_schema.sql:207`:
803:   `GRANT SELECT, INSERT ON sample.item TO reporting_reader;` وهو مطابق
804:   للمشكلة تماماً.
805: - لا منح INSERT/UPDATE/DELETE مباشرة أخرى لهذا الدور؛ `0003:32` و
806:   `0005:269` تمنحان SELECT فقط.
807: - الدور `LOGIN` حسب `cluster/0001_roles.sql:17`، والخطر فعلي لأنه يستطيع
808:   ضبط `app.tenant_id` بنفسه.
809: 
810: **تصحيحات على النص:** لا تصحيحات جوهرية. تبقى مسارات كتابة غير مباشرة
811: عبر ISSUE-001.
812: 
813: **فجوات الاختبار:** لا اختبار سلبي يحاول INSERT/UPDATE/DELETE بهذا الدور.
814: 
815: ## ISSUE-003: تجاوز Tenant Context
816: 
817: **الحالة:** مؤكد.
818: 
819: **الأدلة:**
820: - `libs/kernel/src/db/tenant-database.ts:165`:
821:   `const tenantId = options.tenantId ?? ctx?.tenant_id ?? null;`
822: - كما يُتجاوز `userId` في السطر 166 و`correlationId` في 167، ما يسمح أيضاً
823:   بانتحال الفاعل في سجلات التدقيق.
824: - لا مقارنة بين `options.tenantId` و`ctx.tenant_id`.
825: - `tenant-database.ts:162` يمنع التداخل أصلاً، و`:152-160` ينشئ سياق
826:   Worker اصطناعياً (`client: 'worker'`) بلا هوية مهمة أو تفويض.
827: - `TxProfile` (`:46`) يغيّر Timeouts فقط (`:54-65`, `:168`) ولا يفصل
828:   HTTP/Worker/Admin.
829: 
830: **تصحيحات على النص:** القيمة تأتي من `TxOptions` داخلية لا من مدخل HTTP
831: مباشر؛ والتداخل ممنوع بالفعل (`k04-transactions.int.spec.ts:155-162`).
832: تصحيح إضافي: تمرير `null` لا يمسح Tenant السياق بسبب `??`.
833: 
834: **فجوات الاختبار:** لا اختبار لطلب A يمرر B، ولا لـWorker مخوّل/غير مخوّل.
835: 
836: ## ISSUE-004: نموذج الثقة في RLS وapp.tenant_id
837: 
838: **الحالة:** مؤكد.
839: 
840: **الأدلة:**
841: - السياسات تعتمد GUC: `0004:34-36` وغيرها، و`0005:286-287`.
842: - الضبط عبر `tenant-database.ts:176` و`consumer.ts:471`، والقراءة في
843:   `0005:105`.
844: - `tenant-database.ts:78-93` يمرر `Executor` خاماً، ما يسمح بتغيير
845:   `app.tenant_id` بعد ضبطه داخل نفس المعاملة.
846: - `docs/SAD Document/HLD/SAD_v2-1.md:447-462` يصف RLS كعزل Tenant دون
847:   توثيق حدودها أمام دور تطبيق مخترق؛ لا يوجد Threat Model.
848: 
849: **تصحيحات على النص:** `0003_tenants.sql` لا يستخدم GUC؛ سياسته
850: `USING (true)` (`:24-25`). كما أن `platform.tenant` مكشوف عمداً لكل
851: الأدوار، وهذا قرار منفصل عن RLS الخاصة بجداول الأعمال.
852: 
853: **فجوات الاختبار:** لا اختبار يضبط Tenant B داخل سياق A، ولا اختبار
854: توثيقي لنموذج التهديد.
855: 
856: ## ISSUE-005: حدود حماية Audit Hash Chain
857: 
858: **الحالة:** مؤكد، والأثر أوسع من الوصف.
859: 
860: **الأدلة:**
861: - الحماية عبر Triggers: `0005_audit.sql:241-263`،
862:   `db/migrations/superuser/0001_audit_guards.sql:12-24` و`:53-71`.
863: - `tests/integration/k07-audit.int.spec.ts:219-227` يعطّل Trigger فعلياً
864:   ويعيد كتابة الصف بنجاح بصفة `migrator`، وهو `NOSUPERUSER` حسب
865:   `cluster/0001_roles.sql:34`. لذلك لا حاجة إلى Superuser لتعطيل الحماية.
866: - تعليق `0005:281-283` الذي يدّعي أن Triggers تعمل للمالك والـSuperuser
867:   مضلل؛ المالك يستطيع `ALTER TABLE ... DISABLE TRIGGER`.
868: - لا يوجد External Hash Anchoring في الكود؛ SAD يذكره كخطة
869:   (`SAD_v2-1.md:955`) وقراره `ADR-11` ما زال مقترحاً (`:1330`).
870: 
871: **تصحيحات على النص:** الخطر لا يتطلب Superuser؛ واختبار "TRUNCATE even as
872: the superuser" (`k07:104-114`) يتصل فعلياً كـ`migrator` وليس Superuser.
873: كذلك الجدول `ENABLE` لا `FORCE` RLS ومالكه `migrator`.
874: 
875: **فجوات الاختبار:** لا اختبار لإعادة بناء السلسلة ومقارنتها بمرساة خارجية،
876: ولا لـ`session_replication_role = replica`.
877: 
878: ## ISSUE-006: خطأ Verification للمقطع
879: 
880: **الحالة:** مؤكد.
881: 
882: **الأدلة:**
883: - `db/migrations/0005_audit.sql:199` يهيّئ `v_prev := NULL`، ثم `:211-214`
884:   يضع `v_prev := ''::bytea` و`v_pos := r.chain_pos` لأول صف بلا جلب
885:   السابق.
886: - المقارنة `:220` تفشل حتماً لأي صف أول بـ`chain_pos > 1` لأن
887:   `audit.chain_pending` (`:149-158`) يخزّن Hash السابق غير الفارغ.
888: - فحص التسلسل `:216` يصبح غير فعّال للصف الأول بسبب `v_pos := r.chain_pos`.
889: 
890: **تصحيحات على النص:** الفشل **حتمي** لأي `p_from > 1` وليس احتمالياً؛
891: وفحص "آخر سجل" ليس خللاً مستقلاً لأن الحلقة تتحقق من كل صف؛ والنطاق الفارغ
892: يعيد `OK` رغم عدم التحقق من أي شيء.
893: 
894: **فجوات الاختبار:** لا اختبار يمرر `p_from/p_to`؛ الحالات المطلوبة في
895: المشكلة كلها غير مغطاة. المسار الكامل يعمل "بالصدفة" لأن أول سجل فعلاً
896: `chain_pos = 1` و`prev_hash = ''`.
897: 
898: ## ISSUE-007: اقتران Outbox بـSample
899: 
900: **الحالة:** مؤكد.
901: 
902: **الأدلة:**
903: - `libs/platform/messaging/src/outbox.ts:51-53` يستدعي
904:   `sample.next_aggregate_seq`، و`:82-86` يكتب إلى `sample.outbox`،
905:   والتعليق `:17` يصرّح بالاقتران.
906: - `libs/platform/messaging/src/index.ts:1-4` يعيد تصدير الدالة المقترنة.
907: - لا وجود لـ`OutboxPersistenceAdapter` أو أي تجريد مماثل (البحث لا يجده
908:   إلا في هذا الملف).
909: 
910: **تصحيحات على النص:** `relay.ts` عام بالفعل عبر
911: `RelayConfig.producers[].schema` (`:20`)؛ الاقتران محصور في مسار append
912: وتوليد التسلسل. و`sample` هي الوحدة الوحيدة حالياً، لذا المشكلة معمارية
913: P1 وليست عطلاً وظيفياً نشطاً.
914: 
915: **فجوات الاختبار:** كل اختبارات `k08` تستخدم `sample` فقط؛ لا اختبار
916: لوحدة ثانية ولا لشرط القبول "إضافة وحدة دون تعديل Platform".
917: 
918: ## ISSUE-008: Global Event Log Counter
919: 

(Showing lines 800-919 of 1287. Use offset=920 to continue.)
</content>
```

**Tool: bash**

**Input:**
```json
{
  "command": "grep -rn \"ADR-25\\|ADR-025\\|ADR 25\" --include=*.md --include=*.json --include=*.ts . 2>/dev/null | grep -v node_modules | head -40"
}
```

**Output:**
```
(no output)
```

---

## Assistant (Ucs-Orchestrator · DeepSeek V4.1 Flash Free · 8.6s)

_Thinking:_

No ADR-25 found. But maybe ADRs are numbered ADR-1..ADR-N, and ADR-25 might be planned. The user mentions "eight previously approved architectural decisions" — likely from a prior session (session-ses_e15c.md). Let me search for relevant terms, and also there may be a plan document. Let me search session file for "eight" / "8 decisions" / "ADR". But the session file is 489KB. Let me grep.

Also, the previous session likely has a review report from a prior session. Let me search for ISSUE-003 in session file and .opencode, Ai directory.

Let me now read tenant-database.ts and its tests, SAD sections, MVP plan, and existing ADRs.

Let me parallel: read tenant-database.ts, grep tests.

**Tool: read**

**Input:**
```json
{
  "filePath": "/data/data/com.termux/files/home/UCS-Project/libs/kernel/src/db/tenant-database.ts"
}
```

**Output:**
```
<path>/data/data/com.termux/files/home/UCS-Project/libs/kernel/src/db/tenant-database.ts</path>
<type>file</type>
<content>
1: import { Pool, type PoolClient, type PoolConfig } from 'pg';
2: import {
3:   NestedTransaction,
4:   TxBoundaryViolation,
5: } from '@ucs/shared';
6: import type { ContextStore } from '../context/request-context';
7: import { buildContext } from '../context/request-context';
8: 
9: /**
10:  * withTenantTx (K-04).
11:  *
12:  * Design rules, all enforced here rather than by convention:
13:  *  - The raw pool is never exported; callers get a transaction handle only.
14:  *  - Tenant/user/correlation are set with set_config(..., true) — LOCAL to the
15:  *    transaction, which is what PgBouncer transaction pooling requires
16:  *    (SAD §10.2). A session-level SET would leak across borrowers.
17:  *  - Every transaction carries statement_timeout / lock_timeout /
18:  *    idle_in_transaction_session_timeout.
19:  *  - A nested call throws instead of silently opening a second transaction.
20:  *  - While the transaction is open the context is flagged; external I/O guards
21:  *    (fetch / module facades / mail) raise TxBoundaryViolation (P-05).
22:  */
23: export type Executor = {
24:   query<T extends Record<string, unknown> = Record<string, unknown>>(
25:     sql: string,
26:     params?: unknown[],
27:   ): Promise<T[]>;
28:   queryOne<T extends Record<string, unknown> = Record<string, unknown>>(
29:     sql: string,
30:     params?: unknown[],
31:   ): Promise<T | null>;
32:   execute(sql: string, params?: unknown[]): Promise<number>;
33: };
34: 
35: export interface TxOptions {
36:   /** Defaults to the tenant in the active request context. */
37:   tenantId?: string | null;
38:   userId?: string | null;
39:   correlationId?: string | null;
40:   /** 'interactive' (api) or 'background' (jobs/relay). SAD §10.3. */
41:   profile?: TxProfile;
42:   /** Test hook: fake clock for time-dependent work inside the tx. */
43:   now?: () => Date;
44: }
45: 
46: export type TxProfile = 'interactive' | 'background';
47: 
48: export interface TimeoutProfile {
49:   statementTimeoutMs: number;
50:   lockTimeoutMs: number;
51:   idleInTransactionMs: number;
52: }
53: 
54: export const TIMEOUTS: Record<TxProfile, TimeoutProfile> = {
55:   interactive: {
56:     statementTimeoutMs: 5_000,
57:     lockTimeoutMs: 2_000,
58:     idleInTransactionMs: 10_000,
59:   },
60:   background: {
61:     statementTimeoutMs: 30_000,
62:     lockTimeoutMs: 5_000,
63:     idleInTransactionMs: 30_000,
64:   },
65: };
66: 
67: export interface TenantDatabaseConfig {
68:   connectionString: string;
69:   max?: number;
70:   applicationName?: string;
71:   connectionTimeoutMillis?: number;
72:   idleTimeoutMillis?: number;
73: }
74: 
75: /** Minimal queryable surface, so a pg client and the pool both fit. */
76: type RawClient = Pick<PoolClient, 'query' | 'release'>;
77: 
78: function makeExecutor(client: RawClient): Executor {
79:   return {
80:     async query<T extends Record<string, unknown>>(sql: string, params: unknown[] = []) {
81:       const res = await client.query(sql, params);
82:       return res.rows as T[];
83:     },
84:     async queryOne<T extends Record<string, unknown>>(sql: string, params: unknown[] = []) {
85:       const res = await client.query(sql, params);
86:       return (res.rows[0] as T | undefined) ?? null;
87:     },
88:     async execute(sql: string, params: unknown[] = []) {
89:       const res = await client.query(sql, params);
90:       return res.rowCount ?? 0;
91:     },
92:   };
93: }
94: 
95: export interface P05Options {
96:   /** 'development'|'test' throws, 'production' logs and counts (K04-T05). */
97:   mode?: 'development' | 'test' | 'production';
98:   onViolation?: (operation: string) => void;
99: }
100: 
101: export class TenantDatabase {
102:   readonly #pool: Pool;
103:   private readonly store: ContextStore;
104:   private readonly p05: P05Options;
105:   violationCount = 0;
106: 
107:   constructor(store: ContextStore, config: TenantDatabaseConfig, p05: P05Options = {}) {
108:     this.store = store;
109:     this.p05 = p05;
110:     this.#pool = new Pool({
111:       connectionString: config.connectionString,
112:       max: config.max ?? 3,
113:       application_name: config.applicationName ?? 'ums',
114:       connectionTimeoutMillis: config.connectionTimeoutMillis ?? 1_000,
115:       idleTimeoutMillis: config.idleTimeoutMillis ?? 30_000,
116:     } satisfies PoolConfig);
117:   }
118: 
119:   /** Only used by readiness checks; never hands out a query interface. */
120:   async healthy(): Promise<boolean> {
121:     const client = await this.#pool.connect();
122:     try {
123:       await client.query('SELECT 1');
124:       return true;
125:     } catch {
126:       return false;
127:     } finally {
128:       client.release();
129:     }
130:   }
131: 
132:   stats(): { total: number; idle: number; waiting: number } {
133:     return {
134:       total: this.#pool.totalCount,
135:       idle: this.#pool.idleCount,
136:       waiting: this.#pool.waitingCount,
137:     };
138:   }
139: 
140:   async close(): Promise<void> {
141:     await this.#pool.end();
142:   }
143: 
144:   /**
145:    * Run `fn` inside a tenant-scoped transaction.
146:    * The callback receives only the Executor — never the raw client.
147:    */
148:   async withTenantTx<T>(options: TxOptions, fn: (tx: Executor) => Promise<T>): Promise<T> {
149:     // Workers/relay run outside an HTTP request. Without a bound context there
150:     // is no place to track transaction depth (P-05 marker, nesting guard), so
151:     // open a synthetic scope instead of throwing after borrowing a connection.
152:     if (!this.store.tryGet()) {
153:       const synthetic = buildContext({
154:         tenantId: options.tenantId ?? null,
155:         userId: options.userId ?? null,
156:         correlationId: options.correlationId ?? undefined,
157:         client: 'worker',
158:       });
159:       return this.store.run(synthetic, () => this.withTenantTx(options, fn));
160:     }
161: 
162:     if (this.store.transactionDepth() > 0) throw new NestedTransaction();
163: 
164:     const ctx = this.store.tryGet();
165:     const tenantId = options.tenantId ?? ctx?.tenant_id ?? null;
166:     const userId = options.userId ?? ctx?.user_id ?? null;
167:     const correlationId = options.correlationId ?? ctx?.correlation_id ?? null;
168:     const timeouts = TIMEOUTS[options.profile ?? 'interactive'];
169: 
170:     const client = await this.#pool.connect();
171:     this.store.enterTransaction();
172:     try {
173:       await client.query('BEGIN');
174: 
175:       // PgBouncer-safe: transaction-local settings only (K04-T01, K04-T09).
176:       await client.query(`SELECT set_config('app.tenant_id', $1, true)`, [tenantId ?? '']);
177:       await client.query(`SELECT set_config('app.user_id', $1, true)`, [userId ?? '']);
178:       await client.query(`SELECT set_config('app.correlation_id', $1, true)`, [correlationId ?? '']);
179: 
180:       // K04-T08: timeouts for this transaction only.
181:       await client.query(`SET LOCAL statement_timeout = ${Number(timeouts.statementTimeoutMs)}`);
182:       await client.query(`SET LOCAL lock_timeout = ${Number(timeouts.lockTimeoutMs)}`);
183:       await client.query(
184:         `SET LOCAL idle_in_transaction_session_timeout = ${Number(timeouts.idleInTransactionMs)}`,
185:       );
186: 
187:       const result = await fn(makeExecutor(client));
188:       await client.query('COMMIT');
189:       return result;
190:     } catch (err) {
191:       await client.query('ROLLBACK').catch(() => undefined);
192:       throw err;
193:     } finally {
194:       this.store.exitTransaction();
195:       client.release();
196:     }
197:   }
198: 
199:   /**
200:    * P-05 guard for external calls (K04-T04 / K04-T05).
201:    * Call this from injected fetch/module-facade/mail wrappers before acting.
202:    */
203:   assertOutsideTransaction(operation: string): void {
204:     if (this.store.transactionDepth() === 0) return;
205:     if ((this.p05.mode ?? 'development') === 'production') {
206:       this.violationCount += 1;
207:       this.p05.onViolation?.(operation);
208:       return;
209:     }
210:     throw new TxBoundaryViolation(operation);
211:   }
212: }

(End of file - total 212 lines)
</content>
```

**Tool: bash**

**Input:**
```json
{
  "command": "grep -rln \"withTenantTx\\|tenant-database\\|TxOptions\" tests libs apps tools --include=*.ts | sort"
}
```

**Output:**
```
apps/api/src/app.module.ts
apps/api/src/idempotency/idempotency.adapter.spec.ts
apps/api/src/idempotency/idempotency.adapter.ts
libs/kernel/src/db/tenant-database.ts
libs/kernel/src/idempotency/idempotency-service.ts
libs/kernel/src/idempotency/idempotent.ts
libs/kernel/src/index.ts
libs/modules/sample/src/items.ts
libs/shared/src/errors.ts
tests/integration/k04-transactions.int.spec.ts
tests/integration/k05-ac039-cross-tenant.int.spec.ts
tools/db/test-db.ts
tools/demo/phase0.ts
tools/generators/module/generate.ts

```

**Tool: bash**

**Input:**
```json
{
  "command": "grep -rn \"ADR-\" --include=*.md docs | head -80"
}
```

**Output:**
```
docs/SAD Document/HLD/SAD_v2-1.md:69:| 7 | الكاتب الوحيد للأحداث (ADR-05) | [مقترح] | بدء التنفيذ | Schemas المنصّة | مالك المنتج، ثم G-EVT |
docs/SAD Document/HLD/SAD_v2-1.md:73:| 11 | الأهلية بثلاث بوابات والجلوس المشروط (ADR-22، SAD-OI-14) | [مقترح] | بدء التنفيذ | منطق الأهلية | مالك المنتج والجامعة |
docs/SAD Document/HLD/SAD_v2-1.md:74:| 12 | سياسة الامتحان مع الانقطاع (ADR-10، SAD-OI-09) | [مقترح]، [بوابة] G-OFF | الإطلاق | الامتحان الأوفلاين | مالك المنتج والجامعة، ثم G-OFF |
docs/SAD Document/HLD/SAD_v2-1.md:75:| 13 | خطة التعافي (ADR-16) | [مقترح]، [بوابة] G-DR | الإطلاق | التشغيل الفعلي | تمرين استعادة كامل ناجح |
docs/SAD Document/HLD/SAD_v2-1.md:283:الأهلية لدخول الامتحان [مقترح – ADR-22، SAD-OI-14]
docs/SAD Document/HLD/SAD_v2-1.md:705:القسم 12: الأحداث والـOutbox [مقترح – ADR-05، و[بوابة] G-EVT]
docs/SAD Document/HLD/SAD_v2-1.md:868:14.1 المصادقة (Identity في NestJS) [مقترح – ADR-17]
docs/SAD Document/HLD/SAD_v2-1.md:1028:15.5 الامتحان مع الانقطاع [مقترح – ADR-10، و[بوابة] G-OFF]
docs/SAD Document/HLD/SAD_v2-1.md:1320:| ADR-01 | Modular Monolith | [معتمد] |
docs/SAD Document/HLD/SAD_v2-1.md:1321:| ADR-02 | 16 وحدة | [معتمد] |
docs/SAD Document/HLD/SAD_v2-1.md:1322:| ADR-03 | PostgreSQL واحدة، وSchema ودور لكل وحدة | [معتمد] |
docs/SAD Document/HLD/SAD_v2-1.md:1323:| ADR-04 | FORCE RLS مع set_config وNULLIF | [معتمد] المبدأ، و[مقترح] التفاصيل |
docs/SAD Document/HLD/SAD_v2-1.md:1324:| ADR-05 | Outbox بكاتب وحيد مسوَّر، والإلحاق والتأكيد في معاملة واحدة، وdedup في PostgreSQL | [مقترح] مع G-EVT |
docs/SAD Document/HLD/SAD_v2-1.md:1325:| ADR-06 | لا Broker في الإصدار الأول | [معتمد] |
docs/SAD Document/HLD/SAD_v2-1.md:1326:| ADR-07 | Pool لكل وحدة وعملية، وPgBouncer، وCONNECTION LIMIT لكل دور | [مقترح] مع G-POOL |
docs/SAD Document/HLD/SAD_v2-1.md:1327:| ADR-08 | Valkey غير حرج وبلا طوابير ولا ضمانات أمنية منفردة | [مقترح] |
docs/SAD Document/HLD/SAD_v2-1.md:1328:| ADR-09 | BFF في الـKernel، وSync مكوّن حافة | [معتمد] الـSync (الملحق §16)، و[مقترح] الـBFF |
docs/SAD Document/HLD/SAD_v2-1.md:1329:| ADR-10 | الامتحان الأوفلاين: سماح 120s، وPROVISIONALLY_CLOSED، ومرساة ورمز إغلاق | [مقترح] مع G-OFF |
docs/SAD Document/HLD/SAD_v2-1.md:1330:| ADR-11 | Audit منصّة، والتجزئة في القاعدة، ومرساة WORM | [مقترح] |
docs/SAD Document/HLD/SAD_v2-1.md:1331:| ADR-12 | محوّل ذكاء اصطناعي مع تنقية | [مقترح] |
docs/SAD Document/HLD/SAD_v2-1.md:1332:| ADR-13 | Push بلا محتوى | [مقترح] |
docs/SAD Document/HLD/SAD_v2-1.md:1333:| ADR-14 | التقنيات (23) | [مقترح] |
docs/SAD Document/HLD/SAD_v2-1.md:1334:| ADR-15 | REST/OpenAPI خارجياً، وgRPC داخلياً، وإهمال الإصدارات بعد 6 أشهر | [مقترح] |
docs/SAD Document/HLD/SAD_v2-1.md:1335:| ADR-16 | موقعان، وPITR، وDEK ملفوفة في القاعدة، ولقطات OpenBao | [مقترح] مع G-DR |
docs/SAD Document/HLD/SAD_v2-1.md:1336:| ADR-17 | المصادقة في Identity، وDPoP لكل العملاء، وNonce للعمليات الحساسة | [مقترح] مع G-SEC |
docs/SAD Document/HLD/SAD_v2-1.md:1337:| ADR-18 | عقود إيجار مسوَّرة بـepoch، والـScheduler مؤقِّت فقط | [مقترح] |
docs/SAD Document/HLD/SAD_v2-1.md:1338:| ADR-19 | NestJS أساساً، وRust لـExamSessions وIntegrity | قرار مالك المنتج (D-01) مع G-RUST |
docs/SAD Document/HLD/SAD_v2-1.md:1339:| ADR-20 | وحدة إصدار واحدة: حاوية Rust مرافقة عبر UDS | [CR] CR-01 |
docs/SAD Document/HLD/SAD_v2-1.md:1340:| ADR-21 | قواعد صحة البيانات عبر اللغات | [مقترح] |
docs/SAD Document/HLD/SAD_v2-1.md:1341:| ADR-22 | الأهلية بثلاث بوابات، والجلوس المشروط عند التعذّر التقني فقط، والفرض في القاعدة | [مقترح] |
docs/SAD Document/HLD/SAD_v2-1.md:1342:| ADR-23 | توجيه القراءة والكتابة (9.7) | [مقترح] |
docs/SAD Document/HLD/SAD_v2-1.md:1343:| ADR-24 | قوالب التنفيذ الإلزامية | [مقترح] |
docs/SAD Document/HLD/SAD_v2-1.md:1374:| SAD-OI-01 | تصديق ADR-14 وADR-19 | بدء التنفيذ | مالك المنتج |
docs/SAD Document/HLD/SAD_v2-1.md:1375:| SAD-OI-02 | تصديق ADR-05 | Schemas المنصّة | مالك المنتج |
docs/SAD Document/HLD/SAD_v2-1.md:1405:| الأثر | 6.4، و20.2، وADR-20 |
docs/Implementation Plan/MVP_Implementation_Plan.md:42:| D-2 | «وحدتان داعمتان وKernel فقط» لا يكفي. فهناك ثلاثة مكوّنات لا يمكن الاستغناء عنها | بدونها تسقط BR-007 وAC-054 (التدقيق)، وتسقط الأحداث بين الوحدات، ولا يمكن رفع وثيقة أو إشعار تحويل | إضافة **مكوّنات منصّة** داخل نطاق Kernel: Audit وMessaging (Outbox) وFiles-lite (واجهة S3 فقط بلا فحص ولا أرشيف). وتقتضي موافقة على SAD-OI-03 وADR-05 |
docs/Implementation Plan/MVP_Implementation_Plan.md:68:| Notifications | `notification` | داخل التطبيق (المصدر الدائم)، Push إيقاظاً بلا محتوى (ADR-13) مع Polling، بريد SMTP، الفئات الثماني بقوالب مرقّمة، الأولويات الثلاث وتجاوز الصمت للحرج (AC-041)، التجميع لكل (مستخدم، نوع، مورد)، تفضيلات المستخدم، الاحتفاظ 90 يوماً و1 سنة للحرج والمالي، حظر القوالب AS-13 وSA-04 وSA-05 بفحص CI (AC-040)، التذكيرات المجدولة عبر `kernel.job_due` | البث اللحظي عبر WebSocket (Realtime)، إشعارات المراقب، قوالب الامتحانات والنزاهة |
docs/Implementation Plan/MVP_Implementation_Plan.md:110:| Valkey | اختياري. لا يُبنى إلا للكاش المحلي لاحقاً | SAD نفسه (ADR-08) يجعله غير حرج |
docs/Implementation Plan/MVP_Implementation_Plan.md:181:- القنوات: داخل التطبيق (مصدر دائم) مع Polling، وPush لإيقاظ التطبيق **دون محتوى** (ADR-13)، وبريد SMTP محلي (SPF وDKIM وDMARC).
docs/Implementation Plan/MVP_Implementation_Plan.md:309:| R-7 | Push (FCM) يمر عبر خدمة خارج السودان مع الاستضافة المحلية الإلزامية (NFR-HOST-001) | الحمولة نبضة إيقاظ بلا محتوى (ADR-13) فلا بيانات تخرج، ويُوثَّق للمراجعة. ويبقى Polling بديلاً كاملاً |
docs/issues/phase0/issues.md:869:  (`SAD_v2-1.md:955`) وقراره `ADR-11` ما زال مقترحاً (`:1330`).
docs/issues/phase0/issues.md:1179:  أي طابور أعمال و`ADR-06` (`:1325`) ينص "لا Broker".
docs/issues/phase0/issues.md:1180:- سجل القرارات وADR-01..ADR-24 موجودان **داخل** SAD (`:57`, `:1316`)

```

---

## Assistant (Ucs-Orchestrator · DeepSeek V4.1 Flash Free · 11.0s)

_Thinking:_

ADR-25 does not exist (ADR list goes to ADR-24). Good.

Now "eight previously approved architectural decisions" — from a previous session. Likely they were recorded in session-ses_e15c.md. Let me search that file for ISSUE-003 and "قرار" or "decision". Actually the user says "Verify the eight previously approved architectural decisions." We need to find them. Search across repo for documents with "eight" decisions relating to ISSUE-003, maybe in Ai/ directory or docs/engineering.

Let me look at the Ai/ directory and search for tenant context decisions.

**Tool: bash**

**Input:**
```json
{
  "command": "ls -R Ai | head -50; echo \"---\"; ls -la tests/integration; echo \"---\"; ls db/migrations"
}
```

**Output:**
```
Ai:
UCS-AI-Engineering-Environment-V2-overlay.zip
UCS-Project-main

Ai/UCS-Project-main:
AGENTS.md
README.md
docs
opencode.json
package.json
tools

Ai/UCS-Project-main/docs:
engineering

Ai/UCS-Project-main/docs/engineering:
agent-environment-v2-changelog.md
agent-environment.md
agent-evaluation.md

Ai/UCS-Project-main/tools:
ci

Ai/UCS-Project-main/tools/ci:
---
total 151
drwx------. 2 u0_a380 u0_a380  3452 Nov 14 18:49 .
drwx------. 5 u0_a380 u0_a380  3452 Nov 17 18:25 ..
-rw-------. 1 u0_a380 u0_a380  5851 Nov 13 17:53 k02-database.int.spec.ts
-rw-------. 1 u0_a380 u0_a380  8959 Nov 13 17:53 k04-transactions.int.spec.ts
-rw-------. 1 u0_a380 u0_a380  9587 Nov 13 17:53 k05-ac039-cross-tenant.int.spec.ts
-rw-------. 1 u0_a380 u0_a380  8517 Nov 13 17:53 k05-rls.int.spec.ts
-rw-------. 1 u0_a380 u0_a380 10838 Nov 13 17:53 k07-audit.int.spec.ts
-rw-------. 1 u0_a380 u0_a380 21103 Nov 13 17:53 k08-relay.int.spec.ts
-rw-------. 1 u0_a380 u0_a380 22904 Nov 13 17:53 k09-consumer.int.spec.ts
-rw-------. 1 u0_a380 u0_a380 12615 Nov 13 17:53 k10-idempotency.int.spec.ts
-rw-------. 1 u0_a380 u0_a380 12445 Nov 14 18:52 k15-security-definer.int.spec.ts
-rw-------. 1 u0_a380 u0_a380  6107 Nov 14 18:52 k16-audit-verify-segments.int.spec.ts
---
0002_platform_schemas.sql
0003_tenants.sql
0004_sample_schema.sql
0005_audit.sql
0006_messaging.sql
0007_security_hardening.sql
cluster
superuser

```

**Tool: bash**

**Input:**
```json
{
  "command": "grep -rln \"ISSUE-003\\|tenant context\\|Tenant Context\\|withTenantTx\" --include=*.md . | grep -v node_modules"
}
```

**Output:**
```
./AGENTS.md
./.opencode/agents/ucs-orchestrator.md
./.opencode/agents/ucs-backend-engineer.md
./.opencode/agents/ucs-security-engineer.md
./.opencode/agents/ucs-architect.md
./.opencode/agents/ucs-database-engineer.md
./.opencode/context/handoff-protocol.md
./.opencode/workflows/security-audit.md
./.opencode/skills/postgres-integration-testing/SKILL.md
./.opencode/skills/notifications-domain/SKILL.md
./.opencode/skills/event-driven-outbox/SKILL.md
./Ai/UCS-Project-main/docs/engineering/agent-evaluation.md
./Ai/UCS-Project-main/AGENTS.md
./Ai/UCS-Project-main/README.md
./Ai/UCS-Project-main/.opencode/agents/ucs-orchestrator.md
./Ai/UCS-Project-main/.opencode/agents/ucs-backend-engineer.md
./Ai/UCS-Project-main/.opencode/agents/ucs-security-engineer.md
./Ai/UCS-Project-main/.opencode/agents/ucs-architect.md
./Ai/UCS-Project-main/.opencode/agents/ucs-database-engineer.md
./Ai/UCS-Project-main/.opencode/context/handoff-protocol.md
./Ai/UCS-Project-main/.opencode/workflows/security-audit.md
./Ai/UCS-Project-main/.opencode/skills/postgres-integration-testing/SKILL.md
./Ai/UCS-Project-main/.opencode/skills/notifications-domain/SKILL.md
./Ai/UCS-Project-main/.opencode/skills/event-driven-outbox/SKILL.md
./README.md
./docs/SAD Document/HLD/SAD_v2-1.md
./docs/Implementation Plan/MVP_Implementation_Plan.md
./docs/Implementation Plan/Phase0_Kernel_TDD_Plan.md
./docs/issues/phase0/issues.md
./docs/engineering/agent-evaluation.md
./session-ses_e15c.md

```

---

## Assistant (Ucs-Orchestrator · DeepSeek V4.1 Flash Free · 12.0s)

_Thinking:_

The "eight previously approved architectural decisions" might be in session-ses_e15c.md. Let me search there. The file is huge. Let me grep for "decision" and "ثماني" (eight) and "ISSUE-003".

**Tool: bash**

**Input:**
```json
{
  "command": "grep -n \"ثماني\\|ثمانية\\|eight\\|8 قرار\\|قرارات\" session-ses_e15c.md | head -40"
}
```

**Output:**
```
3093:Maybe implement a lightweight G2/E-06 test? 16 modules × 500 events/s for 20s is heavy on Termux. Could implement a scaled-down version with documented env? No fake. Not in scope.

```

**Tool: bash**

**Input:**
```json
{
  "command": "grep -n \"ISSUE-003\" session-ses_e15c.md | head -40"
}
```

**Output:**
```
(no output)
```

---

## Assistant (Ucs-Orchestrator · DeepSeek V4.1 Flash Free · 10.7s)

_Thinking:_

The session file doesn't contain ISSUE-003. So "eight previously approved architectural decisions" may not be documented anywhere in repo. Possibly they were approved in the previous session by the user, and are now lost (not in repo). I need to ask the user, or infer. The task says "Verify the eight previously approved architectural decisions." Perhaps the decisions are recorded in a handoff file? Let me search .opencode/context/handoff-protocol.md, README, docs/engineering.

Search for terms "Stage", "worker", "admin", "cross-tenant" decisions. Also maybe the eight decisions are:
1. Separate HTTP/worker/admin transaction paths
2. HTTP tenant must come from authenticated context and reject mismatches
3. Workers may specify tenant explicitly with task identity/source/authorization
4. Admin cross-tenant access explicit and protected
5. userId/correlationId also cannot be overridden (from ISSUE-003 evidence)
6. Nested transactions remain forbidden
7. Fail closed on null
8. Preserve PgBouncer-safe transaction-local set_config

But those are mostly from ISSUE-003 spec. The "eight previously approved architectural decisions" likely comes from a prior design proposal (maybe in a prior chat session that isn't saved). Let me check README for an ISSUE-003 section.

Let me grep README for ISSUE-003.

**Tool: bash**

**Input:**
```json
{
  "command": "grep -n \"ISSUE-00\\|ISSUE-003\\|tenant\" README.md | head -60"
}
```

**Output:**
```
4:components every later module depends on: tenant isolation, transactions, audit,
25:| K-05 Tenant isolation RLS (T01–T09, T12) | **Done (DB level)** | Cross-tenant module function returns 403 + audit; API sample controller now exists |
27:| K-07 Audit (per-tenant SHA-256 hash chain, partitions, append-only guards) | **Done** | Segment verification fixed (ISSUE-006) |
114:  kernel/                 context, tenant transaction, idempotency
148:| Technical remediation spec (ISSUE-001..028) | `docs/issues/phase0/issues.md` |
216:- The database is the security boundary: `FORCE RLS` on every tenant-scoped
247:| ISSUE-001 PUBLIC EXECUTE | Implemented and committed; `check:grants` green and negative-tested |
248:| ISSUE-002 `reporting_reader` INSERT | Implemented + tested (k15) |
249:| ISSUE-003 tenant-context override | **Open** — `withTenantTx` still accepts `options.tenantId` over an HTTP context |
250:| ISSUE-004 RLS threat model | **Open** — needs documented trust boundary |
251:| ISSUE-005 audit hash-chain anchoring | **Partial** — guards exist; no external anchor |
252:| ISSUE-006 segment verification | Fixed (0007 + k16) |
253:| ISSUE-007 outbox hardcodes `sample` | **Open** |
254:| ISSUE-008 global event counter | **Open** |
255:| ISSUE-009 backoff classification | **Partial** — `backoffDelayMs()` exists but is unused |
312:- Do not use superuser/owner connections to prove application tenant isolation.

```

**Tool: bash**

**Input:**
```json
{
  "command": "grep -rn \"withTenantTx\\|TxOptions\\|tenantId\" .opencode/context .opencode/workflows .opencode/skills --include=*.md | head -40"
}
```

**Output:**
```
(no output)
```

**Tool: bash**

**Input:**
```json
{
  "command": "git diff --stat; echo \"---\"; git diff -- libs/modules/sample/src/index.ts package.json | head -80"
}
```

**Output:**
```
 .opencode/README.md                                |  80 ++++--
 .opencode/agents/ucs-architect.md                  |  46 ++-
 .opencode/agents/ucs-backend-engineer.md           |  38 ++-
 .opencode/agents/ucs-code-reviewer.md              |  31 +-
 .opencode/agents/ucs-database-engineer.md          |  37 ++-
 .opencode/agents/ucs-devops-documentation.md       |  34 ++-
 .opencode/agents/ucs-frontend-engineer.md          |  33 ++-
 .opencode/agents/ucs-orchestrator.md               | 109 ++++---
 .opencode/agents/ucs-qa-engineer.md                |  33 ++-
 .opencode/agents/ucs-requirements-analyst.md       |  41 +--
 .opencode/agents/ucs-security-engineer.md          |  38 ++-
 .opencode/commands/ucs-architecture-review.md      |   2 +-
 .opencode/commands/ucs-bugfix.md                   |   6 +-
 .opencode/commands/ucs-feature.md                  |   4 +-
 .opencode/commands/ucs-module-task.md              |   4 +-
 .opencode/commands/ucs-release-check.md            |   4 +-
 .opencode/commands/ucs-security-audit.md           |   4 +-
 .opencode/skills/audit-trail/SKILL.md              |  11 +-
 .opencode/skills/ci-traceability-release/SKILL.md  |  12 +-
 .opencode/skills/event-driven-outbox/SKILL.md      |  19 +-
 .opencode/skills/multi-tenancy-rls/SKILL.md        |  30 +-
 .../skills/postgres-integration-testing/SKILL.md   |  13 +-
 .opencode/skills/postgresql-kysely/SKILL.md        |  13 +-
 .opencode/skills/tdd-vitest/SKILL.md               |  16 +-
 .../skills/ucs-architecture-guardrails/SKILL.md    |  15 +-
 .opencode/skills/ucs-project-context/SKILL.md      |  24 +-
 .opencode/workflows/architecture-review.md         |  23 +-
 .opencode/workflows/bug-fixing.md                  |  22 +-
 .opencode/workflows/feature-development.md         |  35 ++-
 .opencode/workflows/release-validation.md          |  24 +-
 .opencode/workflows/security-audit.md              |  21 +-
 AGENTS.md                                          | 317 +++++++++++++--------
 README.md                                          | 226 ++++++---------
 libs/modules/sample/src/index.ts                   |  11 +-
 opencode.json                                      |  38 +++
 package.json                                       |   3 +-
 tsconfig.json                                      |   3 +-
 vitest.config.ts                                   |   6 +-
 38 files changed, 868 insertions(+), 558 deletions(-)
---
diff --git a/libs/modules/sample/src/index.ts b/libs/modules/sample/src/index.ts
index d5c9e34..f15dc31 100644
--- a/libs/modules/sample/src/index.ts
+++ b/libs/modules/sample/src/index.ts
@@ -1 +1,10 @@
-export * from './items';
+export {
+  getSampleItem,
+  SAMPLE_ROUTES,
+  ROUTE_FOREIGN_ID_OUTCOMES,
+  CROSS_TENANT_AUDIT_ACTION,
+  type SampleDeps,
+  type SampleRequestContext,
+  type SampleItemView,
+  type SampleRoute,
+} from './sample.public';
diff --git a/package.json b/package.json
index 57622dd..a78a38d 100644
--- a/package.json
+++ b/package.json
@@ -32,7 +32,8 @@
     "check:traceability": "tsx tools/ci/check-traceability.ts",
     "check:dev-auth": "tsx tools/ci/check-dev-auth.ts",
     "check:contracts": "tsx tools/ci/check-contracts.ts",
-    "check": "npm run typecheck && npm run lint && npm run check:boundaries && npm run test",
+    "check:agent-config": "node tools/ci/check-agent-config.mjs",
+    "check": "npm run typecheck && npm run lint && npm run check:boundaries && npm run check:agent-config && npm run check:contracts && npm run check:money && npm run check:grants && npm run check:rls && npm run check:indexes && npm run check:pools && npm run check:traceability && npm run check:dev-auth && npm test",
     "g:module": "tsx tools/generators/module/generate.ts",
     "demo:phase0": "tsx tools/demo/phase0.ts",
     "api": "tsx apps/api/src/main.ts",

```

---

## Assistant (Ucs-Orchestrator · DeepSeek V4.1 Flash Free · 4.7s)

_Thinking:_

No documented "eight decisions" in repository. Possibly the prior session had a review report with eight decisions; maybe the user is referencing a set they approved in the previous session (not stored). I should ask once I've gathered the evidence, but first continue reviewing. Let me look at the integration tests (k04, k05), the kernel index, request-context, authn, contexts, apps/api usage, worker usage, and docs SAD specific sections and MVP plan.

Let me read k04-transactions.int.spec.ts fully, k05-ac039, request-context.ts, authn.ts, app.module.ts, worker usages.

**Tool: read**

**Input:**
```json
{
  "filePath": "/data/data/com.termux/files/home/UCS-Project/tests/integration/k04-transactions.int.spec.ts"
}
```

**Output:**
```
<path>/data/data/com.termux/files/home/UCS-Project/tests/integration/k04-transactions.int.spec.ts</path>
<type>file</type>
<content>
1: /**
2:  * K-04 — withTenantTx and the P-05 transaction-boundary guard.
3:  * Integration tests against real PostgreSQL.
4:  */
5: import { afterAll, beforeAll, describe, expect, it } from 'vitest';
6: import {
7:   buildContext,
8:   ContextStore,
9:   TenantDatabase,
10:   TIMEOUTS,
11: } from '../../libs/kernel/src';
12: import { NestedTransaction, TxBoundaryViolation } from '@ucs/shared';
13: import {
14:   connectAs,
15:   createTestDatabase,
16:   TENANT_A,
17:   urlFor,
18: } from '../../tools/db/test-db';
19: import type { Client } from 'pg';
20: 
21: let db: { name: string; drop: () => Promise<void> };
22: let store: ContextStore;
23: let database: TenantDatabase;
24: 
25: beforeAll(async () => {
26:   db = await createTestDatabase('ucs_k04');
27:   store = new ContextStore();
28:   database = new TenantDatabase(
29:     store,
30:     { connectionString: urlFor('app_sample', db.name), max: 1 },
31:     { mode: 'test' },
32:   );
33: }, 120_000);
34: 
35: afterAll(async () => {
36:   await database?.close();
37:   await db?.drop();
38: });
39: 
40: describe('[K04-T01] withTenantTx يضبط app.tenant_id محلياً للمعاملة', () => {
41:   it('exposes the tenant inside the transaction', async () => {
42:     const value = await database.withTenantTx({ tenantId: TENANT_A }, async (tx) => {
43:       const rows = await tx.query<{ v: string }>(`SELECT current_setting('app.tenant_id', true) AS v`);
44:       return rows[0]!.v;
45:     });
46:     expect(value).toBe(TENANT_A);
47:   });
48: 
49:   it('uses the tenant from the active request context when not passed explicitly', async () => {
50:     const value = await store.run(buildContext({ tenantId: TENANT_A, userId: null }), () =>
51:       database.withTenantTx({}, async (tx) => {
52:         const rows = await tx.query<{ t: string; u: string }>(
53:           `SELECT current_setting('app.tenant_id', true) AS t, current_setting('app.user_id', true) AS u`,
54:         );
55:         return rows[0]!;
56:       }),
57:     );
58:     expect(value.t).toBe(TENANT_A);
59:     expect(value.u).toBe('');
60:   });
61: });
62: 
63: describe('[K04-T02] بعد COMMIT لا يبقى app.tenant_id على الاتصال', () => {
64:   it('reverts the setting so a later borrower sees nothing', async () => {
65:     await database.withTenantTx({ tenantId: TENANT_A }, async (tx) => {
66:       // Set a session-scoped sentinel inside the tx to prove LOCAL semantics do
67:       // not leak: we only ever use set_config(..., true).
68:       const rows = await tx.query<{ pid: number }>('SELECT pg_backend_pid() AS pid');
69:       expect(rows[0]!.pid).toBeGreaterThan(0);
70:     });
71: 
72:     // Pool max=1, so this borrows the very same backend.
73:     const after = await database.withTenantTx({ tenantId: null }, async (tx) => {
74:       const rows = await tx.query<{ v: string | null }>(
75:         `SELECT current_setting('app.tenant_id', true) AS v`,
76:       );
77:       return rows[0]!.v;
78:     });
79:     expect(after === null || after === '').toBe(true);
80:   });
81: });
82: 
83: describe('[K04-T03] أي خطأ داخل fn يُلغي المعاملة', () => {
84:   it('rolls back the whole transaction', async () => {
85:     const before = await database.withTenantTx({ tenantId: TENANT_A }, (tx) =>
86:       tx.query<{ c: number }>('SELECT count(*)::int AS c FROM sample.item'),
87:     );
88: 
89:     await expect(
90:       database.withTenantTx({ tenantId: TENANT_A }, async (tx) => {
91:         await tx.execute(
92:           `INSERT INTO sample.item (id, tenant_id, public_id, name, seq)
93:            VALUES ('11111111-1111-7111-8111-111111111111', $1, 'rollback-me', 'x', 1)`,
94:           [TENANT_A],
95:         );
96:         throw new Error('boom');
97:       }),
98:     ).rejects.toThrow('boom');
99: 
100:     const after = await database.withTenantTx({ tenantId: TENANT_A }, (tx) =>
101:       tx.query<{ c: number }>('SELECT count(*)::int AS c FROM sample.item'),
102:     );
103:     expect(after[0]!.c).toBe(before[0]!.c);
104:   });
105: });
106: 
107: describe('[K04-T04/T05] حارس P-05 (النداء الخارجي داخل معاملة)', () => {
108:   it('throws TxBoundaryViolation in test/development mode', async () => {
109:     await database.withTenantTx({ tenantId: TENANT_A }, async () => {
110:       expect(store.isInTransaction()).toBe(true);
111:       expect(() => database.assertOutsideTransaction('fetch:https://example.com')).toThrow(
112:         TxBoundaryViolation,
113:       );
114:     });
115:   });
116: 
117:   it('does not throw outside a transaction', () => {
118:     expect(() => database.assertOutsideTransaction('fetch:https://example.com')).not.toThrow();
119:   });
120: 
121:   it('in production mode it logs and increments p05_violation_total instead of throwing', async () => {
122:     const prodStore = new ContextStore();
123:     const violations: string[] = [];
124:     const prodDb = new TenantDatabase(
125:       prodStore,
126:       { connectionString: urlFor('app_sample', db.name), max: 1 },
127:       { mode: 'production', onViolation: (op) => violations.push(op) },
128:     );
129:     try {
130:       await prodDb.withTenantTx({ tenantId: TENANT_A }, async () => {
131:         expect(() => prodDb.assertOutsideTransaction('mail:send')).not.toThrow();
132:       });
133:       expect(violations).toEqual(['mail:send']);
134:       expect(prodDb.violationCount).toBe(1);
135:     } finally {
136:       await prodDb.close();
137:     }
138:   });
139: });
140: 
141: describe('[K04-T06] لا يصل المستدعي إلى اتصال خام', () => {
142:   it('hands out only an Executor with three query helpers', async () => {
143:     await database.withTenantTx({ tenantId: TENANT_A }, async (tx) => {
144:       expect(Object.keys(tx).sort()).toEqual(['execute', 'query', 'queryOne']);
145:       expect((tx as unknown as { release?: unknown }).release).toBeUndefined();
146:       expect((tx as unknown as { pool?: unknown }).pool).toBeUndefined();
147:     });
148:   });
149: 
150:   it('does not expose the pool on the database object', () => {
151:     expect((database as unknown as { pool?: unknown }).pool).toBeUndefined();
152:   });
153: });
154: 
155: describe('[K04-T07] معاملة متداخلة ترفع خطأ', () => {
156:   it('rejects withTenantTx inside withTenantTx', async () => {
157:     await expect(
158:       database.withTenantTx({ tenantId: TENANT_A }, async () => {
159:         await database.withTenantTx({ tenantId: TENANT_A }, async () => undefined);
160:       }),
161:     ).rejects.toThrow(NestedTransaction);
162:   });
163: 
164:   it('recovers cleanly after the nested failure', async () => {
165:     const ok = await database.withTenantTx({ tenantId: TENANT_A }, (tx) =>
166:       tx.queryOne<{ one: number }>('SELECT 1 AS one'),
167:     );
168:     expect(ok?.one).toBe(1);
169:   });
170: });
171: 
172: describe('[K04-T08] المهل مضبوطة لكل معاملة', () => {
173:   it('applies the interactive profile values', async () => {
174:     const row = await database.withTenantTx({ tenantId: TENANT_A }, (tx) =>
175:       tx.queryOne<{ st: string; lt: string; it: string }>(
176:         // Compare as intervals: Postgres normalises 5000 to '5s' on read-back.
177:         `SELECT (current_setting('statement_timeout')::interval = ($1 || ' ms')::interval)::text AS st,
178:                 (current_setting('lock_timeout')::interval = ($2 || ' ms')::interval)::text AS lt,
179:                 (current_setting('idle_in_transaction_session_timeout')::interval = ($3 || ' ms')::interval)::text AS it`,
180:         [
181:           TIMEOUTS.interactive.statementTimeoutMs,
182:           TIMEOUTS.interactive.lockTimeoutMs,
183:           TIMEOUTS.interactive.idleInTransactionMs,
184:         ],
185:       ),
186:     );
187:     expect(row!.st).toBe('true');
188:     expect(row!.lt).toBe('true');
189:     expect(row!.it).toBe('true');
190:   });
191: 
192:   it('applies the background profile values', async () => {
193:     const row = await database.withTenantTx({ tenantId: TENANT_A, profile: 'background' }, (tx) =>
194:       tx.queryOne<{ st: string; lt: string }>(
195:         `SELECT (current_setting('statement_timeout')::interval = ($1 || ' ms')::interval)::text AS st,
196:                 (current_setting('lock_timeout')::interval = ($2 || ' ms')::interval)::text AS lt`,
197:         [TIMEOUTS.background.statementTimeoutMs, TIMEOUTS.background.lockTimeoutMs],
198:       ),
199:     );
200:     expect(row!.st).toBe('true');
201:     expect(row!.lt).toBe('true');
202:   });
203: 
204:   it('cancels a statement that exceeds statement_timeout', async () => {
205:     await expect(
206:       database.withTenantTx({ tenantId: TENANT_A }, async (tx) => {
207:         // 200ms statement timeout, then sleep 2s.
208:         await tx.execute(`SET LOCAL statement_timeout = 200`);
209:         await tx.query('SELECT pg_sleep(2)');
210:       }),
211:     ).rejects.toMatchObject({ code: '57014' });
212:   });
213: });
214: 
215: describe('[K04-T09] توافق PgBouncer: لا SET على مستوى الجلسة', () => {
216:   it('leaves session-level timeouts untouched after the transaction', async () => {
217:     const client: Client = await connectAs('app_sample', db.name);
218:     try {
219:       const before = await client.query<{ st: string }>(`SHOW statement_timeout`);
220:       await database.withTenantTx({ tenantId: TENANT_A }, (tx) => tx.query('SELECT 1'));
221:       const after = await client.query<{ st: string }>(`SHOW statement_timeout`);
222:       // The session default must be unchanged: all our tuning used SET LOCAL.
223:       expect(after.rows[0]!.st).toBe(before.rows[0]!.st);
224:       expect(after.rows[0]!.st).not.toBe(String(TIMEOUTS.interactive.statementTimeoutMs));
225:     } finally {
226:       await client.end();
227:     }
228:   });
229: });

(End of file - total 229 lines)
</content>
```

**Tool: read**

**Input:**
```json
{
  "filePath": "/data/data/com.termux/files/home/UCS-Project/libs/kernel/src/context/request-context.ts"
}
```

**Output:**
```
<path>/data/data/com.termux/files/home/UCS-Project/libs/kernel/src/context/request-context.ts</path>
<type>file</type>
<content>
1: import { AsyncLocalStorage } from 'node:async_hooks';
2: import { ContextMissingError, isUlid, ulid } from '@ucs/shared';
3: 
4: /**
5:  * Request context (K-03).
6:  *
7:  * One immutable object per request, carried by AsyncLocalStorage. Because the
8:  * object is frozen and the storage is async-context-local, it survives nested
9:  * and parallel awaits without leaking between concurrent requests (K03-T03).
10:  */
11: export type DeviceKind = 'web' | 'mobile' | 'kiosk' | 'system';
12: export type ClientKind = 'web' | 'flutter' | 'api' | 'worker' | 'test';
13: 
14: export interface RequestContext {
15:   readonly correlation_id: string;
16:   readonly tenant_id: string | null;
17:   readonly tenant_code: string | null;
18:   readonly user_id: string | null;
19:   readonly roles: readonly string[];
20:   readonly permission_scope: readonly string[];
21:   readonly device_id: string | null;
22:   readonly device_kind: DeviceKind | null;
23:   readonly client: ClientKind;
24:   readonly idempotency_key: string | null;
25:   /** Always read from the server clock — never from a client header (K03-T04). */
26:   readonly request_time_server: Date;
27:   readonly request_id: string;
28:   readonly trace_id: string | null;
29: }
30: 
31: /** Mutable per-request state that is not part of the identity payload. */
32: interface TxState {
33:   depth: number;
34: }
35: 
36: const storage = new AsyncLocalStorage<{ ctx: RequestContext; tx: TxState }>();
37: 
38: /** Correlation ids arriving from clients are only honoured when well-formed (K03-T05). */
39: export function normaliseCorrelationId(raw: unknown): string {
40:   if (typeof raw === 'string' && isUlid(raw.trim().toUpperCase())) {
41:     return raw.trim().toUpperCase();
42:   }
43:   return ulid();
44: }
45: 
46: export interface BuildContextInput {
47:   correlationId?: unknown;
48:   tenantId?: string | null;
49:   tenantCode?: string | null;
50:   userId?: string | null;
51:   roles?: readonly string[];
52:   permissionScope?: readonly string[];
53:   deviceId?: string | null;
54:   deviceKind?: DeviceKind | null;
55:   client?: ClientKind;
56:   idempotencyKey?: string | null;
57:   traceId?: string | null;
58:   /** Injectable clock (fake timers in tests). Defaults to the server clock. */
59:   now?: () => Date;
60: }
61: 
62: export function buildContext(input: BuildContextInput = {}): RequestContext {
63:   const now = input.now ?? (() => new Date());
64:   return Object.freeze({
65:     correlation_id: normaliseCorrelationId(input.correlationId),
66:     tenant_id: input.tenantId ?? null,
67:     tenant_code: input.tenantCode ?? null,
68:     user_id: input.userId ?? null,
69:     roles: Object.freeze([...(input.roles ?? [])]),
70:     permission_scope: Object.freeze([...(input.permissionScope ?? [])]),
71:     device_id: input.deviceId ?? null,
72:     device_kind: input.deviceKind ?? null,
73:     client: input.client ?? 'api',
74:     idempotency_key: input.idempotencyKey ?? null,
75:     request_time_server: now(),
76:     request_id: ulid(),
77:     trace_id: input.traceId ?? null,
78:   });
79: }
80: 
81: export class ContextStore {
82:   /** Run `fn` with `ctx` bound to the async context. */
83:   run<T>(ctx: RequestContext, fn: () => T): T {
84:     return storage.run({ ctx, tx: { depth: 0 } }, fn);
85:   }
86: 
87:   /** K03-T01: reading outside a request is a programming error, not a null. */
88:   get(): RequestContext {
89:     const entry = storage.getStore();
90:     if (!entry) throw new ContextMissingError();
91:     return entry.ctx;
92:   }
93: 
94:   tryGet(): RequestContext | undefined {
95:     return storage.getStore()?.ctx;
96:   }
97: 
98:   /** Replace the context inside the current scope (used after auth resolution). */
99:   update(patch: Partial<RequestContext>): RequestContext {
100:     const entry = storage.getStore();
101:     if (!entry) throw new ContextMissingError();
102:     const next = Object.freeze({ ...entry.ctx, ...patch });
103:     entry.ctx = next;
104:     return next;
105:   }
106: 
107:   /** P-05 marker: set while a database transaction is open (K04-T04). */
108:   isInTransaction(): boolean {
109:     return (storage.getStore()?.tx.depth ?? 0) > 0;
110:   }
111: 
112:   enterTransaction(): void {
113:     const entry = storage.getStore();
114:     if (!entry) throw new ContextMissingError();
115:     entry.tx.depth += 1;
116:   }
117: 
118:   exitTransaction(): void {
119:     const entry = storage.getStore();
120:     if (entry && entry.tx.depth > 0) entry.tx.depth -= 1;
121:   }
122: 
123:   transactionDepth(): number {
124:     return storage.getStore()?.tx.depth ?? 0;
125:   }
126: 
127:   /** Fields required in every structured log line (K03-T06). */
128:   logFields(): { correlation_id: string | null; tenant_id: string | null } {
129:     const ctx = this.tryGet();
130:     return { correlation_id: ctx?.correlation_id ?? null, tenant_id: ctx?.tenant_id ?? null };
131:   }
132: }
133: 
134: /** Process-wide store. NestJS providers receive it, tests may construct their own. */
135: export const contextStore = new ContextStore();

(End of file - total 135 lines)
</content>
```

**Tool: read**

**Input:**
```json
{
  "filePath": "/data/data/com.termux/files/home/UCS-Project/libs/kernel/src/context/authn.ts"
}
```

**Output:**
```
<path>/data/data/com.termux/files/home/UCS-Project/libs/kernel/src/context/authn.ts</path>
<type>file</type>
<content>
1: import type { ClientKind, DeviceKind } from './request-context';
2: 
3: /**
4:  * AuthN contract (K03-T07).
5:  *
6:  * Phase 0 deliberately ships only the *interface* plus a deterministic test
7:  * provider. Real ES256 verification and Google federation land in Phase 1;
8:  * because the kernel depends on this interface and never on a concrete
9:  * implementation, Phase 1 swaps the provider without touching module code.
10:  */
11: export interface AuthnPrincipal {
12:   userId: string;
13:   tenantId: string;
14:   tenantCode: string;
15:   roles: readonly string[];
16:   permissionScope: readonly string[];
17:   deviceId: string | null;
18:   deviceKind: DeviceKind | null;
19:   client: ClientKind;
20:   /** Present when the token was issued for a specific session/device. */
21:   sessionId?: string | null;
22: }
23: 
24: export interface AuthnRequest {
25:   authorizationHeader: string | null;
26:   /** Non-sensitive request metadata a provider may need (device header, etc.). */
27:   headers: Record<string, string | undefined>;
28: }
29: 
30: export interface AuthnContextProvider {
31:   readonly name: string;
32:   /** Resolve a principal, or null when the request is anonymous. */
33:   authenticate(request: AuthnRequest): Promise<AuthnPrincipal | null>;
34: }
35: 
36: /** Deterministic provider for tests and the Phase 0 acceptance demo. */
37: export class StaticAuthnProvider implements AuthnContextProvider {
38:   readonly name = 'static';
39: 
40:   constructor(
41:     private readonly principals: Record<string, AuthnPrincipal> = {},
42:     private readonly fallback: AuthnPrincipal | null = null,
43:   ) {}
44: 
45:   async authenticate(request: AuthnRequest): Promise<AuthnPrincipal | null> {
46:     const header = request.authorizationHeader ?? '';
47:     const token = header.startsWith('Bearer ') ? header.slice(7).trim() : header.trim();
48:     if (token && this.principals[token]) return this.principals[token] ?? null;
49:     return this.fallback;
50:   }
51: }
52: 
53: export function buildStaticPrincipal(overrides: Partial<AuthnPrincipal> = {}): AuthnPrincipal {
54:   return {
55:     userId: '00000000-0000-7000-8000-000000000001',
56:     tenantId: '00000000-0000-7000-8000-0000000000aa',
57:     tenantCode: 'AA',
58:     roles: ['student'],
59:     permissionScope: [],
60:     deviceId: null,
61:     deviceKind: 'web',
62:     client: 'web',
63:     ...overrides,
64:   };
65: }

(End of file - total 65 lines)
</content>
```

---

## Assistant (Ucs-Orchestrator · DeepSeek V4.1 Flash Free · 6.1s)

_Thinking:_

Now let's look at callers: apps/api, worker, sample items, idempotency, tools/demo. Understand how tenantId is passed.

**Tool: bash**

**Input:**
```json
{
  "command": "grep -rn \"withTenantTx\" apps libs tools tests --include=*.ts"
}
```

**Output:**
```
apps/api/src/idempotency/idempotency.adapter.spec.ts:76:    async withTenantTx<T>(_options: TxOptions, fn: (tx: Executor) => Promise<T>) {
apps/api/src/idempotency/idempotency.adapter.ts:20:  withTenantTx<T>(options: TxOptions, fn: (tx: Executor) => Promise<T>): Promise<T>;
apps/api/src/idempotency/idempotency.adapter.ts:44: * A missing key is rejected before `withTenantTx`, so a bad write is cheap and
apps/api/src/idempotency/idempotency.adapter.ts:68:    return this.runner.withTenantTx(
apps/api/src/app.module.ts:60:              database.withTenantTx({ tenantId, profile: 'interactive' }, fn),
libs/kernel/src/db/tenant-database.ts:10: * withTenantTx (K-04).
libs/kernel/src/db/tenant-database.ts:148:  async withTenantTx<T>(options: TxOptions, fn: (tx: Executor) => Promise<T>): Promise<T> {
libs/kernel/src/db/tenant-database.ts:159:      return this.store.run(synthetic, () => this.withTenantTx(options, fn));
libs/modules/sample/src/items.ts:25:  /** Opens a tenant-scoped transaction, exactly as withTenantTx does. */
libs/shared/src/errors.ts:75:/** K04-T07 — nested withTenantTx call. */
tools/db/test-db.ts:122: * Minimal withTenantTx for raw integration tests: mirrors the production
tools/demo/phase0.ts:164:  return needTenantDb().withTenantTx({ tenantId: TENANT_A }, async (tx) => {
tools/demo/phase0.ts:200:  return needTenantDb().withTenantTx({ tenantId: TENANT_A }, async (tx) => {
tools/demo/phase0.ts:222:  return needTenantDb().withTenantTx({ tenantId }, async (tx) => {
tools/demo/phase0.ts:423:        needTenantDb().withTenantTx({ tenantId: TENANT_A, userId: DEMO_USER }, async (tx) => {
tools/demo/phase0.ts:521:      const outbox = await needTenantDb().withTenantTx({ tenantId: TENANT_A }, (tx) =>
tools/demo/phase0.ts:574:        needTenantDb().withTenantTx({ tenantId: TENANT_B, userId: DEMO_USER }, async (tx) => {
tools/demo/phase0.ts:586:          needTenantDb().withTenantTx({ tenantId }, fn),
tools/generators/module/generate.ts:17: *   - withTenantTx, IdempotencyService, AuditService and an outbox publisher
tools/generators/module/generate.ts:383:  /** Opens a tenant-scoped transaction, exactly as withTenantTx does. */
tests/integration/k04-transactions.int.spec.ts:2: * K-04 — withTenantTx and the P-05 transaction-boundary guard.
tests/integration/k04-transactions.int.spec.ts:40:describe('[K04-T01] withTenantTx يضبط app.tenant_id محلياً للمعاملة', () => {
tests/integration/k04-transactions.int.spec.ts:42:    const value = await database.withTenantTx({ tenantId: TENANT_A }, async (tx) => {
tests/integration/k04-transactions.int.spec.ts:51:      database.withTenantTx({}, async (tx) => {
tests/integration/k04-transactions.int.spec.ts:65:    await database.withTenantTx({ tenantId: TENANT_A }, async (tx) => {
tests/integration/k04-transactions.int.spec.ts:73:    const after = await database.withTenantTx({ tenantId: null }, async (tx) => {
tests/integration/k04-transactions.int.spec.ts:85:    const before = await database.withTenantTx({ tenantId: TENANT_A }, (tx) =>
tests/integration/k04-transactions.int.spec.ts:90:      database.withTenantTx({ tenantId: TENANT_A }, async (tx) => {
tests/integration/k04-transactions.int.spec.ts:100:    const after = await database.withTenantTx({ tenantId: TENANT_A }, (tx) =>
tests/integration/k04-transactions.int.spec.ts:109:    await database.withTenantTx({ tenantId: TENANT_A }, async () => {
tests/integration/k04-transactions.int.spec.ts:130:      await prodDb.withTenantTx({ tenantId: TENANT_A }, async () => {
tests/integration/k04-transactions.int.spec.ts:143:    await database.withTenantTx({ tenantId: TENANT_A }, async (tx) => {
tests/integration/k04-transactions.int.spec.ts:156:  it('rejects withTenantTx inside withTenantTx', async () => {
tests/integration/k04-transactions.int.spec.ts:158:      database.withTenantTx({ tenantId: TENANT_A }, async () => {
tests/integration/k04-transactions.int.spec.ts:159:        await database.withTenantTx({ tenantId: TENANT_A }, async () => undefined);
tests/integration/k04-transactions.int.spec.ts:165:    const ok = await database.withTenantTx({ tenantId: TENANT_A }, (tx) =>
tests/integration/k04-transactions.int.spec.ts:174:    const row = await database.withTenantTx({ tenantId: TENANT_A }, (tx) =>
tests/integration/k04-transactions.int.spec.ts:193:    const row = await database.withTenantTx({ tenantId: TENANT_A, profile: 'background' }, (tx) =>
tests/integration/k04-transactions.int.spec.ts:206:      database.withTenantTx({ tenantId: TENANT_A }, async (tx) => {
tests/integration/k04-transactions.int.spec.ts:220:      await database.withTenantTx({ tenantId: TENANT_A }, (tx) => tx.query('SELECT 1'));
tests/integration/k05-ac039-cross-tenant.int.spec.ts:50:  // the request context bound, exactly as withTenantTx does it. Note the module

```

**Tool: read**

**Input:**
```json
{
  "filePath": "/data/data/com.termux/files/home/UCS-Project/tests/integration/k05-ac039-cross-tenant.int.spec.ts"
}
```

**Output:**
```
<path>/data/data/com.termux/files/home/UCS-Project/tests/integration/k05-ac039-cross-tenant.int.spec.ts</path>
<type>file</type>
<content>
1: /**
2:  * AC-039 / K05-T10 + K05-T11 — cross-tenant access is refused with 403, audited.
3:  *
4:  * Two separate properties, and both must hold:
5:  *   1. A public id minted for tenant A, presented by tenant B, answers 403 and
6:  *      leaves a SECURITY.CROSS_TENANT_ACCESS audit row — NOT 404. A 404 would
7:  *      claim the resource does not exist, when in fact it exists and is being
8:  *      refused; the tenant whose data was probed needs to see the attempt.
9:  *   2. The audit row survives the failed request. The 403 path never commits a
10:  *      business transaction, so a naive "audit inside the same tx" design would
11:  *      roll the evidence away with the failure.
12:  *
13:  * K05-T11 sweeps every registered route so a new endpoint cannot ship without
14:  * being classified.
15:  */
16: import { afterAll, beforeAll, describe, expect, it } from 'vitest';
17: import { Client } from 'pg';
18: import { randomUUID } from 'node:crypto';
19: import type { Executor } from '@ucs/kernel';
20: import { PublicIdCodec, CrossTenantAccess, NotFound } from '@ucs/shared';
21: import {
22:   connectAs,
23:   createTestDatabase,
24:   executorFor,
25:   inTenantTx,
26:   queryInDatabase,
27:   TENANT_A,
28:   TENANT_B,
29:   TENANT_CODE_A,
30:   TENANT_CODE_B,
31: } from '../../tools/db/test-db';
32: import {
33:   SAMPLE_ROUTES,
34:   ROUTE_FOREIGN_ID_OUTCOMES,
35:   getSampleItem,
36:   type SampleDeps,
37: } from '../../libs/modules/sample/src/items';
38: 
39: const SECRET = 'test-secret-ac039';
40: let db: { name: string; drop: () => Promise<void> };
41: let app: Client;
42: let deps: SampleDeps;
43: const codec = new PublicIdCodec({ secret: SECRET });
44: 
45: beforeAll(async () => {
46:   db = await createTestDatabase('ucs_ac039');
47:   app = await connectAs('app_sample', db.name);
48: 
49:   // Production wiring: every unit of work is a tenant-scoped transaction with
50:   // the request context bound, exactly as withTenantTx does it. Note the module
51:   // never opens a nested transaction — the security audit runs in its own
52:   // transaction after the refused request's transaction has already ended.
53:   deps = {
54:     codec,
55:     withTx: <T>(tenantId: string, fn: (tx: Executor) => Promise<T>) =>
56:       inTenantTx(app, { tenantId }, async () => fn(executorFor(app))),
57:   };
58: }, 120_000);
59: 
60: afterAll(async () => {
61:   await app?.end().catch(() => undefined);
62:   await db?.drop();
63: });
64: 
65: /** Create one item for `tenantCode`/`tenantId` and return its public id. */
66: async function seedItem(tenantId: string, tenantCode: string, name: string): Promise<string> {
67:   const id = randomUUID();
68:   const publicId = codec.encode(tenantCode, id);
69:   await inTenantTx(app, { tenantId }, async () => {
70:     await app.query(
71:       `INSERT INTO sample.item (id, tenant_id, public_id, name, seq)
72:        VALUES ($1, $2, $3, $4, 1)`,
73:       [id, tenantId, id, name],
74:     );
75:   });
76:   return publicId;
77: }
78: 
79: /**
80:  * Cross-tenant audit rows recorded against the CALLER's tenant.
81:  *
82:  * Read as migrator, never as app_sample: application roles hold no SELECT on
83:  * audit.audit_entry by design (K07-T13 pins that refusal — audit writes are
84:  * only reachable through audit.append). Reading it here as an app role would
85:  * fail on privilege, and RLS would be filtering for a reason unrelated to the
86:  * property under test. migrator bypasses RLS, so the tenant filter is written
87:  * out explicitly.
88:  */
89: async function crossTenantAudits(tenantId: string): Promise<
90:   Array<{ action: string; details: Record<string, unknown> }>
91: > {
92:   return queryInDatabase<{ action: string; details: Record<string, unknown> }>(
93:     db.name,
94:     `SELECT action, details FROM audit.audit_entry
95:       WHERE tenant_id = $1 AND action = 'SECURITY.CROSS_TENANT_ACCESS'
96:       ORDER BY seq`,
97:     [tenantId],
98:   );
99: }
100: 
101: describe('[K05-T10] AC-039: معرّف عام لمستأجر آخر يُرجع 403 مع حدث تدقيق', () => {
102:   it('refuses a foreign public id with 403 and records the attempt', async () => {
103:     // Tenants A and B both exist in the template with codes AA / BB.
104:     const foreignPublicId = await seedItem(TENANT_B, TENANT_CODE_B, 'belongs to B');
105: 
106:     const ctx = { tenantId: TENANT_A, userId: randomUUID(), correlationId: '01JGZ0000000000000000000AB' };
107:     const before = (await crossTenantAudits(TENANT_A)).length;
108: 
109:     const err = await getSampleItem(deps, ctx, foreignPublicId)
110:       .then(() => null)
111:       .catch((e: Error) => e);
112: 
113:     // The decisive assertion: 403, not 404.
114:     expect(err).toBeInstanceOf(CrossTenantAccess);
115:     expect((err as CrossTenantAccess).httpStatus).toBe(403);
116:     expect((err as CrossTenantAccess).code).toBe('CROSS_TENANT_ACCESS');
117:     expect((err as Error)).not.toBeInstanceOf(NotFound);
118: 
119:     // And the attempt is on the record, attributable to the caller's tenant.
120:     const audits = await crossTenantAudits(TENANT_A);
121:     expect(audits.length).toBe(before + 1);
122:     const entry = audits.at(-1)!;
123:     expect(entry.action).toBe('SECURITY.CROSS_TENANT_ACCESS');
124:     expect(entry.details).toMatchObject({
125:       target_tenant_code: TENANT_CODE_B,
126:       attempted_public_id: foreignPublicId,
127:     });
128:   });
129: 
130:   it('keeps the audit row even though the refused request wrote nothing', async () => {
131:     // A refused read commits no business transaction. If the audit trailed the
132:     // same transaction it would be rolled back with the failure, so this test
133:     // pins the property that the evidence survives.
134:     const foreign = await seedItem(TENANT_B, TENANT_CODE_B, 'b item');
135:     const ctx = { tenantId: TENANT_A, userId: null, correlationId: '01JGZ0000000000000000000CD' };
136: 
137:     await expect(getSampleItem(deps, ctx, foreign)).rejects.toBeInstanceOf(CrossTenantAccess);
138: 
139:     const audits = await crossTenantAudits(TENANT_A);
140:     const found = audits.find(
141:       (a) => a.details['attempted_public_id'] === foreign,
142:     );
143:     expect(found).toBeDefined();
144:   });
145: 
146:   it('still returns 200 for the owner of the id', async () => {
147:     const ownPublicId = await seedItem(TENANT_A, TENANT_CODE_A, 'mine');
148: 
149:     const view = await getSampleItem(
150:       deps,
151:       { tenantId: TENANT_A, userId: randomUUID(), correlationId: '01JGZ0000000000000000000EF' },
152:       ownPublicId,
153:     );
154: 
155:     expect(view.name).toBe('mine');
156:     expect(view.seq).toBe(1);
157:   });
158: 
159:   it('answers 404 only when the id is genuinely absent', async () => {
160:     // A valid id for THIS tenant whose row does not exist: absent, not foreign.
161:     const ghost = codec.encode(TENANT_CODE_A, randomUUID());
162:     const err = await getSampleItem(
163:       deps,
164:       { tenantId: TENANT_A, userId: null, correlationId: '01JGZ0000000000000000000GH' },
165:       ghost,
166:     )
167:       .then(() => null)
168:       .catch((e: Error) => e);
169: 
170:     // Compare uuid, not a cast text column: public_id stores the row's id.
171:     expect(err).toBeInstanceOf(NotFound);
172:     expect((err as NotFound).httpStatus).toBe(404);
173:   });
174: });
175: 
176: describe('[K05-T11] مسح كل المسارات المسجّلة بمعرّف من مستأجر آخر', () => {
177:   it('classifies every registered route and finds no undocumented one', () => {
178:     // A new route must be classified explicitly; the sweep below only covers
179:     // routes that declare their expected outcome.
180:     const unclassified = SAMPLE_ROUTES.filter(
181:       (r) => ROUTE_FOREIGN_ID_OUTCOMES[`${r.method} ${r.path}`] === undefined,
182:     );
183:     expect(unclassified.map((r) => `${r.method} ${r.path}`)).toEqual([]);
184:   });
185: 
186:   it('returns only 403 for deny routes and only 404 for not_found routes', async () => {
187:     const foreign = await seedItem(TENANT_B, TENANT_CODE_B, 'sweep target');
188:     const ctx = { tenantId: TENANT_A, userId: randomUUID(), correlationId: '01JGZ0000000000000000000JK' };
189: 
190:     const results: Array<{ route: string; status: number }> = [];
191:     for (const route of SAMPLE_ROUTES) {
192:       const key = `${route.method} ${route.path}`;
193:       const expectation = ROUTE_FOREIGN_ID_OUTCOMES[key];
194:       if (expectation === undefined) continue;
195: 
196:       const err = await route.probe(deps, ctx, foreign).then(
197:         () => null,
198:         (e: Error & { httpStatus?: number }) => e,
199:       );
200: 
201:       const status = err ? (err.httpStatus ?? 500) : 200;
202:       results.push({ route: key, status });
203: 
204:       if (expectation === 'deny') {
205:         expect({ route: key, status }).toEqual({ route: key, status: 403 });
206:       } else {
207:         expect([403, 404]).toContain(status);
208:       }
209:     }
210: 
211:     // The sweep actually ran; an empty loop would make this test vacuous.
212:     expect(results.length).toBe(SAMPLE_ROUTES.length);
213:     expect(results.length).toBeGreaterThan(0);
214:   });
215: 
216:   it('never leaks another tenant\'s row through any route', async () => {
217:     const foreign = await seedItem(TENANT_B, TENANT_CODE_B, 'secret row');
218: 
219:     // Probing the route with that exact id must be refused, not answered.
220:     const err = await getSampleItem(
221:       deps,
222:       { tenantId: TENANT_A, userId: null, correlationId: '01JGZ0000000000000000000LM' },
223:       foreign,
224:     )
225:       .then(() => null)
226:       .catch((e: Error) => e);
227:     expect(err).toBeInstanceOf(CrossTenantAccess);
228: 
229:     // Whatever a route answers, the foreign row must not be readable from A.
230:     const visibleFromA = await inTenantTx(app, { tenantId: TENANT_A }, async () =>
231:       app.query<{ c: string }>(
232:         `SELECT count(*)::text AS c FROM sample.item WHERE name = 'secret row'`,
233:       ),
234:     );
235:     expect(Number(visibleFromA.rows[0]!.c)).toBe(0);
236: 
237:     // RLS is a second line of defence behind the 403: the row exists for B.
238:     const visibleFromB = await inTenantTx(app, { tenantId: TENANT_B }, async () =>
239:       app.query<{ c: string }>(
240:         `SELECT count(*)::text AS c FROM sample.item WHERE name = 'secret row'`,
241:       ),
242:     );
243:     expect(Number(visibleFromB.rows[0]!.c)).toBe(1);
244:   });
245: });

(End of file - total 245 lines)
</content>
```

---

## Assistant (Ucs-Orchestrator · DeepSeek V4.1 Flash Free · 4.7s)

_Thinking:_

Now read apps/api/src/app.module.ts, idempotency.adapter.ts, worker runtime usages (relay/consumer), sample items, and test-db inTenantTx. Also SAD relevant sections (transaction, tenant context, §10.2/10.3, ADR-04, ADR-07, ADR-17, security model). MVP plan relevant sections.

Let me read app.module.ts and idempotency adapter and worker.

**Tool: read**

**Input:**
```json
{
  "filePath": "/data/data/com.termux/files/home/UCS-Project/apps/api/src/app.module.ts"
}
```

**Output:**
```
<path>/data/data/com.termux/files/home/UCS-Project/apps/api/src/app.module.ts</path>
<type>file</type>
<content>
1: import 'reflect-metadata';
2: import { Module, type DynamicModule } from '@nestjs/common';
3: import {
4:   contextStore,
5:   IdempotencyService,
6:   TenantDatabase,
7:   type ContextStore,
8: } from '@ucs/kernel';
9: import { PublicIdCodec } from '@ucs/shared';
10: import type { SampleDeps } from '@ucs/module-sample';
11: import { buildAuthnProvider } from './auth/dev-auth';
12: import { AuthnGuard } from './auth/authn.guard';
13: import type { ApiConfig } from './config';
14: import { IdempotencyAdapter } from './idempotency/idempotency.adapter';
15: import { SampleController } from './sample/sample.controller';
16: import {
17:   APP_CONFIG,
18:   AUTHN_PROVIDER,
19:   CONTEXT_STORE,
20:   IDEMPOTENCY_SERVICE,
21:   SAMPLE_DEPS,
22:   TENANT_DATABASE,
23:   TENANT_TX_RUNNER,
24: } from './tokens';
25: 
26: @Module({})
27: export class AppModule {
28:   static forRoot(config: ApiConfig): DynamicModule {
29:     return {
30:       module: AppModule,
31:       controllers: [SampleController],
32:       providers: [
33:         { provide: APP_CONFIG, useValue: config },
34:         { provide: CONTEXT_STORE, useValue: contextStore },
35:         {
36:           provide: TENANT_DATABASE,
37:           useFactory: (store: ContextStore) =>
38:             new TenantDatabase(
39:               store,
40:               {
41:                 connectionString: config.databaseUrl,
42:                 max: config.databasePoolMax,
43:                 applicationName: 'ucs-api',
44:               },
45:               { mode: config.nodeEnv },
46:             ),
47:           inject: [CONTEXT_STORE],
48:         },
49:         { provide: TENANT_TX_RUNNER, useExisting: TENANT_DATABASE },
50:         {
51:           provide: IDEMPOTENCY_SERVICE,
52:           useFactory: (store: ContextStore) => new IdempotencyService(store),
53:           inject: [CONTEXT_STORE],
54:         },
55:         {
56:           provide: SAMPLE_DEPS,
57:           useFactory: (database: TenantDatabase): SampleDeps => ({
58:             codec: new PublicIdCodec({ secret: config.publicIdSecret }),
59:             withTx: (tenantId, fn) =>
60:               database.withTenantTx({ tenantId, profile: 'interactive' }, fn),
61:           }),
62:           inject: [TENANT_DATABASE],
63:         },
64:         {
65:           provide: AUTHN_PROVIDER,
66:           useValue: buildAuthnProvider(config),
67:         },
68:         AuthnGuard,
69:         IdempotencyAdapter,
70:       ],
71:       exports: [TENANT_DATABASE, IdempotencyAdapter],
72:     };
73:   }
74: }

(End of file - total 74 lines)
</content>
```

**Tool: read**

**Input:**
```json
{
  "filePath": "/data/data/com.termux/files/home/UCS-Project/apps/api/src/idempotency/idempotency.adapter.ts"
}
```

**Output:**
```
<path>/data/data/com.termux/files/home/UCS-Project/apps/api/src/idempotency/idempotency.adapter.ts</path>
<type>file</type>
<content>
1: import 'reflect-metadata';
2: import { Inject, Injectable } from '@nestjs/common';
3: import {
4:   runIdempotent,
5:   type ContextStore,
6:   type Executor,
7:   type IdempotencyService,
8:   type IdempotentResult,
9:   type TxOptions,
10: } from '@ucs/kernel';
11: import { AppError, IdempotencyKeyMissing } from '@ucs/shared';
12: import { CONTEXT_STORE, IDEMPOTENCY_SERVICE, TENANT_TX_RUNNER } from '../tokens';
13: 
14: /**
15:  * The slice of `TenantDatabase` the adapter depends on. Keeping the interface
16:  * minimal lets unit tests supply a fake transaction runner without weakening
17:  * the real database path (the Nest provider uses the actual TenantDatabase).
18:  */
19: export interface TenantTxRunner {
20:   withTenantTx<T>(options: TxOptions, fn: (tx: Executor) => Promise<T>): Promise<T>;
21: }
22: 
23: export interface IdempotentCommand {
24:   /** Module schema that owns the `idempotency_key` table. */
25:   schema: string;
26:   /** Request body the key is bound to. */
27:   payload: unknown;
28:   /** Optional per-endpoint retention override (hours). */
29:   ttlHours?: number;
30:   /** Injectable clock for tests. */
31:   now?: () => Date;
32: }
33: 
34: /**
35:  * HTTP-facing adapter over the kernel's K-10 interceptor logic.
36:  *
37:  * It owns three things and nothing else:
38:  *  1. read the key and caller identity from the bound request context
39:  *     (never from a route handler or trust-the-client parameter);
40:  *  2. open the tenant-scoped transaction that the key claim and the work share;
41:  *  3. delegate to `runIdempotent`, so the replay/`DUPLICATE` contract is exactly
42:  *     the one covered by the real-PostgreSQL K-10 suite.
43:  *
44:  * A missing key is rejected before `withTenantTx`, so a bad write is cheap and
45:  * never borrows a connection.
46:  */
47: @Injectable()
48: export class IdempotencyAdapter {
49:   constructor(
50:     @Inject(TENANT_TX_RUNNER) private readonly runner: TenantTxRunner,
51:     @Inject(IDEMPOTENCY_SERVICE) private readonly service: IdempotencyService,
52:     @Inject(CONTEXT_STORE) private readonly store: ContextStore,
53:   ) {}
54: 
55:   async execute(
56:     command: IdempotentCommand,
57:     work: (tx: Executor) => Promise<unknown>,
58:   ): Promise<IdempotentResult> {
59:     const ctx = this.store.get();
60:     const key = ctx.idempotency_key?.trim();
61:     if (!key) throw new IdempotencyKeyMissing();
62: 
63:     const tenantId = ctx.tenant_id;
64:     if (!tenantId) {
65:       throw new AppError('TENANT_REQUIRED', 'errors.tenant_required', 400);
66:     }
67: 
68:     return this.runner.withTenantTx(
69:       { tenantId, userId: ctx.user_id, profile: 'interactive' },
70:       (tx) =>
71:         runIdempotent(this.service, {
72:           metadata: {
73:             schema: command.schema,
74:             ...(command.ttlHours === undefined ? {} : { ttlHours: command.ttlHours }),
75:           },
76:           request: { idempotencyKey: key, payload: command.payload },
77:           tx,
78:           work,
79:           ...(command.now === undefined ? {} : { now: command.now }),
80:         }),
81:     );
82:   }
83: }

(End of file - total 83 lines)
</content>
```

**Tool: bash**

**Input:**
```json
{
  "command": "grep -rn \"tenant_id\\|tenantId\\|withTenantTx\\|TenantDatabase\" apps/worker libs/platform/messaging/src --include=*.ts | head -60"
}
```

**Output:**
```
apps/worker/src/runtime/audit-chain.service.ts:69:        buildContext({ tenantId: tenant.id, client: 'worker' }),
apps/worker/src/runtime/audit-chain.service.ts:80:  async #sealTenant(tenantId: string): Promise<number> {
apps/worker/src/runtime/audit-chain.service.ts:87:          [tenantId],
apps/worker/src/runtime/audit-chain.service.ts:92:          this.#logger.info({ tenantId, sealed }, 'audit chain sealed tenant entries');
apps/worker/src/runtime/audit-chain.service.ts:97:        this.#logger.error({ tenantId, err }, 'audit chain failed for tenant');
libs/platform/messaging/src/consumer.ts:41: * `app.tenant_id` unset, so FORCE RLS would filter every row away and the cursor
libs/platform/messaging/src/consumer.ts:64:  tenantId: string;
libs/platform/messaging/src/consumer.ts:99:  tenant_id: string;
libs/platform/messaging/src/consumer.ts:116:    tenantId: r.tenant_id,
libs/platform/messaging/src/consumer.ts:456:        event.tenantId,
libs/platform/messaging/src/consumer.ts:471:      await this.#client.query(`SELECT set_config('app.tenant_id', $1, true)`, [event.tenantId]);
libs/platform/messaging/src/consumer.ts:509:          event.tenantId,
libs/platform/messaging/src/consumer.ts:552:          event.tenantId,
libs/platform/messaging/src/envelope.ts:14:  tenant_id: string;
libs/platform/messaging/src/envelope.ts:30:  tenant_id: z.string().uuid(),
libs/platform/messaging/src/envelope.ts:114:  tenantId: string;
libs/platform/messaging/src/envelope.ts:131:  if (!isUuid(input.tenantId)) throw new EventContractViolation({ reason: 'tenant_not_uuid' });
libs/platform/messaging/src/envelope.ts:139:    tenant_id: input.tenantId,
libs/platform/messaging/src/outbox.ts:21:  tenantId: string;
libs/platform/messaging/src/outbox.ts:53:      [input.aggregateId, input.tenantId],
libs/platform/messaging/src/outbox.ts:65:    tenantId: input.tenantId,
libs/platform/messaging/src/outbox.ts:84:       (id, tenant_id, aggregate_type, aggregate_id, aggregate_seq, event_type,
libs/platform/messaging/src/outbox.ts:89:      envelope.tenant_id,
libs/platform/messaging/src/relay.ts:38:  tenant_id: string;
libs/platform/messaging/src/relay.ts:132:            tenant_id: r.tenant_id,

```

---

## Assistant (Ucs-Orchestrator · DeepSeek V4.1 Flash Free · 5.9s)

_Thinking:_

Now, the worker uses withTenantTx perhaps not directly, but consumer sets tenant itself on a raw client. Let me read consumer around lines 430-560 and worker runtime to see transaction usage. Also audit-chain service lines 60-100.

Then read SAD sections around transaction/tenant context. Let me grep SAD for "withTenantTx", "TxOptions", "tenant", §10.2/10.3, "Background".

**Tool: bash**

**Input:**
```json
{
  "command": "grep -n \"withTenantTx\\|TxOptions\\|set_config\\|app.tenant_id\\|سياق المستأجر\\|Tenant Context\\|HTTP\\|Worker\\|العامل\" \"docs/SAD Document/HLD/SAD_v2-1.md\" | sed -n '1,120p'"
}
```

**Output:**
```
236:| 1 | العميل | HTTPS/JSON، ورمز وصول مع DPoP للويب والجوّال، وCorrelation-ID، وIdempotency-Key لكل كتابة | أندرويد لا يستدعي /api/v1 |
241:| 6 | Pool الوحدة ثم PgBouncer | استعارة اتصال، وset_config(...,true) | لا اتصال لكل طلب |
355:متجهات الاختبار المشتركة في contracts/test-vectors/ تُشغَّل في CI على اللغات الثلاث، وأي اختلاف يُفشل البناء. والمنطق المشترك (Outbox وInbox وسياق المستأجر وIdempotency) مبني على دوال SQL واحدة، مع مجموعة اختبارات مطابقة تُشغَّل على مكتبتي اللغتين.
452:  USING      (tenant_id = (SELECT NULLIF(current_setting('app.tenant_id', true), '')::uuid))
453:  WITH CHECK (tenant_id = (SELECT NULLIF(current_setting('app.tenant_id', true), '')::uuid));
456:SELECT set_config('app.tenant_id', $1, true);
457:SELECT set_config('app.user_id', $2, true);
458:SELECT set_config('app.correlation_id', $3, true);
462:1. يُمنع SET على مستوى الجلسة. تُفتح المعاملات حصراً عبر withTenantTx() في Node (Kysely) وtenant_tx() في Rust (sqlx)، ويُفحص ذلك بقاعدة Lint وClippy مخصصة.
513:| قراءة تتطلب أحدث حالة: الأهلية، والأرصدة، وحالة الورقة، وكل قراءة تسبق كتابة، وكل قراءة داخل معاملة | Primary | داخل withTenantTx() وPool الوحدة |
546:| SET لا يستمر بين المعاملات | set_config(...,true) فقط |
1284:| الوصول للبيانات (Node) | Kysely فوق pg | SQL صريح يناسب set_config وRLS والدوال |
1308:| المعاملة | withTenantTx() أو tenant_tx() فقط، مع حارس P-05 |
1323:| ADR-04 | FORCE RLS مع set_config وNULLIF | [معتمد] المبدأ، و[مقترح] التفاصيل |

```

**Tool: bash**

**Input:**
```json
{
  "command": "sed -n '430,480p;860,900p' \"docs/SAD Document/HLD/SAD_v2-1.md\""
}
```

**Output:**
```

9.2 الأدوار والصلاحيات [مقترح]

| الدور | النوع | الصلاحيات |
|---|---|---|
| owner_\ | NOLOGIN | مالك جداول الوحدة ودوال الـOutbox الخاصة بها، ولا يستخدمه إلا أداة الترحيل |
| app_\ (16 دوراً) | LOGIN عبر PgBouncer | DML على Schema الوحدة، وEXECUTE على audit.append() وmessaging.read_subscribed(). لا صلاحية مباشرة على المنصّة. وفي identity لا صلاحية على account_directory |
| app_relay | LOGIN | EXECUTE على \.outbox_fetch() و\.outbox_ack() لكل وحدة، وعلى messaging.relay_batch() ودوال messaging.writer_lease_*(). ولا أي صلاحية على جداول |
| app_audit_chainer | LOGIN | EXECUTE على audit.chain_pending() |
| app_platform | LOGIN | tenancy وreporting.platform_* بسياسة RLS خاصة (FR-OWN-003) |
| reporting_reader | LOGIN على النسخة غير المتزامنة فقط | SELECT على reporting بسياسة المستأجر |
| audit_reader | LOGIN على النسخة غير المتزامنة فقط | SELECT على audit بسياسة المستأجر، وسياسة مستقلة لسلسلة المالك (tenant_id IS NULL) |
| ops_operator | LOGIN، خارج PgBouncer | EXECUTE على دوال \.dlq_*() فقط (12.5) |
| migrator | LOGIN (CI/CD) | يتقمّص owner_* |

ويُطبَّق على الجميع: REVOKE ALL ... FROM PUBLIC، ولا BYPASSRLS لأي دور تطبيقي، وENABLE مع FORCE RLS على كل جداول الأعمال.

9.3 عزل المستأجرين بـRLS

ALTER TABLE exam.exam_paper ENABLE ROW LEVEL SECURITY;
ALTER TABLE exam.exam_paper FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON exam.exam_paper
  USING      (tenant_id = (SELECT NULLIF(current_setting('app.tenant_id', true), '')::uuid))
  WITH CHECK (tenant_id = (SELECT NULLIF(current_setting('app.tenant_id', true), '')::uuid));

BEGIN;
SELECT set_config('app.tenant_id', $1, true);
SELECT set_config('app.user_id', $2, true);
SELECT set_config('app.correlation_id', $3, true);
-- ...
COMMIT;

1. يُمنع SET على مستوى الجلسة. تُفتح المعاملات حصراً عبر withTenantTx() في Node (Kysely) وtenant_tx() في Rust (sqlx)، ويُفحص ذلك بقاعدة Lint وClippy مخصصة.
2. NULLIF(...,'') إلزامي، وصيغة (SELECT …) تحسب القيمة مرة واحدة لكل استعلام. وكل فهرس يبدأ بـtenant_id.
3. AC-039: المعرّف العام بصيغة {tenantCode}{base32(UUIDv7)}{hmac8}، حيث hmac8 هو أول 8 بايت من HMAC-SHA256(مفتاح المنصّة، tenant_id ‖ id). يفكّه الـKernel، فإن فشل أعاد 403 وسجّل SECURITY.CROSS_TENANT_ACCESS. والمفتاح من OpenBao.
4. الأحداث تحمل tenant_id، والمستهلك يضبط السياق منها.
5. العمليات العابرة للمستأجرين تتم بحدث kernel.job_due لكل (مهمة، مستأجر)، تعالجه الوحدة المالكة بسياق ذلك المستأجر.
6. عزل النسخ الاحتياطي (NFR-SEC-008): نسخ العنقود مشفّرة، والتصدير لكل مستأجر بأداة تطبيقية تعمل بسياقه لا بـpg_dump، ويُختبر ربع سنوياً.

9.4 المعرّفات والأنواع

المفتاح الداخلي UUIDv7، والأموال numeric(14,2) بالجنيه السوداني، والأزمنة timestamptz UTC، والـCorrelation-ID بصيغة ULID. قواعد التحويل بين اللغات في 6.5.

9.5 الحذف والاحتفاظ

| البيان | السياسة | المصدر |
|---|---|---|
| السجل الأكاديمي والمالي | بلا حذف، والتصحيح بقيود تصحيحية | BR-044، BR-053 |
| payment.transaction | لا DELETE لأي دور | FR-PAY-026 |
| الوثائق الحساسة | حذف أو تعمية بعد 5 سنوات من التخرج، مع إخطار مسبق | NFR-SEC-010/011، AC-038 |
| الإشعارات | المعلوماتية 90 يوماً، والحرجة سنة | FR-NOT-008 |
| SAGA-02 جدولة امتحان | (1) قبول، (2) حجز، (3) صلاحيات المراقبين، (4) SCHEDULED مع deadline_task لتوليد الحزم، (5) إشعار | فشل 3 يحرر الحجز. فشل 2 يقدّم بديلاً للإداري |
| SAGA-03 تغيير جهاز | طلب، ثم موافقة (الإداري، أو المالك للإداري الرئيسي)، ثم إبطال مع revoked_at والسبب (CHANGE أو COMPROMISE)، ثم إشعار | — |
| SAGA-04 حكم الغش | تثبيت بتعليل، ثم مهلة التظلّم (SAD-OI-16)، ثم verdict_final، ثم الرسوب | قبول التظلّم يؤدي إلى cleared. ولا مسار إلى الرسوب دون الخطوة 1 (AC-022) |
| SAGA-05 الإغلاق والأرشفة | نشر النتائج، ثم تغيير المرحلة، ثم kernel.job_due بعد المدة (BR-048)، ثم مهام تصدير لكل وحدة، ثم بناء الحزمة، ثم SY-32، ثم SY-33 | Idempotent مع تنبيه. ويُحجب البناء ما دامت ورقة في ELIGIBILITY_PENDING |
| SAGA-06 التأكيد المالي | التأكيد النهائي مع الرصيد (ACID)، ثم إيصال PDF، ثم AS-05، ثم تحديث الأهلية | لا عكس. التصحيح بمعاملة تصحيحية (BR-044) |

القسم 14: الأمان

14.1 المصادقة (Identity في NestJS) [مقترح – ADR-17]

| # | من | إلى | الخطوة |
|---|---|---|---|
| 1 | التطبيق | التطبيق | توليد زوج مفاتيح (Keystore في أندرويد، وWebCrypto غير قابل للاستخراج في الويب) |
| 2 | التطبيق | الـKernel | POST /bff/v1/auth/google مع idToken وإثبات DPoP |
| 3 | الـKernel | Identity | توجيه فقط |
| 4 | Identity | — | التحقق من Google ID Token (JWKS مخزّنة، وaud، وexp، وemail_verified) |
| 5 | Identity | — | identity.resolve_login(email_hmac) بصلاحية SECURITY DEFINER |
| 6 | Identity | التطبيق | النتيجة حسب الحالة (الجدول التالي) |

| الحالة | الرد |
|---|---|
| بريد غير مسجّل | 403 مع إرشاد، وقيد Audit، وAUTH-07 |
| البريد مسجّل في أكثر من جامعة | 200 مع tenant_selection_required ومُحدِّد موقّع صالح لدقيقتين (SAD-OI-11) |
| أول دخول أو الجهاز المربوط | رمز وصول (15 دقيقة، مع cnf.jkt) ورمز تجديد مربوط بالجهاز |
| جهاز آخر خارج إعارة نشطة | 409 مع طلب تغيير جهاز (AC-004) |

مواصفات الرموز والمفاتيح:

| البند | القيمة |
|---|---|
| رمز الوصول | JWT بتوقيع ES256، وصلاحية 15 دقيقة، ويحمل tenant_id وuser_id وroles وdevice_id وdevice_kind وcnf.jkt. المفاتيح في OpenBao Transit، تُدوَّر ربع سنوياً، وتُنشر في JWKS داخلي |
| رمز التجديد | يدور مع كل استخدام، ويُخزَّن في identity.refresh_token مربوطاً بالجهاز. وإعادة استخدام رمز قديم تبطل سلسلته كلها |
| DPoP (RFC 9449) | إلزامي لكل العملاء المصادَقين. الإثبات يربط htm وhtu وath ونافذة iat (±60 ثانية) |
| دليل الحسابات | identity.account_directory(email_hmac، tenant_id، user_id، status) مملوك لدور NOLOGIN مستقل بلا GRANT لـapp_identity، والوصول عبر الدالة فقط. وemail_hmac هو HMAC-SHA256 بمفتاح من OpenBao |
| الأجهزة المؤسسية | device.kind = INSTITUTIONAL يسجّله الإداري للجامعة، ثم ينشئ device_loan يسمح لطالب بالدخول لجلسة امتحان واحدة دون إبطال جهازه الشخصي |
| مسار الطوارئ | رمز لمرة واحدة يصدره المالك للإداري الرئيسي، صالح 24 ساعة، مربوط بجهازه، ومسجّل (SAD-OI-07) |

الحماية من إعادة استخدام إثبات DPoP

كاش jti في Valkey مشترك بين النسخ، فإن تعطّل لا يكشف الكاش المحلي في كل نسخة الإعادةَ الموجهة إلى نسخة أخرى. لذلك لا يُبنى الضمان على Valkey، بل على ثلاث طبقات:


```

---

## Assistant (Ucs-Orchestrator · DeepSeek V4.1 Flash Free · 61.9s)

_Thinking:_

Now let me look at SAD section 10 (transaction / pooling), and 9.3. Let me find section 10 headings. Also check MVP plan for tenant/transaction decision D-3 etc. And Phase 0 plan for K-04 details maybe has TxOptions semantics.

Let me grep headings and read section 10 area.

**Tool: bash**

**Input:**
```json
{
  "command": "grep -n \"^## \\|^### \\|^#### \" \"docs/SAD Document/HLD/SAD_v2-1.md\" | sed -n '1,140p'"
}
```

**Output:**
```
(no output)
```

**Tool: bash**

**Input:**
```json
{
  "command": "grep -n \"withTenantTx\\|TxOptions\\|tenantId\\|K-04\\|K04\\|معاملة\\|Tenant\" \"docs/Implementation Plan/Phase0_Kernel_TDD_Plan.md\" | head -60"
}
```

**Output:**
```
13:**مخرج المرحلة (عرض القبول):** وحدة تجريبية فارغة `sample` مُولَّدة بالمولّد، تنفّذ طلباً واحداً يفعل الآتي في معاملة واحدة:
22:Kernel (سياق الطلب، `withTenantTx`، Idempotency، Timers، Saga هيكل، Contract Registry، AuthN Context بواجهة) + المنصّة (Audit، Messaging، Files-lite) + مولّد الوحدة + CI.
50:- عنوان كل اختبار يبدأ بمعرّفه: `[K03-T02] يرفض نداء خارجياً داخل معاملة (P-05)`.
58:- كل اختبار يعمل بمستأجرَين `tenant_a` و`tenant_b` من بذرة أساسية، ويُنظَّف بـ`TRUNCATE` أو معاملة تُلغى.
144:### K-04: `withTenantTx` وحارس P-05 (يوم 5 إلى 7)
147:- K04-T01: `withTenantTx(fn)` يفتح معاملة ويضبط `app.tenant_id` بـ`set_config(..., true)` (محلي للمعاملة).
148:- K04-T02: بعد `COMMIT` لا يبقى `app.tenant_id` على الاتصال: استعلام لاحق على الاتصال نفسه من الـPool يرى قيمة فارغة (وهو شرط PgBouncer بوضع المعاملة).
149:- K04-T03: أي خطأ داخل `fn` يُلغي المعاملة كلها (`ROLLBACK`).
150:- K04-T04: **P-05:** نداء `fetch` أو نداء Facade وحدة أخرى أو إرسال بريد داخل `fn` يرفع `TxBoundaryViolation` في التطوير والاختبار.
151:- K04-T05: في الإنتاج لا يرفع بل يسجّل ويزيد عدّاداً `p05_violation_total` (اختبار بتبديل الوضع).
152:- K04-T06: لا يمكن الحصول على اتصال خام من Pool خارج `withTenantTx` (الواجهة لا تصدّره، واختبار نوعي `expectTypeOf`).
153:- K04-T07: معاملة متداخلة (`withTenantTx` داخل `withTenantTx`) ترفع خطأ ولا تفتح معاملة ثانية.
154:- K04-T08: `statement_timeout` و`idle_in_transaction_session_timeout` مضبوطان لكل معاملة، وتجاوزهما يلغي المعاملة.
155:- K04-T09: الاستعلامات تُجهَّز بشكل متوافق مع PgBouncer (لا `SET` على مستوى الجلسة، ولا Prepared Statements مسمّاة خارج الحد).
157:التنفيذ: غلاف Kysely فوق `pg`، وحارس CLS يعلّم «داخل معاملة» ويراقبه مُلتقِط `fetch`/Facade.
158:الإنجاز: **لا مسار شيفرة** يصل إلى قاعدة البيانات دون `withTenantTx` (يُفرض بقاعدة ESLint ونوع TypeScript).
203:- K07-T01: `audit.append()` يكتب في **معاملة العمل نفسها**: إلغاء المعاملة يلغي قيد التدقيق.
224:- K08-T01: الكتابة في `sample.outbox` تتم في معاملة العمل نفسها: إلغاؤها يلغي الحدث، وتثبيتها يثبّته (لا حدث بلا عمل ولا عمل بلا حدث).
229:- K08-T06: `messaging.relay_batch(epoch, events[])` ترفض `epoch` غير الحالي (E-03) وتلغي المعاملة كلها.
247:- K09-T02: **G4:** المعالجة وإدراج `inbox(event_id)` وتقديم `offset` في معاملة واحدة. فشل المعالج يُبقي الثلاثة كما كانت.
257:- K09-T12: مستهلك تجريبي يكتب نتيجته بـ`withTenantTx` للمستأجر في الحدث (سياق الحدث لا سياق ثابت).
264:القاعدة: مفتاح `Idempotency-Key` (UUID من العميل) يُثبَّت **داخل معاملة العمل** مع تجزئة الحمولة، فلا ينفصل الأثر عن تسجيل المفتاح.
270:- K10-T04: إلغاء معاملة العمل يلغي تسجيل المفتاح، فيُنفَّذ إعادة الطلب فعلياً.
277:التنفيذ: جدول `<schema>.idempotency_key` من قالب الوحدة، ومُزخرف `@Idempotent()` ومعترض (Interceptor) يعمل داخل `withTenantTx`.
297:- K12-T04: المهمة المتكررة تُعيد جدولة نفسها بعد النشر في المعاملة نفسها.
362:| 1 | 1–5 | K-01، K-02، K-03، بداية K-04 | CI أخضر، قاعدة بأدوار صحيحة، سياق طلب ثابت |
363:| 2 | 6–10 | إكمال K-04، **K-05 (بوابة RLS)**، K-06، بداية K-07 | `withTenantTx` وRLS وAC-039 |
385:| SAD §9.3 (RLS وNULLIF وwithTenantTx) | K04، K05 |
386:| SAD §8.1 / P-05 | K04-T04، T05 |
405:6. وثيقة قصيرة `docs/kernel-guide.md` تشرح لمطوّر الوحدة كيف يكتب معاملة وحدثاً وتدقيقاً.

```

---

## Assistant (Ucs-Orchestrator · DeepSeek V4.1 Flash Free · 6.5s)

_Thinking:_

Now let me read MVP plan tenant-related decisions and see whether background worker explicit tenant is described. Also read SAD section headings (the grep failed maybe due to headings with bold or numbered). Let me grep lines starting with "10." etc.

Let's read MVP plan relevant parts (search "Tenant", "worker", "Background", "Tx"). Also read the Phase 0 plan K-04 section fully for exact requirements.

Also there might be a prior review report expected to contain the 8 decisions. Since it isn't in the repo, I'll need to ask the user at the end, or present my verification against the decisions as reconstructed from ISSUE-003. But the user says "eight previously approved architectural decisions" — this is likely known from the previous session. Maybe it's in the session file under different wording — let me search for "قرار" near "003" impossible. Search session file for "tenant" lines.

The session file is the previous session log (489KB). Search for "worker" or "admin" maybe. Actually let me grep the previous session for "معتمد" or "decision" and for "ADR".

**Tool: bash**

**Input:**
```json
{
  "command": "grep -n \"ADR\\|قرار\\|decision\\|Decision\" session-ses_e15c.md | head -50"
}
```

**Output:**
```
568:2:description: Read-only UCS architecture analysis for module boundaries, contracts, data ownership, failure modes and ADRs.
1561:description: Read-only UCS architecture analysis for module boundaries, contracts, data ownership, failure modes and ADRs.
1922:description: Read-only UCS architecture analysis for module boundaries, contracts, data ownership, failure modes and ADRs.
2147:This environment helps OpenCode agents work within UCS requirements and architecture while producing verifiable code. It is not a replacement for the BRD, SAD, implementation plans, tests, or product-owner decisions.
2160:| Templates | `.opencode/templates/` | Consistent briefs, ADRs, handoffs, test matrices and verification reports. |
2170:- Review architecture with `/ucs-architecture-review <decision/change>`.
2180:3. Architect identifies ownership, dependencies, contracts, decision status and migration impact.
2402: * phase. Keeping them excluded is a scope decision from the source document,
3148:- E-06/G2: no load test. Could map G2 to `K08-T04` + `K08-T05` + `G1`? Not honest. Exclude G2/E-06 with reason: "Load/soak scenario (16 modules × 500 ev/s × 20s) is CI-only and not present in the supplied snapshot; it is not part of the env-fix remediation scope and is disclosed in the final report." Then gate passes but the matrix documents it. Is that "whitelisting missing evidence"? The required-ids.ts comment says exclusions are scope decisions. This would be a policy decision by me, not owner. Risky.
4633:Root cause: `.eslintrc.cjs:5` sets `parserOptions.project: './tsconfig.json'`, but `tsconfig.json` `include` covers only `apps/**`, `libs/**`, `tools/**`, `tests/**`, `vitest.config.ts` — not the new root-level `vitest.workspace.ts`. `check:money` passes because it lints `libs` only. Fix options (owner/engineer decision, not made here): add `"vitest.workspace.ts"` to tsconfig `include`, or add it to eslint `ignorePatterns`, or switch to `parserOptions.projectService`.
5065:The repository README says the old SAD v3 and the separate SSD file were removed. The MVP plan still contains historical references to SSD. Do not cite either deleted file as if it were present. Do not reconstruct missing SSD details from a similarly named resource or from memory. If a task depends on those details, report the missing source and request the original or an owner decision.

```

**Tool: bash**

**Input:**
```json
{
  "command": "grep -n \"tenant\" session-ses_e15c.md | head -40"
}
```

**Output:**
```
120:  "prompt": "You are the UCS backend engineer in /data/data/com.termux/files/home/UCS-Project (Termux, Node 26). Other agents edit DIFFERENT files concurrently. You own ONLY:\n- new files under `apps/api/**`\n- `libs/modules/sample/src/sample.public.ts` (new public facade)\n- `libs/modules/sample/src/index.ts` (only to re-export the facade; keep existing exports working)\nDo NOT edit package.json, vitest.config.ts, tsconfig.json, .dependency-cruiser.cjs, .opencode/**, libs/kernel/**, libs/platform/**, libs/shared/**, db/**, tools/**, tests/**, apps/worker/**. If a kernel/platform API is missing, report it instead of changing those files.\n\nRead first: `AGENTS.md`, `env-fix.md` section 4, `docs/Implementation Plan/Phase0_Kernel_TDD_Plan.md` (API/K05-T10, K10 adapter), `docs/SAD Document/HLD/SAD_v2-1.md` (§10.2/§10.4, §14.1-14.2), `libs/kernel/src/{index.ts,context/request-context.ts,context/authn.ts,context/logger.ts,db/tenant-database.ts,idempotency/*}`, `libs/modules/sample/src/{index.ts,items.ts}`, `tests/integration/k05-ac039-cross-tenant.int.spec.ts`, `tests/integration/k10-idempotency.int.spec.ts`, `package.json` (scripts `api`), installed `@nestjs/*` packages. Check `git status --short`; never revert/reset/clean/commit.\n\nGOAL: a real, bounded NestJS API that `npm run api` (tsx apps/api/src/main.ts) runs, architecture-compliant, no fake endpoints.\nImplement:\n1. NestJS bootstrap (`apps/api/src/main.ts`) using @nestjs/core + @nestjs/common + @nestjs/platform-express (verify they are installed; if not, report BLOCKED, do not add dependencies). Config validation at startup: `DATABASE_URL` (app_sample connection), `PUBLIC_ID_SECRET` (required, no default), `API_PORT` (default 3000), `NODE_ENV`.\n2. Request context middleware: use `buildContext`/`contextStore`/`normaliseCorrelationId` from kernel. Correlation id may come from `x-correlation-id` only if well-formed via kernel normaliser; tenant/user/roles MUST come only from the authenticated principal — never from client headers. Bind the context with `contextStore.run` around the request.\n3. Authentication: use `AuthnContextProvider` + `StaticAuthnProvider`/`buildStaticPrincipal` from kernel. Implement `DEV_AUTH_BYPASS` dev mode with EXACT semantics: only enabled when `NODE_ENV !== 'production'`; in production startup MUST throw if it is truthy. Require explicit `DEV_AUTH_TOKEN` and `DEV_TENANT_ID` (and optional `DEV_USER_ID`, `DEV_TENANT_CODE`) when bypass is on; no default token/secret. Invalid/missing bearer → 401. Use a Nest guard; do not trust headers for identity.\n4. Route `GET /api/v1/sample/items/:publicId` calling `getSampleItem` with `SampleDeps = { codec: new PublicIdCodec(secret), withTx }` backed by one `TenantDatabase` (app_sample, pool max from env/ default 3). Responses: 200 view; 403 for `CrossTenantAccess`; 404 for `NotFound`; 400/401 appropriately. A global exception filter maps `AppError` (`httpStatus`, `code`) to JSON `{ code, message, correlation_id }`; unknown errors → 500 without leaking internals. Use kernel `createContextLogger`; never log tokens/secrets/PII.\n5. Idempotency adapter over `runIdempotent()` (K-10): provide an injectable `IdempotencyAdapter`/service that resolves the tenant tx, builds metadata/request from the active context and `Idempotency-Key`, and returns `{duplicate, body, headers}`. It must be real (not a stub), testable, and ready for write endpoints; do NOT invent a write route. It may be an interceptor + service if that is cleaner. Unit-test the adapter's key-missing/duplicate behavior with a fake tx/work only where DB-independent; do not mock away DB guarantees in integration paths.\n6. Sample public facade `sample.public.ts` exporting the public surface (`getSampleItem`, `SampleDeps`, view/error types, `SAMPLE_ROUTES` if appropriate) and make `index.ts` re-export it without breaking current imports. No cross-module imports.\n7. Graceful shutdown: close the pg pool on SIGTERM/SIGINT. Add `apps/api/.env.example` with placeholder values only (no real secrets) documenting every variable. Keep files focused; no speculative modules/features.\n\nVERIFICATION (run exactly, report observed results):\n- `./node_modules/.bin/tsc --noEmit -p tsconfig.json` → PASS.\n- Start API on a free port (e.g. 3100) with `NODE_ENV=development DEV_AUTH_BYPASS=1 DEV_AUTH_TOKEN=dev-token DEV_TENANT_ID=00000000-0000-7000-8000-0000000000aa DEV_TENANT_CODE=AA PUBLIC_ID_SECRET=local-demo-secret-that-is-long-enough API_PORT=3100 DATABASE_URL=...` (use the repo's existing local PG URL pattern from tests/tools/db; do not print secrets). Curl: no token → 401; bad token → 401; valid token + nonexistent valid-format public id → 404; malformed id → 400. Kill the process and confirm clean exit. Do NOT run DB migrations/resets or modify `ucs`/`ucs_template`.\n- Prove production rejection: `NODE_ENV=production DEV_AUTH_BYPASS=1 ... tsx apps/api/src/main.ts` exits non-zero with a clear error (run with a short timeout).\n- Add focused unit tests under `apps/api/**/*.spec.ts` and run `./node_modules/.bin/vitest run apps/api` → PASS.\n- Do not run the full test suite (other agents are active).\nReturn: files, route/auth flow, exact commands/results (PASS/FAIL/BLOCKED/NOT RUN), env vars used (no secrets), and blockers."
136:  "prompt": "You are the UCS backend engineer in /data/data/com.termux/files/home/UCS-Project (Termux, Node 26). Other agents edit DIFFERENT files concurrently. You own ONLY new files under `apps/worker/**`. Do NOT edit package.json, vitest.config.ts, tsconfig.json, .opencode/**, libs/**, db/**, tests/**, tools/**, apps/api/**.\n\nRead first: `AGENTS.md`, `env-fix.md` section 5, `docs/Implementation Plan/Phase0_Kernel_TDD_Plan.md` (K-07 audit chainer, K-08 relay, K-09 consumers), `docs/SAD Document/HLD/SAD_v2-1.md` (§10.3 background transactions, §10.4 pools, §12.2/§12.3, audit chain), `libs/platform/messaging/src/{relay,consumer,outbox,envelope}.ts`, `libs/platform/audit/src/*`, `libs/kernel/src/{context/*,db/tenant-database.ts}`, `db/migrations/0005_audit.sql`, `db/migrations/0007_security_hardening.sql`, `db/migrations/0003_tenants.sql`, `tests/integration/k07-audit.int.spec.ts`, `tests/integration/k08-relay.int.spec.ts`, `tests/integration/k09-consumer.int.spec.ts`, `package.json` (script `worker`). Check `git status --short`; never revert/reset/clean/commit.\n\nGOAL: a real Phase 0 worker that `npm run worker` (tsx apps/worker/src/main.ts) runs, no undocumented features.\nImplement:\n1. NestJS standalone application (`NestFactory.createApplicationContext`) with validated config and a single graceful shutdown path. Required env: `DATABASE_URL_RELAY` (app_relay), `DATABASE_URL_SAMPLE` (app_sample), `DATABASE_URL_AUDIT_CHAINER` (app_audit_chainer). Optional intervals: `RELAY_INTERVAL_MS` (default 1000), `AUDIT_CHAIN_INTERVAL_MS` (default 2000), `RELAY_SCHEMAS` (default `sample`). Fail fast with clear messages, no defaults for URLs/secrets.\n2. Relay loop: use the existing `Relay` API on an app_relay pool with max 1 (SAD §10.4), schemas from config, background tx profile, correlation/log context. It must run continuously, catch/log errors without killing the process, and stop cleanly.\n3. Audit chain loop: every 2s, list tenant ids via the app_sample pool (`SELECT id FROM platform.tenant` — existing grant), then for each tenant execute `SELECT audit.chain_pending($1)` on the app_audit_chainer pool with max 1. Do NOT add migrations or grants. Serialize so ticks never overlap; handle per-tenant errors and continue. Log counts/tenant only.\n4. Consumer runtime: create the structure that owns a `Consumer` (or a registry) but register ZERO fake consumers by default. It must be ready for real subscriptions, start/stop cleanly, and not process anything until a subscription is registered. If the existing Consumer API cannot start with zero subscriptions, implement a registry that only starts consumers that are registered and log `consumers: 0`.\n5. No external I/O inside a tenant transaction (P-05); background profile timeouts; no secrets/PII in logs. Optional `apps/worker/.env.example` with placeholders only.\n6. Do not add brokers, queues, cron libraries, or other infrastructure. Use existing dependencies.\n\nVERIFICATION (run exactly, report observed results):\n- `./node_modules/.bin/tsc --noEmit -p tsconfig.json` → PASS.\n- Start `npm run worker` with env pointing at the existing local `ucs` database and the real app roles (obtain usernames/passwords/URL format from `tools/db/test-db.ts`/`db/migrations/cluster/0001_roles.sql`; do not print passwords). Observe at least 2 relay ticks and 2 chain ticks in logs, then send SIGTERM/SIGINT and confirm exit code 0 and no unhandled rejection. Use `timeout`/background PID as needed. Do NOT run migrations/resets or modify `ucs`/`ucs_template`.\n- Add a small unit test for config validation / interval gating if it is DB-independent and run `./node_modules/.bin/vitest run apps/worker` → PASS. Do not run the full suite.\nReturn: files, architecture (which role/pool per loop), exact commands/results (PASS/FAIL/BLOCKED/NOT RUN), and blockers."
158:- `libs/kernel/src/context/*`, `libs/kernel/src/db/tenant-database.ts`
159:- Migrations `0003_tenants.sql`, `0005_audit.sql`, `0007_security_hardening.sql`, cluster roles
196:   - Lists tenant ids via an `app_sample` pool (`SELECT id FROM platform.tenant`)
197:   - Seals each tenant via `SELECT audit.chain_pending($1)` on an `app_audit_chainer` pool
199:   - Per-tenant errors are logged and the next tenant continues
200:   - Logs tenant counts / tenant id and sealed counts only
303:  "prompt": "You are the UCS backend engineer in /data/data/com.termux/files/home/UCS-Project (Termux, Node 26). Other agents edit DIFFERENT files concurrently. You own ONLY:\n- new files under `tools/generators/module/**`\n- `tests/unit/module-generator.spec.ts` (new)\nDo NOT edit package.json (the `g:module` script already exists: `tsx tools/generators/module/generate.ts`), vitest.config.ts, tsconfig.json, .opencode/**, libs/**, db/**, apps/**, other tests.\n\nRead first: `AGENTS.md`, `env-fix.md` section 6, `docs/Implementation Plan/Phase0_Kernel_TDD_Plan.md` (K-14 generator requirements), `docs/SAD Document/HLD/SAD_v2-1.md` (§24 module templates; §12/§14 for outbox/audit/idempotency), `libs/modules/sample/**`, `db/migrations/0004_sample_schema.sql`, `db/migrations/0005_audit.sql`, `db/migrations/0006_messaging.sql`, `.dependency-cruiser.cjs`, `tools/eslint-rules/*`, `db/schemas-contract/*.json`, `tools/contracts/*`, naming conventions. Check `git status --short`; never revert/reset/clean/commit.\n\nGOAL: a real, tested module generator runnable as `npm run g:module -- --name <kebab> --schema <snake> [--out <dir>] [--dry-run] [--force]`.\nImplement `tools/generators/module/generate.ts`:\n- Strict CLI parsing; validate module name kebab-case and schema snake_case; reject path traversal, empty names, reserved names, and names colliding with existing modules.\n- Refuse to overwrite an existing directory unless `--force`; `--dry-run` prints planned files and writes nothing. Exit codes: 0 success, 1 validation/IO error, with actionable stderr.\n- Generate a COMPLETE module consistent with `libs/modules/sample` and K-14. Read K-14 before deciding the exact file set. At minimum include: `src/index.ts`, `src/<name>.public.ts` (the only cross-module contract), `src/<name>.ts` service/domain, `src/errors.ts` if the sample pattern requires, and the module migration template if K-14 requires one. Generated code must embed the project invariants: tenant_id + RLS ENABLE/FORCE + tenant_isolation policy, tenant-first indexes, outbox/audit/idempotency integration points matching existing APIs, no cross-module private imports, no fake tests that pass vacuously, UTC/timestamptz, UUID public IDs, no JS number for money.\n- Do not add a new dependency. Use node built-ins/fs.\n- If K-14 requires a contract schema, generate a valid JSON schema file under the module or contract registry location only if that is the documented convention; otherwise report the gap.\n\nTESTS (`tests/unit/module-generator.spec.ts`, run by the default vitest include):\n- valid generation into a temp directory: expected files exist with required invariants.\n- invalid name/schema, traversal, duplicate existing dir, `--dry-run` writes nothing, `--force` overwrites.\n- Use `fs.mkdtemp` under the OS temp dir; clean only your temp dirs.\n- Do not generate permanently into `libs/modules`.\n\nVERIFICATION (report observed results):\n- `./node_modules/.bin/tsc --noEmit -p tsconfig.json` → PASS.\n- `./node_modules/.bin/vitest run tests/unit/module-generator.spec.ts` → PASS.\n- Run the real CLI into a temp dir: `./node_modules/.bin/tsx tools/generators/module/generate.ts --name demo-widget --schema demo_widget --out <tmp>`; inspect output; then remove only that temp dir. Also prove a bad name exits 1.\n- Do not run the full suite, DB migrations, or DB resets.\nReturn: file set generated, K-14 traceability, exact commands/results (PASS/FAIL/BLOCKED/NOT RUN), and any documented gaps."
335:  "prompt": "You are the UCS backend engineer in /data/data/com.termux/files/home/UCS-Project (Termux, Node 26). Other agents edit DIFFERENT files concurrently. You own ONLY new files under `tools/demo/**`. Do NOT edit package.json, vitest.config.ts, tsconfig.json, .opencode/**, apps/**, libs/**, db/**, tests/**, other tools.\n\nRead first: `AGENTS.md`, `env-fix.md` section 7 (demo:phase0), `README.md` Phase 0 exit demo, `docs/Implementation Plan/Phase0_Kernel_TDD_Plan.md` exit criteria, `docs/Implementation Plan/MVP_Implementation_Plan.md` Phase 0 exit, `tests/integration/k05-ac039-cross-tenant.int.spec.ts`, `k08-relay.int.spec.ts`, `k09-consumer.int.spec.ts`, `k10-idempotency.int.spec.ts`, `libs/kernel/src/{context/*,db/tenant-database.ts,idempotency/*}`, `libs/platform/{audit,messaging}/src/**`, `libs/modules/sample/src/**`, `tools/db/test-db.ts`, `db/migrations/0002..0007`. Check `git status --short`; never revert/reset/clean/commit.\n\nGOAL: `tools/demo/phase0.ts` runnable as `npm run demo:phase0` (tsx tools/demo/phase0.ts), non-destructive, with real PostgreSQL and real roles. It must demonstrate the Phase 0 exit criteria, not mock them.\nImplementation requirements:\n1. Create an isolated temp database by cloning `ucs_template` using the existing `createTestDatabase` helper (name prefix e.g. `ucs_phase0_demo`). Never touch `ucs` or `ucs_template`; always drop only the demo DB you created, in `finally`, including on assertion failure. If the template is missing, exit 1 with clear instructions.\n2. Build real dependencies: TenantDatabase as `app_sample`; PublicIdCodec with a per-run random demo secret (never committed/defaulted); contextStore contexts for TENANT_A (owner) and TENANT_B (foreign); idempotency service; audit service; relay; one consumer.\n3. Create a demo-only consumer result table in the cloned DB as migrator/admin with `tenant_id`, RLS ENABLE+FORCE, tenant_isolation policy, and `GRANT SELECT, INSERT` to `app_sample` (mirror k09's `sample.consumer_result` pattern). This is demo infrastructure, not a production schema change.\n4. Subscribe the consumer at its current head BEFORE relaying, so it will see the event produced in step 5.\n5. One tenant transaction with a fixed Idempotency-Key whose work: inserts one `sample.item` row, appends one outbox event via the existing `appendEvent` API, and appends one audit entry via the existing audit API. Assert all three committed atomically.\n6. Replay the same key + same payload: assert `duplicate === true`, same body, and exactly one item / one outbox row / one audit entry (no second effect).\n7. Run the relay until the event is captured into `event_log` (or the equivalent existing table) and the outbox row is published; assert exactly one delivery.\n8. Run consumer `pollOnce` (or the real API) and assert the handler effect is applied exactly once; run it again and assert no duplicate effect and that the inbox count is 1.\n9. Cross-tenant: call `getSampleItem` for TENANT_A with TENANT_B's valid public id; assert `CrossTenantAccess` (403) and a `SECURITY.CROSS_TENANT_ACCESS` audit row; assert the foreign row is not visible to A (RLS).\n10. Print a concise PASS summary per criterion and exit 0; any failed assertion exits 1 with the failing criterion. No `process.exit(0)` before cleanup. No fake PASS if a step is skipped.\n11. Demo must be repeatable: each run uses a fresh clone; do not leave DBs behind.\n\nVERIFICATION (report exact observed results):\n- `./node_modules/.bin/tsc --noEmit -p tsconfig.json` → PASS.\n- `node /data/data/com.termux/files/usr/lib/node_modules/npm/bin/npm-cli.js run demo:phase0` → PASS, capture the output summary.\n- Run it a second time to prove repeatability → PASS.\n- Confirm with `psql`/helper that no `ucs_phase0_demo*` DB remains (do not drop anything else). Do not run migrations/resets.\nReturn: demo step list, exact commands/results (PASS/FAIL/BLOCKED/NOT RUN), DB cleanup evidence, and blockers."
596:2:description: Read-only UCS threat modeling and security review for identity, tenant isolation, data access and reliability boundaries.
937:[5/9] commit item + outbox event + audit in one tenant transaction ... PASS
1163:  "prompt": "Implement one missing UCS quality gate. LIMITED steps: read only the listed files, write, verify. Repo: /data/data/com.termux/files/home/UCS-Project.\n\nYOU OWN ONLY:\n- `tools/ci/check-dev-auth.ts` (new)\n- `tests/unit/check-dev-auth.spec.ts` (new)\nYou MAY make a minimal fix to `apps/api/src/auth/dev-auth.ts` and/or `apps/api/src/config.ts` ONLY if the required production guard is genuinely missing; report any such edit explicitly. Do not edit anything else (not package.json — the `check:dev-auth` script already exists).\n\nRead only: `env-fix.md` sections 7 + 10, `docs/Implementation Plan/MVP_Implementation_Plan.md` line ~159 (R-6), `docs/SAD Document/HLD/SAD_v2-1.md` §14.1, `apps/api/src/auth/dev-auth.ts`, `apps/api/src/config.ts`, `apps/api/src/main.ts`, `apps/api/.env.example`, root `.gitignore`, `package.json` scripts.\n\nREQUIRED BEHAVIOR of the gate (real, not vacuous):\n1. Discover config files: root and apps/* `.env.example`, `.env.sample`, `.env`, plus tracked config (`.github/**`, `Dockerfile*`, `docker-compose*`, `opencode.json`, `package.json` scripts). Ignore `node_modules`, `dist`, `.git`.\n2. FAIL if `DEV_AUTH_BYPASS` is truthy in a production config file (`.env.production*`, `*.prod.env*`, `config/production*`) or if `NODE_ENV=production` is paired with `DEV_AUTH_BYPASS` truthy in the same file/environment definition.\n3. FAIL if the API source contains a dev-auth bypass without BOTH:\n   - an explicit `NODE_ENV !== 'production'` (or equivalent `isProduction` false) gate on the enabled path, AND\n   - a startup-time throw/rejection when `NODE_ENV === 'production'` and the bypass flag is truthy.\n4. FAIL if `DEV_AUTH_BYPASS` is enabled by default (missing env read with truthy fallback), or if a dev token/tenant/user credential has a hardcoded default value rather than an explicit required env var.\n5. FAIL if `PUBLIC_ID_SECRET` (or any public-id/signing secret) has a hardcoded default in app source.\n6. FAIL if any real-looking secret (long base64/hex token, `sk-`, `Bearer eyJ`, PEM private key) is committed in tracked config/source (scan apps/, libs/, tools/, .env*, .github/; allow obvious placeholders like `change-me`, `<...>`, `local-demo-...` only if clearly non-production and documented — otherwise report as warning, not fail).\n7. Runtime proof: spawn `tsx apps/api/src/main.ts` with `NODE_ENV=production DEV_AUTH_BYPASS=1` plus dummy required env, short timeout, assert non-zero exit and stderr mentioning `DEV_AUTH_BYPASS` (or the production guard). If the process starts and stays alive, FAIL. Do not bind the default DB or mutate data: pass a syntactically valid local `DATABASE_URL` and a free `API_PORT`; the guard must fire before listening. Kill on timeout.\n8. Also assert `NODE_ENV !== production` with bypass enabled is ACCEPTED at config level (spawn or pure import) — but do not leave a server running.\n9. Exit 0 with a short PASS summary listing files scanned; exit 1 with actionable findings. No skip/bypass env flag.\n\nUnit tests: use temp fixture dirs for rules 1-6 (production config, missing startup throw, default token, hardcoded secret, placeholder accepted, truthiness parser). Rules 7-8 run as the real gate, not in unit fixtures.\n\nVERIFY (exact, observed):\n- `npm run check:dev-auth` → PASS\n- `./node_modules/.bin/vitest run tests/unit/check-dev-auth.spec.ts` → PASS\n- `./node_modules/.bin/tsc --noEmit -p tsconfig.json` → PASS\n- Negative proof: temporarily copy a fixture into a temp dir and run gate logic, or document a unit test that fails the bad fixture. Do NOT break the real repo to prove failure.\nNo DB migrations/resets, no commits/resets.\nReturn: checks implemented, files, exact commands/results, any API fix, blockers.",
1471: ✓ |integration| tests/integration/k05-ac039-cross-tenant.int.spec.ts (7 tests) 421ms
2630:40: [K04-T01] withTenantTx يضبط app.tenant_id محلياً للمعاملة
2631:41: exposes the tenant inside the transaction
2632:49: uses the tenant from the active request context when not passed explicitly
2633:63: [K04-T02] بعد COMMIT لا يبقى app.tenant_id على الاتصال
2653:=== tests/integration/k05-ac039-cross-tenant.int.spec.ts
2662:216: never leaks another tenant\
2664:52: [K05-T01] بدون app.tenant_id لا صفوف ولا خطأ
2667:60: treats empty string as no tenant thanks to NULLIF
2670:77: cannot see tenant B by id
2672:86: refuses to write a row belonging to tenant B from tenant A
2677:120: rejects UPDATE ... SET tenant_id = B on a row owned by A
2679:130: binding the table owner still filters rows by app.tenant_id
2680:146: owner sees nothing with no tenant set
2685:195: [K05-T09] فحص آلي: الفهارس تبدأ بـtenant_id
2687:200: fails when a secondary index skips tenant_id
2695:67: records tenant, actor, correlation and action from the context
2706:176: keeps an independent chain per tenant (K07-T07)
2719:136: fills event_id, tenant, producer, correlation, occurred_at and a growing seq
2766:559: writes effects under the tenant carried by each event
2779:240: does not collide across tenants or across users of one tenant
2793:216: has SELECT only on sample.item, audit.audit_entry and platform.tenant
2849:tests/integration/k05-ac039-cross-tenant.int.spec.ts
2875:- K03-T02: يحمل السياق الحقول الإلزامية (SAD §7.3): `correlation_id` (ULID)، `tenant_id`، `user_id`، `roles`، `permission_scope`، `device_id`، `device_kind`، `client`، `idempotency_key`، `request_time_server`.
2879:- K03-T06: كل سطر سجل (pino) يحمل `correlation_id` و`tenant_id` تلقائياً.
2883:الإنجاز: ثابت الأنواع، ولا مكان في الشيفرة يقرأ `tenant_id` إلا من السياق.
2889:- K06-T02: المعرّف العام `{tenantCode}{base32(UUIDv7)}{hmac8}`: الترميز وفكّه ذهاباً وإياباً متطابقان.

```

---

## Assistant (Ucs-Orchestrator · DeepSeek V4.1 Flash Free · 7.8s)

_Thinking:_

The previous session did not include ISSUE-003 decisions, so the "eight previously approved architectural decisions" must be from a different prior conversation not saved here. I need to either (a) ask the user to restate them, or (b) reconstruct from the ISSUE-003 spec, clearly labeling that the eight decisions are not recorded in the repo. The user asked to "Verify the eight previously approved architectural decisions." Since I don't have them, the honest approach: report that no artifact in the repository records eight approved decisions, and ask the user to provide/confirm the list, while offering a reconstructed list from ISSUE-003's own requirements and SAD.

But maybe they exist in `.opencode/context/handoff-protocol.md` or another file? Let me check quickly. And maybe under `docs/engineering/agent-evaluation.md`. Search "eight" across repo (excluding node_modules).

**Tool: bash**

**Input:**
```json
{
  "command": "grep -rn \"eight\\|ثماني\\|8 architectural\\|decision 8\\|D8\\|D-8\" --include=*.md --include=*.json --include=*.ts . 2>/dev/null | grep -v node_modules | grep -v session-ses | head -30"
}
```

**Output:**
```
./package-lock.json:691:      "integrity": "sha512-93zYdMES/c1D69yZiKDBj0V24vqNzB/koF26KPaagAfd3P/4gUlh3Dys5ogAK+Exi9QyzlD8x/08Zt7wIKcDcA==",
./package-lock.json:864:      "integrity": "sha512-5tY+GC/1gpt79cKS2DQzu6iD824j6BmI4q5Zb6qftZ4kWqIQmvR3DD4eJ2Gclu6/nVMYDk2IVpqxypWOiAuWJg==",
./package-lock.json:1200:      "integrity": "sha512-ADb1Uz2MNM0sxVpAlMNdQG16Hw4sgW1aqVL7NeqBMpcZeiHb192d7W6shZdMQs33D+w9ihDYBBPsYqqc4MlD8w==",
./package-lock.json:1248:      "integrity": "sha512-K6uROf1LD88uDQqJCktA4yzL1YYAK6NgfsI0v/mTgyPKWsX1CnJ0XPSDhViejru1GcRkLWb8RlzFYJRqGUbaug==",
./package-lock.json:1265:      "integrity": "sha512-sKYVuV7Sv9fbPIt/442koC7+IIwK5olP1KWeD88e/idgoJqDm3JV/YUiPwkoKK92ylff2MGxSz1CSjsXelx0YA==",
./package-lock.json:1307:      "integrity": "sha512-fKVHpikPdg4GKks3JuLEhvwSyvwzF23hnabPy6DD8ljVbC7+6J5dQzdv4arV6jqq57djnMgs1HKBxX4P8aBI3A==",
./package-lock.json:2251:      "integrity": "sha512-WMwm9LhRUo+WUaRN+vRuETqG89IgZphVSNkdFgeb6sS/E4OrDIN7t48CAewSHXc6C8lefD8KKfr5vY61brQlow==",
./package-lock.json:2578:      "integrity": "sha512-MMdARuVEQziNTeJD8DgMqmhwR11BRQ/cBP+pLtYdSTnf3MIO8fFeiINEbX36ZdNlfU/7A9f3gUw49B3oQsvwBA==",
./package-lock.json:3677:      "integrity": "sha512-OWND8ei3VtNC9h7V60qff3SVobHr996CTwgxubgyQYEpg290h9J0buyECNNJexkFm5sOajh5G116RYA1c8ZMSw==",
./package-lock.json:3885:      "integrity": "sha512-LDJzPVEEEPR+y48z93A0Ed0yXb8pAByGWo/k5YYdYgpY2/2EsOsksJrq7lOHxryrVOn1ejG6oAp8ahvOIQD8sw==",
./package-lock.json:4143:      "integrity": "sha512-oCkNVj4OKnKEcocVBcDfiIugN1/cE6rgfT3nCtzeqZPA8+rIxMaQ0xXzIkGP8Gj2qUaP1UR7uhJ1VD8lUCpzCg==",
./package-lock.json:4173:      "integrity": "sha512-5nnx0yGyVUcY6t9RnWcARWtwT9F1D8O9rt08htPvnd49W1IgZtmLkhu9WfMzQj1cFxjHIO6connUNVW5k7AVyQ==",
./package-lock.json:4846:      "integrity": "sha512-0+DUvqWMValLmha6lr4kD8iAMK1HzV0/aKnCtWb9v9641TnP/MFb7Pc2bxoxQjTXAErryXVgUOfv2YqNllqGeg==",
./package-lock.json:5016:      "integrity": "sha512-Ne+eE4r0/iWnpAxD852z3A+N0Bt5RN//NjJwRd2VFHEmrywxf5vsZlh4R6lixl6B+wz/8d+maTSAkN1FIkI3LQ==",
./package-lock.json:5029:      "integrity": "sha512-faYHw0anBbc/kWF3zFTEnxSFOAGUX9GFbOBthvDdLsIlEoWOFOtS0zgCiQYwIskL9iGXZL3kAXD8OoZ4GmMATA==",
./package-lock.json:5783:      "integrity": "sha512-LKYU1iAXJXUgAXn9URjiu+MWhyUXHsvfp7mcuYm9dSUKK0/CjtrUwFAxD82/mCWbtLsGjFIad0wIsod4zrTAEQ==",
./docs/BRD Document/BRD.md:107:| SC-IN-11 | الإشعارات | خريطة الإشعارات الكاملة بفئاتها الثماني ومستويات الأولوية الثلاثة ومركز الإشعارات |
./docs/BRD Document/BRD.md:620:| FR-DSH-004 | يجب أن تعرض المؤشرات السريعة ثماني بطاقات: عدد الطلاب الكلي، عدد المحاضرين، عدد البرامج والدفعات النشطة، إيرادات اليوم، إيرادات الشهر، الامتحانات الجارية الآن، الامتحانات القادمة خلال الأسبوع، الحالات في قائمة المراجعة والحكم | إ | REF-A 6-B |
./docs/BRD Document/BRD.md:641:| FR-SET-010 | يجب أن توفّر إعدادات المحاضر ستة أقسام كما في REF-B 2.3، وإعدادات الطالب ثمانية أقسام كما في REF-B 2.4 | إ | REF-B |
./docs/BRD Document/BRD.md:652:| FR-NOT-001 | يجب أن يطبّق النظام خريطة الإشعارات كاملة بفئاتها الثماني: AUTH، ADM-LEC، ADM-STD، LEC-STD، STD-LEC، LEC-ADM، STD-ADM، SYS | إ | REF-B ج3 |
./docs/SAD Document/HLD/SAD_v2-1.md:259:| 8 | ExamSessions | exam | Rust | الموازين، والجلسات، والحزم، والأوراق، والتسليم، والحرمان، والاستثناءات، والملحق، والنتائج، والأهلية | weighting، exam، bank_snapshot، exam_package، exam_key، exam_paper، answer، submission، close_anchor، deprivation_request، eligibility_projection، eligibility_exception، result، deadline_task |
./docs/SAD Document/HLD/SAD_v2-1.md:802:| exam.weighting_confirmed / scheduled / session_started / session_ended | ExamSessions | Facilities، Integrity، Notifications، Identity، Reporting |
./docs/SAD Document/HLD/SAD_v2-1.md:1144:ثماني فئات بقوالب مرقّمة. القوالب AS-13 وSA-04 وSA-05 محظورة بفحص في CI (AC-040). الأولويات ثلاث: حرج يتجاوز الصمت (AC-041)، ثم مطلوب إجراء، ثم معلوماتي. لكل إشعار زر أو زران بـDeep Link، ويُجمَّع لكل (مستخدم، نوع، مورد). القنوات: داخل التطبيق (المصدر الدائم)، وPush للإيقاظ مع Polling عند الفتح، وSMTP محلي بـSPF وDKIM وDMARC. المراقب يتلقى إشعاراته عبر البوابة فقط، والتذكيرات المجدولة تمر عبر kernel.job_due.
./docs/SAD Document/Resource/UCS_305_Functions_Layer_Classification.md:286:| 272 | FR-DSH-004 | Web | يجب أن تعرض المؤشرات السريعة ثماني بطاقات: عدد الطلاب الكلي، عدد المحاضرين، عدد البرامج والدفعات النشطة، إيرادات اليوم، إيرادات الشهر، الامتحانات الجارية الآن، الامتحانات القادمة خلال الأسبوع، الحالات في قائمة المراجعة والحكم |
./docs/SAD Document/Resource/UCS_305_Functions_Layer_Classification.md:302:| 288 | FR-SET-010 | Shared | يجب أن توفّر إعدادات المحاضر ستة أقسام كما في REF-B 2.3، وإعدادات الطالب ثمانية أقسام كما في REF-B 2.4 |
./docs/SAD Document/Resource/UCS_305_Functions_Layer_Classification.md:308:| 294 | FR-NOT-001 | Shared | يجب أن يطبّق النظام خريطة الإشعارات كاملة بفئاتها الثماني: AUTH، ADM-LEC، ADM-STD، LEC-STD، STD-LEC، LEC-ADM، STD-ADM، SYS |
./docs/SAD Document/Resource/UCS_All_Functions_By_Module.md:318:- **FR-DSH-004** — يجب أن تعرض المؤشرات السريعة ثماني بطاقات: عدد الطلاب الكلي، عدد المحاضرين، عدد البرامج والدفعات النشطة، إيرادات اليوم، إيرادات الشهر، الامتحانات الجارية الآن، الامتحانات القادمة خلال الأسبوع، الحالات في قائمة المراجعة والحكم
./docs/SAD Document/Resource/UCS_All_Functions_By_Module.md:337:- **FR-SET-010** — يجب أن توفّر إعدادات المحاضر ستة أقسام كما في REF-B 2.3، وإعدادات الطالب ثمانية أقسام كما في REF-B 2.4
./docs/SAD Document/Resource/UCS_All_Functions_By_Module.md:346:- **FR-NOT-001** — يجب أن يطبّق النظام خريطة الإشعارات كاملة بفئاتها الثماني: AUTH، ADM-LEC، ADM-STD، LEC-STD، STD-LEC، LEC-ADM، STD-ADM، SYS
./docs/SAD Document/Resource/UCS_Project_Handoff_Brief.md:108:| الامتحانات | EXM | question_bank, exam_sessions, submissions | WeightsFinalized |

```

**Tool: bash**

**Input:**
```json
{
  "command": "ls -la docs/engineering; echo \"---\"; sed -n '1,80p' .opencode/context/handoff-protocol.md"
}
```

**Output:**
```
total 27
drwx------. 2 u0_a380 u0_a380 3452 Nov 17 16:48 .
drwx------. 7 u0_a380 u0_a380 3452 Nov 17 20:43 ..
-rw-------. 1 u0_a380 u0_a380 2793 Nov 17 16:15 agent-environment-v2-changelog.md
-rw-------. 1 u0_a380 u0_a380 6293 Nov 17 20:40 agent-environment.md
-rw-------. 1 u0_a380 u0_a380 8154 Nov 17 16:15 agent-evaluation.md
---
# UCS Agent Handoff Protocol

A subagent response is a work product, not an authority source. The receiving agent must inspect the referenced source and relevant code independently.

## Required handoff fields

Every non-trivial specialist handoff must include:

1. **Task and outcome:** what was asked and what this agent completed.
2. **Source references:** exact repository paths and BR/FR/AC or SAD sections consulted.
3. **Scope state:** in accepted MVP / deferred / open / not applicable, with evidence.
4. **Decisions:** accepted decisions, proposals, assumptions, and unresolved owner questions separated.
5. **Files:** inspected, changed, generated, and deliberately not changed.
6. **Contracts/data:** module ownership, public facade, API/event contracts, migrations, indexes, RLS, grants and compatibility impact.
7. **Security/reliability:** tenant context, authorization, PII, audit, idempotency, retries, replay and failure windows as relevant.
8. **Tests:** test-first evidence, exact commands, pass/fail counts, skips, blockers, and coverage gaps.
9. **Risks:** severity, concrete failure scenario, and mitigation.
10. **Next action:** one concrete task for the next role, or explicit “ready for independent review”.

## Handoff sequence

`Requirements brief → Architecture decision/impact → Test matrix → Database/API/event design → Implementation → Security review → Code review → Implementation verification → Traceability/documentation`

Not every small task needs every specialist. The Orchestrator may omit a stage only with a short reason. Security review is mandatory for changes affecting identity, permissions, tenant context, RLS, database roles/grants, public IDs, files, money, attendance tokens, event trust, or audit integrity.

## Parallel work rules

- Parallel read-only analysis is encouraged when scopes are independent.
- Never assign concurrent write tasks that overlap files, migrations, contracts, generated artifacts, or shared configuration.
- Give each write task an explicit file/ownership boundary.
- Require the agent to report its starting Git status and final diff summary.
- Integrate one write task at a time; run checks after integration.
- If a task fails or delegation is unavailable, disclose it. Do not fabricate a handoff.

```

---

## Assistant (Ucs-Orchestrator · DeepSeek V4.1 Flash Free · 488.1s)

_Thinking:_

No eight decisions recorded. I'll flag this as a gap and reconstruct from the ISSUE-003 spec. But before that, let me gather more evidence: git status details (existing changes relevant to ISSUE-003), whether tenant-database.ts is unmodified (it is not in git status -> unmodified from HEAD). So ISSUE-003 remains open.

Check the integration tests: k04 has nested transaction test but no A/B context mismatch test, no worker auth tests. Also confirm there's no failing test yet.

Check `libs/kernel/src/index.ts` exports, and `tools/db/test-db.ts` inTenantTx (test helper) — it may itself use set_config and need change for tests. Also `libs/modules/sample/src/items.ts` withTx call pattern. And `tools/demo/phase0.ts` passing tenantId explicitly inside a context? Let's inspect.

Also need to check whether `TxOptions` has any notion of background authorization. And what "eight decisions" would mean architecturally. I can propose eight decisions in the report as "not found; reconstructed" and ask approval.

Let me now dispatch subagents in parallel for independent read-only reviews: Requirements Analyst (traceability + decisions), Architect (SAD/MVP contradiction), Security Engineer (threat review), QA (test spec), maybe Database Engineer not needed since no schema change (tenant transaction is kernel code; but DB role/RLS impact?). Task routing: this is review-only. I'll use:
- ucs-requirements-analyst: trace ISSUE-003 to BRD/Phase0/SAD/MVP, note missing decisions.
- ucs-architect: boundaries, public API, ADR-25, contradictions.
- ucs-security-engineer: threat model for tenant override and actor impersonation.
- ucs-qa-engineer: integration test matrix.

That's a good set, with specific prompts. But the subagents have fresh context; I should tell them exactly what to read and what to return. They must not modify files. Let me launch them in parallel. Also could use ucs-database-engineer for real-PG test design and role details (inTenantTx helper, app roles). But the change is kernel code, though tests need real PG. QA can handle; but DB Engineer for whether DB-level enforcement can support HTTP vs worker distinction (RLS/GUC) — useful. I'll include Database Engineer too since decisions involve whether TxOptions should be allowed to change GUC and whether worker identity is DB-verified.

Let me also read remaining key files myself in parallel while agents work: tools/db/test-db.ts, sample items, demo usage, worker runtime, kernel index, errors.

Let me first launch subagents.

I have the core evidence. Now dispatching parallel read-only specialist reviews while I inspect the remaining call paths.

**Tool: task**

**Input:**
```json
{
  "description": "Trace ISSUE-003 requirements",
  "subagent_type": "ucs-requirements-analyst",
  "prompt": "READ-ONLY. Do not modify any file. Repository: /data/data/com.termux/files/home/UCS-Project.\n\nTask: produce a source-backed requirements/traceability analysis for ISSUE-003 \"Tenant Context Override\" only. This is a review; no implementation.\n\nRead:\n- AGENTS.md\n- docs/issues/phase0/issues.md — the full ISSUE-003 spec at BOTH occurrences (around lines 165-190 and 815-834), plus ISSUE-004 (RLS trust model) because it is adjacent.\n- docs/SAD Document/HLD/SAD_v2-1.md — §9.2, §9.3, §10 (transaction/pooling), §12 (events), §14 (security), ADR table (ADR-01..ADR-24), SAD-OI list.\n- docs/Implementation Plan/MVP_Implementation_Plan.md — relevant decisions (D-*) and any tenant-context/worker/transaction statements.\n- docs/Implementation Plan/Phase0_Kernel_TDD_Plan.md — K-03, K-04, K-09, K-10 and exit criteria.\n- docs/BRD Document/BRD.md — only if ISSUE-003/tenant isolation/AC-039/audit attribution map to specific FR/BR/AC/NFR IDs.\n- libs/kernel/src/db/tenant-database.ts, libs/kernel/src/context/request-context.ts, libs/kernel/src/context/authn.ts\n- tests/integration/k04-transactions.int.spec.ts, tests/integration/k05-ac039-cross-tenant.int.spec.ts\n- README.md status table (dated snapshot, not proof).\n\nDeliver:\n1. Exact requirement/AC/SAD references that ISSUE-003 maps to (quote IDs and short lines).\n2. Current state per the evidence: what the spec says, what code actually does, what tests exist/missing. Separate specified / implemented / tested / verified.\n3. A short list of genuine ambiguities or open owner decisions in the ISSUE-003 text (e.g. how worker authorization is established, whether userId/correlationId overrides are also forbidden).\n4. IMPORTANT: search the entire repository (including .opencode/, docs/, README.md, Ai/) for any record of \"eight previously approved architectural decisions\" for ISSUE-003, or ADR-25. Report whether such a record exists (exact path/line) or that it is absent. Do not invent the list.\n5. Note any conflict between documents.\n\nReturn a structured handoff with source paths/line numbers and no recommendations to edit."
}
```

**Output:**
```
<task id="ses_e148e7f4fffe3hduNOa649mICL" state="completed">
<task_result>
# Handoff — ISSUE-003 "Tenant Context Override" requirements/traceability analysis

> **Status note:** Maximum steps for this agent have been reached before the final assembly pass. All source reading was completed; this response is the deliverable, written from observed evidence. No files were modified (read-only task). Nothing below is inferred from an unread file; every claim carries an inspected path/line. Items I did **not** verify are labelled NOT RUN.

---

## 1. Exact requirement / AC / SAD references ISSUE-003 maps to

| Source | ID / heading | Short quoted line | Relation to ISSUE-003 |
|---|---|---|---|
| `docs/issues/phase0/issues.md:165-189` | **ISSUE-003** (primary spec) | "يستطيع `options.tenantId` استبدال Tenant الموجود في سياق الطلب" | The defect statement |
| `docs/issues/phase0/issues.md:815-834` | **ISSUE-003** (evidence section) | "تجاوز `tenantId` مؤكد، وكذلك `userId`" ; "لا مقارنة بين `options.tenantId` و`ctx.tenant_id`" | Verified-state record + corrections |
| `docs/issues/phase0/issues.md:59` | Verification table row ISSUE-003 | "التداخل ممنوع أصلاً، والقيمة تأتي من `TxOptions` داخلية لا من مدخل HTTP مباشر" | Scopes severity: internal `TxOptions`, not HTTP input |
| `docs/BRD Document/BRD.md:282` | **FR-OWN-002** | "بيانات كل جامعة معزولة عزلاً كاملاً منطقياً… لا يمكن لأي مستخدم في جامعة الوصول لأي بيان في جامعة أخرى بأي حال" | Governing functional requirement |
| `docs/BRD Document/BRD.md:967` | **AC-039** | "محاولة وصول مستخدم جامعة إلى أي معرّف بيانات في جامعة أخرى تُرجع رفضاً لا نتيجة فارغة، وتُسجَّل كحادثة أمنية" | Acceptance criterion |
| `docs/BRD Document/BRD.md:708` | **NFR-SEC-008** | "فرض عزل كامل بين بيانات الجامعات على مستوى الوصول والاستعلام والنسخ الاحتياطي" | Security NFR |
| `docs/BRD Document/BRD.md:702` | **NFR-SEC-002** | least privilege | Supports worker-transaction scoping |
| `docs/BRD Document/BRD.md:1687-1693` | §18 Tenant Isolation | "يجب ألا يكون وجود `tenant_id` في الطلب وحده كافيًا" | Explicitly says request tenant alone is insufficient |
| `docs/SAD Document/HLD/SAD_v2-1.md:447-467` | **§9.3 عزل المستأجرين بـRLS** | "تُفتح المعاملات حصراً عبر `withTenantTx()`… ويُفحص ذلك بقاعدة Lint" ; "`NULLIF(...,'')` إلزامي" ; item 5: cross-tenant work via `kernel.job_due` "تعالجه الوحدة المالكة بسياق ذلك المستأجر" | The architectural rule ISSUE-003 tests the enforcement of |
| SAD §9.3 item 3, line 464 | AC-039 mechanism | public-id decode → 403 + `SECURITY.CROSS_TENANT_ACCESS` | Explains AC-039 is an *application* boundary, distinct from `withTenantTx` override |
| `docs/SAD Document/HLD/SAD_v2-1.md:431-445` | **§9.2 الأدوار والصلاحيات** | role table, "REVOKE ALL … FROM PUBLIC، ولا BYPASSRLS لأي دور تطبيقي" | Role basis for worker authorization |
| `docs/SAD Document/HLD/SAD_v2-1.md:542-563` | **§10.2/§10.3** | "set_config(...,true) فقط" ; interactive vs background timeouts | Transaction-local context + profile semantics |
| `docs/SAD Document/HLD/SAD_v2-1.md:759-770` | **§12.3 Envelope** | "الأحداث تحمل `tenant_id`، والمستهلك يضبط السياق منها" (§9.3 item 4) | Event-driven tenant context for consumers |
| `docs/SAD Document/HLD/SAD_v2-1.md:910-917` | **§14.2 التفويض** | Kernel guards + "قاعدة البيانات: RLS" | Authorization layers |
| `docs/SAD Document/HLD/SAD_v2-1.md:938-956` | **§14.5 سجل التدقيق** | `audit_entry` has `tenant_id, actor_id, … correlation_id`; write inside unit's transaction | Why `userId`/`correlationId` override is an audit-attribution risk |
| `docs/SAD Document/HLD/SAD_v2-1.md:1320-1343` | **ADR table** | ADR-01…**ADR-24** (ends at ADR-24 "قوالب التنفيذ الإلزامية") | Context: no ADR for tenant-context override |
| `docs/SAD Document/HLD/SAD_v2-1.md:1369-1386` | **SAD-OI list** | SAD-OI-01…17 | **No OI covers tenant-context override / RLS threat model** |
| `docs/Implementation Plan/Phase0_Kernel_TDD_Plan.md:144-158` | **K-04** | T01 `set_config` local; T07 nested rejection; T09 no session SET | The kernel contract ISSUE-003 sits behind |
| `Phase0_Kernel_TDD_Plan.md:130-139` | **K-03** | context fields incl. `tenant_id`; T03 no leak across concurrent tenants | Context trust |
| `Phase0_Kernel_TDD_Plan.md:243-257` | **K-09** | T12 "مستهلك تجريبي يكتب نتيجته بـ`withTenantTx` للمستأجر في الحدث (سياق الحدث لا سياق ثابت)" | Implies explicit worker tenant, but no authorization requirement stated |
| `Phase0_Kernel_TDD_Plan.md:262-275` | **K-10** | T06 "المفتاح محصور بالمستأجر والمستخدم" | Tenant scoping of idempotency |
| `Phase0_Kernel_TDD_Plan.md:375-391` | Coverage map | "SAD §9.3 … → K04، K05" | Traceability map already ties §9.3 to K-04/K-05 |
| `docs/Implementation Plan/MVP_Implementation_Plan.md:97` | §4.1 adopted-as-is | "`FORCE RLS` … و`withTenantTx()` حصراً (SAD §9.3)" | Accepted MVP constraint |
| `MVP_Implementation_Plan.md:35` | Approved decisions | "D-1…D-10 معتمدة" | Decision register does **not** include tenant-context items |
| `docs/issues/phase0/issues.md:191-211` | **ISSUE-004** (adjacent) | "لا يجوز اعتبار GUC وحده حدّاً أمنياً نهائياً ضد اختراق التطبيق" | Explicitly separate issue; trust-boundary, not override |
| `README.md:249` | Status table | "ISSUE-003 … **Open** — `withTenantTx` still accepts `options.tenantId` over an HTTP context" | Dated snapshot, not proof |

**Explicitly absent from issue text:** there is **no** FR/BR/AC ID that names `withTenantTx` override specifically. ISSUE-003 is an engineering remediation task traceable *upward* to FR-OWN-002 / AC-039 / NFR-SEC-008 and SAD §9.3, not to a dedicated requirement ID.

---

## 2. Current state: specified / implemented / tested / verified

### 2.1 What the spec says (`docs/issues/phase0/issues.md:181-189`)
- Separate **HTTP**, **Worker**, and **Administrative cross-tenant** transaction classes.
- HTTP: tenant from authenticated context; reject any differing tenant; never allow `TxOptions` to override context.
- Workers: explicit tenant allowed **with task identity, source, and authorization verification**.
- Admin cross-tenant: explicit, protected path only.
- Tests: A→B must fail; authorized worker for B succeeds; unauthorized worker fails; nested still forbidden.

### 2.2 What the code actually does (implemented state)

**`libs/kernel/src/db/tenant-database.ts`**
- L148: `withTenantTx(options, fn)`.
- L152-160: if no active context, builds a synthetic context with `client: 'worker'`, taking `tenantId`/`userId`/`correlationId` from `options` and recursing. **No task identity, no authorization check, no source field.**
- L162: `if (this.store.transactionDepth() > 0) throw new NestedTransaction();` — nesting guard present.
- **L165: `const tenantId = options.tenantId ?? ctx?.tenant_id ?? null;`** — override confirmed.
- **L166: `const userId = options.userId ?? ctx?.user_id ?? null;`** — user override confirmed.
- **L167: `const correlationId = options.correlationId ?? ctx?.correlation_id ?? null;`** — correlation override confirmed.
- L168: `const timeouts = TIMEOUTS[options.profile ?? 'interactive'];`
- L176-178: `set_config('app.tenant_id'|'app.user_id'|'app.correlation_id', ..., true)` — transaction-local, per SAD §10.2.
- L46 `TxProfile = 'interactive' | 'background'`; L54-65 timeouts only. **No `http`/`worker`/`admin` distinction.**
- L78-93: raw `Executor` wrapper exposes arbitrary `query(sql)` — a caller can re-`set_config` mid-transaction (this is ISSUE-004's finding, `issues.md:844-845`, not ISSUE-003's).
- Because of `??`, passing `tenantId: null` **does not clear** the context tenant; it falls back to context (correction recorded at `issues.md:832`).

**`libs/kernel/src/context/request-context.ts`**
- L14-29: immutable `RequestContext` with `tenant_id`, `user_id`, `correlation_id`, `client`.
- L99-105: `update(patch)` mutates the stored context (frozen object replaced) — the guard uses it post-auth.
- L94-96: `tryGet()` is the branch switch used by `withTenantTx`.

**`libs/kernel/src/context/authn.ts`**
- L11-22: `AuthnPrincipal` carries `tenantId`, `userId`, roles, scope; **no worker/job identity type**.
- L37-51: `StaticAuthnProvider` (test only); L6-9 comment: real ES256 deferred to Phase 1.

**HTTP wiring (relevant to "HTTP must not override")**
- `apps/api/src/context/request-context.middleware.ts:8-33`: context built with only `correlationId`, `idempotencyKey`, `client: 'web'`; comment L16-18 says tenant/user absent, headers never read. Correct.
- `apps/api/src/auth/authn.guard.ts:41-52`: fills `tenant_id`/`user_id` from provider.
- `apps/api/src/sample/sample.controller.ts:29-39`: reads `ctx.tenant_id`, passes `tenantId: ctx.tenant_id` onward.
- `apps/api/src/app.module.ts:57-61`: `withTx: (tenantId, fn) => database.withTenantTx({ tenantId, profile: 'interactive' }, fn)` — **the module receives an unrestricted tenantId and passes it into an overriding API**. Today the caller supplies the context tenant, but nothing in `withTenantTx` enforces that.
- `apps/api/src/idempotency/idempotency.adapter.ts:59-76`: derives `tenantId` from `ctx.tenant_id` then calls `withTenantTx({ tenantId, userId, profile: 'interactive' })` — same pattern, unenforced.

**Worker wiring**
- `apps/worker/src/runtime/audit-chain.service.ts:60-71`: iterates **all tenants** from `platform.tenant` and runs `buildContext({ tenantId: tenant.id, client: 'worker' })` — no job identity/authorization.
- L80-86: opens a **raw `pg` transaction** on `#chainer` and calls `audit.chain_pending($1)` directly — bypasses `withTenantTx` entirely (legitimate for the chainer role, but shows the worker path does not use the tenant helper).
- `apps/worker/src/runtime/relay-loop.service.ts:57-63`: `buildContext({ client: 'worker' })` with **no tenant**.
- `libs/platform/messaging/src/consumer.ts:468-473`: consumer sets `app.tenant_id` from `event.tenantId` on its own connection — **another path that sets tenant context outside `withTenantTx`**.
- `apps/worker/src/runtime/consumer-registry.service.ts:48-52`: zero subscriptions in Phase 0.

### 2.3 What tests exist

| Test | File / lines | Covers ISSUE-003? |
|---|---|---|
| K04-T01 tenant inside tx | `tests/integration/k04-transactions.int.spec.ts:40-61` | Proves `options.tenantId` is applied; proves context fallback when `{}`. **Does not** test A-context + B-option. |
| K04-T02 no leak after COMMIT | `:63-81` | Not override. |
| K04-T03 rollback | `:83-105` | No. |
| K04-T04/T05 P-05 | `:107-139` | No. |
| K04-T06 no raw client | `:141-153` | No. |
| **K04-T07 nested rejection** | `:155-169` | Confirms the "nested is already forbidden" correction (`issues.md:831,834`). |
| K04-T08 timeouts | `:172-213` | Confirms `profile` is timeouts-only. |
| K04-T09 PgBouncer | `:215-228` | No. |
| AC-039 foreign public id 403 + audit | `tests/integration/k05-ac039-cross-tenant.int.spec.ts:101-174` | Application-level AC-039; **module-level, not HTTP**; asserts 403 not 404; audit row attributed to caller tenant. |
| K05-T11 all-routes sweep | `:176-244` | Route classification; no tenant-context override. |
| RLS behaviour | `tests/integration/k05-rls.int.spec.ts` (grep: lines 62, 137, 184 use `set_config`) | RLS, not helper override. |

### 2.4 Explicitly missing tests (confirmed absent by grep)
- **No test** where an active HTTP context tenant A calls `withTenantTx({ tenantId: B })` and is rejected. (Grep for `TENANT_B` in `k04-transactions.int.spec.ts`: none.)
- **No test** for authorized worker tenant B succeeding.
- **No test** for unauthorized worker tenant B failing.
- **No test** that `userId` / `correlationId` cannot be overridden (audit impersonation).
- **No test** that `tenantId: null` does or does not clear context.
- **No HTTP-level AC-039 test** through the Nest controller/guard (the existing test injects `deps.withTx` with a client-side `inTenantTx`, per `k05-ac039-cross-tenant.int.spec.ts:53-57`). README exit criterion #2 (`README.md:302`) demands the HTTP route test; that is not evidenced by this test.

### 2.5 Specified vs implemented vs tested vs verified — summary

| Dimension | State |
|---|---|
| **Specified** | Yes — `issues.md:165-189` + `815-834`; remediation guidance in `issues.md:644-653` ("المرحلة A" places ISSUE-003 3rd). |
| **Implemented** | **No.** `tenant-database.ts:165-167` still override; `TxProfile` has no HTTP/worker/admin split; synthetic worker context has no identity/authorization. |
| **Tested** | **Partially.** Nested-transaction prohibition tested (`k04:155-169`). Override negative tests and worker authorization tests absent. |
| **Verified** | **No.** README status `Open` (`README.md:249`); git log shows no ISSUE-003 commit (latest remediation commit `9dc01ee` covers ISSUE-001/002/006 only). Tests were **NOT RUN** in this review (read-only; integration tests require PostgreSQL, which I did not provision). I make no claim of green/red. |

---

## 3. Genuine ambiguities / open owner decisions in the ISSUE-003 text

1. **How is worker authorization established?** Spec says workers may specify tenant "مع تسجيل هوية المهمة ومصدرها والتحقق من التفويض" (`issues.md:184-185`). It does not say *what* the identity is (job row? signed job token? worker role allowlist?), *who* verifies, or where the allowlist lives. No `kernel.job_due`/worker-identity schema exists (SAD §9.3 item 5 names `kernel.job_due` but K-12 timers are unimplemented per `README.md:283`). **Owner decision required.**
2. **Does the rule also forbid `userId` and `correlationId` overrides, or only `tenantId`?** The evidence section explicitly flags `userId` (L166) and `correlationId` (L167) as also overridden and calls it actor impersonation in audit (`issues.md:822-823`), but the **solution text (L181-186) speaks only of tenant**. Whether actor/correlation overrides must be blocked (and whether a worker may legitimately set a system actor) is unstated. **Owner decision required.**
3. **What is "administrative cross-tenant transaction"?** L185-186 requires an "explicit, protected path" but defines neither its actor (Owner? platform? `app_platform`?) nor its authorization model. BRD FR-OWN-003 (`BRD.md:284`) says the Owner must NOT see operational tenant data, which constrains what this path may do. **Owner decision required.**
4. **Is `tenantId: null` supposed to mean "clear" or "inherit"?** Correction at `issues.md:832` notes `??` means passing `null` does not clear. Which semantic is required is not stated. **Ambiguity.**
5. **Exact failure contract.** "يجب أن يفشل" — which error type/HTTP status? No code exists for a context-conflict error (`libs/shared/src/errors.ts` has `NestedTransaction`, `CrossTenantAccess`, `NotFound`, `TxBoundaryViolation`; no conflict error was observed). **Ambiguity.**
6. **Where does enforcement live?** In `withTenantTx` itself, in a caller-side guard, via `TxProfile`, or via a new typed API? ISSUE-003 says "separate HTTP/Worker/Admin transactions" but the accepted SAD §9.3/§10.3 only defines `interactive` vs `background` *timeouts*. Choosing a new profile taxonomy is an architecture decision not in the ADR table.
7. **Scope of "request"** — does an event consumer processing `tenant_id` from an envelope count as a "worker" requiring authorization, given SAD §9.3 item 4 says the consumer simply sets context from the event? There is a potential tension (see §5).

---

## 4. Search result: "eight previously approved architectural decisions" / ADR-25

**No such record exists in the repository.** Exhaustive searches returned no match:

- Searched terms: `eight previously`, `approved architectural`, `architectural decisions`, `previously approved`, `8 decisions`, `eight approved`, `ثماني قرار`, `ثمانية قرار`, `قرارات معمارية`, `قرارات معتمدة`, `ADR-25`, `ADR 25`, `adr_25`, `ADR-2[5-9]`, `D-1[1-9]`.
- Scope: whole repo excluding `node_modules`/`.git`, plus explicit re-runs over `docs/`, `.opencode/` (incl. `.opencode/context/`, agents, workflows, templates), `Ai/` (incl. the overlay ZIP contents), `README.md`, `AGENTS.md`, `session-ses_e15c.md`, `env-fix.md`.
- Only `ISSUE-003` occurrences anywhere: `docs/issues/phase0/issues.md:59,165,648,815`, `README.md:249`, `Ai/UCS-Project-main/README.md:242` (note: `AI/.../README.md:292` has a *different* line about "reject an `options.tenantId` on an HTTP request that differs", read during grep; no decision list), and `Ai/.../README.md:242`.
- **ADR register ends at ADR-24** (`SAD_v2-1.md:1320-1343`); `docs/issues/phase0/issues.md:1180` states "سجل القرارات وADR-01..ADR-24 موجودان **داخل** SAD (`:57`, `:1316`)".
- The only "eight" references in docs are unrelated (notifications categories, dashboard cards, settings sections, "ثماني وحدات" historical plan row at `MVP_Implementation_Plan.md:11`, and ISSUE-020 "الأهداف الثمانية" at `issues.md:76`).
- `MVP_Implementation_Plan.md:12,35` record approved decisions as **D-1…D-10** only.

**Conclusion:** the "eight previously approved architectural decisions for ISSUE-003" and **ADR-25 do not exist** in this repository. I did not invent a list. If the owner believes they were approved elsewhere, that source must be supplied.

---

## 5. Conflicts / tensions between documents

1. **SAD §9.3 item 4 vs ISSUE-003 worker authorization.** SAD: "الأحداث تحمل `tenant_id`، والمستهلك يضبط السياق منها" (event-driven, no authorization step described). ISSUE-003: workers need "هوية المهمة ومصدرها والتحقق من التفويض". The issue adds a control the accepted SAD does not specify. Current code follows SAD (`consumer.ts:471`) and has no authorization. Not a contradiction of fact, but a **scope addition relative to accepted architecture** → owner decision.
2. **SAD §9.3 item 5 vs ISSUE-003 admin path.** SAD: all cross-tenant work is per-tenant `kernel.job_due`, handled by the owning module in that tenant's context. ISSUE-003 additionally permits an "administrative cross-tenant transaction". SAD does not define such a path. **Tension.**
3. **`README.md:249` vs `README.md:302` (exit criteria).** README marks ISSUE-003 Open but lists the AC-039 *HTTP* route test as a Phase 0 exit criterion; only a module-level test exists (`k05-ac039-cross-tenant.int.spec.ts:53-57`). The README status is a dated snapshot (`README.md:220` "committed 2026-11-17`") and must not be read as proof either way.
4. **`issues.md:59` vs `issues.md:177-179` (severity framing).** Row 59 says the value comes from internal `TxOptions`, "not a direct HTTP input"; the body still describes "قد يكون الطلب تابعاً للجامعة A". Not a contradiction, but the body can be read as an external-attacker path when the verified record says it is an internal-API footgun plus worker path.
5. **ISSUE-003 vs ISSUE-004 boundary.** ISSUE-003 is the *helper's override precedence*; ISSUE-004 is the *RLS/GUC trust model* and the raw `Executor` allowing `set_config` mid-transaction (`issues.md:198-211`, `844-845`). Fixing ISSUE-003 does not fix ISSUE-004 and vice versa; `tenant-database.ts:78-93` remains an escape hatch either way. Documents treat them as separate and both P1.
6. **`Phase0_Kernel_TDD_Plan.md:158`** asserts "لا مسار شيفرة يصل إلى قاعدة البيانات دون `withTenantTx`" (enforced by ESLint/TS). Observed code contradicts this: `consumer.ts:468-473`, `audit-chain.service.ts:80-86`, and `tools/db/test-db.ts:148-155` all issue `BEGIN`/`set_config` directly. This is a **document-vs-code conflict**, not ISSUE-003 itself, but it invalidates any argument that "all transactions go through the helper".

---

## 6. Requirement-to-acceptance matrix (ISSUE-003)

| # | Requirement (source) | Acceptance scenario | Current coverage | Status |
|---|---|---|---|---|
| R1 | HTTP request context A + `options.tenantId = B` rejected (`issues.md:182-183`) | request fails, no tenant-B data touched | none | **Missing** |
| R2 | HTTP request tenant taken from authenticated context (`issues.md:183`; `authn.guard.ts:43-52`) | context tenant == `app.tenant_id` | implicit via controller (`sample.controller.ts:31-37`), not enforced in helper | **Partial / unenforced** |
| R3 | Nested transactions remain forbidden (`issues.md:189`) | `withTenantTx` in `withTenantTx` throws | `k04:155-169` | **Tested** |
| R4 | Authorized worker for B succeeds (`issues.md:188`) | worker tx with B works | no worker auth model; synthetic context (`tenant-database.ts:152-160`) | **Missing (blocked on §3.1)** |
| R5 | Unauthorized worker for B fails (`issues.md:188`) | unauthorized tx rejected | none | **Missing** |
| R6 | Worker identity/source recorded (`issues.md:184`) | task identity + provenance audited | none | **Missing** |
| R7 | Admin cross-tenant path is explicit + protected (`issues.md:185-186`) | path requires privileged actor; audited | none; no Owner admin path in code | **Missing (undefined)** |
| R8 | Actor impersonation via `options.userId` prevented (`issues.md:822-823`) | override rejected; audit `actor_id` == context user | `tenant-database.ts:166`; audit reads context | **Missing (ambiguous, §3.2)** |
| R9 | `correlationId` override prevented (`issues.md:822`) | audit correlation == request correlation | `tenant-database.ts:167` | **Missing (ambiguous)** |
| R10 | AC-039: foreign public id → 403 + `SECURITY.CROSS_TENANT_ACCESS` (`BRD.md:967`) | 403 not 404, audit row | `k05-ac039:101-174` (module-level) | **Tested (module), HTTP unverified** |
| R11 | HTTP != worker != admin transaction classes (`issues.md:181-182`) | distinct profiles/gates | `TxProfile` = timeouts only (`tenant-database.ts:46,54-65`) | **Missing** |

---

## 7. Actors, permissions, data ownership, lifecycle rules established by sources

- **Actors:** HTTP user (authenticated principal from `AuthnGuard`), background worker (relay, consumer, audit chainer), platform/owner admin (BRD FR-OWN-001/003/006, `BRD.md:280-287`), DB roles `app_*`, `app_relay`, `app_audit_chainer`, `app_platform`, `reporting_reader`, `audit_reader`, `ops_operator`, `migrator` (SAD §9.2, `431-443`).
- **Permissions:** non-superuser, non-BYPASSRLS application roles (SAD §9.2 L445); `REVOKE ALL FROM PUBLIC`; Owner may not view operational tenant data (FR-OWN-003), all Owner actions audited independently (FR-OWN-006).
- **Data ownership:** every business table carries `tenant_id`, RLS `USING`/`WITH CHECK` equal to `NULLIF(current_setting('app.tenant_id',true),'')::uuid` (SAD §9.3 L451-453); index leading column `tenant_id` (L463); `audit_entry` carries `tenant_id`, `actor_id`, `correlation_id` (SAD §14.5 L943-944); tenant record owned by Tenancy (§9.6 L494).
- **Lifecycle/state:** no tenant-context state machine is defined; context is per-request immutable (`request-context.ts:14-29`), transaction-local settings (`tenant-database.ts:176-178`), cleared on COMMIT (K04-T02, tested `k04:63-81`).
- **Audit:** audit writes inside the unit-of-work transaction (SAD §14.5 L951; K07-T01 `Phase0:203`), except the AC-039 security event which must survive the refused request and is written in its own transaction (`libs/modules/sample/src/items.ts:54-82`; `k05-ac039:130-144`).
- **Idempotency:** key scoped to `(tenant_id, key)` (K10-T05/T06, `Phase0:271-272`); tenant derived from context (`idempotency.adapter.ts:60-68`).

---

## 8. Scenarios not covered by any test (for the eventual test matrix)

- **Happy path:** worker with explicit tenant B and valid task authorization writes successfully.
- **Validation:** `options.tenantId` = malformed UUID; `''`; `null` (inherit vs clear — undecided).
- **Authorization:** HTTP context A → option B; context A → option `undefined` (inherit, works today); context A → `null` (inherits A today, per `??`).
- **Cross-tenant:** A-context request that reaches DB with B tenant — must be impossible after fix; today possible if a module passes B.
- **Concurrency/retry:** 100 concurrent requests with different tenants (`K03-T03` exists in `context.spec.ts` per traceability, but not for override); worker retry must not switch tenant.
- **Failure:** worker without authorization must fail closed, and must not leave a partially-written audit row attributed to the wrong actor.
- **Audit attribution:** `app.user_id`/`app.correlation_id` must equal context values even when options are supplied.

---

## 9. Verification performed in this review

| Command / check | Result |
|---|---|
| Read all listed sources | PASS (read-only) |
| Grep for ADR-25 / eight decisions across repo incl. `.opencode/`, `docs/`, `Ai/`, `session-*.md` | PASS — **no match** |
| Grep for override negative test in `k04` | PASS — none found |
| Integration/unit test execution | **NOT RUN** (read-only review; PostgreSQL not provisioned; no green/red claimed) |
| Any file modification | None (read-only honored) |

---

## 10. Suggested next specialist and handoff

Per `.opencode/templates/task-handoff.md` (which exists at `.opencode/templates/task-handoff.md` per `ls .opencode/` / `git status`; I did not read its body inside this pass — treat the structure below as populated from the required fields named in `AGENTS.md` §8):

**Handoff → `ucs-architect` (primary), with `ucs-security-engineer` review.**

Reason: the blocking unknowns in §3.1–§3.6 are **architecture/authorization decisions** (worker identity model, admin cross-tenant path, profile taxonomy, null semantics), not implementation details. `ucs-requirements-analyst` cannot resolve them; they require an owner-approved ADR (which does **not** currently exist — there is no ADR-25).

```
Task: ISSUE-003 Tenant Context Override — architecture decision + TDD plan (read-only analysis stage complete)
Sources:
  - docs/issues/phase0/issues.md:165-189, 815-834, 59, 648
  - docs/BRD Document/BRD.md:282 (FR-OWN-002), 967 (AC-039), 708 (NFR-SEC-008), 1687-1693 (§18)
  - docs/SAD Document/HLD/SAD_v2-1.md:431-467 (§9.2/§9.3), 542-563 (§10.2/10.3), 759-770 (§12.3), 910-917 (§14.2), 938-956 (§14.5), 1320-1343 (ADR-01..24), 1369-1386 (SAD-OI-01..17)
  - docs/Implementation Plan/MVP_Implementation_Plan.md:35, 97
  - docs/Implementation Plan/Phase0_Kernel_TDD_Plan.md:130-158 (K-03/K-04), 243-275 (K-09/K-10), 375-391
Current state (verified by inspection):
  - libs/kernel/src/db/tenant-database.ts:165-167 override tenantId/userId/correlationId
  - :152-160 synthetic worker context has no identity/authorization
  - :46/54-65/168 TxProfile = timeouts only (no HTTP/worker/admin split)
  - Nested guard :162 works; tested at tests/integration/k04-transactions.int.spec.ts:155-169
  - No A→B override test, no authorized/unauthorized worker test
  - AC-039 tested only at module level (tests/integration/k05-ac039-cross-tenant.int.spec.ts), not through HTTP
  - README.md:249 marks ISSUE-003 Open (dated snapshot)
  - Direct tenant-context paths outside withTenantTx: libs/platform/messaging/src/consumer.ts:468-473; apps/worker/src/runtime/audit-chain.service.ts:80-86
Decisions required (no record exists, must not be invented):
  1. Worker task identity/source/authorization model (K-12/kernel.job_due absent)
  2. Whether userId and correlationId overrides are also forbidden
  3. Definition + permission model of the administrative cross-tenant path
  4. tenantId:null semantics (inherit vs clear)
  5. Error contract/type for context/tenant conflict
  6. Enforcement location (withTenantTx vs profile vs caller guard)
Verification NOT RUN: integration/unit tests (read-only review). No test green/red claimed.
Next action: owner decision on items 1-6; then ADR; then TDD red test (A-context + B-option must fail) in k04.
```

---

## 11. Remaining tasks not completed in this pass

1. **Did not read** `.opencode/templates/task-handoff.md` body to populate its exact field names (inferred structure from `AGENTS.md` §8).
2. **Did not read** `docs/issues/phase0/issues.md` §14 beyond ISSUE-007 (lines 930+) — not required for ISSUE-003, but the tail (1260-1287) final assessment was not quoted.
3. **Did not read** `tools/db/test-db.ts` lines 1-130 (only `inTenantTx`), nor the full `consumer.ts` — enough to establish the direct-`set_config` path, but not a complete audit.
4. **Did not run** `npm test`, `typecheck`, `lint`, or the integration suite — no pass/fail claim made.
5. **Did not inspect** `docs/BRD Document/BRD.md` for any BR-007/AC-054 audit-attribution wording beyond grep hits; ISSUE-003→audit attribution mapping therefore rests on SAD §14.5 and `issues.md:822-823`, not on a BRD BR ID.

**Recommendation:** authorize the `ucs-architect` + `ucs-security-engineer` pair to resolve items 1-6 as an explicit owner decision (there is **no** ADR-25 today), then schedule `ucs-backend-engineer` for a TDD red test before any change to `tenant-database.ts`.
</task_result>
</task>
```

**Tool: task**

**Input:**
```json
{
  "description": "Architecture review ISSUE-003",
  "subagent_type": "ucs-architect",
  "prompt": "READ-ONLY. Do not modify any file. Repository: /data/data/com.termux/files/home/UCS-Project.\n\nTask: architecture review of a proposed ISSUE-003 remediation (tenant-context override in withTenantTx). No implementation.\n\nRead:\n- AGENTS.md, .opencode/context/source-map.md, .opencode/context/repository-map.md\n- docs/SAD Document/HLD/SAD_v2-1.md (accepted architecture): §9.2/§9.3 (roles/RLS/set_config), §10 (transactions/pools/background), §12 (events), §14, ADR-01..ADR-24 and SAD-OI list. Note ADR-25 does NOT appear to exist — confirm.\n- docs/Implementation Plan/MVP_Implementation_Plan.md (accepted scope/sequence; do not expand or shrink it)\n- docs/Implementation Plan/Phase0_Kernel_TDD_Plan.md (K-03/K-04/K-09/K-10)\n- docs/issues/phase0/issues.md ISSUE-003 and ISSUE-004 sections\n- libs/kernel/src/db/tenant-database.ts; libs/kernel/src/context/request-context.ts; libs/kernel/src/context/authn.ts; libs/kernel/src/index.ts\n- apps/api/src/app.module.ts; apps/api/src/idempotency/idempotency.adapter.ts; apps/worker/src/runtime/audit-chain.service.ts; apps/worker/src/worker.module.ts; libs/platform/messaging/src/consumer.ts (tenant context handling); libs/platform/messaging/src/relay.ts\n- libs/modules/sample/src/items.ts; tools/demo/phase0.ts; tools/db/test-db.ts\n- tests/integration/k04-transactions.int.spec.ts; tests/integration/k05-ac039-cross-tenant.int.spec.ts\n- .dependency-cruiser.cjs\n\nAssess and report:\n1. Module ownership and whether a fix belongs in libs/kernel (tenant-database) alone, or also API/worker/consumer. Identify every current caller that passes tenantId/userId explicitly.\n2. Proposed public API changes for TxOptions / withTenantTx that separate HTTP request transactions, background worker transactions, and explicit administrative cross-tenant transactions — without breaking accepted architecture (PgBouncer transaction-local set_config, no nested tx, P-05 guard, no raw client exposure).\n3. Architectural contradictions/risks in the ISSUE-003 spec vs SAD v2.1 and the MVP plan (e.g. \"worker authorized for tenant B\" has no current authorization source; audit attribution; consumer path sets GUC directly).\n4. Whether an ADR is required; whether ADR-25 is the next free ID; what it must record. Do not create it.\n5. Backward-compatibility implications for existing callers/tests.\n6. Any implementation-order constraints.\n\nReturn a structured handoff with exact file/line evidence and clearly label accepted vs proposed vs open. Do not edit anything."
}
```

**Output:**
```
<task id="ses_e148e713fffeEzzc21w401Z8HV" state="completed">
<task_result>
# UCS Task Handoff: ARCHITECTURE REVIEW — ISSUE-003 remediation (`withTenantTx` tenant override)

## 1. Task and outcome

- **Requested outcome:** Read-only architecture review of a proposed ISSUE-003 remediation (tenant-context override in `withTenantTx`), with decisions on ownership, API shape, contradictions, ADR need, backward compatibility and implementation order. **No implementation.**
- **Work completed:** Inspected the live repo, `.dependency-cruiser.cjs`, kernel/API/worker/consumer code, migrations, tests, tooling, SAD v2.1, MVP plan, Phase 0 plan and the ISSUE-003/004 text.
- **Current state:** **Proposed / partly Open** — the defect is confirmed; the remediation approach is not yet decideable without owner input (§5, §8).
- **No files changed.** (`git status` shows a pre-existing dirty working tree of agent-config/docs/apps/libs files; I did not touch it.)

---

## 2. Source references and scope

| Source path / section / ID | What it establishes | How it applies |
|---|---|---|
| `SAD_v2-1.md` §7.1 (l.361-370), §7.3 (l.376-388) | AuthN Context → ALS; `tenant_id`/`user_id`/`roles`/`permission_scope` in request context | Tenant identity source of truth |
| `SAD_v2-1.md` §8.1 (l.394-398) | Read via `*.public.ts`; **no external call inside a tx; P-05** | Guard must remain in Kernel |
| `SAD_v2-1.md` §9.2 (l.431-445) | Role per module; `app_*` DML; **REVOKE ALL FROM PUBLIC; no BYPASSRLS** | Authorization baseline is DB-role-based |
| `SAD_v2-1.md` §9.3 (l.447-467) | FORCE RLS + `NULLIF`; **item 1 (l.462): transactions open *exclusively* via `withTenantTx()`/`tenant_tx()`**; item 4 (l.465) events carry `tenant_id` and consumer sets context from it; **item 5 (l.466): cross-tenant work is `kernel.job_due` per (task, tenant) processed in that tenant's context** | Directly constrains the fix |
| `SAD_v2-1.md` §10.2 (l.542-550) | `set_config(...,true)` only; no session SET; external I/O inside tx forbidden (P-05) | Must not be broken |
| `SAD_v2-1.md` §10.3 (l.552-563) | Interactive vs background timeouts | `profile` is a timeout concept only |
| `SAD_v2-1.md` §12.2 (l.721-740), §12.3 (l.759-768) | One Relay, tenantless/global; event envelope carries `tenant_id` | Relay is a legitimate cross-tenant exception |
| `SAD_v2-1.md` §14.5 (l.938-956) | `audit.append(...)` inside the module tx; chain per tenant | Audit attribution risk |
| `SAD_v2-1.md` §25 (l.1316-1343) | ADR register; **last entry is ADR-24 (l.1343)** | ADR-25 is next free |
| `SAD_v2-1.md` §27 (l.1370-1390) | SAD-OI-01…SAD-OI-17 | New model may need SAD-OI-18 |
| `MVP_Implementation_Plan.md` §3.1 (l.69), §4.1 (l.97), §5 Phase 0 (l.146-155), §7 (l.260-266) | Phase 0 scope: `withTenantTx` + P-05; `withTenantTx()` exclusively; no worker-ACL in scope | No MVP scope change |
| `Phase0_Kernel_TDD_Plan.md` K-03 (l.130-142), K-04 (l.144-158), K-09 (l.243-260), K-10 (l.262-277) | K04-T01/T06/T07/T09; **K09-T12 (l.257): consumer writes via `withTenantTx` for the event's tenant**; K10 in-tx idempotency | Acceptance obligations |
| `docs/issues/phase0/issues.md` ISSUE-003 (l.165-189), evidence (l.815-834); ISSUE-004 (l.191-211), evidence (l.836-854); verification log (l.59) | Confirms tenantId **and userId** override; synthetic worker context has no job identity/authorization; spec demands worker authorized/unauthorized tests | Diagnostic source, not proof |
| `.dependency-cruiser.cjs` l.4-13, l.15-34, l.45 | Module→module rule still lists `index.ts`; kernel/platform/shared rules; tests excluded | Enforcement gap (see §2a) |
| `libs/kernel/src/db/tenant-database.ts` l.35-44, 54-65, 148-197, 203-211 | `TxOptions`, timeouts, `withTenantTx`, P-05 | Fix site |
| `libs/kernel/src/context/request-context.ts` l.81-131; `authn.ts` l.11-64; `index.ts` l.1-7 | Context store/update/depth; principal; public exports | Public contract |
| `apps/api/src/app.module.ts` l.57-61; `idempotency.adapter.ts` l.63-69; `sample.controller.ts` l.30-42 | HTTP wiring, explicit tenant | Callers to migrate |
| `libs/modules/sample/src/items.ts` l.23-27, 62-124; `sample.public.ts` | Module tx contract `withTx(tenantId, fn)` | Cross-module contract |
| `apps/worker/src/runtime/audit-chain.service.ts` l.61-103; `relay-loop.service.ts` l.29-35, 60-64 | Raw pool / no tenant; relay tenantless | Bypass paths |
| `libs/platform/messaging/src/consumer.ts` l.3, 465-542 | Sets GUC directly; no `withTenantTx`, no `app.user_id`, no nesting guard/P-05 | Bypass path |
| `tools/db/test-db.ts` l.114-166; `tools/demo/phase0.ts` l.164-586; `tools/generators/module/generate.ts` l.383, 644-652, 1577 | Mirrors/generator spread the explicit-tenant shape | Compatibility + generator order |
| `tests/integration/k04-transactions.int.spec.ts` (l.42-220), `k05-ac039-cross-tenant.int.spec.ts` (l.53-57) | Current tests depend on explicit tenant | Backward-compat proof |

**Status:** In accepted MVP (Phase 0 / Phase A security). **No scope expansion is required to fix the override**; a per-tenant worker authority model would be new design (see §3, §8).
**Related IDs:** ISSUE-003, ISSUE-004, ISSUE-012; K-04, K-09/K09-T12, K-10; SAD §9.3, §10.2, §14.5; AC-039.

### 2a. Current **executable** enforcement vs **intended** architecture

- **Enforced today:** `check:boundaries` = `depcruise --config .dependency-cruiser.cjs apps libs tools` (`package.json` l.26), included in `npm run check` (l.36). Rules exist for: module→module, kernel→modules/platform, shared→anything, platform→modules, no-circular.
- **NOT fully enforced (gap):** the "public-facade-only" intent is weaker than the comment. `.dependency-cruiser.cjs` l.11 `pathNot` still includes `'^libs/modules/[^/]+/src/index\\.ts$'`, so **`src/index.ts` is still an allowed module import target**. Do not describe the `*.public.ts`-only rule as enforced. (Also, the rule's `from` is only `^libs/modules/…`; `apps/api` importing `@ucs/module-sample` is unrestricted, and tests are excluded by l.45.)
- **Not enforced at all:** no rule forbids `SELECT set_config('app.tenant_id', …)` outside the kernel; no rule requires the kernel transaction helper; no rule forbids explicit `tenantId` in API code. These must be added as executable checks, not prompt rules.

---

## 3. Requested assessments

### 3.1 Module ownership — Kernel alone, or also API/worker/consumer?

**Decision: Kernel owns the mechanism, but a Kernel-only fix is insufficient.** `[ACCEPTED]` ownership = Kernel (`libs/kernel/src/db/tenant-database.ts`); `[OPEN]` whether the authority model is in scope.

- Kernel must own: `TxOptions` shape, tenant-source rule, nesting guard (l.162), P-05 (l.203-211), transaction-local `set_config` (l.176-178), timeouts (l.181-185), and Executor-only surface (l.76-93). SAD §9.3 item 1 (l.462) makes `withTenantTx` the sole entry point, and §7.2 (l.374) forbids business logic/tables in Kernel. 
- Kernel **cannot** own "is worker X authorized for tenant B": there is no such source anywhere in the repo (see §3.3).

**Every current caller that passes `tenantId`/`userId` explicitly:** `[VERIFIED by inspection]`

| Caller | Evidence | Passes |
|---|---|---|
| API `SAMPLE_DEPS` factory | `apps/api/src/app.module.ts:59-60` | explicit `tenantId`, `profile:'interactive'` |
| API idempotency adapter | `apps/api/src/idempotency/idempotency.adapter.ts:68-69` | explicit `tenantId`, `userId` (read from ctx, but still explicit) |
| Sample module contract | `libs/modules/sample/src/items.ts:25-26`; calls at `:68`, `:97`, `:112` | explicit `tenantId` via `withTx(tenantId, fn)` |
| Sample controller (indirect) | `apps/api/src/sample/sample.controller.ts:35-42` | passes `ctx.tenant_id` into module |
| Demo | `tools/demo/phase0.ts:164, 200, 222, 423, 521, 574, 586` | explicit `tenantId` (and `userId` at 423/574) |
| Integration K-04 | `tests/integration/k04-transactions.int.spec.ts:42, 51, 65, 73, 85, 90, 100, 109, 130, 143, 158-159, 165, 174, 193, 206, 220` | explicit `tenantId` |
| Test DB mirror | `tools/db/test-db.ts:131-166` | explicit `tenantId`/`userId` |
| Generator template | `tools/generators/module/generate.ts:383, 644-652` | generates the same explicit-tenant shape; `:1577` writes GUC directly |

**Bypass paths that never call `withTenantTx` (must be included in the architecture decision):**

- **Consumer** sets GUC itself: `libs/platform/messaging/src/consumer.ts:471-476` — `set_config('app.tenant_id', event.tenantId)`; no `app.user_id`; no nesting guard; no `idle_in_transaction_session_timeout`; no P-05 marker. This contradicts SAD §9.3 item 1, though K09-T12 (Phase0 l.257) expects the consumer to write "via `withTenantTx` for the event tenant".
- **Audit chainer** uses a raw `Pool` and passes `tenantId` as a function argument: `apps/worker/src/runtime/audit-chain.service.ts:81-88`; tenant list from `platform.tenant` (`:61-64`). This is a legitimate cross-tenant role path per SAD §14.5, but must be an explicit documented exception.
- **Relay** is tenantless/global by design: `libs/platform/messaging/src/relay.ts:100-165`; supported by SAD §12.2.
- **Test harness** writes GUC directly: `tools/db/test-db.ts:151-155`; also `tests/integration/k05-rls.int.spec.ts:137`, `k07-audit.int.spec.ts:41,54,70,139`, `k16-audit-verify-segments.int.spec.ts:77`.

**Recommendation:** Keep the mechanism in Kernel, but the remediation must also touch API wiring, the sample module facade contract, the generator template, and the platform consumer (or explicitly record consumer/relay/audit-chain as exceptions). Do **not** put a tenant ACL in Kernel tables: SAD §7.2 (l.374) forbids Kernel business tables.

### 3.2 Proposed `TxOptions` / `withTenantTx` API

**Accepted constraints to preserve:** transaction-local `set_config(...,true)` (SAD §9.3 l.456; §10.2 l.546; code l.176-178); no nested tx (l.162; K04-T07); P-05 (l.203-211; K04-T04/T05; SAD §8.1 l.398); no raw client (l.76-93; K04-T06); no session `SET` (K04-T09).

**Key structural bug to fix first:** `tenant-database.ts:152-160` fabricates a `client:'worker'` context for *any* caller with no bound context, and `:164-168` uses `??`, so:
- an explicit `tenantId`/`userId` always wins;
- `tenantId: null` does **not** clear the context (issues.md:832);
- a request path that loses its context falls back to an explicit tenant instead of failing closed (a fail-open design).

**Proposed API (recommended): discriminated `TxOptions` by intent, with `profile` kept purely for timeouts.** `[PROPOSED]`

```ts
type TxIntent =
  | { kind: 'request' }        // tenant/user/correlation come ONLY from bound context
  | { kind: 'background'; tenantId: string; userId?: string|null; job: BackgroundJobRef }
  | { kind: 'administrative'; tenantId: string; actorId: string; reason: string; ticketRef?: string };
interface TxOptions {
  intent: TxIntent;
  profile?: TxProfile;         // timeouts only (unchanged)
  now?: () => Date;
}
```

Rules:
- `request`: no `tenantId`/`userId`/`correlationId` override at all (type-level and runtime). Missing context or missing `ctx.tenant_id` → throw (fail closed); **delete** the synthetic-worker fallback for this intent.
- `background`: explicit `tenantId` required; must carry a **non-forgeable job identity** (`BackgroundJobRef`) and be rejected when a request context is bound (an HTTP handler must never reach the background path).
- `administrative`: explicit/audited, per-tenant, rejected from request context; writes an audit entry (see §3.3).
- All intents still: one connection, `BEGIN`, transaction-local config, `COMMIT/ROLLBACK`, `exitTransaction`, `release`; nested guard; P-05 intact; background auto-selects `background` timeouts so callers cannot forget.

**Viable alternatives (for the ADR):**
- **(B) Separate methods:** `withRequestTx(fn)`, `withBackgroundTx({tenantId, job}, fn)`, `withAdministrativeTx(...)`. Clearer intent separation, but larger Kernel surface and generator/template churn.
- **(C) Capability token:** a `TenantScope` object minted only by trusted layers (`RequestScope.fromPrincipal`, `WorkerScope.forJob`, `AdminScope.forTenant`), so a bare UUID can never be passed. Strongest against accidental misuse, but the biggest change and requires an ADR + new Kernel exports.

Do **not** overload `profile` as the security selector: today `TxProfile` only switches `TIMEOUTS` (`tenant-database.ts:46, 54-65, 168`), and ISSUE-003 evidence confirms it does not separate HTTP/worker/admin (issues.md:827-828).

**Important:** SAD §9.3 item 5 (l.466) defines cross-tenant work as `kernel.job_due` **per (task, tenant)**, processed in that tenant's context. Since the GUC is single-valued and BYPASSRLS is forbidden (SAD §9.2 l.445), a *single transaction spanning multiple tenants* is **not representable** in the accepted RLS model. Therefore `administrative` should mean "explicitly authorized, audited, **one tenant per transaction**, loop over tenants" — not a multi-tenant transaction. `[OPEN]` owner must confirm this reading.

### 3.3 Contradictions / risks of the ISSUE-003 spec vs SAD v2.1 and the MVP plan

1. **"Worker authorized for tenant B" has no authorization source.** `[OPEN]`
   - No per-tenant worker ACL exists. Worker config has only DB URLs and schema names: `apps/worker/src/config.ts:12-19, 56-63`. Audit chain assumes *all* tenants: `audit-chain.service.ts:61-71`. Consumer trusts `event.tenantId` from the event log: `consumer.ts:471`. Relay is tenantless by design.
   - The actual authorization in the accepted architecture is **DB-role-level**: `app_relay` has EXECUTE on every module's outbox functions; `app_audit_chainer` has `audit.chain_pending` (SAD §9.2 l.437-438). There is no "worker authorized for B" concept to test.
   - Implementing "unauthorized worker fails" (issues.md:188-189) requires inventing a new authority/job-identity model. That is new design not present in SAD v2.1 or the MVP plan. **Owner decision required**; do not silently invent it.

2. **Audit attribution is directly controlled by the override.** `[ACCEPTED defect]`
   - `options.userId` overrides `ctx.user_id` (`tenant-database.ts:166`), and `audit.append(...)` derives `tenant_id`, `actor_id`, `correlation_id` from the GUCs (`db/migrations/0005_audit.sql:105-121`). So caller-supplied `userId` impersonates the audit actor (issues.md:822-823). An `administrative` intent must define an explicit `actorId`/`reason` and must never accept an unvalidated user id.

3. **Consumer sets the GUC directly and is not covered by a Kernel-only fix.** `[VERIFIED]`
   - `consumer.ts:471-476` bypasses `withTenantTx`, does not set `app.user_id`, does not participate in the nesting/P-05 marker, and does not set `idle_in_transaction_session_timeout`. A Kernel change alone leaves the consumer able to open arbitrary-tenant transactions. This is both an ISSUE-003 gap and a SAD §9.3 item 1 violation.

4. **"Administrative cross-tenant transaction" conflicts with RLS/single-valued GUC.** `[OPEN]`
   - SAD §9.3 (l.452-453, 462) is single-tenant per tx; §9.3 item 5 (l.466) mandates per-(task, tenant) processing. A true multi-tenant transaction would need a bypass role (forbidden, §9.2 l.445) or multi-valued config. Keep admin = per-tenant + audited loop; otherwise this is a SAD change requiring an ADR/owner approval.

5. **Audit-chain and relay are legitimate exceptions that the spec does not acknowledge.** `[PROPOSED]`
   - If the ADR says "all transactions go through `withTenantTx`", it must carve out the global relay (`relay.ts:100+`), the per-tenant audit chainer (`audit-chain.service.ts:80-103`), and the test harness (`test-db.ts:151-155`) with explicit roles and tests. Otherwise the claim is false and the check cannot be enforced.

6. **MVP-scope risk.** `[ACCEPTED]`
   - Phase 0 scope already includes `withTenantTx` + P-05 (MVP l.146-155); fixing the override is in-scope hardening. Adding a worker/admin authorization model is **not** in the MVP plan (Phase 0 K-04 does not mention it). If the owner wants the "authorized/unauthorized worker" test literally, that is a scope/decision change, not an implementation detail.

7. **Related but separate:** ISSUE-004 remains open even after ISSUE-003. The `Executor` allows arbitrary SQL, including changing `app.tenant_id` mid-transaction (`tenant-database.ts:78-93`; issues.md:844-845), and DB roles can always set GUCs. ISSUE-003 is a *guardrail against application mistakes*, not a hard DB security boundary. Do not claim it closes ISSUE-004.

### 3.4 ADR requirement, ADR-25, required content

- **ADR-25 does not exist — confirmed.** The register ends at ADR-24 (`SAD_v2-1.md:1343`); a repo-wide grep for `ADR-25`/`ADR-26` returns nothing. **ADR-25 is the next free ID.** `[VERIFIED]`
- **An ADR is required.** `[PROPOSED/REQUIRED]` Reasons: it changes a public Kernel contract (`TxOptions` is exported via `libs/kernel/src/index.ts:4`), defines a trust/authorization model for background and administrative transactions, and records deliberate exceptions to "all transactions via `withTenantTx`" (relay, audit chainer, consumer). AGENTS.md §4 invariants 2/6/8/9 and §6 require an ADR for cross-module, security, contract and transaction-boundary changes. The register lives inside the SAD (§25), so the ADR must be added there (and probably a new SAD-OI entry).
- **What ADR-25 must record (do not create it):**
  1. The three transaction intents and that `profile` remains timeout-only.
  2. Tenant source-of-truth per intent; fail-closed on missing request context; removal of the synthetic-worker fallback.
  3. The worker authorization source: either "DB role + event provenance/per-(task,tenant) job identity" (no per-tenant ACL) or a new explicit authority model — with the owner's decision and the SAD-OI it references.
  4. That "administrative cross-tenant" = audited per-tenant transactions, not a multi-tenant transaction (RLS/single GUC constraint).
  5. Explicit exemptions: global relay, audit chainer, consumer, test harness; and why each is safe.
  6. Audit attribution rules for each intent.
  7. Status `[مقترح]`, date, approver, and links to `SAD-OI-*` (likely a new **SAD-OI-18** for worker authorization semantics).
  8. Migration/compatibility statement: no schema change expected; one atomic release of API+worker+modules.

### 3.5 Backward-compatibility implications

Changing `TxOptions` to a required discriminant is **breaking** for every caller in §3.1. Concretely:

- `apps/api/src/app.module.ts:59-60` and `idempotency.adapter.ts:68-69` — compile break; must switch to reading context only.
- `libs/modules/sample/src/items.ts:25-26` — `SampleDeps.withTx(tenantId, fn)` is a **cross-module public contract** (re-exported by `sample.public.ts` / `index.ts`). Removing the `tenantId` parameter is a contract change; update `sample.controller.ts:35-42`, demo, `k05-ac039` and the generator together.
- `tools/generators/module/generate.ts:383, 644-652, 1577` — if not updated in the same change, **every newly generated module reintroduces the vulnerability** and its tests use the stale API.
- `tools/db/test-db.ts:114-166` — separate `TxOptions` type and direct-GUC mirror; must be updated or it will keep proving the wrong semantics.
- `tests/integration/k04-transactions.int.spec.ts`: many tests pass an explicit tenant with **no bound context** (`:42, 65, 73, 85, 100, 109, 130, 143, 174, 193, 206, 220`). Under a fail-closed `request` intent these must become `background`/test intent. `k04:51` uses a bound context and will still work. `k04:73` (`tenantId:null`) depends on the `??` bug; the new contract must define explicit `null` semantics (recommend: reject `null`, or treat as "no tenant" only for a dedicated test intent).
- `tools/demo/phase0.ts:423,574` pass a tenant equal to the bound context; they should be changed to context-only (not "allowed if equal") so the guard is simple and auditable. `:164,200,222,521,586` run without context and need a background/test intent.
- `apps/api/src/idempotency/idempotency.adapter.spec.ts:76` accepts `TxOptions` in a fake runner — compiles if the type stays compatible, but the adapter's runtime behavior changes.
- **Recommended compatibility path:** make the new intent **optional only if** the legacy behavior is made safe — i.e. when a context exists, default to `request` and **reject any tenant/user override**; when no context exists, require an explicit intent. This avoids a flag-day while still closing the exploit. If the team prefers a clean break, it must be a single atomic release (API and worker are one deployment unit per the MVP monolith).

### 3.6 Implementation-order constraints

1. **Owner decision + ADR-25 (proposed) first** — the API shape depends on what "worker authorized" means and whether admin is per-tenant. Do not code a guessed authority model.
2. Write failing Kernel tests first (Red): request A + tenant B rejected; request + `userId` override rejected; no-context `request` throws; `background` explicit tenant works only with job identity and only outside a request; nested still throws; P-05 still throws; no raw client; `null` semantics.
3. Kernel change + `libs/kernel/src/index.ts` exports (public contract).
4. **Generator template updated in the same change** (`tools/generators/module/generate.ts`), otherwise the repository re-creates the defect.
5. API wiring: `app.module.ts`, `idempotency.adapter.ts`, sample controller; remove explicit `tenantId`/`userId`.
6. Sample module contract (`SampleDeps.withTx`) + its tests + demo.
7. Platform consumer: either route the event-scoped transaction through the new Kernel helper, or record an explicit documented exemption. Keep relay/audit-chain exemptions and add tests for them.
8. Update `tools/db/test-db.ts`, K-04/K-05/K-09 tests.
9. Add executable enforcement to `npm run check` (see §4) — a grep/lint rule forbidding `set_config('app.tenant_id'` outside kernel and `withTenantTx({ tenantId` in `apps/api`; and fix the `index.ts` exception if the facade-only claim is to be made.
10. Run real-PostgreSQL integration tests; update `docs/traceability.json` for K-04/K-09/K-10/ISSUE-003.
11. **Rollout/rollback:** no schema change expected; API+worker+modules deploy together. If a job-identity/authority table is introduced, that is a new migration (and raises SAD §7.2's "no Kernel business tables" question) requiring expand/contract and an owner decision. Rollback = revert the release; no data migration to unwind if no table is added.

---

## 4. Required tests and enforceable architecture checks

| Check | Type | Why |
|---|---|---|
| Request context A + `tenantId: B` → reject | Kernel integration (real PG) | Core ISSUE-003 |
| Request context + `userId`/`correlationId` override → reject | Kernel integration | Audit impersonation (issues.md:822-823) |
| No context + `request` intent → throw, no connection borrowed | Kernel unit/integration | Fail closed; remove synthetic fallback |
| `background` + explicit tenant + job identity → works, sets `app.tenant_id`/`user_id`; rejected inside a request | Kernel integration | Worker path |
| `administrative` → per-tenant, audited, not reachable from HTTP | Integration + audit assertion | Admin path |
| Nested call still throws (`NestedTransaction`) | Existing K04-T07 | Preserve |
| P-05 still throws in dev/test, counts in prod | Existing K04-T04/T05 | Preserve |
| No raw client/pool exposed | Existing K04-T06 | Preserve |
| `null` does not silently inherit a context tenant | New | Closes the `??` bug |
| API path never passes `tenantId` | Code check (grep/lint) | Regressions |
| Consumer event tenant drives the tx; no cross-tenant effect | Existing K09 tests | Preserve |
| Relay/audit-chain exemption still works | Worker integration | Avoid silent break |
| `check:boundaries` still green; **new rule** forbidding direct `set_config` outside kernel | CI (`npm run check`) | Executable policy |
| Fix `.dependency-cruiser.cjs` index.ts exception (ISSUE-012) if facade-only is claimed | CI | Enforcement honesty |

Note: `npm run check` currently chains typecheck, lint, boundaries, agent-config, contracts, money, grants, rls, indexes, pools, traceability, dev-auth and both Vitest projects (`package.json:36`). Any new rule must be wired there, not documented as intent.

---

## 5. Decisions and unknowns

### Accepted
- `withTenantTx` is the sole transaction entry point (SAD §9.3 l.462).
- Transaction-local `set_config`, no session SET, no nested tx, P-05, no raw client.
- Kernel must not own business tables (SAD §7.2 l.374).
- Tenant for events comes from the event envelope (SAD §9.3 l.465).
- `profile` = timeouts only.

### Proposed
- Discriminated `TxOptions.intent` (`request` / `background` / `administrative`), with `profile` left for timeouts.
- Fail-closed context rule; remove the synthetic-worker fallback for request intent.
- Administrative cross-tenant = audited per-tenant transactions, not multi-tenant.
- Explicit exemptions for relay, audit chainer, consumer, test harness.
- ADR-25 (proposed) in SAD §25; new SAD-OI-18 for worker authorization semantics.

### Open owner questions (blocking)
1. **What authorizes a worker for tenant B?** Choose: DB-role + event provenance/per-(task,tenant) job identity (no per-tenant ACL), or add an explicit authority model. This is not in SAD v2.1 or the MVP plan.
2. **Does "administrative cross-tenant" mean per-tenant loop or a genuine multi-tenant transaction?** The latter is incompatible with the accepted single-valued RLS model.
3. Is a breaking `TxOptions` change acceptable, or must a safe backward-compatible default be shipped first?
4. Are relay / audit chainer / consumer allowed to remain documented exceptions to "all transactions via `withTenantTx`"?
5. Should ISSUE-003 be closed as "application guardrail", with ISSUE-004 explicitly left open (i.e., don't claim GUC is a security boundary)?

---

## 6. Files and artifacts

- **Inspected (read-only):** all paths in §2, plus `libs/platform/audit/src/audit-service.ts`, `db/migrations/0005_audit.sql:92-125`, `apps/api/src/main.ts`, `apps/api/src/context/request-context.middleware.ts`, `apps/api/src/auth/authn.guard.ts`, `apps/worker/src/runtime/{consumer-registry,relay-loop,worker-runtime,background-db}.ts`, `tools/db/test-db.ts`, `.opencode/templates/task-handoff.md`, `package.json` scripts.
- **Changed:** none.
- **Generated:** none.
- **Deliberately not changed:** `SAD_v2-1.md` (ADR register), `.dependency-cruiser.cjs`, kernel code, tests, migrations.

---

## 7. Impact and risks

- **Security / tenant isolation:** The defect is real and confirmed (issues.md:59, 815-834). Fixing the Kernel guard does not close ISSUE-004; the Executor can still change GUCs mid-tx (`tenant-database.ts:78-93`). State this explicitly.
- **Authorization / privacy:** Audit actor impersonation is the highest-impact secondary risk (`tenant-database.ts:166` + `0005_audit.sql:105-121`). No worker ACL exists; inventing one is new scope.
- **Transactions / audit / idempotency / messaging:** Idempotency depends on context tenant/user (`idempotency-service.ts:77-81`) and currently gets them from an explicit-tenant path (`idempotency.adapter.ts:63-69`). Consumer bypass must be addressed. Relay/audit-chain exemptions must be preserved.
- **Migration / data compatibility:** No schema change for the guard itself. A worker/job-authority table would be new schema and must respect SAD §7.2.
- **Performance / operations:** No change to pooling/PgBouncer if `set_config(...,true)` and profiles are preserved; background timeouts auto-selected avoids caller error.
- **Architecture enforcement:** Currently weaker than intended (`.dependency-cruiser.cjs:11`; no rule for direct GUC or explicit tenant).

---

## 8. Findings and next action

**Findings (severity + evidence):**
1. **[High]** Tenant **and** user override is confirmed: `tenant-database.ts:164-168`, `??` semantics at `:165`, synthetic worker context at `:152-160`; audit attribution follows the GUC (`0005_audit.sql:105-121`).
2. **[High]** A Kernel-only fix is insufficient: consumer sets GUC directly (`consumer.ts:471-476`); audit chainer uses raw pool (`audit-chain.service.ts:81-88`).
3. **[High]** "Worker authorized for tenant B" has no source in the current architecture; DB roles are the only authorization layer (`SAD §9.2`; `worker/src/config.ts:12-19`).
4. **[Medium]** "Administrative cross-tenant transaction" conflicts with single-valued RLS/GUC unless defined as per-tenant (`SAD §9.3` l.452-466).
5. **[Medium]** ADR-25 does not exist and is the next free ID (`SAD_v2-1.md:1343`); an ADR is required for the contract/security change.
6. **[Medium]** `TxOptions`/`SampleDeps.withTx` are public contracts; generator (`generate.ts:383`) will re-introduce the defect if not updated atomically.
7. **[Low/Enforcement]** Public-facade-only is **not** fully enforced: `.dependency-cruiser.cjs:11` still allows `src/index.ts`; no rule forbids direct `set_config`.

**Required follow-up:** Obtain owner decisions on §5 questions 1–5, then produce ADR-25 (proposed) and a TDD plan. Do not implement until the worker/admin authorization semantics are decided.

**Next owner/agent:** Product owner (authorization model / admin semantics), then Architect (ADR-25) and Backend/Database engineers (Kernel + consumer + generator + tests).

**Ready for independent review?** **Yes** — as an architecture review. Not ready for implementation because the worker/admin authorization model is unresolved.
</task_result>
</task>
```

**Tool: task**

**Input:**
```json
{
  "description": "Security review ISSUE-003",
  "subagent_type": "ucs-security-engineer",
  "prompt": "READ-ONLY threat-focused review. Do not modify any file. Repository: /data/data/com.termux/files/home/UCS-Project.\n\nTask: security review of ISSUE-003 (tenant context override) and the design space for a fix. No implementation.\n\nRead:\n- AGENTS.md security invariants (tenant isolation, trust of client-supplied tenant/user IDs, RLS/grants).\n- docs/issues/phase0/issues.md — ISSUE-003 (both sections) AND ISSUE-004 (RLS trust model / app.tenant_id GUC), because they interact.\n- docs/SAD Document/HLD/SAD_v2-1.md §9.2/§9.3/§10/§14 and ADR-04/ADR-07/ADR-17.\n- libs/kernel/src/db/tenant-database.ts (esp. lines 148-197: synthetic worker context, `options.tenantId ?? ctx?.tenant_id`, userId/correlationId override, set_config)\n- libs/kernel/src/context/request-context.ts and authn.ts\n- apps/api/src/app.module.ts (SampleDeps passes tenantId explicitly), apps/api/src/idempotency/idempotency.adapter.ts\n- apps/api/src/context/request-context.middleware.ts and apps/api/src/auth/* (how identity is bound)\n- libs/platform/messaging/src/consumer.ts around lines 430-560 (sets app.tenant_id directly, not via withTenantTx)\n- libs/modules/sample/src/items.ts (withTx(tenantId) pattern)\n- tests/integration/k04-transactions.int.spec.ts and k05-ac039-cross-tenant.int.spec.ts (what is and is not tested)\n- README.md status (dated)\n\nDeliver:\n1. Concrete threat scenarios: HTTP request bound to tenant A opening a tx for B; actor (userId) impersonation in audit rows; correlationId spoofing; worker with no task identity/authorization; null override silently keeping ctx tenant (the `??` bug); consumer GUC path bypassing withTenantTx.\n2. Which of these are currently exploitable in code and by whom (internal code path vs client-supplied input). Be precise; ISSUE-003 notes tenantId comes from internal TxOptions, not directly from HTTP.\n3. Security requirements a fix MUST satisfy (fail-closed on mismatch, no client-supplied tenant trust, worker authorization provenance, audit attribution integrity, no session-scoped GUC, no raw client leakage, nested-tx prohibition).\n4. Residual risk after a kernel-only fix (e.g. consumer.ts direct set_config, ISSUE-004 trust model).\n5. Any security-sensitive backward-compat concerns.\n6. Explicitly note whether RLS alone mitigates the override (it does not, if GUC is set to B).\n\nReturn a structured handoff with file/line evidence. Do not edit anything."
}
```

**Output:**
```
<task id="ses_e148e623bffePIWKmobQVDOg0E" state="completed">
<task_result>
## Step Limit Reached

The maximum number of steps for this agent has been reached, so I must stop before completing the live-PostgreSQL verification step. Below is the evidence-based review produced from the repository source. No files were modified. Because I could not start a throwaway PostgreSQL cluster (`initdb`/`postgres` 18.6 are present, but no server is running on the default port), every RLS/grant claim below is marked **source-verified (migration text), not live-catalog verified**.

---

# Security Handoff — ISSUE-003 (tenant context override) and fix design space

## 0. Scope, sources, threat actors, trust boundaries

**Sources read**
- `AGENTS.md` (security invariants §5, architecture invariants §4)
- `docs/issues/phase0/issues.md` ISSUE-003 (`:165-189`, `:815-834`) and ISSUE-004 (`:191-212`, `:836-854`)
- `docs/SAD Document/HLD/SAD_v2-1.md` §9.2 (`:431-445`), §9.3 (`:447-467`), §10.1-10.3 (`:495-560`), §14.1-14.5 (`:868-960`), ADR-04/07/17 (`:1323-1336`)
- `libs/kernel/src/db/tenant-database.ts` (esp. `:148-197`)
- `libs/kernel/src/context/request-context.ts`, `libs/kernel/src/context/authn.ts`
- `apps/api/src/app.module.ts`, `apps/api/src/idempotency/idempotency.adapter.ts`
- `apps/api/src/context/request-context.middleware.ts`, `apps/api/src/auth/authn.guard.ts`, `apps/api/src/auth/dev-auth.ts`, `apps/api/src/config.ts`, `apps/api/src/main.ts`
- `libs/platform/messaging/src/consumer.ts` (`:465-542`, `:39-42`), `libs/platform/messaging/src/relay.ts` (`:100-160`)
- `libs/modules/sample/src/items.ts`, `apps/api/src/sample/sample.controller.ts`
- `tests/integration/k04-transactions.int.spec.ts`, `tests/integration/k05-ac039-cross-tenant.int.spec.ts`, `tests/integration/k07-audit.int.spec.ts`, `tools/db/test-db.ts`
- `db/migrations/0003_tenants.sql`, `0004_sample_schema.sql`, `0005_audit.sql`, `0006_messaging.sql`, `0007_security_hardening.sql`, `cluster/0001_roles.sql`
- `README.md` (`:249-250`, snapshot 2026-11-17), `.opencode/skills/multi-tenancy-rls/SKILL.md`

**Threat actors**
1. External unauthenticated client.
2. Authenticated user of tenant A (low privilege).
3. Malicious or compromised *internal code* (module/service/bug or SQL injection at the app layer).
4. Malicious/compromised worker job, event producer, or event-log writer.
5. Holder of an application DB credential (`app_sample`, `reporting_reader`, etc.).
6. Insider with repository/CI access.

**Trust boundaries**
- HTTP boundary → `AuthnGuard` → immutable ALS context (identity provenance server-side).
- Kernel `withTenantTx` → tenant-local GUCs → PostgreSQL RLS.
- Worker/consumer → event log / scheduler → GUCs (no HTTP identity).
- DB role boundary (`app_*`, `reporting_reader`, NOLOGIN owners) → RLS.

**Confirmed current fact:** the accepted SAD explicitly says every transaction must open through `withTenantTx()`/`tenant_tx()` and session-level `SET` is prohibited (`SAD:462`). The code does use transaction-local `set_config(..., true)` (`tenant-database.ts:176-178`), so the *session-scope* invariant is currently honoured. The gap is identity provenance, not GUC scope.

---

## 1. Concrete threat scenarios

### T1 — Request bound to tenant A opens a transaction for tenant B
- **Code:** `tenant-database.ts:165` `const tenantId = options.tenantId ?? ctx?.tenant_id ?? null;` — no comparison with `ctx.tenant_id`.
- **Scenario:** an HTTP handler (or a service it calls) executes `withTenantTx({ tenantId: B })` while the ALS context says A. The kernel sets `app.tenant_id = B` (`:176`). Every RLS predicate then evaluates `tenant_id = B` (`0004:34-36`), so SELECT/INSERT/UPDATE/DELETE and `audit.append` all operate on B, under A's authenticated user.
- **Impact:** full cross-tenant read/write with a valid authenticated session; audit row attributed to tenant B; returned data may be rendered to the A user.
- **Confidence:** **confirmed code behavior**; external exploitability **not confirmed** (see §2).
- **File/line:** `libs/kernel/src/db/tenant-database.ts:165`, `:176`; policy `db/migrations/0004_sample_schema.sql:34-36`.

### T2 — Actor (`userId`) impersonation in audit rows
- **Code:** `tenant-database.ts:166` `const userId = options.userId ?? ctx?.user_id ?? null;` then `:177` sets `app.user_id`. `audit.append` reads actor/id from GUC (`0005_audit.sql:105-107`, insert `:116-122`).
- **Scenario:** internal caller passes `userId: <admin user of B>` (or just leaves ctx user while tenant is B). Audit rows, `created_by` columns, idempotency keys (`idempotency-service.ts:79-112`) and any attribution derived from GUC claim the wrong actor.
- **Impact:** false attribution / framing a user; destroys audit evidentiary value; can pollute tenant B's audit chain permanently (append-only).
- **Confidence:** **confirmed mechanism**; no current client-reachable path.
- **File/line:** `tenant-database.ts:166,177`; `0005_audit.sql:105-107,116-122`.

### T3 — `correlationId` spoofing / trace desynchronization
- **Code:** `tenant-database.ts:167,178`; client correlation is already accepted when it is a well-formed ULID (`request-context.ts:39-44`, middleware `:22`). `options.correlationId` can replace the request's correlation for the transaction.
- **Scenario:** internal code (or a future endpoint that forwards a request field) opens a tx with a different correlation. Audit/log lines no longer join to the HTTP request. A client can already choose its own correlation id by design, so the incremental risk is **desynchronizing server-side evidence**, not tenant access.
- **Impact:** investigation/traceability confusion; weakens cross-signal correlation.
- **Confidence:** **confirmed mechanism**, low direct impact; **design-acknowledged** client-chosen value.
- **File/line:** `tenant-database.ts:167,178`; `request-context.ts:39-44`.

### T4 — Worker with no task identity or authorization
- **Code:** `tenant-database.ts:152-160`: if no ALS context exists, a synthetic context is built **only from `options`** (`tenantId`, `userId`, `correlationId`, `client: 'worker'`), then the call recurses. No job id, no source, no authorization, no check that the tenant is in the job's scope. `TxProfile` (`:46`) only changes timeouts (`:54-65`, `:168`).
- **Scenario:** any worker/job/test/demo code that reaches `withTenantTx({ tenantId: B, userId: X })` outside a request gets a fully functional B transaction with arbitrary actor. A compromised consumer registration, a bad scheduler row, or a future job reading `tenantId` from an event payload is trusted completely.
- **Impact:** cross-tenant access and audit fabrication with no provenance; impossible to distinguish authorized from unauthorized background work.
- **Confidence:** **confirmed code behavior** (synthetic branch); no production call site currently uses it (worker uses direct pools — see T6), so currently a latent control gap.
- **File/line:** `tenant-database.ts:148-162`.

### T5 — Null override silently keeps the context tenant (the `??` bug)
- **Code:** `tenant-database.ts:165` uses `??`, not an explicit presence check. `withTenantTx({ tenantId: null })` inside a request keeps `ctx.tenant_id`; it is indistinguishable from omitted.
- **Scenario:** a caller intends a tenantless/platform or explicitly-scoped operation and passes `null`; the transaction silently runs as the request's tenant A. Conversely, an auditor/developer reading the code believes the tenant was cleared. Write operations that should have been rejected as "no tenant" are executed against A.
- **Impact:** least-privilege violation / unintended tenant write; false sense of fail-closed semantics. It is **not** a cross-tenant leak by itself, but it defeats explicit intent and is a correctness/security trap.
- **Confidence:** **confirmed** (`??` semantics), and the existing test only covers the *no-context* case: `k04-transactions.int.spec.ts:73` runs `{tenantId: null}` with no ALS context, so the in-context case is untested.
- **File/line:** `tenant-database.ts:165`; test gap `k04:63-80`.

### T6 — Consumer GUC path bypassing `withTenantTx`
- **Code:** `consumer.ts:468-475` opens `BEGIN` on a long-lived `pg.Client`, then `SELECT set_config('app.tenant_id', $1, true)` with `event.tenantId` (`:471`), plus `app.correlation_id` (`:472`) but **no `app.user_id`**. It does not use `withTenantTx`, so no nesting guard, no synthetic/worker provenance, no audit-actor binding. `event.tenantId` comes from `messaging.event_log.tenant_id` (`consumer.ts:112-128`; relay copies `outbox.tenant_id` at `relay.ts:132`).
- **Scenario:** an event row with a forged/incorrect tenant (bad producer, compromised relay input, migration bug, or a producer that can set GUC) is applied under that tenant. Handler effects, inbox row, cursor advance and any `audit.append` in the handler all commit under that tenant, with `actor_id = NULL`.
- **Impact:** cross-tenant writes via messaging; audit rows with no actor; consumer state and effects for the wrong tenant. Also means a **kernel-only fix to `withTenantTx` does not protect this path at all**.
- **Confidence:** **confirmed** that the path bypasses the kernel helper and trusts the event tenant. Whether a producer can currently forge `tenant_id` depends on outbox/RLS and relay privileges — **unverified** (no live DB).
- **File/line:** `consumer.ts:465-542` (esp. `:471`), `:39-42`; `relay.ts:132`; `0006_messaging.sql:27-45`.

---

## 2. What is currently exploitable, and by whom

| Scenario | Reachable from client input today? | By whom | Status |
|---|---|---|---|
| T1 A→B via `options.tenantId` | **No direct HTTP path found.** The only controller passes `ctx.tenant_id` (`sample.controller.ts:38`); module/ facade calls use `ctx.tenantId` (`items.ts:68,97,112`); idempotency adapter uses `ctx.tenant_id` (`idempotency.adapter.ts:63-69`). All `withTenantTx` call sites are internal (`grep` of `withTenantTx(`). | Malicious/compromised module code, future route that forwards body/param, insider. | **Confirmed code weakness; current external exploitability unconfirmed.** |
| T2 actor impersonation | No; `options.userId` only passed by idempotency adapter from ctx. | same internal actors. | Confirmed mechanism; not client-reachable. |
| T3 correlation spoofing | Partially by design: any well-formed `x-correlation-id` is accepted (`middleware:22`). Override via options is internal. | Authenticated user (their own correlation) / internal code. | Low; design-acknowledged. |
| T4 worker unauthenticated | No HTTP path; requires code that calls kernel outside a context. | Worker/service code, job config, test/demo. | Confirmed control gap; latent. |
| T5 `null` keeps ctx tenant | No direct path; an internal caller using `{tenantId: null}` in a request is affected. | internal code. | Confirmed semantics bug; latent. |
| T6 consumer direct GUC | Indirect: depends on who can write `messaging.event_log`; relay copies outbox values. | Relay/producer compromise, module with outbox write, direct app-role access. | Confirmed bypass of kernel; forgery precondition **unverified**. |
| **Package/DB-credential actor** | n/a | Anyone with `app_sample` or `reporting_reader` credentials can `SELECT set_config('app.tenant_id', B, true)` and read any tenant (ISSUE-004). `reporting_reader` has `SELECT, INSERT ON sample.item` (`0004:207`) and is a LOGIN role (`cluster/0001_roles.sql:17`). | **Confirmed by migration text; live-catalog unverified.** |

**Important precision:** ISSUE-003's own diagnostic correction is right — `tenantId` is an **internal `TxOptions` field, not an HTTP field** (`issues.md:830`). Today no route maps a body/param/header to `options.tenantId`. The security defect is that the kernel provides a high-blast-radius capability with **no provenance contract and no fail-closed check**, so the first future route or module mistake silently becomes a cross-tenant vulnerability. That is a High-severity design/guardrail finding, not a currently-demonstrated external exploit.

**Also confirmed:** nested transactions are already prohibited (`tenant-database.ts:162`; test `k04:155-162`). A fix must preserve this.

---

## 3. Security requirements a fix MUST satisfy

**R1 — Fail closed on mismatch, before connection borrow.**
If an ALS context exists and carries a non-null `tenant_id`, then `options.tenantId` must be absent or exactly equal; otherwise throw a typed `TenantContextMismatch` before `#pool.connect()`. No partial transaction. (`tenant-database.ts:162-170`.)

**R2 — No client-supplied tenant can reach `TxOptions`.**
Change the API so HTTP code *cannot* name a tenant: e.g. `withRequestTx(fn)` reads the tenant from the context only, and a separate `withWorkerTx(jobIdentity, fn)` is required for explicit tenants. At minimum, reject any interactive call that supplies `tenantId`.

**R3 — Worker authorization provenance.**
Explicit tenant requires a trusted worker/job descriptor: job id, task name, tenant id, authorizing source (scheduler row / authorized tenant set), and correlation. Validate membership (e.g. the job row's tenant) and reject otherwise. `client: 'worker'` inferred from "no ALS context" is not identity. Do not accept a tenant taken only from an untrusted event payload.

**R4 — Audit attribution integrity.**
- Interactive: `userId` must equal `ctx.user_id` or be absent; never arbitrary.
- Background: use an explicit system/service principal, not `null`-by-default, and record actor kind (`user` vs `system` vs `job`).
- Both `app.tenant_id` and `app.user_id` set in the same guarded step from the same authorized descriptor.
- Add a test proving that a mismatch *rejects* rather than writing an audit row into the target tenant. Note `audit.append` trusts GUC entirely (`0005:105-107`), so there is no second line of defence today.

**R5 — No session-scoped GUC.**
Keep `set_config(..., true)` only; never `SET` / `set_config(..., false)` (SAD §9.3 rule 1, `SAD:462`). Preserve the k04-T02 property that nothing survives COMMIT (`k04:63-80`).

**R6 — No raw client leakage.**
Mismatch/rejection must not echo tenant ids or internal SQL; use a stable opaque error code via `AppExceptionFilter` (it already masks unknown errors to `errors.internal`, `app-exception.filter.ts:89-97`).

**R7 — Preserve nested-transaction prohibition** in every new entry point (request, worker, consumer), including the synthetic-context recursion.

**R8 — Define `null` semantics explicitly.**
`undefined` = inherit (request path only); explicit `null` = "no tenant" and must not silently inherit in a request context. Interactive should reject/null-or-fail rather than fall back. Tests must cover in-context `{tenantId: null}` — the current suite does not.

**R9 — Consumer path must share the guard.**
Refactor `consumer.ts` off raw `set_config` onto a validated event-tenant helper that: verifies the tenant exists/is active, validates schema/version, sets `app.user_id` to a system principal, and rejects missing/invalid tenant. Otherwise the kernel fix is bypassed.

**R10 — Regression tests (real PostgreSQL, real roles).**
1. A-context + `{tenantId: B}` → reject; no row in B; no audit row in B.
2. A-context + `{tenantId: null}` → defined behavior (reject or explicit none), not silent A.
3. Worker authorized for B → succeeds and audit actor is the job principal.
4. Worker unauthorized for B → rejects before borrowing a connection.
5. Nested still throws.
6. Consumer event with tenant B under an unauthorized subscription/job → rejects.
7. Negative test proving RLS follows the GUC (set B in A's tx → B rows visible), documented as the accepted residual, so nobody claims RLS mitigates override.

---

## 4. Residual risk after a kernel-only fix

1. **`consumer.ts` direct `set_config` (`:471`) is untouched.** Any kernel-only change leaves the entire message-consumer tenant path outside the new control. This is the largest specific residual.
2. **`Executor` permits arbitrary SQL, including `SELECT set_config('app.tenant_id', '<B>', true)` mid-transaction** (`tenant-database.ts:78-93`). An entry-point check does not prevent a module from retargeting the GUC after the check. This is ISSUE-004's core point (`issues.md:198-211`) and cannot be fixed by validating `TxOptions` alone.
3. **RLS is not an independent boundary against the app role.** Policies compare against the same mutable GUC (`0004:34-36`); `reporting_reader` is LOGIN with `SELECT` on `sample.item` (`cluster/0001_roles.sql:17`, `0004:207`). Any holder of those credentials can select any tenant by setting the GUC. Document this as the trust model, do not claim RLS prevents it.
4. **Global mutable context.** `contextStore` is a process-wide singleton (`request-context.ts:135`) and `update()` has no provenance guard (`:99-105`); any code can rewrite `tenant_id`/`user_id` after the guard. A kernel fix should not assume the context object is trustworthy forever.
5. **Auth is opt-in per controller.** `@UseGuards(AuthnGuard)` is on `SampleController` only; there is no global guard (`grep` for `APP_GUARD`/`useGlobalGuards` found none). A new controller that forgets the guard has no tenant → reads fail closed under RLS, but any `withTenantTx({tenantId: ...})` call is unprotected.
6. **Audit actor_role is caller-supplied** (`audit.append` parameter `p_actor_role`, `0005:98,120`), so actor *role* attribution can be spoofed by internal code even after R4.
7. **Consumer schema identifier interpolation** (`consumer.ts:403,424,505`, etc.) is ISSUE-011; not tenant isolation, but relevant to trust of worker config.
8. **`platform.tenant` policy is `USING (true)`** (`0003:24-25`) and is deliberately world-readable to app roles; not cross-tenant business data, but it does expose the tenant directory.
9. **No live verification** of RLS/grants in this environment (see §7); the SAD threat-model documentation (ISSUE-004) and external audit-chain anchoring (ISSUE-005) remain open.

---

## 5. Security-sensitive backward-compatibility concerns

- **`SampleDeps.withTx(tenantId)` is a published module contract** (`items.ts:23-27`, re-exported in `sample.public.ts`) and is copied by the generator (`tools/generators/module/generate.ts:383-388,604-692`). Any fix must either keep it compatible or regenerate all modules atomically. Its production implementation passes `ctx.tenant_id`, so an equality check passes — but an "interactive may not supply tenantId" rule would require changing this facade to `withRequestTx(fn)`.
- **`withTenantTx({ tenantId })` outside any context is used by tests and demo:** `k04:42,65,73,85,...`, `tools/demo/phase0.ts:164,200,222,423,521,574,586`. A strict "worker identity required" rule breaks these unless the synthetic/test path is explicitly supported. Distinguish test/dev scope from production worker provenance rather than weakening the production rule.
- **`k04-T02` deliberately calls `{tenantId: null}` with no context** (`k04:73`). A fix that makes `null` an error would change this documented behavior; decide whether "no tenant" is legal only for non-interactive scope.
- **`IdempotencyAdapter` passes `{tenantId, userId}` from ctx** (`idempotency.adapter.ts:68-70`). An equality rule is compatible; a "never pass userId" rule requires editing the adapter.
- **`TxProfile` is currently advisory.** Reusing `profile: 'background'` as an authorization signal would be unsafe unless the profile is derived server-side, not from caller options.
- **Session/pool semantics:** keep transaction-local settings so PgBouncer transaction pooling and k04-T02 remain valid (SAD §10.2, `SAD:503-506`). Do not add a session-level "trusted tenant" GUC.
- **Consumer long-lived connection:** refactoring it to a pooled `withTenantTx` would break its session advisory lock design (`consumer.ts:23-42,381-400`). The fix should reuse the *validation* and GUC binding logic without changing lock topology.
- **Audit-chain worker** sets `buildContext({tenantId})` around `audit.chain_pending(tenantId)` (`audit-chain.service.ts:69-88`); it passes the tenant explicitly to the function and does not use `withTenantTx`. If a new guard is applied globally, this path needs review for compatibility (not necessarily authorization — it comes from `platform.tenant`).

---

## 6. Does RLS alone mitigate the override? **No.**

The policy is `USING (tenant_id = NULLIF(current_setting('app.tenant_id', true), '')::uuid)` / same for `WITH CHECK` (`0004:34-36`; SAD §9.3 `:452-453`). When `withTenantTx` sets `app.tenant_id = B`, the predicate becomes `tenant_id = B`, so:
- SELECT/UPDATE/DELETE return B's rows;
- INSERT is permitted for `tenant_id = B`;
- `audit.append` writes `tenant_id = B` because it reads the same GUC (`0005:105-107`).

RLS enforces "the transaction only sees the tenant it claims", not "the transaction may only claim its authenticated tenant". It is a **query-correctness and accidental-bug control**, not a defence against a caller that can choose the GUC. This is exactly ISSUE-004's documented limitation (`issues.md:198-211`), and the claim "RLS mitigates the override" is **false**.

---

## 7. What was not tested / evidence gaps

- **No live PostgreSQL catalog query was run.** `psql`/`initdb` (PG 18.6) exist, but no server is running and the step limit was reached before a throwaway cluster could be created. Therefore all RLS/grant statements above are **source-verified from migration text**, not verified against `pg_policies`/`pg_class`/ACL catalogs. Treat PostgreSQL-level claims as **unverified-live**.
- **Integration suite not re-run** (`k04`, `k05`, `k07`, `k09`). Test *intent* was read; pass/fail was not observed in this session.
- **No dynamic exploit was executed.** T1/T2/T4/T5 are confirmed by code reading, not by a running exploit.
- **Event-forgery precondition for T6 is unverified.** Whether an `app_*` role can write an arbitrary `tenant_id` to an outbox and thus into `messaging.event_log` depends on outbox RLS/`relay_batch` internals not fully traced here.
- **Worker runtime was not started**, so the "no current production caller of the synthetic branch" claim is based on static grep (`withTenantTx(` has no worker call sites), not runtime observation.
- **`reporting_reader` cross-tenant read** is inferred from grants + LOGIN + free-form GUC; not executed.

---

## 8. Recommendations / next action

1. **Owner decision first:** accept that ISSUE-003 is a *latent High* control gap (not a currently external exploit) and choose the fix shape: (a) fail-closed equality check + API split, or (b) full `withRequestTx` / `withWorkerTx` / `withSystemTx` capability model. (b) is the durable answer and matches ISSUE-003's proposed solution (`issues.md:181-186`).
2. Write the ISSUE-004 threat model **before** claiming RLS isolation; state explicitly that a compromised `app_*`/`reporting_reader` session can retarget the GUC, and that RLS is not a boundary against arbitrary SQL as the app role (mirror `AGENTS.md` §5 and `.opencode/skills/multi-tenancy-rls`).
3. Add failing tests first (R10), starting with A-context + B override and A-context + `{tenantId: null}`, using real PostgreSQL and `app_sample` (not owner/migrator).
4. Refactor `consumer.ts:471` onto the validated helper in the same or an immediately following change; a kernel-only fix leaves the largest bypass open.
5. Add a CI gate (or extend `check-rls`/`check-grants`) that greps for direct `set_config('app.tenant_id'` outside the kernel helper, so the consumer-style bypass cannot regress.
6. Verify with a live PostgreSQL run once available: confirm policies, grants (`reporting_reader` INSERT removal per ISSUE-002), `FORCE RLS` flags, and the set-B-in-A-tx negative test.

**Status:** review complete for the code-reading scope; live-DB verification **BLOCKED** by step limit. **No files were modified.**
</task_result>
</task>
```

**Tool: task**

**Input:**
```json
{
  "description": "QA test matrix ISSUE-003",
  "subagent_type": "ucs-qa-engineer",
  "prompt": "READ-ONLY. Do not modify any file. Repository: /data/data/com.termux/files/home/UCS-Project.\n\nTask: define the exact, meaningful integration-test specifications for an ISSUE-003 remediation (tenant-context override in withTenantTx). No implementation; no file edits.\n\nRead:\n- AGENTS.md, .opencode/skills/postgres-integration-testing/SKILL.md, .opencode/templates/test-matrix.md\n- tests/integration/k04-transactions.int.spec.ts (existing K-04 coverage; note it has the nested-tx test only)\n- tests/integration/k05-ac039-cross-tenant.int.spec.ts and k05-rls.int.spec.ts\n- tools/db/test-db.ts (createTestDatabase, connectAs, inTenantTx, executorFor, urlFor, TENANT_A/B)\n- libs/kernel/src/db/tenant-database.ts, libs/kernel/src/context/request-context.ts, libs/kernel/src/context/authn.ts\n- apps/api/src/app.module.ts, apps/api/src/idempotency/idempotency.adapter.ts\n- apps/worker/src/runtime/*, libs/platform/messaging/src/consumer.ts\n- docs/issues/phase0/issues.md ISSUE-003 (the test requirements: tenant A request passing B must fail; authorized worker for B succeeds; unauthorized worker fails; nested transactions remain forbidden)\n- docs/Implementation Plan/Phase0_Kernel_TDD_Plan.md K-04/K-09\n- package.json + vitest.workspace.ts (test commands)\n\nDeliver:\n1. A test matrix in the repo's style: test ID, requirement, scenario, setup/roles, exact expected observable (error type/code, GUC value, row visibility, audit row, no connection leak), and rationale (which bug it catches).\n2. Exact new test cases needed (name them e.g. [K04-T10] ...). Cover:\n   - HTTP context tenant A + options.tenantId B => fail-closed before/without side effects; assert no rows written and no GUC set to B, and connection not leaked.\n   - HTTP context tenant A + options.tenantId null/undefined => uses A.\n   - HTTP context tenant A + mismatched userId => forbid (actor impersonation) if that is in scope per ISSUE-003 evidence.\n   - No context (worker) + explicit tenant => allowed only with valid worker authorization; assert synthetic context identity.\n   - Worker authorized for B => succeeds and GUC is B.\n   - Worker unauthorized for B => fails.\n   - Admin cross-tenant explicit protected path => only if the spec requires it; describe what is testable now vs blocked.\n   - Nested tx still throws (regression).\n   - PgBouncer transaction-local semantics preserved (no session GUC leak) regression.\n   - P-05 guard still works.\n3. Which cases are testable with current code/roles vs BLOCKED by missing authorization model, and what real-PostgreSQL roles/connections are needed.\n4. Recommended exact commands to run (targeted file + full project) and expected counts.\n5. Note any vacuous-test risk.\n\nReturn a structured test matrix/handoff with file/line references. Do not edit anything."
}
```

**Output:**
```
<task id="ses_e148e5238ffeq7d6ztV2n6FUSu" state="completed">
<task_result>
# ISSUE-003 — Integration Test Specification (READ-ONLY)

**Status:** No files modified. No tests run. This is a test-design handoff only.

**Bottom line:** The current implementation still has the exact defect described in ISSUE-003: `libs/kernel/src/db/tenant-database.ts:165` lets `options.tenantId` replace the authenticated request tenant, and `:166` lets `options.userId` replace the actor. The no-context worker path at `:152-160` synthesizes a `client: 'worker'` context with no task identity or authorization. There is no worker-authorization model or admin cross-tenant path in the repository.

---

## 1. Current-state evidence

| Evidence | Reference |
|---|---|
| Override is confirmed | `docs/issues/phase0/issues.md:165-189`, especially the test requirements at `:188-189` |
| Additional evidence: `userId` and `correlationId` are also overridden | `docs/issues/phase0/issues.md:819-834` |
| Current tenant selection | `libs/kernel/src/db/tenant-database.ts:164-167` |
| Current no-context synthetic worker context | `libs/kernel/src/db/tenant-database.ts:148-160` |
| Nested check already exists before override | `libs/kernel/src/db/tenant-database.ts:162` |
| GUC writes are transaction-local | `libs/kernel/src/db/tenant-database.ts:173-178` |
| Connection release is in `finally` | `libs/kernel/src/db/tenant-database.ts:193-196` |
| `null` does not clear the context tenant because of `??` | `docs/issues/phase0/issues.md:830-832`; `tenant-database.ts:165` |
| Existing K-04 tests: only same-context nested-tx regression | `tests/integration/k04-transactions.int.spec.ts:155-170` |
| Existing PgBouncer test uses a separate client, not the pooled backend | `tests/integration/k04-transactions.int.spec.ts:215-229` |
| Test harness mirror does not enforce override checks | `tools/db/test-db.ts:131-166` |
| API wiring passes an explicit tenant from the context | `apps/api/src/app.module.ts:56-62`; `apps/api/src/idempotency/idempotency.adapter.ts:59-69` |
| Worker runtime sets tenant itself via raw pools, not `TenantDatabase` | `apps/worker/src/runtime/audit-chain.service.ts:68-69`, `:83`; `relay-loop.service.ts:62`; `libs/platform/messaging/src/consumer.ts:465-476` |
| No worker/admin authorization model exists in the repo | repository-wide search found no authorizer; only `roles`/`permission_scope` fields in `request-context.ts:19-20` |
| Real application role and grants | `db/migrations/cluster/0001_roles.sql:8-22`; `db/migrations/0004_sample_schema.sql:10`, `:202-207` |
| Test commands / live projects | `package.json:19-21`; `vitest.workspace.ts:7-33`; `vitest.config.ts:18-30` |

**Important integration impact:** nearly every existing K-04 test calls `TenantDatabase.withTenantTx` **without a context** (e.g. `k04-transactions.int.spec.ts:42,65,85,90,100,109,130,143,158,174,193,206,220`). If the remediation makes no-context explicit-tenant calls fail closed by default, those tests will fail for a setup reason, not a behavior reason. The remediation needs a test worker-authorization fixture, or the existing tests must be updated to run with an authorized worker identity. A test-only bypass must not be added silently.

---

## 2. Proposed observable error contract

The ISSUE-003 text does not name an error type. For meaningful, non-vacuous tests, the implementation must expose a **stable `AppError` type/code**. Recommended contract to be confirmed by the owner/remediation before coding:

```text
ContextOverrideDenied
  code:        CONTEXT_OVERRIDE_DENIED
  httpStatus:  403
  details:     { field: 'tenant_id' | 'user_id',
                 contextValue: string | null,
                 requestedValue: string | null }

WorkerTenantUnauthorized
  code:        WORKER_TENANT_UNAUTHORIZED
  httpStatus:  403
  details:     { tenantId, task, source,
                 reason: 'missing_identity' | 'tenant_not_granted' }
```

These classes do **not** exist in `libs/shared/src/errors.ts` today. If the owner chooses different names/codes, update this matrix before writing tests. Tests must not assert only `toThrow()` or a message string.

For the worker-authorized success case, a testable seam is required. Recommended shape:

```ts
// Proposed, not implemented:
new TenantDatabase(store, config, p05, { workerAuthorizer });
database.withTenantTx(
  { tenantId: TENANT_B, worker: { task: 'audit-chain', source: 'worker-1', principal: WORKER_ID } },
  fn,
);
```

The authorizer must be an injected policy/callback so a test can prove both allow and deny decisions. A synthetic context alone is not authorization.

---

## 3. Test matrix

Recommended new file: `tests/integration/k04-tenant-context.int.spec.ts` (automatically included because `vitest.workspace.ts:30` includes `tests/integration/**/*.int.spec.ts`). Alternatively append to `k04-transactions.int.spec.ts`; a separate file avoids disturbing the existing 15-test K-04 file.

| AC / requirement ID | Scenario | Preconditions / setup / roles | Input / action | Exact expected observable | Test layer | Test ID/file | Rationale / bug caught | Status now |
|---|---|---|---|---|---|---|---|---|
| ISSUE-003; K04 | Authenticated HTTP context A passes explicit tenant B | Throwaway DB from `createTestDatabase`; `app_sample` pool `max:1`, `connectionTimeoutMillis:500`, unique `application_name`; context `buildContext({tenantId:A,userId:U,client:'web'})`; seed A/B rows via raw `inTenantTx` as `app_sample`; `migrator` for audit counts | `store.run(ctxA, () => database.withTenantTx({tenantId:B}, fnSpy))` | Rejects `ContextOverrideDenied`, `code='CONTEXT_OVERRIDE_DENIED'`, `httpStatus=403`, `details.field='tenant_id'`, `contextValue=A`, `requestedValue=B`; `fnSpy` never called; A/B row counts unchanged; audit counts unchanged unless an explicit audit requirement is added; `stats().waiting=0`; no context leak | Real PostgreSQL integration | `[K04-T10a]` | Current `tenant-database.ts:165` selects B over the authenticated A context | **RED** — current code opens B and invokes callback |
| ISSUE-003; K04 | Denied override does not leak a connection | Same database, `max:1`; run denial 3 times, then a valid A transaction | Denials then `store.run(ctxA, () => database.withTenantTx({tenantId:A}, tx => tx.queryOne(...)))` | All denials reject as above; `stats().waiting=0`; `stats().idle===stats().total`; `stats().total<=1`; `pg_stat_activity` has zero rows for this `application_name` with `state='idle in transaction'`; subsequent valid transaction completes within 500 ms; never a connection-timeout error | Real PostgreSQL integration | `[K04-T10b]` | Catches early-throw paths that forget `client.release()` or leave an open transaction | **RED** — denial does not happen today; after fix must pass |
| ISSUE-003 | No `set_config('app.tenant_id', B)` executed | Requires a test seam: injected `Pool`/client query observer or SQL spy | Call denial with observer attached | No `BEGIN`/`set_config` with B; callback not invoked; if the implementation validates before `pool.connect`, zero queries is also acceptable | Real PostgreSQL integration + test seam | `[K04-T10c]` | Directly proves “no GUC set to B”, not merely “no visible effect” | **BLOCKED** — no query observer / pool injection today |
| ISSUE-003; K04-T01 | Context A with null, undefined, or equal explicit tenant | Context `{tenantId:A,userId:U,correlationId:C,client:'web'}`; same real DB | Run each of `{}`, `{tenantId:null}`, `{tenantId:undefined}`, `{tenantId:A}`, `{userId:U}` | Every call succeeds; inside `tx`, `current_setting('app.tenant_id',true)=A`, `app.user_id=U`, `app.correlation_id=C`; `store.get()` remains the original web context; A row visible, B row not | Real PostgreSQL integration | `[K04-T11]` | `null` must not clear the tenant (`issues.md:830-832`); equal explicit values must remain allowed so `app.module.ts:59` / `idempotency.adapter.ts:69` keep working; catches an over-strict fix | **GREEN regression** — current code passes |
| ISSUE-003 evidence | HTTP context A + mismatched `userId` | Context `{tenantId:A,userId:U1,client:'web'}`; same real DB; also test context user `null` + explicit U2 | `withTenantTx({tenantId:A,userId:U2}, fnSpy)` | Rejects `ContextOverrideDenied`, `details.field='user_id'`, `contextValue=U1`, `requestedValue=U2`; callback never called; no rows; no audit actor row written by this attempt | Real PostgreSQL integration | `[K04-T12]` | Current `tenant-database.ts:166` allows actor impersonation; `audit.append` reads `app.user_id`, so audit attribution would be false (`issues.md:822-823`) | **RED** — current code accepts U2 |
| ISSUE-003 | No context and no worker authorization | Construct `TenantDatabase` with no worker authorizer, or with an authorizer that denies/absent identity; do not bind a context | `database.withTenantTx({tenantId:B,userId:W}, fnSpy)` | Rejects `WorkerTenantUnauthorized`, `reason='missing_identity'`, `httpStatus=403`; callback never called; B/A row counts unchanged; no pool borrow or no leak (`stats`/follow-up tx); `store.tryGet()` is `undefined` after rejection | Real PostgreSQL integration | `[K04-T13]` | Current `tenant-database.ts:152-160` synthesizes a trusted worker context and runs with no authorization | **RED** — current code succeeds |
| ISSUE-003 | Authorized worker for B succeeds | Inject a worker authorizer that grants `{task:'audit-chain', source:'worker-1', principal:W}` tenant B; no HTTP context; `app_sample` real connection | `database.withTenantTx({tenantId:B, worker:{task:'audit-chain', source:'worker-1', principal:W}}, fn)` | Succeeds; inside tx `current_setting('app.tenant_id',true)=B`, `app.user_id=W`, correlation set; synthetic context exists with `client='worker'`, `tenant_id=B`, `user_id=W`, `roles`/`permission_scope` reflecting the grant; authorizer called exactly once with the B request; B row visible, A row not; B insert succeeds; `store.tryGet()` is `undefined` after return | Real PostgreSQL integration + authorization seam | `[K04-T14]` | Meets “worker authorized for B succeeds” and proves identity/source recording via the synthetic context; current unconditional allow makes a success-only test vacuous | **BLOCKED** — no authorizer/worker identity API |
| ISSUE-003 | Worker authorized for A asks for B | Same injected authorizer granting only A; no context | `withTenantTx({tenantId:B, worker:{task:'...', source:'...'}}, fnSpy)` | Rejects `WorkerTenantUnauthorized`, `reason='tenant_not_granted'`, `details.tenantId=B`; authorizer was called with B; callback never called; B/A rows unchanged; no borrow/leak | Real PostgreSQL integration + authorization seam | `[K04-T15]` | Meets “worker unauthorized fails”; catches a check that only verifies “some worker identity exists” rather than tenant grant | **BLOCKED** for exact grant-vs-request variant; current no-auth code would allow it |
| K04-T07 regression | Nested same-tenant transaction still throws | Context A; outer transaction A | Outer `withTenantTx({tenantId:A}, () => database.withTenantTx({tenantId:A}, innerSpy))` | Rejects `NestedTransaction`, `code='NESTED_TRANSACTION'`; `innerSpy` never called; subsequent transaction works | Real PostgreSQL integration | `[K04-T16a]` | Preserves existing `k04-transactions.int.spec.ts:155-170` contract | **GREEN regression** — current code passes |
| K04-T07 regression | Nested cross-tenant attempt still throws | Context A; outer A | Outer A, inner `withTenantTx({tenantId:B}, innerSpy)` | Rejects `NestedTransaction` (nested check must precede override check); no B GUC is set; if outer catches the inner error, it can continue and query `app.tenant_id = A`; after outer, `store.transactionDepth()===0` | Real PostgreSQL integration | `[K04-T16b]` | Prevents a nested cross-tenant bypass and catches a remediation that reorders checks and returns a non-nesting error | **GREEN** — current `:162` check runs first |
| K04-T02/T09; PgBouncer | No session GUC leak on the reused pooled backend | Capture the actual `pg` `PoolClient` via an injected pool/test hook; run success A, denied A→B, and authorized worker B; after each release query the same client | On captured client: `SELECT current_setting('app.tenant_id',true), current_setting('app.user_id',true), current_setting('app.correlation_id',true), current_setting('statement_timeout')` | All three app GUCs are empty/unchanged after release; `statement_timeout` equals the pre-test session default, not `TIMEOUTS.interactive/background`; no session-level `SET` observed | Real PostgreSQL integration + test seam | `[K04-T17]` | Existing `K04-T02` is effectively vacuous because the next `withTenantTx({tenantId:null})` sets `''` before its assertion; existing `K04-T09` checks a **new** client, not the pooled backend | **BLOCKED** — no same-backend observation seam |
| K04-T04/T05 regression | P-05 guard still throws inside a transaction | Context/worker-authorized transaction A; `TenantDatabase` mode `test` | Inside tx call `assertOutsideTransaction('fetch:https://example.com')`; outside call it again | Inside throws `TxBoundaryViolation`, `code='TX_BOUNDARY_VIOLATION'`; outside does not throw | Real PostgreSQL integration | `[K04-T18a]` | Preserves P-05 behavior after adding context validation | **GREEN regression** |
| K04-T04/T05; ISSUE-003 | Rejection does not leave transaction depth/P-05 state stuck | Context A; denied override A→B; no open tx | After rejection, inside `store.run(ctxA, ...)`: inspect `store.transactionDepth()`, call `assertOutsideTransaction`, then run a valid A transaction | `transactionDepth()===0`; outside-tx P-05 call does not throw; valid transaction succeeds; no connection leak | Real PostgreSQL integration | `[K04-T18b]` | Catches an early throw after `enterTransaction()` that skips `finally`/`exitTransaction`, leaving P-05 falsely “inside tx” | **RED** — denial does not occur today; after fix must pass |
| ISSUE-003 solution (`issues.md:185-186`) | Explicit protected admin cross-tenant path | Would require an admin role/permission, explicit grant, reason, and audit contract; none exists today | Authorized admin A requests B; unauthorized admin attempts B | Authorized: succeeds, GUC B, audit row records actor A, target B, reason, action; unauthorized: fails, no rows/GUC/leak | Real PostgreSQL integration | `[K04-T19]` | Prevents “admin path” from becoming the same bare `tenantId:B` override; defines explicit audited cross-tenant access | **BLOCKED** — no admin authorization model, path, permission, or audit contract |
| API wiring compatibility | Equal explicit tenant/user from `IdempotencyAdapter` must keep working | Context A/U with idempotency key; real `TenantDatabase`, real `IdempotencyService`, `IdempotencyAdapter` from `apps/api` | `adapter.execute({schema:'sample',payload}, tx => insert item)`; run twice | First succeeds with GUC A/U and one row; second is a duplicate/replay; no `ContextOverrideDenied`; `app.tenant_id=A` equals idempotency ledger tenant | Real PostgreSQL integration | `[K04-T20]` | Protects `app.module.ts:59` and `idempotency.adapter.ts:69` from an over-strict fix; also catches the split where idempotency uses context A but the tx GUC uses B | **GREEN regression** — current equal-explicit path works |

---

## 4. Exact assertions to implement

### K04-T10a/T10b/T10c

- Use a **real `TenantDatabase`**, not `inTenantTx` (`tools/db/test-db.ts:131-166` is a mirror and does not enforce the new rule). Use `inTenantTx` only to seed/observe.
- `fnSpy` must set a flag and, if called, attempt a B write. Asserting only “throws” is not enough: the test must fail if the callback is invoked.
- Assert the exact error class/code and `httpStatus`. A plain `Error` or a database permission error must fail the test.
- “No GUC set to B” is only directly provable with a SQL observer (`T10c`). Without it, the honest assertions are: callback not invoked, no business rows, no audit rows (unless explicitly required), no connection outstanding, and no `idle in transaction` backend.
- Do not require `stats().total===0`; a safe implementation may acquire, validate, and release. Require `waiting=0`, `idle===total`, `total<=max`, and a successful follow-up tx.

### K04-T11

- Run each case as a separate input within one `it`, or as a small table of cases. Every case must assert:
  - `current_setting('app.tenant_id', true) = TENANT_A`
  - `current_setting('app.user_id', true) = USER_A`
  - `current_setting('app.correlation_id', true) = CORRELATION_C`
  - `store.get()` inside the callback still has `client='web'` and `tenant_id=A`
- `{tenantId:null}` must **not** produce an empty tenant. This is explicitly called out in `issues.md:830-832`.
- `{tenantId:TENANT_A}` must be allowed; otherwise the API’s `SAMPLE_DEPS` and `IdempotencyAdapter` break.

### K04-T12

- Isolate tenant from user: use `{tenantId: TENANT_A, userId: U2}` with context A/U1.
- Assert `details.field='user_id'`, exact context/requested values, no callback, no rows.
- Add the `context.user_id=null` + explicit `userId=U2` subcase; it is also impersonation and should be denied.

### K04-T13/T14/T15

- The no-context default must be **fail closed**. A test that only asserts “no-context + explicit tenant succeeds” is vacuous today because `tenant-database.ts:152-160` always allows it.
- The authorized case must prove the authorizer was called with the exact `task`, `source`, `principal`, and `tenantId`.
- The synthetic context assertions must include:
  - `store.get().client === 'worker'`
  - `store.get().tenant_id === TENANT_B`
  - `store.get().user_id === WORKER_ID`
  - `store.get().roles` / `permission_scope` contain the grant
  - `store.get().correlation_id` is set/stable
  - `store.tryGet()` is `undefined` after the call
- T13 and T15 must both prove no callback, no rows, no GUC side effect, and no connection leak.

### K04-T16

- Keep `NestedTransaction` as the expected error for both same-tenant and cross-tenant nesting. The existing check at `tenant-database.ts:162` runs before tenant selection; a remediation that checks override first would change established K04-T07 behavior. If the owner intentionally changes that precedence, update `K04-T16b` and the K04-T07 contract first.
- After the nested failure, run a normal transaction and assert it works; also assert `transactionDepth()===0`.

### K04-T17

- This is the only meaningful proof of PgBouncer transaction-local semantics. It requires capturing the actual pooled `PoolClient`.
- Recommended implementation of the test seam: allow `TenantDatabase` to receive an injected `Pool`/client factory or a query observer for tests. Then after `withTenantTx` resolves, query that same client directly:
  ```sql
  SELECT current_setting('app.tenant_id', true) AS t,
         current_setting('app.user_id', true) AS u,
         current_setting('app.correlation_id', true) AS c,
         current_setting('statement_timeout') AS st;
  ```
- Assert `t/u/c` are empty/unchanged and `st` is the session default. Do not reuse the existing pattern of opening a brand-new `Client` (`k04-transactions.int.spec.ts:217-227`); that cannot see a session-level leak on the pooled backend.

### K04-T18

- `T18a` preserves `TxBoundaryViolation` inside the tx and no throw outside.
- `T18b` is the important new assertion: a denied override must not leave `store.transactionDepth()>0`. This catches a common early-return bug and keeps P-05 honest.

### K04-T19

- Do not write a skipped test. Record as **BLOCKED**. A bare `withTenantTx({tenantId:B})` under an admin-looking context is not an admin path; it is the same ISSUE-003 bug.
- If the owner defines the admin path, add tests for explicit grant, reason, audit row, and denial without grant.

### K04-T20

- Using `app_sample` and a real context is enough. The adapter passes `{tenantId: ctx.tenant_id, userId: ctx.user_id}` at `idempotency.adapter.ts:68-69`, so this must remain allowed after the fix.
- Assert one row in A, no row in B, GUC A/U, and replay behavior.

---

## 5. Testable now vs BLOCKED

| Category | Cases | Why |
|---|---|---|
| Writable against current code, expected to fail for the right reason (RED) | `K04-T10a`, `K04-T10b`, `K04-T12`, `K04-T13`, `K04-T15` default-deny form, `K04-T18b` | These assert rejection that the current code does not produce. They can be written now and should fail with the current implementation. |
| Writable now, expected to remain GREEN regressions | `K04-T11`, `K04-T16a`, `K04-T16b`, `K04-T18a`, `K04-T20` | They pin behavior that must not regress while the override check is added. |
| BLOCKED by missing observability seam | `K04-T10c`, `K04-T17` | No way to inspect the actual pooled backend / executed `set_config` without a pool/client injection or query observer. The existing `K04-T02`/`K04-T09` patterns do not prove the same-backend property. |
| BLOCKED by missing worker authorization model | `K04-T14`; exact grant-vs-request part of `K04-T15` | No `WorkerAuthorizer`, no worker identity in `TxOptions`, no real worker role. A success-only no-context test is vacuous because the current code always allows it. |
| BLOCKED by missing admin cross-tenant model | `K04-T19` | No admin path, permission, role, reason/audit contract. ISSUE-003’s test list does not require it, but its solution sentence does. |

---

## 6. Required real PostgreSQL roles and connections

| Role / connection | Use in these tests |
|---|---|
| `app_sample` (LOGIN, `CONNECTION LIMIT 3`) | The real application role for the transaction under test. It has DML on `sample.item` via `0004_sample_schema.sql:202-206`. Use pool `max:1` for the core tests and keep the raw seed client within the limit (max 1 + one raw client = 2). |
| `migrator` (`NOSUPERUSER`, `NOBYPASSRLS`, table-owner membership) | Seed/read audit rows and inspect `pg_stat_activity`. `app_sample` deliberately has no SELECT on `audit.audit_entry` (`tests/integration/k05-ac039-cross-tenant.int.spec.ts:79-88`). Never use it to assert application tenant isolation. |
| `owner_sample` via `SET LOCAL ROLE` as `migrator` | Only if a FORCE RLS/owner probe is needed; not required for ISSUE-003. |
| `app_relay`, `app_audit_chainer` | Do **not** use for the worker-authorized `sample.item` test. They are specialized and do not have `sample.item` DML; `app_relay` has only schema USAGE (`0004_sample_schema.sql:10`). |
| `app_worker` | Does not exist. This is why true worker-role authorization cannot be proven today. If remediation introduces it, it must be a cluster migration with explicit module grants. |
| Admin superuser connection (`ADMIN_DATABASE_URL`) | Only for `createTestDatabase`/drop and catalog setup, exactly as `tools/db/test-db.ts:15-16,28-64`. Never for application-behavior assertions. |
| Template DB `ucs_template` | Required by `createTestDatabase` (`tools/db/test-db.ts:17,70-92`). |

---

## 7. Recommended commands and expected counts

No command was run in this read-only pass. Before running, verify PostgreSQL, the cluster roles, and `ucs_template` exist. Do **not** run `db:reset` without explicit owner approval.

```bash
# Targeted existing K-04 regression
npx vitest run --project integration tests/integration/k04-transactions.int.spec.ts

# Targeted new ISSUE-003 spec (after the file exists)
npx vitest run --project integration tests/integration/k04-tenant-context.int.spec.ts

# Full integration project
npm run test:integration

# Full suite (unit + integration)
npm test

# After implementation, relevant gates
npm run typecheck
npm run check:boundaries
```

Expected counts based on static inspection:

- Existing `k04-transactions.int.spec.ts`: **15 tests**, 1 file.
- New `k04-tenant-context.int.spec.ts`: **14 core tests** if `K04-T19` is excluded; **11 writable now** without the three blocked seam cases (`T10c`, `T14`, `T17`); **14 after remediation and seams**.
- Existing integration suite: static count is **122 `it()` blocks across 10 files**. The README records an earlier observed run of **123 tests** (`README.md:54-60`). Treat the exact baseline as NOT RE-RUN; the expected delta is **+14** once the new file is complete.
- Therefore expected full integration count after remediation: **136–137 tests**, 11 files. If `K04-T19` is later added, add one more.

---

## 8. Vacuous-test risks

1. **Existing K04-T02 is effectively vacuous for GUC leakage.** It calls `withTenantTx({tenantId:null})` and then reads `app.tenant_id` inside the new transaction. The implementation sets the GUC to `''` before the callback (`tenant-database.ts:176`), so the assertion passes whether or not the previous COMMIT leaked. It does not prove transaction-local cleanup on the same backend.
2. **Existing K04-T09 is weak for the same reason.** It uses a new `connectAs('app_sample')` client (`k04-transactions.int.spec.ts:217`), not the pooled backend used by `TenantDatabase`. A session-level `SET` on the pooled backend would not be visible on the new client.
3. **`inTenantTx` from `tools/db/test-db.ts:131-166` cannot test this defect.** It sets GUC directly from `opts` and does not compare against a context. Using it for the ISSUE-003 cases would produce a false green. Use the real `TenantDatabase`.
4. **A rejection-only test is insufficient.** Assert the exact `ContextOverrideDenied`/`WorkerTenantUnauthorized` type and code, plus callback-not-invoked. Otherwise a `NestedTransaction`, `ContextMissingError`, or a `TypeError` could satisfy `toThrow()`.
5. **“No-context + explicit tenant succeeds” is vacuous for authorization.** It passes today for the wrong reason. It must be paired with a deny case and an authorizer spy.
6. **A subsequent `withTenantTx` cannot prove “no GUC B”.** It sets its own tenant before the assertion. Only a captured backend/query observer can prove the denied call never executed `set_config('app.tenant_id', B)`.
7. **Do not add `.skip` for blocked admin/worker cases.** A skipped test creates false assurance. Report them as BLOCKED with the exact missing contract.
8. **Existing K-04 no-context tests will break after a fail-closed change.** If they are not updated with a worker fixture, the suite will fail for environmental reasons. This must be handled in the remediation PR, not masked by weakening the new tests.
9. **Audit expectations are undefined.** ISSUE-003 does not require an audit row for a denied override. If the owner wants one, define the action/details and add a separate test. Otherwise assert no business side effects and treat audit as out of scope.

---

## 9. Handoff / next action

1. **Owner decision required before implementation:**
   - exact error classes/codes (`ContextOverrideDenied`, `WorkerTenantUnauthorized`);
   - worker authorization seam (`WorkerAuthorizer` + worker identity in `TxOptions`, or an approved equivalent);
   - whether denied overrides are audited;
   - whether an admin cross-tenant path is in scope for this remediation.
2. **Implementation prerequisites for tests:**
   - add the stable error types in `libs/shared/src/errors.ts`;
   - add worker authorization with an injectable policy;
   - add a test-visible pool/client/query observer or injectable `Pool` for same-backend PgBouncer assertions;
   - update existing no-context K-04 tests with an authorized worker fixture, without adding a production test bypass.
3. **Then write tests first:** `K04-T10` through `K04-T18`, plus `K04-T20`; leave `K04-T19` BLOCKED until an admin contract exists.
4. **After implementation:** update K-04 traceability in `docs/traceability.json` and run the targeted and full commands above.
</task_result>
</task>
```

**Tool: task**

**Input:**
```json
{
  "description": "DB constraints ISSUE-003",
  "subagent_type": "ucs-database-engineer",
  "prompt": "READ-ONLY. Do not modify any file. Repository: /data/data/com.termux/files/home/UCS-Project.\n\nTask: database-side review for ISSUE-003 (tenant-context override) — determine whether the fix needs any schema/role/RLS change and whether DB guarantees can reinforce a kernel-level fix. No implementation.\n\nRead:\n- AGENTS.md DB rules, .opencode/skills/multi-tenancy-rls/SKILL.md, .opencode/skills/postgresql-kysely/SKILL.md\n- db/migrations/0003_tenants.sql, 0004_sample_schema.sql, 0005_audit.sql, 0007_security_hardening.sql, db/migrations/cluster/0001_roles.sql\n- libs/kernel/src/db/tenant-database.ts (set_config calls, timeouts)\n- libs/platform/messaging/src/consumer.ts (direct set_config around 456-480)\n- tools/db/test-db.ts (inTenantTx helper, roles, urlFor)\n- docs/issues/phase0/issues.md ISSUE-003 and ISSUE-004\n- docs/SAD Document/HLD/SAD_v2-1.md §9.2/§9.3 and ADR-04/ADR-07\n- tests/integration/k05-rls.int.spec.ts, k04-transactions.int.spec.ts\n\nDeliver:\n1. Whether a kernel-only code fix is sufficient for ISSUE-003 or whether DB roles/grants/RLS/functions must change. Justify.\n2. The exact DB-level facts that constrain the design: which roles exist (app_sample, app_relay, app_audit_chainer, migrator, etc.), whether any role can change app.tenant_id, whether RLS is FORCE, and what that means for a \"worker authorized for tenant B\" test.\n3. Whether the existing test helper `inTenantTx` mirrors production and whether tests would give false confidence.\n4. Any need for a new migration (e.g. tenant authorization for background jobs) — if the current spec lacks a data model for worker authorization, say so explicitly rather than inventing one.\n5. Real-PostgreSQL verification requirements (roles, connections, what cannot be claimed without them).\n6. Backward-compatibility impact on existing schema/tests.\n\nReturn a structured handoff with file/line evidence. Do not edit anything."
}
```

**Output:**
```
<task id="ses_e148e4762ffeB3N1G6DuS3kz95" state="completed">
<task_result>
# UCS Task Handoff: ISSUE-003 DB-side review

> **Constraint notice:** The maximum number of steps for this agent has been reached. No further tool calls were made. The repository was not modified.

## 1. Task and outcome

- **Requested outcome:** Read-only database review of ISSUE-003 (tenant-context override) to determine whether DB schema/roles/grants/RLS must change, and whether DB guarantees can reinforce the kernel fix.
- **Work completed:** Inspected AGENTS DB rules, both relevant Skills, all named migrations, `tenant-database.ts`, `consumer.ts`, the real-PostgreSQL test harness, ISSUE-003/004, SAD §9.2/§9.3 and ADR-04/07, and the K-04/K-05 tests. No files changed.
- **Current state:** **Verified statically; live-PostgreSQL verification BLOCKED** (server not running).

### Bottom line

- **A kernel-only fix is sufficient for ISSUE-003 as reported.** No schema, role, grant, RLS-policy, or function change is required.
- **The database cannot enforce the kernel authorization decision.** RLS enforces *whichever* `app.tenant_id` the connection sets; it cannot tell a legitimate background tenant from an override.
- **A “worker authorized for tenant B” test is not a DB test under the current model.** The schema has no worker/job authorization data model, and the worker consumer connects as the same `app_sample` role as the API.
- **No migration should be written for ISSUE-003.** Any DB-enforced worker authorization would be a separate architecture/product decision.

---

## 2. Source references and evidence

| Source | What it establishes |
|---|---|
| `libs/kernel/src/db/tenant-database.ts:148-197` | `withTenantTx` implementation |
| `tenant-database.ts:165-167` | `options.tenantId ?? ctx?.tenant_id`; same override for `userId`/`correlationId` |
| `tenant-database.ts:152-159` | Synthetic `client: 'worker'` context when no context exists |
| `tenant-database.ts:176-178` | `set_config(..., true)` transaction-local settings |
| `tenant-database.ts:78-93` | Raw `Executor` exposes arbitrary `query`, allowing later `set_config` |
| `libs/platform/messaging/src/consumer.ts:465-476` | Consumer begins its own tx and sets `app.tenant_id` directly |
| `consumer.ts:471` | `set_config('app.tenant_id', event.tenantId, true)` |
| `consumer.ts:36-42` | Consumer state is cross-tenant by design via SECURITY DEFINER functions |
| `apps/worker/src/runtime/consumer-registry.service.ts:44-57` | Consumer uses `databaseUrlSample` |
| `apps/api/src/config.ts:84-90` | API `DATABASE_URL` must be `app_sample` |
| `db/migrations/cluster/0001_roles.sql:10-20,34-41,45-47` | Role inventory, attributes, memberships |
| `db/migrations/0003_tenants.sql:21-25,31-33,36-38` | `platform.tenant` RLS, grants, seeded predictable UUIDs |
| `db/migrations/0004_sample_schema.sql:31-36,61-67,96-106,144-150,171-177,193-197` | ENABLE + FORCE RLS on sample tables |
| `0004_sample_schema.sql:202-206,213-220` | Table grants and `owner_sample` ownership |
| `0004_sample_schema.sql:426-445,608-627` | `consumer_record` and consumer function grants |
| `db/migrations/0005_audit.sql:105-107,268-276,284-287` | Audit reads GUC; ENABLE-only RLS; owner bypass |
| `db/migrations/0007_security_hardening.sql:9-10,23-38,50-58` | Latest migration changes privileges only |
| `tools/db/test-db.ts:24-26,80,94-98,131-166` | `urlFor`, CONNECT grant list, `connectAs`, `inTenantTx` |
| `tests/integration/k04-transactions.int.spec.ts:28-32,40-61,155-162` | Real `TenantDatabase` tests |
| `tests/integration/k05-rls.int.spec.ts:28-44,52-66,129-158,213-219` | RLS tests as `app_sample`; owner/FORCE proof; no identity schema |
| `tests/integration/k15-security-definer.int.spec.ts:18-19,99-105,119-181,242-306` | Grant matrix, role matrix, SECURITY DEFINER proof |
| `docs/SAD Document/HLD/SAD_v2-1.md:431-445` | Proposed role model; not all roles implemented |
| `SAD_v2-1.md:447-467` | RLS/GUC contract; `withTenantTx`; job_due design |
| `SAD_v2-1.md:1323,1326` | ADR-04 only principle accepted; ADR-07 proposed |
| `docs/issues/phase0/issues.md:815-853` | ISSUE-003 evidence and proposed solution |
| `docs/issues/phase0/issues.md:836-853` | ISSUE-004 GUC trust-model finding |
| `db/schemas-contract/kernel.job_due.v1.json:1-28` | `job_due` contract only; no DB table |
| `libs/platform/messaging/src/envelope.ts:181-187` | `job_due` registry entry; no producer/consumer |

---

## 3. Deliverable 1 — Is a kernel-only fix sufficient?

**Yes, for ISSUE-003 as reported.**

The defect is that internal code can pass `options.tenantId` (and `options.userId`) that differ from the authenticated request context; `tenant-database.ts:165-167` silently prefers `options` over context. The proposed remedy in `issues.md:815-834` is explicitly about separating HTTP, worker, and administrative transactions in `withTenantTx`. That is a kernel/application-boundary change.

**No DB change is required to fix it:**

- RLS already enforces the selected tenant on all sample business tables: `0004:31-36` etc. The policy is stable regardless of how the kernel chooses the tenant.
- Roles and grants already prevent app roles from becoming owner/migrator or bypassing RLS: `cluster/0001_roles.sql:34-41`, `0004:213-220`.
- `0007_security_hardening.sql:9-10` explicitly scopes itself to privileges and does not alter roles, RLS, or tables.

**DB guarantees cannot reinforce the kernel decision itself:**

- Any connection that can run SQL can set the custom GUC. `app_sample` can call `SELECT set_config('app.tenant_id', ..., true)` or `SET LOCAL`; `tests/integration/k05-rls.int.spec.ts:61-64` already does this directly as `app_sample`.
- PostgreSQL custom GUCs are USERSET; the `GRANT SET ON PARAMETER` privilege governs persistent `ALTER ROLE ... SET`/`CREATE FUNCTION ... SET` defaults, not `SET`/`SET LOCAL`/`set_config` on a connection. So no realistic revocation can stop this.
- RLS sees only the resulting GUC value. It cannot distinguish “request A legitimately acting for B” from “request A overriding to B.”

**What DB does reinforce:** once a tenant is selected, FORCE RLS prevents cross-tenant reads/writes, and app roles cannot escalate to `owner_sample`, `relay_reader`, or `consumer_reader` because only `migrator` holds those memberships (`cluster/0001_roles.sql:45-47`). That is defense against query mistakes, not against the ISSUE-003 override.

**Optional DB defense-in-depth (not required):** add invariant checks inside SECURITY DEFINER consumer functions, e.g. require `p_tenant_id = current_setting('app.tenant_id', true)::uuid` in `sample.consumer_record` (`0004:426-445`). This detects consumer/kernel mismatch but does not authorize a tenant. It would be a new corrective migration and needs owner approval; it is not part of ISSUE-003.

---

## 4. Deliverable 2 — Exact DB-level facts

### Roles that exist

From `db/migrations/cluster/0001_roles.sql:10-20`:

| Role | Login | Conn limit | Purpose |
|---|---:|---:|---|
| `migrator` | yes | 8 | migration/CI role; member of NOLOGIN owners |
| `owner_sample` | no | unlimited | owns sample tables |
| `app_sample` | yes | 3 | API and worker consumer |
| `app_relay` | yes | 1 | relay/outbox functions |
| `app_audit_chainer` | yes | 1 | audit chain function |
| `reporting_reader` | yes | 4 | reporting reads |
| `relay_reader` | no | unlimited | owner of relay functions |
| `consumer_reader` | no | unlimited | owner of consumer-state functions |

All are `NOSUPERUSER NOBYPASSRLS` (`cluster/0001_roles.sql:34-41`). Only `migrator` receives role memberships: `GRANT owner_sample TO migrator; GRANT relay_reader TO migrator; GRANT consumer_reader TO migrator` (`:45-47`). No `app_*` role is a member of another role according to the migrations.

The SAD proposes additional roles (`app_platform`, `audit_reader`, `ops_operator`, 16 `app_*` roles) at `SAD_v2-1.md:431-443`, but only the eight above exist in the migrations.

### Can a role change `app.tenant_id`?

**Yes.** Every LOGIN role can set its own custom GUC; `set_config` is a normal function and `SET LOCAL` requires no project grant. The seed tenant IDs are also discoverable and predictable: `platform.tenant` has `GRANT SELECT` to `app_sample`, `app_relay`, `reporting_reader` (`0003:31-33`) and seeded UUIDs ending `…aa`/`…bb` (`0003:36-38`). `app_sample` already demonstrates direct GUC control in `k05-rls.int.spec.ts:61-64`.

`migrator` is additionally able to `SET ROLE owner_sample` because of membership; K-05 uses exactly that path to test FORCE (`k05:129-158`). `app_*` roles cannot do that.

### RLS FORCE status

- **`sample.*` business tables:** `ENABLE` + `FORCE` RLS on `item`, `outbox`, `aggregate_sequence`, `inbox`, `offset`, `dead_letter`, `parked_event`, `idempotency_key` (`0004:31-32,61-62,76-77,96-97,114-118,144-145,171-172,193-194`). FORCE means even `owner_sample` is filtered.
- **`platform.tenant`:** `ENABLE` only, no FORCE (`0003:21`); policy is `FOR SELECT USING (true)` (`0003:24-25`). This is intentional; the tenant directory is readable, not writable, by app roles.
- **`audit.audit_entry`:** `ENABLE` only, no FORCE (`0005:284`); policy is `USING`, with no `WITH CHECK` (`0005:286-287`). `migrator` (owner) bypasses RLS; app roles have no direct table access except `reporting_reader` SELECT. `audit.append` is SECURITY DEFINER and reads `app.tenant_id`/`app.user_id` from GUC (`0005:105-107`).
- **`messaging` tables:** no RLS; only `migrator` holds direct table grants (`0006:298-303`). App roles access only through SECURITY DEFINER functions.

### What this means for a “worker authorized for tenant B” test

It cannot be proven at the DB layer with the current model:

1. The worker consumer uses `DATABASE_URL_SAMPLE` (`consumer-registry.service.ts:44-57`), i.e. `app_sample` — the same role as the API (`apps/api/src/config.ts:84-90`). PostgreSQL cannot distinguish an HTTP transaction from a worker transaction.
2. RLS admits any tenant whose UUID is placed in the GUC. `app_sample` can place B there.
3. There is no table, role, or function that records which tenants a worker is authorized for. A test asserting “B succeeds” would pass simply because `app_sample` can set B; a test asserting “unauthorized B fails” has nothing to fail against.
4. Testing with `app_relay` or `app_audit_chainer` would fail with permission errors, not an authorization decision, because those roles lack sample DML (`0004:202-206,641-649`; `k15:290-305`).

---

## 5. Deliverable 3 — Does `inTenantTx` mirror production?

**Partially, and not for this issue.**

Similarities (`tools/db/test-db.ts:131-166`):

- Opens `BEGIN`/`COMMIT`/`ROLLBACK`.
- Sets `app.tenant_id`, `app.user_id`, `app.correlation_id` with `set_config(..., true)`.
- Binds AsyncLocalStorage context like entry points.

Differences that matter:

- It does **not** implement `options.tenantId ?? ctx.tenant_id` or any mismatch check. It always uses `opts.tenantId` directly (`test-db.ts:151`). Therefore it reproduces the *current vulnerable override behavior*, not the intended fixed behavior.
- It does **not** call `ContextStore.enterTransaction/exitTransaction`, so the P-05 marker and nesting guard are not exercised.
- It applies only optional `statement_timeout` (`:156-158`), not the production `lock_timeout`/`idle_in_transaction_session_timeout` (`tenant-database.ts:181-185`).
- It does not use the real pool, synthetic-context path, or connection release semantics.

**False-confidence risk:** an ISSUE-003 negative test written with `inTenantTx` (context A, `opts.tenantId` B) would set B and likely succeed, proving only that RLS works for B. It would not prove the kernel rejects the override. The existing K-05 suite is valid for RLS but says nothing about ISSUE-003. The correct test must use `TenantDatabase.withTenantTx` with a bound `ContextStore`, as K-04 does (`k04:28-32,40-61`).

---

## 6. Deliverable 4 — Is a new migration needed?

**No new migration is needed for ISSUE-003.**

- The fix is kernel-only; existing schema and RLS already express the invariant.
- `0007_security_hardening.sql` is the latest applied migration. Any future change must be `0008_*.sql`; applied migrations must not be edited.

**Explicit gap — worker authorization has no data model:**

- The only relevant artifact is the `kernel.job_due.v1` contract (`db/schemas-contract/kernel.job_due.v1.json:1-28`) and its registry entry (`envelope.ts:181-187`). It carries `jobId`, `module`, `jobType`, payload; the envelope carries `tenant_id`.
- There is **no** `job_schedule`/`job_due` table, no job-assignment table, no worker role, no per-tenant worker authorization table, and no producer/consumer in `db/migrations` or application code.
- SAD §9.3 item 5 (`SAD_v2-1.md:466`) describes cross-tenant operations via `kernel.job_due` per (job, tenant), but that is design intent, not implemented schema.
- Therefore: **do not invent a worker-authorization schema.** If the owner wants DB-enforced worker authorization, that requires a separate architecture decision (new table/role/policies, grants, migration 0008+, and test-harness updates).

If such a migration were ever added, blast radius includes:
- cluster role migration and CONNECT grants in `test-db.ts:80`;
- K-02 role assertions (`k02:24-36`) and K-15 role/function allowlists (`k15:18-62`);
- `check:grants`, templates, worker configuration, and test-template rebuild.

---

## 7. Deliverable 5 — Real-PostgreSQL verification requirements

**Current result: BLOCKED.** `pg_isready -h 127.0.0.1 -p 5432` returned `no response`. No live catalog or role probes were performed. The local cluster data directory reports `PG_VERSION` 18; `pg_config --version` reports PostgreSQL 18.6. CI uses `postgres:17` (`.github/workflows/ci.yml:23-24`). README says “>=16 (17 in this sandbox)” (`README.md:160`), which is stale relative to the local cluster. Do not claim production-version parity.

Required setup (not run; `db:reset` is not authorized):

```bash
npm run db:roles
npm run db:migrate
npm run db:template
```

Required catalog queries as `migrator`/admin, but never as superuser for app-isolation claims:

```sql
SELECT version();
SELECT rolname, rolsuper, rolbypassrls, rolcanlogin, rolconnlimit
  FROM pg_roles
 WHERE rolname IN ('migrator','owner_sample','app_sample','app_relay',
                   'app_audit_chainer','reporting_reader','relay_reader','consumer_reader');

SELECT m.rolname AS member, g.rolname AS granted_role
  FROM pg_auth_members am
  JOIN pg_roles m ON m.oid = am.member
  JOIN pg_roles g ON g.oid = am.roleid;

SELECT n.nspname, c.relname, c.relrowsecurity, c.relforcerowsecurity
  FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace
 WHERE n.nspname IN ('sample','platform','audit');

SELECT schemaname, tablename, policyname, cmd, qual, with_check
  FROM pg_policies
 WHERE schemaname IN ('sample','platform','audit');
```

Role probes that must use real app roles:

- As `app_sample`, in one transaction, set `app.tenant_id` to B and read/write sample rows; this demonstrates that GUC selection is possible. It is **evidence for ISSUE-004**, not proof that ISSUE-003 is fixed.
- As `app_sample`, attempt `SET ROLE owner_sample` and `SET ROLE migrator`; expect `42501`.
- As `migrator`, `SET LOCAL ROLE owner_sample`, set tenant A, and read `sample.item`; this is the K-05 FORCE proof.
- As `app_relay`, attempt direct `SELECT * FROM sample.item` and `sample.outbox`; expect denial, while `sample.outbox_fetch` works.
- As `reporting_reader`, set any tenant and read `sample.item`/`audit.audit_entry`; this confirms the reporting role can choose its own GUC.
- Kernel behavior must be tested with `TenantDatabase.withTenantTx` under a bound context, not with `inTenantTx`.

**Cannot be claimed without real PostgreSQL:**

- Actual role attributes, memberships, FORCE flags, policies, and effective grants.
- That empty/missing tenant context returns zero rows without error (`k05:52-66`).
- That cross-tenant writes fail with `WITH CHECK` (`k05:85-127`).
- That owner/migrator cannot bypass FORCE on sample tables (`k05:129-158`).
- That any app role can set the GUC in practice.
- That the kernel fix rejects the override; this needs code and tests, not DB inspection.
- Any “worker authorized/unauthorized” result; no authorization model exists.

---

## 8. Deliverable 6 — Backward-compatibility impact

**If the fix remains kernel-only:**

- No schema, grants, RLS, roles, functions, or data changes. No lock/backfill/expand-contract concerns.
- Existing K-05 RLS tests remain valid and unchanged.
- Existing K-04 tests should remain green if the fix preserves matching-tenant behavior:
  - explicit tenant outside a context uses the synthetic context (`k04:40-47`);
  - context-provided tenant is used when options omit it (`k04:49-60`);
  - nested calls still throw (`k04:155-169`);
  - null/empty-tenant behavior must be preserved (`k04:63-80`). Note ISSUE-003’s correction that `??` means passing `null` does not clear a context tenant; changing that is a separate semantic change and may require test updates.
- Existing callers found in the repo pass matching tenants: API (`app.module.ts:59-61`, `idempotency.adapter.ts:63-71`), module facade (`libs/modules/sample/src/items.ts:45-112`), and the Phase 0 demo (`tools/demo/phase0.ts:573-590,625-630`). No repo caller intentionally passes a tenant different from its bound context, so the fix should not break them.
- The consumer path (`consumer.ts:471`) does not use `withTenantTx`; a fix there is separate. If background authorization is added, the consumer must be integrated or it remains an alternate path.

**If a DB-level worker-authorization change is later chosen:**

- It is not backward-compatible by default: it adds roles/tables/policies and requires cluster + database migration sequencing, grants, test-template rebuild, K-02/K-15 updates, and `check:grants` updates.
- It must not be smuggled into ISSUE-003.

---

## 9. Impact and risks

- **Security/tenant isolation:** Kernel-only fix closes the internal override path. DB cannot defend against an app role issuing its own SQL; that remains ISSUE-004. Do not claim RLS prevents all tenant-isolation attacks.
- **Audit:** `audit.append` derives tenant and actor from GUC (`0005:105-107`). If `options.userId` is still overridable, audit attribution can be spoofed even after the tenant fix. There is no identity membership model in Phase 0 (`k05:213-219`), so DB cannot validate user-to-tenant attribution.
- **Messaging/consumer:** `consumer_record` trusts `p_tenant_id` (`0004:426-445`), and its policy admits `consumer_reader` (`0004:102-106`). A DB invariant check is possible but optional and out of scope.
- **Transactions:** no DB transaction changes; kernel tests must preserve nested-transaction and timeout behavior.
- **Migration/performance:** none for the kernel fix.

---

## 10. Findings and next action

### Findings

1. **ISSUE-003 is a kernel authorization defect, not a DB defect.** No schema/role/RLS/grant change is required.
2. **DB cannot enforce the selection.** Any app role can set `app.tenant_id`; this is ISSUE-004’s documented trust boundary.
3. **No worker authorization model exists.** `app_sample` is used by both API and consumer; no job/authorization table or role exists. A DB-level “worker authorized for B” test cannot be written honestly.
4. **`inTenantTx` does not mirror `withTenantTx` for override semantics.** It would give false confidence for ISSUE-003; use `TenantDatabase` for that test.
5. **No migration is needed.** Do not create one for ISSUE-003; do not invent worker authorization schema.

### Required follow-up

- Implement and test the kernel fix in `TenantDatabase.withTenantTx`: interactive requests must derive tenant from context and reject mismatched options; background paths must require an explicit trusted authorization source.
- Add tests using the real `TenantDatabase` and app role: context A + options B must reject; worker authorized for B must succeed only once an authorization source exists; unauthorized must reject. The worker cases are blocked on a product/architecture decision.
- Address `userId` spoofing in the same kernel boundary; DB cannot validate it in Phase 0.
- Separately decide whether ISSUE-004 needs a threat-model document or optional function-level invariant checks; do not conflate it with ISSUE-003.
- Run the real-PostgreSQL verification commands above once the server is available and record the actual PostgreSQL version.

**Next owner/agent:** Kernel/backend engineer for the code fix, with product/architecture owner decision on worker authorization. Independent security review is required because the change affects tenant isolation and audit attribution.

**Ready for independent review?** Yes for the DB conclusion; the implementation is not started. Live-PostgreSQL claims remain **BLOCKED** until the server is running.
</task_result>
</task>
```

---

## Assistant (Ucs-Orchestrator · DeepSeek V4.1 Flash Free · 10.1s)

_Thinking:_

Now I have thorough specialist inputs. Let me verify a few crucial claims myself per "handoff is index, not proof":

1. Check `consumer.ts` lines ~460-480 to confirm direct set_config.
2. Check `apps/api/src/sample/sample.controller.ts` and request-context.middleware/authn.guard to confirm.
3. Check `libs/shared/src/errors.ts` for existing error types.
4. Check `libs/kernel/src/index.ts` exports.
5. Check `db/migrations/0005_audit.sql` audit.append using GUC.
6. Check `tools/db/test-db.ts` inTenantTx.
7. Check SAD line numbers ~443-467 and ADR list confirm ends ADR-24.
8. Check whether the working tree has changes to tenant-database.ts (git diff says not modified).
9. Check README status and traceability for K-04.

Also check test DB availability (is Postgres running?) since the user wants review only, but we can report whether tests can be run later. Run `pg_isready` or check. That's non-destructive.

Let me read those files.

**Tool: bash**

**Input:**
```json
{
  "command": "sed -n '450,485p' libs/platform/messaging/src/consumer.ts; echo \"---ERRORS---\"; sed -n '1,140p' libs/shared/src/errors.ts; echo \"---KERNEL INDEX---\"; cat libs/kernel/src/index.ts"
}
```

**Output:**
```
  async #park(event: ConsumedEvent, expected: number): Promise<void> {
    await this.#client.query(
      `SELECT ${this.#config.schema}.consumer_park($1,$2,$3,$4,$5,$6,$7)`,
      [
        this.#config.name,
        event.eventId,
        event.tenantId,
        event.aggregateId,
        event.aggregateSeq,
        expected,
        event.logSeq,
      ],
    );
  }

  async #handleOne(event: ConsumedEvent): Promise<'ok' | 'duplicate' | 'dead' | 'retry'> {
    const t = TIMEOUTS.background;
    // G4 / E-07: handler effects + inbox + cursor advance in a single tx.
    await this.#client.query('BEGIN');
    let inTx = true;
    try {
      await this.#client.query(`SELECT set_config('app.tenant_id', $1, true)`, [event.tenantId]);
      await this.#client.query(`SELECT set_config('app.correlation_id', $1, true)`, [
        event.correlationId ?? '',
      ]);
      await this.#client.query(`SET LOCAL statement_timeout = ${Number(t.statementTimeoutMs)}`);
      await this.#client.query(`SET LOCAL lock_timeout = ${Number(t.lockTimeoutMs)}`);

      const seen = await this.#client.query<{ consumer_seen: boolean }>(
        `SELECT ${this.#config.schema}.consumer_seen($1, $2) AS consumer_seen`,
        [this.#config.name, event.eventId],
      );
      if (seen.rows[0]?.consumer_seen) {
        // Idempotent replay: advance the cursor, do not re-run the handler.
        await this.#advance(event.logSeq);
        await this.#client.query('COMMIT');
---ERRORS---
/**
 * Unified error shape (SAD §7.5 / K06-T08).
 * Messages are i18n keys (`message_key`), never user-facing prose, so the
 * web (RTL) and Flutter clients can localise without server changes.
 */
export type ErrorDetails = Record<string, unknown>;

export interface ErrorPayload {
  code: string;
  message_key: string;
  details: ErrorDetails;
  correlation_id: string | null;
}

export class AppError extends Error {
  readonly code: string;
  readonly messageKey: string;
  readonly details: ErrorDetails;
  readonly httpStatus: number;
  correlationId: string | null = null;

  constructor(
    code: string,
    messageKey: string,
    httpStatus: number,
    details: ErrorDetails = {},
  ) {
    super(`${code}: ${messageKey}`);
    this.name = new.target.name;
    this.code = code;
    this.messageKey = messageKey;
    this.details = details;
    this.httpStatus = httpStatus;
    Error.captureStackTrace?.(this, new.target);
  }

  toPayload(correlationId: string | null): ErrorPayload {
    return {
      code: this.code,
      message_key: this.messageKey,
      details: this.details,
      correlation_id: correlationId ?? this.correlationId,
    };
  }
}

/** K06-T03 — tampered or malformed public identifier. */
export class InvalidPublicId extends AppError {
  constructor(details: ErrorDetails = {}) {
    super('INVALID_PUBLIC_ID', 'errors.invalid_public_id', 400, details);
  }
}

/** AC-039 — a caller touched a resource owned by another tenant. */
export class CrossTenantAccess extends AppError {
  constructor(details: ErrorDetails = {}) {
    super('CROSS_TENANT_ACCESS', 'errors.cross_tenant_access', 403, details);
  }
}

/** K03-T01 — context was read outside a request scope. */
export class ContextMissingError extends AppError {
  constructor() {
    super('CONTEXT_MISSING', 'errors.context_missing', 500);
  }
}

/** K04-T04 / P-05 — external I/O attempted inside a database transaction. */
export class TxBoundaryViolation extends AppError {
  constructor(operation: string) {
    super('TX_BOUNDARY_VIOLATION', 'errors.tx_boundary_violation', 500, { operation });
  }
}

/** K04-T07 — nested withTenantTx call. */
export class NestedTransaction extends AppError {
  constructor() {
    super('NESTED_TRANSACTION', 'errors.nested_transaction', 500);
  }
}

/** K08-T03 — event does not match its registered JSON Schema. */
export class EventContractViolation extends AppError {
  constructor(details: ErrorDetails = {}) {
    super('EVENT_CONTRACT_VIOLATION', 'errors.event_contract_violation', 500, details);
  }
}

/** K10-T03 — idempotency key reused with a different payload. */
export class IdempotencyKeyReused extends AppError {
  constructor(details: ErrorDetails = {}) {
    super('IDEMPOTENCY_KEY_REUSED', 'errors.idempotency_key_reused', 422, details);
  }
}

/** K10-T01 — a write endpoint marked @Idempotent was called without a key. */
export class IdempotencyKeyMissing extends AppError {
  constructor() {
    super('IDEMPOTENCY_KEY_MISSING', 'errors.idempotency_key_missing', 400);
  }
}

/**
 * The resource does not exist *within the caller's tenant*.
 *
 * Deliberately distinct from CrossTenantAccess: a row that belongs to another
 * tenant must answer 403 (AC-039), because telling the caller "not found" would
 * hide the fact that their identifier was valid and is being refused. 404 is
 * reserved for ids that resolve to nothing at all.
 */
export class NotFound extends AppError {
  constructor(details: ErrorDetails = {}) {
    super('NOT_FOUND', 'errors.not_found', 404, details);
  }
}
---KERNEL INDEX---
export * from './context/request-context';
export * from './context/authn';
export * from './context/logger';
export * from './db/tenant-database';
export * from './idempotency/hash';
export * from './idempotency/idempotency-service';
export * from './idempotency/idempotent';

```

**Tool: bash**

**Input:**
```json
{
  "command": "sed -n '85,130p' db/migrations/0005_audit.sql; echo \"---TESTDB---\"; sed -n '110,170p' tools/db/test-db.ts"
}
```

**Output:**
```
  ))
$$;

-- ---------------------------------------------------------------------
-- K07-T01/T02/T05: append inside the caller's transaction.
-- SECURITY DEFINER so app_* roles never receive SELECT/INSERT on the table.
-- ---------------------------------------------------------------------
CREATE OR REPLACE FUNCTION audit.append(
  p_action        text,
  p_resource_type text DEFAULT NULL,
  p_resource_id   uuid DEFAULT NULL,
  p_purpose       text DEFAULT NULL,
  p_details       jsonb DEFAULT NULL,
  p_actor_role    text DEFAULT NULL
) RETURNS bigint
LANGUAGE plpgsql
SECURITY DEFINER
SET search_path = audit, public
AS $$
DECLARE
  v_tenant uuid := NULLIF(current_setting('app.tenant_id', true), '')::uuid;
  v_actor  uuid := NULLIF(current_setting('app.user_id', true), '')::uuid;
  v_corr   text := NULLIF(current_setting('app.correlation_id', true), '');
  v_seq    bigint;
BEGIN
  IF p_action IS NULL OR btrim(p_action) = '' THEN
    RAISE EXCEPTION 'audit.append requires an action';
  END IF;

  PERFORM audit.ensure_month_partition(now());

  INSERT INTO audit.audit_entry
    (tenant_id, actor_id, actor_role, action, resource_type, resource_id,
     purpose, correlation_id, details)
  VALUES
    (v_tenant, v_actor, p_actor_role, p_action, p_resource_type, p_resource_id,
     p_purpose, v_corr, p_details)
  RETURNING seq INTO v_seq;

  RETURN v_seq;
END $$;

-- ---------------------------------------------------------------------
-- K07-T06..T08: seal pending entries into the hash chain.
-- Advisory xact lock per chain serialises concurrent runs; only NULL-chain
-- rows are touched, so two simultaneous callers stay safe.
---TESTDB---
    return err as Error;
  }
}

export interface TxOptions {
  tenantId?: string | null;
  userId?: string | null;
  correlationId?: string;
  statementTimeoutMs?: number;
}

/**
 * Minimal withTenantTx for raw integration tests: mirrors the production
 * implementation in libs/kernel/db (SET LOCAL only, never session SET).
 *
 * It also binds the request context in AsyncLocalStorage, exactly as the real
 * HTTP/worker entry points do. Without it, code that legitimately reads the
 * context (outbox correlation ids, audit actor, P-05 transaction marker) would
 * behave differently under test than in production — the harness must not
 * change the semantics it is meant to verify.
 */
export async function inTenantTx<T>(
  client: Client,
  opts: TxOptions,
  fn: () => Promise<T>,
): Promise<T> {
  if (contextStore.tryGet()) {
    return runInTx(client, opts, fn);
  }
  const ctx = buildContext({
    tenantId: opts.tenantId ?? null,
    userId: opts.userId ?? null,
    correlationId: opts.correlationId ?? undefined,
    client: 'test',
  });
  return contextStore.run(ctx, () => runInTx(client, opts, fn));
}

async function runInTx<T>(client: Client, opts: TxOptions, fn: () => Promise<T>): Promise<T> {
  await client.query('BEGIN');
  try {
    await client.query(`SELECT set_config('app.tenant_id', $1, true)`, [opts.tenantId ?? '']);
    await client.query(`SELECT set_config('app.user_id', $1, true)`, [opts.userId ?? '']);
    await client.query(`SELECT set_config('app.correlation_id', $1, true)`, [
      opts.correlationId ?? '',
    ]);
    if (opts.statementTimeoutMs) {
      await client.query(`SET LOCAL statement_timeout = ${Number(opts.statementTimeoutMs)}`);
    }
    const out = await fn();
    await client.query('COMMIT');
    return out;
  } catch (err) {
    await client.query('ROLLBACK').catch(() => undefined);
    throw err;
  }
}

/**
 * Real `Executor` over a live client — the same three-method surface the kernel
 * hands to module code, so tests exercise the production contract rather than a

```

**Tool: bash**

**Input:**
```json
{
  "command": "sed -n '1,80p' apps/api/src/sample/sample.controller.ts; echo \"---MW---\"; sed -n '1,60p' apps/api/src/context/request-context.middleware.ts; echo \"---GUARD---\"; sed -n '30,70p' apps/api/src/auth/authn.guard.ts"
}
```

**Output:**
```
import 'reflect-metadata';
import { Controller, Get, Inject, Param, UseGuards } from '@nestjs/common';
import { type ContextStore } from '@ucs/kernel';
import { AppError } from '@ucs/shared';
import {
  getSampleItem,
  type SampleDeps,
  type SampleItemView,
} from '@ucs/module-sample';
import { AuthnGuard } from '../auth/authn.guard';
import { CONTEXT_STORE, SAMPLE_DEPS } from '../tokens';

/**
 * `GET /api/v1/sample/items/:publicId` (K05-T10 / AC-039).
 *
 * The handler reads tenant identity from the bound request context only. The
 * controller contains no business rule: the sample module owns decoding,
 * tenant verification, the 403 audit and the row lookup.
 */
@Controller('api/v1/sample/items')
@UseGuards(AuthnGuard)
export class SampleController {
  constructor(
    @Inject(SAMPLE_DEPS) private readonly deps: SampleDeps,
    @Inject(CONTEXT_STORE) private readonly store: ContextStore,
  ) {}

  @Get(':publicId')
  async getItem(@Param('publicId') publicId: string): Promise<SampleItemView> {
    const ctx = this.store.get();
    if (!ctx.tenant_id) {
      throw new AppError('TENANT_REQUIRED', 'errors.tenant_required', 401);
    }

    return getSampleItem(
      this.deps,
      {
        tenantId: ctx.tenant_id,
        userId: ctx.user_id,
        correlationId: ctx.correlation_id,
      },
      publicId,
    );
  }
}
---MW---
import type { NextFunction, Request, Response } from 'express';
import {
  buildContext,
  normaliseCorrelationId,
  type ContextStore,
} from '@ucs/kernel';

/**
 * Bind one immutable request context around the whole Express request.
 *
 * Only transport-safe, non-identity values are read here:
 *  - `x-correlation-id` is honoured only when the kernel normaliser accepts it
 *    as a ULID; anything else is replaced by a fresh server ULID;
 *  - `Idempotency-Key` is a client request identifier, not identity.
 *
 * Tenant, user, roles and permission scope are absent at this point. The auth
 * guard fills them from the authenticated principal after this middleware has
 * run. Client-supplied tenant/user headers are never read.
 */
export function createRequestContextMiddleware(store: ContextStore) {
  return (req: Request, _res: Response, next: NextFunction): void => {
    const correlationId = normaliseCorrelationId(req.headers['x-correlation-id']);
    const rawKey = req.headers['idempotency-key'];
    const idempotencyKey =
      typeof rawKey === 'string' && rawKey.trim() !== '' ? rawKey.trim() : null;

    const ctx = buildContext({
      correlationId,
      idempotencyKey,
      client: 'web',
    });

    store.run(ctx, () => next());
  };
}
---GUARD---
    const authorizationHeader =
      typeof req.headers.authorization === 'string' ? req.headers.authorization : null;

    const principal = await this.provider.authenticate({
      authorizationHeader,
      headers: {
        authorization: authorizationHeader ?? undefined,
        'x-device-id': typeof req.headers['x-device-id'] === 'string' ? req.headers['x-device-id'] : undefined,
      },
    });

    if (!principal) throw new Unauthenticated();

    this.store.update({
      tenant_id: principal.tenantId,
      tenant_code: principal.tenantCode,
      user_id: principal.userId,
      roles: principal.roles,
      permission_scope: principal.permissionScope,
      device_id: principal.deviceId,
      device_kind: principal.deviceKind,
      client: principal.client,
    });

    return true;
  }
}

```

**Tool: bash**

**Input:**
```json
{
  "command": "pg_isready -h 127.0.0.1 -p 5432; echo \"exit=$?\"; echo \"---SAD ADR tail---\"; sed -n '1316,1350p' \"docs/SAD Document/HLD/SAD_v2-1.md\""
}
```

**Output:**
```
127.0.0.1:5432 - no response
exit=2
---SAD ADR tail---
القسم 25: سجل القرارات (ADR)

| ADR | القرار | الحالة |
|---|---|---|
| ADR-01 | Modular Monolith | [معتمد] |
| ADR-02 | 16 وحدة | [معتمد] |
| ADR-03 | PostgreSQL واحدة، وSchema ودور لكل وحدة | [معتمد] |
| ADR-04 | FORCE RLS مع set_config وNULLIF | [معتمد] المبدأ، و[مقترح] التفاصيل |
| ADR-05 | Outbox بكاتب وحيد مسوَّر، والإلحاق والتأكيد في معاملة واحدة، وdedup في PostgreSQL | [مقترح] مع G-EVT |
| ADR-06 | لا Broker في الإصدار الأول | [معتمد] |
| ADR-07 | Pool لكل وحدة وعملية، وPgBouncer، وCONNECTION LIMIT لكل دور | [مقترح] مع G-POOL |
| ADR-08 | Valkey غير حرج وبلا طوابير ولا ضمانات أمنية منفردة | [مقترح] |
| ADR-09 | BFF في الـKernel، وSync مكوّن حافة | [معتمد] الـSync (الملحق §16)، و[مقترح] الـBFF |
| ADR-10 | الامتحان الأوفلاين: سماح 120s، وPROVISIONALLY_CLOSED، ومرساة ورمز إغلاق | [مقترح] مع G-OFF |
| ADR-11 | Audit منصّة، والتجزئة في القاعدة، ومرساة WORM | [مقترح] |
| ADR-12 | محوّل ذكاء اصطناعي مع تنقية | [مقترح] |
| ADR-13 | Push بلا محتوى | [مقترح] |
| ADR-14 | التقنيات (23) | [مقترح] |
| ADR-15 | REST/OpenAPI خارجياً، وgRPC داخلياً، وإهمال الإصدارات بعد 6 أشهر | [مقترح] |
| ADR-16 | موقعان، وPITR، وDEK ملفوفة في القاعدة، ولقطات OpenBao | [مقترح] مع G-DR |
| ADR-17 | المصادقة في Identity، وDPoP لكل العملاء، وNonce للعمليات الحساسة | [مقترح] مع G-SEC |
| ADR-18 | عقود إيجار مسوَّرة بـepoch، والـScheduler مؤقِّت فقط | [مقترح] |
| ADR-19 | NestJS أساساً، وRust لـExamSessions وIntegrity | قرار مالك المنتج (D-01) مع G-RUST |
| ADR-20 | وحدة إصدار واحدة: حاوية Rust مرافقة عبر UDS | [CR] CR-01 |
| ADR-21 | قواعد صحة البيانات عبر اللغات | [مقترح] |
| ADR-22 | الأهلية بثلاث بوابات، والجلوس المشروط عند التعذّر التقني فقط، والفرض في القاعدة | [مقترح] |
| ADR-23 | توجيه القراءة والكتابة (9.7) | [مقترح] |
| ADR-24 | قوالب التنفيذ الإلزامية | [مقترح] |

القسم 26: المخاطر المعمارية

| المعرف | الخطر | الاحتمال / الأثر | التخفيف |
|---|---|---|---|
| AR-01 | فشل PoC البلوتوث | متوسط / عالٍ | G-BLE قبل المرحلة 2، وQR جاهز |
| AR-02 | تآكل الحدود | عالٍ / عالٍ | Nx، وGRANT، والقوالب، ومراجعة العقود |

```

---

## Assistant (Ucs-Orchestrator · DeepSeek V4.1 Flash Free · 8.9s)

_Thinking:_

Confirmed. Postgres not running (BLOCKED for live verification). Now, the "eight previously approved architectural decisions" — not in the repo. I must ask the user.

Before that, let me check `docs/traceability.json` for K-04 entries and ISSUE-003 presence; check `README.md` status lines; check whether ADR-25 exists anywhere (confirmed no). Check `mvp plan` decision list D-1..D-10. And check `sample.public.ts`, items.ts for the withTx contract, and generator template lines. Also check Ai/UCS-Project-main/README.md:292 which the requirements analyst mentioned — interesting: it says "reject an options.tenantId on an HTTP request that differs" maybe a previous design note. Let me read it. That might contain the eight decisions? Let's inspect Ai/UCS-Project-main/README.md around 280-320 and 230-250. Also `Ai/UCS-Project-main` may be an overlay (a copy) but could contain a checklist. Let me check.

**Tool: bash**

**Input:**
```json
{
  "command": "sed -n '225,320p' Ai/UCS-Project-main/README.md"
}
```

**Output:**
```
- `tools/ci/check-grants.ts` (explicit ACL vs inherited membership; green, negative-tested)
- `tests/integration/k15-security-definer.int.spec.ts`
- `tests/integration/k16-audit-verify-segments.int.spec.ts`
- `libs/shared/src/public-id.ts` + `money.ts` + `shared.spec.ts` (ISSUE-013/014/015)
- `libs/modules/sample/src/items.ts` (minor cleanup)
- `.eslintrc.cjs` (lint override for the ESLint rule file)
- `docs/` document move (renames)
- `docs/issues/phase0/issues.md` (remediation spec)

The supplied snapshot also includes the repository-local OpenCode environment. The current V2 guide is `.opencode/README.md`; validate it with `npm run check:agent-config`. Check `git status` before committing so that existing user changes are preserved.

### Remediation status (from `docs/issues/phase0/issues.md`)

| Issue | Status |
|---|---|
| ISSUE-001 PUBLIC EXECUTE | Implemented and committed; `check:grants` green and negative-tested |
| ISSUE-002 `reporting_reader` INSERT | Implemented + tested (k15) |
| ISSUE-003 tenant-context override | **Open** — `withTenantTx` still accepts `options.tenantId` over an HTTP context |
| ISSUE-004 RLS threat model | **Open** — needs documented trust boundary |
| ISSUE-005 audit hash-chain anchoring | **Partial** — guards exist; no external anchor |
| ISSUE-006 segment verification | Fixed (0007 + k16) |
| ISSUE-007 outbox hardcodes `sample` | **Open** |
| ISSUE-008 global event counter | **Open** |
| ISSUE-009 backoff classification | **Partial** — `backoffDelayMs()` exists but is unused |
| ISSUE-010 consumer reconnect | **Open** |
| ISSUE-011 dynamic schema identifiers | **Open** |
| ISSUE-012 missing `*.public.ts` facades | **Open** |
| ISSUE-013/014 public-id HMAC/canonical base32 | Fixed in working tree (v2 codec) |
| ISSUE-015 Money edge cases | Fixed in working tree |
| ISSUE-016 idempotency HTTP adapter | **Open** |
| ISSUE-017/018 no API/worker app | **Open** |
| ISSUE-019 no module generator | **Open** |
| ISSUE-020 missing check scripts | **Open** (`pools`, `traceability`, `dev-auth`) |
| ISSUE-021 Vitest projects | **Open** |
| ISSUE-022 CI gates | **Open** — no `.github/` workflow and `npm run check` omits the gates |
| ISSUE-023..027 docs/readiness | **Open** |

---

# WHAT TO DO NEXT

> **Status at handoff:** the remediation batch is committed as `9dc01ee` and all
> available gates are green. Start with step 2.

Work in this order. Each step names its files and how to verify it.

### 1. Baseline: remediation batch (done, commit `9dc01ee`)

The following gate set is green on the committed tree. Re-run it after any
migration or privilege change:

```bash
node node_modules/typescript/bin/tsc --noEmit
node node_modules/eslint/bin/eslint.js . --rulesdir tools/eslint-rules
node node_modules/dependency-cruiser/bin/dependency-cruise.mjs \
  --config .dependency-cruiser.cjs apps libs tools
node node_modules/vitest/vitest.mjs run                       # 177 tests
node node_modules/tsx/dist/cli.mjs tools/ci/check-rls.ts
node node_modules/tsx/dist/cli.mjs tools/ci/check-indexes.ts
node node_modules/tsx/dist/cli.mjs tools/ci/check-contracts.ts
node node_modules/tsx/dist/cli.mjs tools/ci/check-grants.ts
```

Do not edit already-applied migrations; add corrective migrations instead.

### 2. Close Phase A security properly (next action)

- **ISSUE-003**: reject an `options.tenantId` on an HTTP request that differs
  from the authenticated context tenant; workers need an explicit authorized
  path. Add integration tests for allowed/denied worker and mismatched request.
- **ISSUE-004**: write the RLS threat model (what RLS protects against, what the
  application role can still do with arbitrary SQL) into the security docs.
- **ISSUE-005**: implement or explicitly schedule external hash anchoring for
  audit; document the residual superuser risk.
- Verify with real PostgreSQL roles, never as superuser.

### 3. Build `apps/api` and `apps/worker`

- `apps/api`: NestJS bootstrap, request context middleware, auth context
  interface, sample controller for `GET /api/v1/sample/items/:publicId`
  (AC-039 → 403 + audit), and the Nest adapter over `runIdempotent()`.
- `apps/worker`: relay loop, consumers, later timers.
- No business module may be imported except through `*.public.ts`; create the
  first real facades (ISSUE-012) as part of this step.
- Add the route sweep (K05-T11) over `SAMPLE_ROUTES`.
- Add `npm run demo:phase0` proving: write row + outbox + audit in one tenant
  transaction → relay → consumer applies exactly once → duplicate
  `Idempotency-Key` returns `DUPLICATE` with no second effect.

### 4. Finish K-11 (contracts → generated clients)

- Generate OpenAPI from the controllers added in step 3, then generate the
  TypeScript web client and Dart Flutter client in CI.
- Add drift detection: generated output must match committed output.
- Keep `check:contracts` green and add a breaking-change scenario.


```

**Tool: bash**

**Input:**
```json
{
  "command": "grep -n \"K-04\\|K04\\|ISSUE-003\\|tenant\" docs/traceability.json | head -40; echo \"---MVP D---\"; sed -n '30,45p' \"docs/Implementation Plan/MVP_Implementation_Plan.md\""
}
```

**Output:**
```
62:          "name": "does not leak between 100 concurrent requests with different tenants"
71:      "id": "K-04",
75:        "libs/kernel/src/db/tenant-database.ts"
80:          "name": "exposes the tenant inside the transaction"
94:      "requirement": "Database-enforced tenant isolation (RLS) and AC-039 route coverage",
112:          "file": "tests/integration/k05-ac039-cross-tenant.int.spec.ts",
132:          "name": "round-trips tenant code and uuid"
335:      "requirement": "No cross-tenant access by any route; foreign public id returns 403 with audit",
343:          "file": "tests/integration/k05-ac039-cross-tenant.int.spec.ts",
348:          "name": "raises CrossTenantAccess for a foreign tenant code"
---MVP D---

الفروق بين الطلب الأول والوثائق، وقد اعتمدها مالك المنتج جميعاً. D-5 حُسم: **ويب وFlutter كلاهما ضمن النطاق**. الأعمدة «التوصية» تصير «القرار المعتمد».

| الحالة | البنود |
|---|---|
| معتمد | D-1، D-2، D-3، D-4، D-5، D-6، D-7، D-8، D-9، D-10، تأجيل DPoP والأجهزة المؤسسية حتى G-SEC |
| مطلوب تحديث في الوثائق | BRD §14.3 (تعريف الـMVP) ليشمل المالية والتقارير والإشعارات، وإغلاق OI-07. وتعبئة جدول التوقيع §0.4 (D-10) |
| ما زال مفتوحاً | **OI-02:** الجامعة التجريبية (الاسم، عدد الطلاب، البرامج). تبقى بيانات افتراضية قابلة للضبط |

| # | الملاحظة | الأثر | التوصية |
|---|---|---|---|
| D-1 | الـBRD نفسه يعرّف الـMVP بأنه المرحلتان 1 و2 **دون مالية** (§14.3). وطلبك يضيف Payment وReporting ويحذف Files وConversations وNotifications | الإضافة تحسم OI-07 (ضم المالية) لكنها تخالف نص §14.3 | تسجيلها قراراً صريحاً من مالك المنتج، وتحديث §14.3 |
| D-2 | «وحدتان داعمتان وKernel فقط» لا يكفي. فهناك ثلاثة مكوّنات لا يمكن الاستغناء عنها | بدونها تسقط BR-007 وAC-054 (التدقيق)، وتسقط الأحداث بين الوحدات، ولا يمكن رفع وثيقة أو إشعار تحويل | إضافة **مكوّنات منصّة** داخل نطاق Kernel: Audit وMessaging (Outbox) وFiles-lite (واجهة S3 فقط بلا فحص ولا أرشيف). وتقتضي موافقة على SAD-OI-03 وADR-05 |
| D-3 | ترتيب الأولوية يضع Kernel تاسعاً. لكن Identity وكل وحدة بعدها تحتاج `withTenantTx` وRLS والـOutbox والـAudit، وكلها من Kernel | لا يمكن بناء أي وحدة قبل هيكل Kernel | بناء **هيكل Kernel** في المرحلة 0 أولاً. وما يُؤجَّل إلى آخر المشروع هو الأجزاء الاختيارية فقط (BFF، Saga كامل) |
| D-4 | Tenancy يجب أن يسبق Identity أو يُبنى معه، لأن الرمز يحمل `tenant_id` | ترتيبك (Identity ثم Tenancy) غير ممكن حرفياً | بناؤهما معاً في المرحلة 1، مع Tenancy الأدنى (إنشاء الجامعة بسكربت، كما في SSD §24) |
| D-5 | الواجهات: SAD يفترض ويب للإدارة وأندرويد للمحاضر والطالب. والحضور بـQR يحتاج هاتفاً ماسحاً. والـBRD يستبعد ويب الطالب والمحاضر (SC-OUT-13) | بدون تطبيق لا يمكن اختبار الحضور فعلياً، ولا رفع الطالب لإشعار التحويل | قرارك مطلوب (القسم 10). والخطة تبني الـAPI أولاً مع عميل اختبار آلي |

```

**Tool: bash**

**Input:**
```json
{
  "command": "sed -n '1,60p' libs/modules/sample/src/items.ts; echo \"---PUBLIC---\"; cat libs/modules/sample/src/sample.public.ts | head -60; echo \"---GEN---\"; sed -n '375,395p;640,660p' tools/generators/module/generate.ts"
}
```

**Output:**
```
import {
  CrossTenantAccess,
  NotFound,
  PublicIdCodec,
  type AppError,
} from '@ucs/shared';
import type { Executor } from '@ucs/kernel';

/**
 * Sample module — the reference implementation every generated module copies.
 *
 * AC-039 lives here: a public id belonging to another tenant must answer **403
 * with a SECURITY.CROSS_TENANT_ACCESS audit entry**, never 404. The distinction
 * matters because the id is cryptographically valid — it was minted for a real
 * row that really exists. Answering 404 would pretend the resource is absent,
 * which both hides a security event from the tenant's administrators and gives
 * an attacker a clean signal that the id format was accepted.
 *
 * The audit entry is written in its OWN transaction, after the failed request's
 * transaction has rolled back. A security event that disappears because the
 * request it describes failed is not a security event at all.
 */
export interface SampleDeps {
  codec: PublicIdCodec;
  /** Opens a tenant-scoped transaction, exactly as withTenantTx does. */
  withTx: <T>(tenantId: string, fn: (tx: Executor) => Promise<T>) => Promise<T>;
}

export interface SampleRequestContext {
  tenantId: string;
  userId: string | null;
  correlationId: string;
}

export interface SampleItemView {
  publicId: string;
  name: string;
  seq: number;
}

/** Action code, duplicated from the audit module to keep the boundary one-way. */
export const CROSS_TENANT_AUDIT_ACTION = 'SECURITY.CROSS_TENANT_ACCESS';

/** The authoritative tenant code. Read from the database, never from a header. */
async function tenantCodeOf(tx: Executor, tenantId: string): Promise<string> {
  const row = await tx.queryOne<{ code: string }>(
    `SELECT code FROM platform.tenant WHERE id = $1`,
    [tenantId],
  );
  if (!row) throw new NotFound({ reason: 'tenant_not_found' });
  return row.code;
}

/**
 * Record a refused cross-tenant read in its own committed transaction.
 *
 * The row is attributed to the CALLER's tenant: the tenant whose user attempted
 * the access is the one that needs to see it. Details carry the target tenant
 * code and the attempted public id so an investigator can reconstruct the
 * attempt without a second lookup.
---PUBLIC---
/**
 * Public facade of the sample module.
 *
 * Other layers may import only from this file (or the module index that
 * re-exports it). The implementation in `items.ts` stays private to the module
 * so its internals can change without becoming an accidental contract.
 */
export {
  getSampleItem,
  SAMPLE_ROUTES,
  ROUTE_FOREIGN_ID_OUTCOMES,
  CROSS_TENANT_AUDIT_ACTION,
  type SampleDeps,
  type SampleRequestContext,
  type SampleItemView,
  type SampleRoute,
} from './items';
---GEN---

/**
 * Public types for the ${name} module. Re-exported only through
 * ../${name}.public.ts; this file is not a cross-module entry point.
 */
export interface ${P}Deps {
  codec: PublicIdCodec;
  idempotency: IdempotencyService;
  /** Opens a tenant-scoped transaction, exactly as withTenantTx does. */
  withTx: <T>(tenantId: string, fn: (tx: Executor) => Promise<T>) => Promise<T>;
}

export interface ${P}RequestContext {
  tenantId: string;
  userId: string | null;
  correlationId: string;
}

export interface ${P}ItemView {
  publicId: string;
  name: string;
        const seq = Number(rows[0]!.next_aggregate_seq);

        await insertItem(workTx, {
          id: itemId,
          tenantId: ctx.tenantId,
          publicId,
          name,
          seq,
          createdBy: ctx.userId,
        });

        await append${P}Event(workTx, {
          tenantId: ctx.tenantId,
          aggregateId: itemId,
          aggregateSeq: seq,
          itemId,
          name,
        });

        await new AuditService(workTx).append({
          action: ITEM_CREATED_AUDIT_ACTION,

```

---

## Assistant (Ucs-Orchestrator · DeepSeek V4.1 Flash Free · 7.8s)

_Thinking:_

Now I have a clear picture. Let me also check the README status and traceability K-04 content for what is currently recorded (to assess traceability update needs). Read traceability.json K-04 section.

**Tool: bash**

**Input:**
```json
{
  "command": "sed -n '1,120p' docs/traceability.json"
}
```

**Output:**
```
{
  "snapshotDate": "2026-11-17",
  "description": "Phase 0 requirement-to-implementation-to-test traceability. K-12 timers and K-13 files are excluded with documented reasons in tools/ci/traceability/required-ids.ts.",
  "source": "docs/Implementation Plan/Phase0_Kernel_TDD_Plan.md",
  "entries": [
    {
      "id": "K-01",
      "requirement": "Repository structure and toolchain smoke",
      "source": "docs/Implementation Plan/Phase0_Kernel_TDD_Plan.md",
      "implementation": [
        "package.json",
        ".dependency-cruiser.cjs",
        "tools/eslint-rules"
      ],
      "tests": [
        {
          "file": "tests/smoke.spec.ts",
          "name": "runs vitest and can assert"
        }
      ]
    },
    {
      "id": "K-02",
      "requirement": "Database roles, migration and privilege checks",
      "source": "docs/Implementation Plan/Phase0_Kernel_TDD_Plan.md",
      "implementation": [
        "tools/db/migrate.ts",
        "db/migrations/cluster/0001_roles.sql",
        "tools/ci/check-grants.ts"
      ],
      "tests": [
        {
          "file": "tests/integration/k02-database.int.spec.ts",
          "name": "creates every required role"
        },
        {
          "file": "tests/integration/k02-database.int.spec.ts",
          "name": "enforces the SAD §10.4 pool sizes"
        },
        {
          "file": "tests/integration/k02-database.int.spec.ts",
          "name": "records each migration exactly once"
        }
      ]
    },
    {
      "id": "K-03",
      "requirement": "Request context and authn contract",
      "source": "docs/Implementation Plan/Phase0_Kernel_TDD_Plan.md",
      "implementation": [
        "libs/kernel/src/context/request-context.ts",
        "libs/kernel/src/context/authn.ts",
        "libs/kernel/src/context/logger.ts"
      ],
      "tests": [
        {
          "file": "libs/kernel/src/context/context.spec.ts",
          "name": "carries every required field"
        },
        {
          "file": "libs/kernel/src/context/context.spec.ts",
          "name": "does not leak between 100 concurrent requests with different tenants"
        },
        {
          "file": "libs/kernel/src/context/context.spec.ts",
          "name": "emits both fields automatically without the caller passing them"
        }
      ]
    },
    {
      "id": "K-04",
      "requirement": "Tenant transaction helper and P-05 guard",
      "source": "docs/Implementation Plan/Phase0_Kernel_TDD_Plan.md",
      "implementation": [
        "libs/kernel/src/db/tenant-database.ts"
      ],
      "tests": [
        {
          "file": "tests/integration/k04-transactions.int.spec.ts",
          "name": "exposes the tenant inside the transaction"
        },
        {
          "file": "tests/integration/k04-transactions.int.spec.ts",
          "name": "throws TxBoundaryViolation in test/development mode"
        },
        {
          "file": "tests/integration/k04-transactions.int.spec.ts",
          "name": "rolls back the whole transaction"
        }
      ]
    },
    {
      "id": "K-05",
      "requirement": "Database-enforced tenant isolation (RLS) and AC-039 route coverage",
      "source": "docs/Implementation Plan/Phase0_Kernel_TDD_Plan.md",
      "implementation": [
        "db/migrations/0004_sample_schema.sql",
        "tools/ci/check-rls.ts",
        "tools/ci/check-indexes.ts",
        "libs/modules/sample/src/items.ts"
      ],
      "tests": [
        {
          "file": "tests/integration/k05-rls.int.spec.ts",
          "name": "returns zero rows, not all rows and not an error"
        },
        {
          "file": "tests/integration/k05-rls.int.spec.ts",
          "name": "passes on the migrated schema"
        },
        {
          "file": "tests/integration/k05-ac039-cross-tenant.int.spec.ts",
          "name": "refuses a foreign public id with 403 and records the attempt"
        }
      ]
    },
    {
      "id": "K-06",
      "requirement": "Shared primitives: ids, public ids, money, time, errors, i18n",
      "source": "docs/Implementation Plan/Phase0_Kernel_TDD_Plan.md",

```

**Tool: bash**

**Input:**
```json
{
  "command": "grep -n \"ISSUE-003\\|ISSUE-004\\|Open\\|Phase 0\" README.md | head -40"
}
```

**Output:**
```
1:# UMS — Phase 0 Kernel
3:Integrated University Management System. Phase 0 builds the kernel and platform
15:Phase 0 is **partially complete**. The kernel, API, worker, module generator and
16:Phase 0 demo now exist, and the local gates listed below pass. Client generation,
31:| K-11 Contract registry + client generation | **Partial** | 3 event schemas + `check:contracts`; OpenAPI/TS/Dart client generation remains the gap |
42:observation, not re-run in this pass). Phase 0 demo: **9/9**.
57:| `node node_modules/tsx/dist/cli.mjs tools/ci/check-traceability.ts` | OK — 30 required Phase 0 IDs, 6 documented exclusions; warns K-11/E-06/G2 partial |
117:  modules/sample/         demo module used by the Phase 0 exit criteria
147:| Phase 0 execution detail | `docs/Implementation Plan/Phase0_Kernel_TDD_Plan.md` |
153:> **Agent-environment note:** the repository-local OpenCode kit is maintained under `.opencode/`, with repository-wide rules in `AGENTS.md`. Its source paths must remain aligned with the `docs/` layout above. Run `npm run check:agent-config` after changing agents, Skills, commands, workflows, or their referenced paths.
241:The supplied snapshot also includes the repository-local OpenCode environment. Agent permissions use the OpenCode **V1** schema; see `docs/engineering/agent-environment.md` and `.opencode/README.md`. Validate with `npm run check:agent-config`. Check `git status` before committing so that existing user changes are preserved.
249:| ISSUE-003 tenant-context override | **Open** — `withTenantTx` still accepts `options.tenantId` over an HTTP context |
250:| ISSUE-004 RLS threat model | **Open** — needs documented trust boundary |
253:| ISSUE-007 outbox hardcodes `sample` | **Open** |
254:| ISSUE-008 global event counter | **Open** |
256:| ISSUE-010 consumer reconnect | **Open** |
257:| ISSUE-011 dynamic schema identifiers | **Open** |
267:| ISSUE-023..027 docs/readiness | **Open** |
273:> **Status:** Phase 0 is still **partially complete**. The local gates and the
274:> Phase 0 demo pass, but the items below are not done. Do not claim READY.
276:1. **K-11 client generation.** Generate OpenAPI from the controllers, then the
282:   implement it as part of Phase 0.
295:### Phase 0 exit criteria (do not declare Phase 0 done without all of these)

```

---

## Assistant (Ucs-Orchestrator · DeepSeek V4.1 Flash Free · 26.5s)

_Thinking:_

Now I need to structure the report. Also, the key blocker: eight previously approved architectural decisions are not recorded in the repository. I should ask the user to supply/confirm them. The user asked "Verify the eight previously approved architectural decisions." I cannot verify unknown decisions. I'll present a reconstructed candidate list from the ISSUE-003 spec and ask the user to confirm. Actually, I should use the `question` tool to ask — but the report should be delivered first. The user said "Produce a report... Wait for my approval before proceeding." So deliver the report, and include a clear statement that the 8 decisions are not found and a proposed reconstruction requiring confirmation.

Let me think about what the eight decisions likely are, based on the ISSUE-003 spec and typical remediation design:
1. TxOptions cannot override tenant in an HTTP/request context (fail closed on mismatch).
2. Tenant for request transactions comes exclusively from the authenticated context.
3. Background/worker transactions may specify tenant explicitly, but require job identity, source, and authorization.
4. Administrative cross-tenant access is an explicit, protected, audited path.
5. userId (actor) must also not be overridden in request context (audit integrity).
6. correlationId must follow the request context (audit/log correlation).
7. Nested transactions remain prohibited (existing invariant preserved).
8. Preserve PgBouncer-safe transaction-local set_config and do not regress P-05/timeouts/no-raw-client.

Alternatively decisions could be:
1. Keep single withTenantTx or split into three methods.
2. TxOptions discriminated union.
3. Worker authorizer injected.
4. Admin path per-tenant.
5. Error type.
6. Consumer bypass included/exempt.
7. ADR-25.
8. Backward compatibility.

Since not recorded, I'll present both: "The 8 decisions are not in the repo; here are the 8 decision points the ISSUE-003 spec implies, with my verification/status" and mark each as "cannot be verified against an approved record". That's honest and useful.

Actually, better: I'll list the 8 decisions as "candidate reconstruction (unconfirmed)" and verify each against code/docs. Then explicitly say: "None is recorded as approved; I cannot certify them. Please confirm/correct the list or point me to the artifact."

But I could also ask the user in the same response via the question tool. The instruction says wait for approval. Using the question tool at the end is appropriate to resolve the missing decisions. However, the report should be complete. I'll produce the report in text and then ask a question via the tool? The tool is a user-facing question. It might be better to include the question in text and also call the question tool. But tool use would pause execution. The user explicitly asked "Wait for my approval before proceeding" - so ending with a clear request for confirmation is fine. I could use the `question` tool to present options for the 8 decisions gap. But this is a review with many questions; better to write a clear report and then ask them to confirm. The question tool is for choices; I can ask "How should we treat the missing record of the 8 decisions?" with options. That may be useful.

Hmm, "use multi subagent" was satisfied. Now produce the report.

Before writing, let me verify a few more specifics for the report:

- Git status: many modified/untracked files, but `libs/kernel/src/db/tenant-database.ts` is NOT modified (not in git status). Confirm with `git status --short libs/kernel/src/db/tenant-database.ts` and `git diff --stat` for relevant files. Also check whether `docs/issues/phase0/issues.md` is tracked/unmodified (not in status, so unchanged). `tests/integration` unchanged. Good.

- ADR-25: absent.

- "Eight previously approved decisions" absent. Search also in `Ai/`? The requirements analyst did. I did grep too. Confirmed.

- Exact integration test spec: I'll produce a refined matrix. Need to be careful about the QA agent's claims:
  - Existing K04-T02 test uses pool max=1 and calls `withTenantTx({tenantId: null})` which sets GUC to '' at start of the new transaction. So reading inside the new transaction indeed cannot prove the prior value was cleared because it overwrites. The QA agent is right: it's vacuous for leak detection. But it does prove the call works with null. Actually, `current_setting` inside the new tx is set to '' by the code, so yes vacuous. However, K04-T02 checks with the same pool, but the value is overwritten. True.
  - Existing K04-T09 opens a new client; can't observe session state on pooled backend. True.
  - They propose K04-T10...T20. I'll present a simpler, exact set. I should not overstate test expectations that require a pool injection seam as blocking. But the user asked for exact integration test specifications, so include both what can be done now and what needs seams.

- Public API changes: propose a discriminated union TxOptions or separate methods. I need to present one recommended design clearly, with alternatives. The user asked "Proposed public API changes" - plural. I'll present a recommended design and note alternatives.

Let me think carefully about the recommended design, because it must align with the "eight decisions" and be implementable.

Current:
```ts
interface TxOptions {
  tenantId?: string | null;
  userId?: string | null;
  correlationId?: string | null;
  profile?: 'interactive' | 'background';
  now?: () => Date;
}
withTenantTx<T>(options: TxOptions, fn)
```

Proposed design A (discriminated union):
```ts
export type TxIntent =
  | { kind: 'request' }
  | { kind: 'background'; tenantId: string; job: BackgroundJobIdentity }
  | { kind: 'administrative'; tenantId: string; actorId: string; reason: string; ticketRef?: string };

export interface TxOptions {
  intent: TxIntent;
  profile?: TxProfile; // maybe derived
  now?: () => Date;
}
```
But making `intent` required breaks all callers. Could default to 'request' when a context exists, and require intent when no context. That preserves most API calls. However, when `kind: 'request'`, no tenantId allowed. The existing `app.module.ts` passes tenantId; we'd change it to `{ intent: { kind: 'request' } }` or call a new `withRequestTx(fn)`. The sample module's `SampleDeps.withTx(tenantId, fn)` still passes a tenant from the context; we could keep signature but change the production implementation to verify equality against ctx, OR change the facade to `withTx(fn)` (context-only). Which is better?

The architect recommended changing `SampleDeps.withTx(tenantId, fn)` to no tenant param. But that's a cross-module contract. Alternative: keep `withTx(tenantId, fn)` but the adapter passes it as an expected tenant and withTenantTx enforces equality. That keeps the module contract and is backward compatible. The "tenant" parameter becomes an assertion, not a selector. For the sample module, it receives ctx.tenantId from the controller and passes it back; equality holds. This is a less invasive change. But the security agent says "At minimum, reject any interactive call that supplies tenantId". Equality check is sufficient for ISSUE-003: request A + option B fails. If request A + option A passes, that's safe. So no need to remove the parameter, but the semantics should be documented. However, the architect prefers context-only to eliminate the ability to name a tenant. Which is stronger? Context-only.

Given the user wants "proposed public API changes" and "eight decisions", I'll present recommended design with:
- `withTenantTx` overloads? Actually, a clean approach preserving backward compatibility:
  - Add a new `TxOptions.tenantSource` discriminator with default behavior:
    - If a context exists: tenant/user/correlation come from context; `tenantId`/`userId`/`correlationId` are treated as **expectations** and must equal context values (or be omitted). This closes the exploit without breaking existing matching callers.
    - If no context: `tenantId` is required and must come with a `background` intent + `job` identity, or `administrative` intent.
  - Add `background` object to `TxOptions`.
  - Add explicit `withBackgroundTx` / `withAdminTx`? Or keep `withTenantTx`.

But the user asked to verify eight "previously approved" decisions, so the design should map to decisions. Since we don't know them, I'll present a design as a proposal, not claim it's approved.

Let me define the recommended API precisely:

Proposed public types (kernel):
```ts
export interface BackgroundJobIdentity {
  jobId: string;          // kernel.job_due row id or equivalent
  task: string;           // task type
  source: string;         // scheduler/relay/consumer name
  principalId: string;    // system actor recorded in audit
  authorizedTenantIds?: readonly string[]; // or verifier callback
}

export interface TxOptions {
  /**
   * Request transactions: tenant/user/correlation come only from the bound
   * context. Supplying tenantId/userId/correlationId is allowed only if equal.
   */
  intent?: 'request' | 'background' | 'administrative'; // default: derived
  tenantId?: string | null;   // request: assertion; background/admin: selector
  userId?: string | null;     // request: assertion; background: system actor
  correlationId?: string | null; // request: assertion
  background?: BackgroundJobIdentity;
  administrative?: { actorId: string; reason: string; ticketRef?: string };
  profile?: TxProfile;
  now?: () => Date;
}
```
But this allows a caller with a request context to set `intent: 'background'` and tenant B—unless we reject background intent when a request context exists. So rule: if a context is bound, only `request` intent is allowed; `background`/`administrative` throw `TxIntentNotAllowed`. If no context, `request` intent throws `ContextMissingError`; background/admin require identity.

Also, the synthetic context creation: for background intent, build a context with `client: 'worker'`, tenant, user=principalId, roles perhaps ['system:worker'], and maybe a `job` field? RequestContext doesn't have a job field; we can add an optional `job_id`/`job_source`? Adding fields to immutable RequestContext is a public contract change. Alternatively, keep job identity in TxOptions only and use the synthetic context for P-05/nesting as today. But the spec says "record task identity and source". Audit `actor_role` can record `worker:<task>`, and `correlationId` can be the job id? Better: add optional `job_id`, `job_source`, `actor_kind` to RequestContext, or pass them into audit explicitly. Hmm, adding fields may be reasonable but is a public contract change. We can propose optional fields with defaults.

Worker authorization: There is no model. The injected `WorkerAuthorizer` callback is the minimal design:
```ts
export interface WorkerAuthorizer {
  authorize(input: { job: BackgroundJobIdentity; tenantId: string }): Promise<boolean> | boolean;
}
```
Constructor injection: `new TenantDatabase(store, config, p05, { workerAuthorizer })`.
- Default authorizer: **deny all** (fail closed).
- Tests inject allow/deny.
- Production worker wires an authorizer backed by the job source (once a job model exists). In Phase 0, worker paths that need explicit tenant (demo/tests) use a test authorizer; production worker currently uses raw pools and is unaffected, or we require explicit registration. But failing closed by default would break the demo/tests unless they inject an authorizer. That's acceptable with test fixtures.

However, "worker authorized for B succeeds" test can be implemented with an injected authorizer even without a DB model. But is that honest? It tests the kernel contract, not a real authorization source. We can mark the end-to-end worker auth as BLOCKED until the job model exists; the kernel contract test with a fake authorizer verifies the mechanism. That's a good distinction.

Administrative path: There is no admin model. Proposal: `intent: 'administrative'` requires an injected `AdministrativeAuthorizer` (or the same authorizer) and writes an audit row to the **actor's** tenant or a platform audit? But ISSUE-003 says "explicit and protected". The SAD doesn't define it. So mark as PROPOSED/OPEN. Minimal: reject if unsupported; do not implement a speculative admin path. The report should recommend deferring admin intent until owner defines it, and instead implement `request` + `background`. But the ISSUE-003 solution demands separation including admin. We can propose the API shape but not implement admin until approved.

Now, what about `userId`/`correlationId` in request intent?
- If a context exists and `options.userId` differs → throw `ContextOverrideDenied`.
- If `options.userId` equals → allow (backward compatible).
- `correlationId` same.
- If `options.tenantId` is `null` and context tenant is A: With `??`, null currently inherits. The new rule should distinguish `undefined` (inherit) from `null` (explicit no tenant). Should null be rejected in request context, or treated as "no tenant" and then fail closed because context has A? The safest: in request intent, any supplied `tenantId` must be a string equal to ctx.tenant_id; `null` is a mismatch → throw. That closes the `??` trap. But existing test `k04:73` calls `{tenantId: null}` with no context. Under the new rules, no context + null + no background intent would throw — that test needs updating to use a background/test intent or a dedicated "tenantless" case. Is a tenantless transaction legitimate? Some operations are cross-tenant/platform (readiness, migration, relay). The relay doesn't use withTenantTx. The audit chainer doesn't. The consumer sets its own. So in the kernel helper, a tenantless transaction may not be needed except tests. We can make `tenantId: null` require `intent: 'background'` with `tenantId: null`? But `BackgroundJobIdentity` requires tenantId string. Hmm.

Maybe keep a dedicated `intent: 'system'` for tenantless/system operations (relay/readiness), but that expands scope. Alternatively, permit `{ intent: 'request' }` with context tenant null (anonymous/system) and no tenant? But request transactions without a tenant could write global tables? In Phase 0, app roles have limited grants. Still, a tenantless request tx is unusual.

I'll present this as an open decision: what `null` means and whether a tenantless intent exists. The report should not pretend to resolve it.

Given the user's request, the report can be quite long. But I should keep it structured and readable. Desired oververbosity 5. I'll produce a thorough but organized report with tables.

Let me also verify `docs/Implementation Plan/MVP_Implementation_Plan.md` line 97 (accepted constraint) and line 146-155 (Phase 0). Quick read.

**Tool: bash**

**Input:**
```json
{
  "command": "sed -n '90,100p;140,160p' \"docs/Implementation Plan/MVP_Implementation_Plan.md\"; echo \"---PHASE0 EXIT---\"; sed -n '10,30p' \"docs/Implementation Plan/Phase0_Kernel_TDD_Plan.md\""
}
```

**Output:**
```

---

## 4. القرارات المعمارية المقترحة لهذا المشروع

### 4.1 ما يؤخذ من SAD v2.1 كما هو
- Modular Monolith بـNestJS 11 وTypeScript strict، وNx للحدود.
- PostgreSQL 16+، وSchema ودور `app_<module>` لكل وحدة، وFORCE RLS على كل جدول أعمال، و`withTenantTx()` حصراً (SAD §9.3).
- لا استدعاء مباشر بين الوحدات: Facade في ملفات `*.public.ts`، أو أحداث. ويُفرض بـdependency-cruiser في CI.
- Kysely فوق `pg`. المال `numeric(14,2)` مع `decimal.js`. المعرّفات UUIDv7. الأزمنة `timestamptz` UTC.
- Outbox بكاتب وحيد، وتسليم «مرة على الأقل» مع `inbox` للتكرار (G1 إلى G4).
---

## 5. المراحل

التسلسل: المرحلة 0 ثم 1 ثم 2 ثم 3 ثم 4 ثم 5 ثم 6 ثم 7. مطوّر واحد، فلا توازي.

### المرحلة 0: الأساس وهيكل Kernel (4 أسابيع)
**التفصيل الكامل بأسلوب TDD في `Phase0_Kernel_TDD_Plan.md`.** ملخصه:
- مستودع Nx، وNestJS 11، وKysely، وdbmate. وقاعدة PostgreSQL بأدوار `owner_*` و`app_*` و`REVOKE ALL FROM PUBLIC`.
- سياق الطلب (`nestjs-cls`)، و`withTenantTx()` وحارس P-05.
- RLS مع `NULLIF` وفحوص آلية (`check:rls`، `check:indexes`)، واختبار AC-039 على كل مسار.
- Audit بسلسلة تجزئة، وMessaging (Outbox وRelay واحد وInbox وOffset وDLQ) باختبارات E-01..E-04 وE-06..E-09 وE-11 وG1..G4.
- Idempotency، Timers، Contract Registry وتوليد عميلي TypeScript وDart.
- مولّد الوحدة، وCI بعشرة فحوص معمارية.
- **مؤجَّل منها إلى المرحلة 2:** Files-lite وSaga. **ومؤجَّل إلى المرحلة 7:** E-05 وE-10.
- **مخرج المرحلة:** وحدة تجريبية تكتب صفاً وحدثاً وقيد تدقيق في معاملة واحدة، ويعالج الحدثَ مستهلكٌ مرة واحدة فعلية، ويفشل الاختبار إن حاولت جامعة قراءة صف جامعة أخرى.

### المرحلة 1: Tenancy وIdentity (3.5 أسبوع)
- إنشاء الجامعة والإداري الرئيسي (FR-AUTH-003، FR-OWN الأدنى).
- التحقق من Google ID Token مع **وضع تطوير** يتجاوز Google في البيئات غير الإنتاجية، فلا يتعطل العمل على بيانات اعتماد Google.
- رموز ES256 وتدوير رمز التجديد وربط الجهاز وطلبات تغيير الجهاز (BR-005، AC-004).
---PHASE0 EXIT---

بناء **هيكل Kernel ومكوّنات المنصّة** التي تقوم عليها كل وحدة لاحقة، بحيث لا تحتاج أي وحدة أن تعيد حلّ: العزل بين الجامعات، والمعاملات، والتدقيق، والأحداث، والتكرار.

**مخرج المرحلة (عرض القبول):** وحدة تجريبية فارغة `sample` مُولَّدة بالمولّد، تنفّذ طلباً واحداً يفعل الآتي في معاملة واحدة:
1. يكتب صفاً في جدول الوحدة.
2. يكتب حدثاً في Outbox الوحدة.
3. يكتب قيد تدقيق.
4. يُعاد الطلب بنفس `Idempotency-Key` فيرجع `DUPLICATE` بلا أثر ثانٍ.

ثم يلتقط Relay الحدث إلى `event_log`، ويعالجه مستهلك تجريبي مرة واحدة فعلية. وفي الوقت نفسه **يفشل** الاختبار الآلي إن حاولت جامعة قراءة أو كتابة صف جامعة أخرى، أو حاولت وحدة قراءة Schema وحدة أخرى.

### ما يدخل المرحلة
Kernel (سياق الطلب، `withTenantTx`، Idempotency، Timers، Saga هيكل، Contract Registry، AuthN Context بواجهة) + المنصّة (Audit، Messaging، Files-lite) + مولّد الوحدة + CI.

### ما لا يدخلها
أي منطق أعمال. تحقق Google وإصدار الرموز (المرحلة 1). الـBFF وSync Gateway (مؤجلان). الإشعارات كوحدة (مرحلة مستقلة، انظر §9 لما تحتاجه من Kernel). الواجهات (ويب وFlutter) باستثناء توليد العملاء من العقود (K-13).

---

## 2. منهجية TDD المعتمدة


```

**Tool: bash**

**Input:**
```json
{
  "command": "git status --short libs/kernel/src/db/tenant-database.ts tests/integration/k04-transactions.int.spec.ts docs/issues/phase0/issues.md docs/traceability.json README.md; echo \"exit=$?\"; echo \"---diff names---\"; git diff --name-only | grep -E \"tenant|k04|issues|traceability|README\" || true"
}
```

**Output:**
```
 M README.md
?? docs/traceability.json
exit=0
---diff names---
.opencode/README.md
.opencode/skills/ci-traceability-release/SKILL.md
README.md

```

---

## Assistant (Ucs-Orchestrator · DeepSeek V4.1 Flash Free · 11.8s)

_Thinking:_

Good. `tenant-database.ts`, k04 test, issues.md are unmodified (not in status). `docs/traceability.json` is untracked (new). README modified.

Now let me produce the report. I need to be precise about the eight decisions gap. I'll structure:

1. Review scope & method
2. Git status / existing changes
3. Current implementation status (specified/implemented/tested/verified)
4. Requirements traceability table
5. Verification of the eight decisions (blocked: no record; reconstructed candidate list + code verification)
6. Architectural contradictions
7. Proposed public API changes
8. Exact integration test specifications
9. Implementation sequence
10. Risks & backward compatibility
11. Blockers / owner decisions needed
12. Sources inspected

For the eight decisions, I'll be explicit: "I could not find any record of the eight approved decisions in the repo (searched X). Therefore I cannot verify approval status. To keep the review useful, here is the eight-decision set reconstructed from ISSUE-003 + SAD, each verified against code as a *requirement*, not as an approved decision. Please confirm or supply the original list."

List the eight candidates:
D1. Request transaction tenant comes only from authenticated context; any different TxOptions tenant is rejected.
D2. TxOptions.correlationId cannot diverge from request context; audit/log correlation stays bound to the request.
D3. TxOptions.userId cannot override the authenticated actor (audit integrity); workers use an explicit system/job principal.
D4. Worker/background transactions may name a tenant only with a task identity, source, and authorization check.
D5. Administrative cross-tenant access is an explicit, separately protected and audited path; not a normal option override.
D6. Existing invariants preserved: nested transactions forbidden, PgBouncer transaction-local set_config, P-05 guard, no raw client.
D7. Fail-closed defaults: missing request context does not silently synthesize a trusted worker; null does not inherit implicitly.
D8. Scope boundary: fix in Kernel + callers + consumer path; no DB schema change; RLS threat model (ISSUE-004) remains separate; no claim RLS prevents GUC retargeting.

These map well. Each verification status:
D1: NOT IMPLEMENTED (line 165).
D2: NOT IMPLEMENTED (167/178).
D3: NOT IMPLEMENTED (166/177).
D4: NOT IMPLEMENTED (152-160, no auth).
D5: NOT IMPLEMENTED / NOT DEFINED.
D6: IMPLEMENTED & TESTED (162, 176-185, 203-211; k04 T04/T05/T06/T07/T09) — but K04-T09/T02 weak as proofs.
D7: NOT IMPLEMENTED (synthetic fallback; ?? semantics).
D8: NOT IMPLEMENTED; and consumer path bypasses helper; ISSUE-004 open.

Also state: if the user's actual eight decisions differ, the report must be re-run.

Requirements traceability:
- ISSUE-003 primary spec
- FR-OWN-002 (BRD line 282)
- AC-039 (BRD line 967)
- NFR-SEC-008 (BRD 708)
- NFR-SEC-002
- BRD §18 tenant isolation
- SAD §9.2, §9.3, §10.2/10.3, §12.3, §14.5
- Phase0 K-03/K-04/K-09-T12/K-10
- MVP D-3 / §4.1 / Phase 0
- README status

Note: The BRD line numbers came from the analyst. I should verify at least FR-OWN-002 and AC-039 quickly to avoid reporting wrong line numbers. Let me check.

**Tool: bash**

**Input:**
```json
{
  "command": "sed -n '278,288p;960,972p;700,712p' \"docs/BRD Document/BRD.md\""
}
```

**Output:**
```

| المعرف | المتطلب | الأولوية | المصدر |
|---|---|---|---|
| FR-OWN-001 | يجب أن يوفّر النظام لوحة للمالك لإنشاء جامعة جديدة (مستأجر) وتعيين إداريها الرئيسي | إ | REF-B 1.2 |
| FR-OWN-002 | يجب أن تكون بيانات كل جامعة معزولة عزلاً كاملاً منطقياً، بحيث لا يمكن لأي مستخدم في جامعة الوصول لأي بيان في جامعة أخرى بأي حال | إ | قرار (1) |
| FR-OWN-003 | يجب ألا يملك المالك صلاحية عرض البيانات التشغيلية داخل أي جامعة (بيانات طلاب، درجات، معاملات)، ويقتصر وصوله على البيانات الاشتراكية والتشغيلية المجمّعة | إ | افتراض |
| FR-OWN-004 | يجب أن يعرض النظام للمالك عدّاد الطلاب النشطين لكل جامعة لأغراض الفوترة السنوية | إ | قرار (4) |
| FR-OWN-005 | يجب أن يتمكن المالك من تعليق أو تعطيل وصول جامعة كاملة عند انتهاء الاشتراك، دون حذف بياناتها | م | افتراض |
| FR-OWN-006 | يجب أن يسجّل النظام كل عمليات المالك في سجل تدقيق مستقل | إ | افتراض |

## 6.4 الإدارة الأكاديمية (ADM)
|---|---|
| NFR-SEC-001 | يجب تشفير كل البيانات أثناء النقل (TLS) وأثناء التخزين للبيانات الشخصية والمالية والوثائق |
| NFR-SEC-002 | يجب تطبيق مبدأ أقل صلاحية، بحيث لا يرى أي دور إلا ما تتطلبه وظيفته فعلاً |
| NFR-SEC-003 | يجب تسجيل كل وصول لوثائق الطالب الحساسة (الهوية، الشهادة، الكشف الطبي) في سجل تدقيق باسم المستخدم والزمن والغرض |
| NFR-SEC-004 | يجب تشفير حزم الأرشيف بمفتاح عشوائي لكل حزمة، بطول مفتاح لا يقل عن المعيار المحدد في الإعدادات |
| NFR-SEC-005 | يجب أن تكون سجلات التدقيق غير قابلة للتعديل أو الحذف من أي دور، بما فيه الإداري الرئيسي والمالك |
| NFR-SEC-006 | يجب تطبيق تقليل البيانات: لا يُجمع أي حقل بلا استخدام موثّق في هذه الوثيقة |
| NFR-SEC-007 | يجب ألا تُرسل بيانات معرّفة للطالب إلى أي خدمة ذكاء اصطناعي خارجية |
| NFR-SEC-008 | يجب فرض عزل كامل بين بيانات الجامعات على مستوى الوصول والاستعلام والنسخ الاحتياطي |
| NFR-SEC-009 | يجب حماية بوابة المراقب برابط فريد وكلمة دخول قصيرة الصلاحية وانتهاء تلقائي بانتهاء الجلسة |
| NFR-SEC-010 | يجب حفظ السجل الأكاديمي والمالي بلا سقف زمني، وحذف أو تعمية (Anonymization) وثائق الهوية والشهادة السابقة والكشف الطبي بعد خمس سنوات من التخرج أو من انتهاء علاقة الطالب بالجامعة |
| NFR-SEC-011 | يجب أن يُخطَر الإداري الرئيسي قبل تنفيذ الحذف التلقائي للوثائق الحساسة بمدة كافية |
| NFR-SEC-012 | يجب تسجيل موافقة الطالب على أذونات وضع الامتحان ومراقبة الحساسات بطابع زمني قابل للاسترجاع |
| AC-032 | FR-PAY-014 | التصدير بصيغتي PDF و Excel يُنتج نفس الأرقام الظاهرة في الشاشة بالفلتر نفسه |
| AC-033 | FR-FAC-010 | محاولة حجز منشأة محجوزة في نفس النافذة مرفوضة دائماً مع اقتراح بديل ذي سعة كافية |
| AC-034 | FR-FAC-008 | المنشآت المقترحة مرتبة بحيث تظهر أولاً المتاحة زمنياً وذات السعة الكافية لعدد طلاب الدفعة |
| AC-035 | FR-ADM-024 | الانتقال لمرحلة الدراسة مرفوض ما دامت مادة واحدة بلا محاضر، مع تسمية المادة |
| AC-036 | FR-ADM-041/046 | حزمة الأرشيف لا تُفتح بلا كلمة سرها، والنسخة الخارجية لا تُنزَّل إلا للإداري الرئيسي وتُسجَّل العملية باسمه وزمنها |
| AC-037 | FR-ADM-042 / FR-FIL-007 | لا يوجد أي ملف فيديو في أي حزمة أرشيف ولا في أي فئة من مستودع الملفات، ومحاولة الرفع مرفوضة |
| AC-038 | NFR-SEC-010 | تشغيل مهمة الحفظ على بيانات تجريبية بعمر يتجاوز خمس سنوات من التخرج يحذف أو يعمّي الوثائق الحساسة ويحفظ السجل الأكاديمي والمالي كاملاً |
| AC-039 | FR-OWN-002 | محاولة وصول مستخدم جامعة إلى أي معرّف بيانات في جامعة أخرى تُرجع رفضاً لا نتيجة فارغة، وتُسجَّل كحادثة أمنية |
| AC-040 | FR-NOT-009 | لا يظهر أي أثر للرموز AS-13 و SA-04 و SA-05 في الكود ولا في خريطة الإشعارات ولا في مركز الإشعارات |
| AC-041 | FR-NOT-006 | إشعار حرج يُسلَّم
خلال ساعات الصمت المضبوطة، ولا يظهر له خيار كتم في أي شاشة إعدادات |
| AC-042 | FR-NOT-010 | إشعارات المراقب لا تُسلَّم لأي تطبيق جوّال، وتظهر في بوابة الويب فقط ما دامت صلاحيتها سارية |
| AC-043 | FR-DSH-003 | لا تتغير أي قيمة في لوحة التحكم الرئيسية بلا ضغط زر التحديث، وتتغير كل القيم عند تغيير فلتر النطاق |

```

**Tool: bash**

**Input:**
```json
{
  "command": "sed -n '1680,1696p' \"docs/BRD Document/BRD.md\""
}
```

**Output:**
```
· نطاق العملية.
· Tenant.
· الموارد التي يسمح للمستخدم بالوصول إليها.
· قواعد المجال الخاصة بالوحدة.

---

18. عزل الجامعات (Tenant Isolation)

يعتمد النظام على "tenant_id" لعزل بيانات الجامعات.

ويُستخدم Row-Level Security (RLS) كطبقة إضافية لحماية البيانات وفق حدود المستأجر.

يجب ألا يكون وجود "tenant_id" في الطلب وحده كافيًا للوصول إلى البيانات، بل يجب فرض العزل على مستوى الوصول إلى البيانات أيضًا.

---


```

---

## Assistant (Ucs-Orchestrator · DeepSeek V4.1 Flash Free · 10.2s)

_Thinking:_

Now, let me think about whether the eight decisions might be inferable from a prior conversation with the user in this session? The conversation started fresh. The user says "new session" and references "eight previously approved architectural decisions" as if known. They are not in the repository. This is a critical blocker. I must ask for them.

However, maybe the user expects me to find them in a previous session transcript file? `session-ses_e15c.md` is the previous session. It doesn't contain them. There might be another session file elsewhere (e.g., ~/.local/share/opencode/storage). We have access to /data/data/com.termux/files/usr/tmp/opencode (temp), but searching outside workspace may be possible. The user said new session; previous session logs might be in opencode storage. Should I search? The instruction says use `/data/data/com.termux/files/usr/tmp/opencode` for temp work outside workspace. Searching the user's home for session files could be invasive but might be legitimate. The user asked to verify previously approved decisions; locating the prior approval record is relevant. Let me check if there are other session files in the repo or in the standard opencode storage. The repo has `session-ses_e15c.md` (a previous session export). Maybe there's another exported session under Ai/ or /tmp. Let me search the home directory for files containing "ISSUE-003" outside the repo (limited, non-destructive). The opencode session storage is typically `~/.local/share/opencode/project/<hash>/storage/session/...`. Let me look. This is reasonable due diligence. Use `ls`/`grep` carefully.

Let me check `~/.local/share/opencode` and `~/.config/opencode`.

**Tool: bash**

**Input:**
```json
{
  "command": "ls -la /data/data/com.termux/files/home/.local/share/opencode 2>/dev/null || echo \"no opencode data dir\"; ls -la /data/data/com.termux/files/home/.config/opencode 2>/dev/null || echo \"no opencode config dir\""
}
```

**Output:**
```
total 136477
drwx------.  7 u0_a380 u0_a380      3452 Nov 17 19:04 .
drwx------. 14 u0_a380 u0_a380      3452 Nov 17 16:57 ..
-rw-------.  1 u0_a380 u0_a380        76 Nov 17 19:04 auth.json
drwx------.  2 u0_a380 u0_a380      3452 Oct  9 10:29 log
-rw-------.  1 u0_a380 u0_a380 132427776 Nov 17 23:46 opencode.db
-rw-------.  1 u0_a380 u0_a380     32768 Nov 17 23:46 opencode.db-shm
-rw-------.  1 u0_a380 u0_a380   7123512 Nov 17 23:46 opencode.db-wal
drwx------.  2 u0_a380 u0_a380      3452 Oct  9 10:29 repos
drwx------.  3 u0_a380 u0_a380      3452 Nov  6 16:41 snapshot
drwx------.  3 u0_a380 u0_a380      3452 Oct 20 16:12 storage
drwx------.  2 u0_a380 u0_a380      3452 Nov 17 18:21 tool-output
total 39
drwx------.  3 u0_a380 u0_a380  3452 Oct  9 11:33 .
drwx------. 15 u0_a380 u0_a380  3452 Oct 26 09:17 ..
-rw-------.  1 u0_a380 u0_a380    63 Oct  9 10:29 .gitignore
drwx------. 29 u0_a380 u0_a380  3452 Oct  9 11:33 node_modules
-rw-------.  1 u0_a380 u0_a380   123 Nov 14 14:33 opencode.jsonc
-rw-------.  1 u0_a380 u0_a380 14633 Oct  9 11:33 package-lock.json
-rw-------.  1 u0_a380 u0_a380    65 Oct  9 11:33 package.json

```

**Tool: bash**

**Input:**
```json
{
  "command": "find /data/data/com.termux/files/home -maxdepth 4 -type f \\( -name \"*.md\" -o -name \"*.json\" \\) 2>/dev/null | grep -v \"UCS-Project/node_modules\" | grep -iE \"session|handoff|decision|issue\" | head -40"
}
```

**Output:**
```
/data/data/com.termux/files/home/.themes/Dracula/.github/issue_template.md
/data/data/com.termux/files/home/dracula-gtk/.github/ISSUE_TEMPLATE/bug_report.md
/data/data/com.termux/files/home/dracula-gtk/.github/ISSUE_TEMPLATE/feature_request.md
/data/data/com.termux/files/home/dracula-gtk/.github/issue_template.md
/data/data/com.termux/files/home/Nordzy-icon/.github/ISSUE_TEMPLATE/bug_report.md
/data/data/com.termux/files/home/Nordzy-icon/.github/ISSUE_TEMPLATE/feature_request.md
/data/data/com.termux/files/home/Nordzy-icon/.github/ISSUE_TEMPLATE/icon-request.md
/data/data/com.termux/files/home/UCS-Project/.opencode/context/handoff-protocol.md
/data/data/com.termux/files/home/UCS-Project/.opencode/templates/task-handoff.md
/data/data/com.termux/files/home/UCS-Project/session-ses_e15c.md

```

---

## Assistant (Ucs-Orchestrator · DeepSeek V4.1 Flash Free · 9.4s)

_Thinking:_

There's an opencode.db with all sessions. Searching a 132MB sqlite DB for "ISSUE-003" or "eight" could find the prior conversation. But that's the user's private session data. However, the user explicitly asks to verify "previously approved architectural decisions" from a previous session; finding them in the session store is arguably necessary. But privacy: we're an agent in the user's environment; reading session DB may expose unrelated data. Better to ask the user rather than mine their session DB. Also, the user says "new session" and likely expects the decisions to be in a handoff doc, not the DB.

I'll ask the user to provide the eight decisions. But before that, maybe I can search the existing exported session file for the exact phrase "eight" or decision table. Already did; no. So no.

I'll now produce the report and end with a clear request. I will use the `question` tool to ask how to proceed regarding the missing decisions? The report itself is the deliverable; adding a question tool might be good, but the tool limits options. I think a text request is sufficient and more flexible. The instruction says "Wait for my approval before proceeding" — so end with "Awaiting approval." and list the decisions needed.

Let me now draft the report carefully.

Key facts to cite:

Current state:
- `libs/kernel/src/db/tenant-database.ts` unchanged from HEAD (not in git status).
- Line 148-197 implementation; 152-160 synthetic worker; 162 nested guard; 165-167 overrides; 176-178 set_config; 181-185 timeouts.
- `TxProfile` = interactive/background timeouts only (46, 54-65).
- `withTenantTx` callers: app.module 59-60; idempotency adapter 68-70; sample items facade; demo; tests; test-db mirror; generator.
- Audit attribution reads GUC in `0005_audit.sql:105-107`.
- Consumer direct set_config `consumer.ts:471-472`.
- Worker audit chain raw pool `audit-chain.service.ts` (need exact lines). I didn't read it fully. Let me quickly read lines 55-105 to be precise. Also relay-loop. But I can cite the agent's lines; better verify.

**Tool: bash**

**Input:**
```json
{
  "command": "sed -n '55,105p' apps/worker/src/runtime/audit-chain.service.ts; echo \"---RELAY---\"; sed -n '50,70p' apps/worker/src/runtime/relay-loop.service.ts"
}
```

**Output:**
```
  }

  async onApplicationShutdown(): Promise<void> {
    await this.stop();
  }

  async #tick(): Promise<void> {
    const tenants = await this.#tenants.query<{ id: string }>(
      'SELECT id FROM platform.tenant ORDER BY id',
    );

    let sealedTotal = 0;
    for (const tenant of tenants.rows) {
      sealedTotal += await contextStore.run(
        buildContext({ tenantId: tenant.id, client: 'worker' }),
        () => this.#sealTenant(tenant.id),
      );
    }

    this.#logger.info(
      { tenants: tenants.rowCount ?? 0, sealed: sealedTotal },
      'audit chain tick',
    );
  }

  async #sealTenant(tenantId: string): Promise<number> {
    const client = await this.#chainer.connect();
    try {
      await client.query('BEGIN');
      try {
        const res = await client.query<{ chain_pending: number }>(
          'SELECT audit.chain_pending($1) AS chain_pending',
          [tenantId],
        );
        await client.query('COMMIT');
        const sealed = Number(res.rows[0]?.chain_pending ?? 0);
        if (sealed > 0) {
          this.#logger.info({ tenantId, sealed }, 'audit chain sealed tenant entries');
        }
        return sealed;
      } catch (err) {
        await client.query('ROLLBACK').catch(() => undefined);
        this.#logger.error({ tenantId, err }, 'audit chain failed for tenant');
        return 0;
      }
    } finally {
      client.release();
    }
  }
}
---RELAY---
    this.#closed = true;
    this.#relay.stop();
    await this.#loop.stop();
    await this.#relay.close();
  }

  async onApplicationShutdown(): Promise<void> {
    await this.stop();
  }

  async #tick(): Promise<void> {
    const startedAt = Date.now();
    const result = await contextStore.run(buildContext({ client: 'worker' }), () =>
      this.#relay.cycle(),
    );
    this.#logger.info(
      {
        acquired: result.acquired,
        epoch: result.epoch,
        fetched: result.fetched,
        appended: result.appended,

```

**Tool: bash**

**Input:**
```json
{
  "command": "sed -n '1,45p' libs/platform/messaging/src/consumer.ts; echo \"---registry---\"; sed -n '40,60p' apps/worker/src/runtime/consumer-registry.service.ts"
}
```

**Output:**
```
import { Client } from 'pg';
import type { Logger } from '@ucs/shared';
import { TIMEOUTS } from '@ucs/kernel';

/**
 * Consumer framework (K-09).
 *
 * The correctness rules live in the database; this class expresses the protocol.
 *
 *  - G4  : handler writes, inbox row and cursor advance share ONE transaction per
 *          event, so a failure leaves all three untouched.
 *  - E-07: a crash after handling but before commit replays the event; the inbox
 *          primary key makes the second attempt a no-op.
 *  - E-08: replicas exclude each other with a session advisory lock held for the
 *          whole batch. A row lock released after reading would let both handle
 *          the same events.
 *  - E-09: a forward gap in aggregate_seq parks the event in `parked_event`,
 *          recording why and since when, so the condition is observable rather
 *          than an in-process counter nothing can alert on.
 *  - E-11: a persistently failing event moves to dead_letter, parking only its
 *          aggregate; dlq_replay_aggregate() rewinds the cursor after the fix.
 *
 * ## Why one long-lived connection, not a pool
 *
 * The E-08 lock is *session* scoped: it lives and dies with the backend that
 * took it. A pool hands a different borrower to each statement sequence, so the
 * lock would either be taken on a connection we then give away (releasing it
 * invisibly) or re-entered on a connection we already hold (the counter grows
 * and one unlock can never clear it). Owning exactly one connection for this
 * consumer's lifetime makes the lock's scope identical to the object's scope,
 * and removes the whole class of "released twice" / "released by someone else"
 * bugs by construction: nothing here ever releases a connection back to a pool,
 * because there is no pool. `close()` closes the socket, and PostgreSQL drops
 * every session-level lock with it.
 *
 * Consumer state is cross-tenant by nature (a cursor spans every tenant's
 * events), and it must be read before an event — and therefore a tenant — is
 * known. Every such read/write therefore goes through a `sample.consumer_*`
 * SECURITY DEFINER function owned by the NOLOGIN `consumer_reader` role, which
 * the RLS policies admit. Reading `sample.offset` directly here would leave
 * `app.tenant_id` unset, so FORCE RLS would filter every row away and the cursor
 * would stay at 0 forever.
 */
export interface ConsumerConfig {
  connectionString: string;
---registry---
  readonly #registrations = new Map<string, ConsumerRegistration>();
  readonly #consumers = new Map<string, Consumer>();
  readonly #runs: Array<Promise<void>> = [];
  #started = false;
  #closed = false;

  constructor(
    @Inject(WorkerConfigService) config: WorkerConfigService,
    @Inject(WORKER_LOGGER) logger: Logger,
  ) {
    this.#logger = logger.child({ component: 'consumers' });
    this.#databaseUrl = config.value.databaseUrlSample;
  }

  get count(): number {
    return this.#registrations.size;
  }

  /** Register a real subscription. Must happen before start(). */
  register(registration: ConsumerRegistration): void {
    if (this.#started) {

```

---

## Assistant (Ucs-Orchestrator · DeepSeek V4.1 Flash Free · 35.0s)

_Thinking:_

Good. Now I have enough.

Let me consider the proposed API more concretely and make it coherent with the codebase and test requirements.

I'll propose a **minimal, staged** design and an **ideal** design.

### Proposed public API (recommended)

Keep `withTenantTx` as the single entry point but add a **tenant source** discriminator and an injected authorization hook.

```ts
// libs/kernel/src/db/tenant-database.ts
export type TenantTxMode = 'request' | 'background' | 'administrative';

export interface BackgroundTaskIdentity {
  readonly jobId: string;        // kernel.job_due id / task row
  readonly task: string;         // task type
  readonly source: string;       // relay | consumer | scheduler | audit-chainer
  readonly principalId: string;  // audited system actor
}

export interface AdministrativeContext {
  readonly actorId: string;      // privileged human/service principal
  readonly reason: string;
  readonly ticketRef?: string;
}

export interface TxOptions {
  /** Required when there is no bound request context. */
  mode?: TenantTxMode;           // default: 'request' when a context exists
  /** Request mode: optional assertion; background/admin: selector. */
  tenantId?: string | null;
  /** Request mode: optional assertion; background: system actor. */
  userId?: string | null;
  /** Request mode: optional assertion. */
  correlationId?: string | null;
  /** Required for mode='background'. */
  task?: BackgroundTaskIdentity;
  /** Required for mode='administrative'. */
  admin?: AdministrativeContext;
  profile?: TxProfile;           // timeouts only
  now?: () => Date;
}

export interface WorkerAuthorizer {
  /** Return true only if the task identity is entitled to the tenant. */
  authorize(input: {
    task: BackgroundTaskIdentity;
    tenantId: string;
  }): boolean | Promise<boolean>;
}

export interface TenantDatabaseOptions {
  /** Default: deny-all. Injected by the worker composition root. */
  workerAuthorizer?: WorkerAuthorizer;
  /** Optional; required only if an administrative mode is enabled. */
  administrativeAuthorizer?: WorkerAuthorizer; // or separate type
  now?: () => Date;
}
```

Rules:
- Context exists + mode undefined/'request' + tenantId present and != ctx.tenant_id → `TenantContextMismatch` (403). userId/correlationId same.
- Context exists + mode 'background'/'administrative' → `TxIntentNotAllowed` (500/403) — an HTTP request must never take the worker/admin path.
- No context + mode 'request' (or omitted) → `ContextMissingError` (fail closed), no connection borrowed.
- No context + mode 'background' → `tenantId` required; `task` required; `workerAuthorizer.authorize(...)` must return true; then synthetic context with client 'worker', tenant, user=principalId, and job metadata.
- No context + mode 'administrative' → `tenantId`, `admin.actorId`, `reason`; `administrativeAuthorizer` must allow; audit row required; **one tenant per transaction**.
- `tenantId: null` in request mode → mismatch/deny (not inherit). In background/admin, null is invalid.
- Nested check remains first.
- `profile` remains timeouts-only; background mode defaults to `background` profile unless explicitly overridden.

For backward compatibility:
- Existing internal callers that pass a tenant equal to the context continue to work if we allow equality assertions. This avoids a flag day for `app.module.ts`, `idempotency.adapter.ts`, and the sample module facade.
- Existing tests/demo that call with no context and explicit tenant will now throw unless updated to `mode: 'background'` + a test authorizer, or a dedicated `mode: 'request'` with a bound context. This is a necessary test-harness update, not a weakening. We must not add a production test bypass.
- Alternatively, provide `withRequestTx(fn)` and `withBackgroundTx(...)` convenience methods to make the call sites clearer. I'll list as an option.

Error types:
```ts
class TenantContextMismatch extends AppError // code TENANT_CONTEXT_MISMATCH, 403
class TxIntentNotAllowed extends AppError // code TX_INTENT_NOT_ALLOWED, 403
class WorkerTenantUnauthorized extends AppError // code WORKER_TENANT_UNAUTHORIZED, 403
class WorkerIdentityMissing extends AppError // code WORKER_IDENTITY_MISSING, 403/500
```
Or a single `TenantContextViolation` with details. The QA agent proposed `CONTEXT_OVERRIDE_DENIED`. I'll propose one error with a `field` detail to keep the surface small:
- `TenantContextViolation` code `TENANT_CONTEXT_VIOLATION`, 403, details `{ field, reason }`. But tests benefit from specific codes. I'll recommend:
  - `TenantContextMismatch` (403) for mismatched tenant/user/correlation.
  - `TenantTxNotAllowed` (403) for intent misuse.
  - `WorkerTenantUnauthorized` (403) for missing/denied background authorization.
  - Reuse `ContextMissingError` for no-context request.

Message keys must be added to i18n (ar/en?) — check `libs/shared/src/i18n.ts`? There's i18n. Should mention.

### Integration tests exact spec

I'll produce a table with IDs, scenario, setup, expected. Let me refine:

Test file: `tests/integration/k04-tenant-integrity.int.spec.ts` (new) — avoids destabilizing existing k04.

Group A — request/context integrity (real TenantDatabase, real PostgreSQL, app_sample, bound ContextStore):
- K04-T10: context A + `{tenantId: B}` → reject before callback; error `TenantContextMismatch`, details field tenant_id; callback spy not called; no rows in B; no connection leak (follow-up tx works, stats waiting 0).
- K04-T11: context A + `{tenantId: A}` → succeeds; GUC A; callback runs. (Backward compat.)
- K04-T12: context A/U1 + `{userId: U2}` → reject `TenantContextMismatch` field user_id; callback not called.
- K04-T13: context A/C1 + `{correlationId: C2}` → reject; callback not called.
- K04-T14: context A + `{tenantId: null}` → reject (explicit null is not inherit); callback not called. This pins the `??` fix.
- K04-T15: context A + `{mode:'background', tenantId:B, task:...}` → reject `TenantTxNotAllowed` (request cannot take worker path).
- K04-T16: no context + `{tenantId:B}` (no mode/task) → reject `ContextMissingError` or `WorkerIdentityMissing`; no connection borrowed/leaked.
- K04-T17: no context + `{mode:'background', tenantId:B, task}` with authorizer allow → succeeds; GUC B; synthetic context client worker, tenant B, user principal; authorizer called once with task+tenant; B row visible, A not.
- K04-T18: no context + background with authorizer deny → reject `WorkerTenantUnauthorized`; callback not called; no leak.
- K04-T19: no context + background missing task → reject `WorkerIdentityMissing`; callback not called.
- K04-T20: nested same-tenant still `NestedTransaction`; nested cross-tenant still `NestedTransaction` (precedence preserved); inner callback not called.
- K04-T21: P-05 still throws inside tx; outside no throw; denied request does not leave `transactionDepth > 0`.
- K04-T22: PgBouncer transaction-local semantics: after a successful A tx, a denied B attempt, and a background B tx, the same pooled backend (requires pool/client seam) has empty app GUCs and unchanged session statement_timeout. Mark BLOCKED unless a seam is added; existing K04-T02/T09 don't prove it.
- K04-T23: admin mode (if approved): authorized admin A→B succeeds, audit row records actor, target, reason; unauthorized fails. BLOCKED until owner defines admin model.
- K04-T24: consumer path — event tenant B under a subscription authorized for B applies once; wrong tenant/unauthorized fails. BLOCKED until consumer integration with the kernel helper or an explicit exemption is decided.

Also API-level tests:
- `apps/api/src/idempotency/idempotency.adapter.spec.ts`: assert the adapter no longer passes tenant/user as overrides; or if equality assertion remains, it passes equal values. But this is a unit test, not integration. The user asked integration test specs; mention it as supporting.
- HTTP integration (optional): Nest app with dev auth, tenant A, route; no way to inject tenant B, so it's a regression test that the controller passes ctx tenant. Not strictly needed.

Test counts and commands: 
- `./node_modules/.bin/vitest run --project integration tests/integration/k04-tenant-integrity.int.spec.ts`
- `npm run test:integration`
- Full `npm test`.
- Postgres is not running: `pg_isready` = no response. So all integration tests are **BLOCKED** until a server and roles/template are available. This is important: I must state that no tests were run and live verification is BLOCKED. The user asked review only, so that's fine.

### Implementation sequence

Phase 0: Owner decisions + ADR-25.
1. Resolve the 8 decisions / open questions (worker auth source, admin path, userId/correlation scope, null semantics, error contract, public API shape, consumer fate, backward-compat strategy).
2. Write ADR-25 in SAD §25 (proposed), new SAD-OI if needed.
3. Red tests: new integration spec (request mismatch, user mismatch, null, no-context fail-closed, nested, P-05). Run → expected fail.
4. Implement Kernel:
   - add error types + i18n keys.
   - add `TxMode`/`task`/`admin`/authorizer to `TxOptions`/`TenantDatabase`.
   - rewrite `withTenantTx` selection logic; keep nested check first; fail closed; remove synthetic fallback for request mode; keep transaction-local set_config and timeouts; no raw client.
   - add `withRequestTx`/`withBackgroundTx` convenience if approved.
5. Update callers:
   - `apps/api/src/app.module.ts`: `withTx` uses context-only (or equality assertion).
   - `apps/api/src/idempotency/idempotency.adapter.ts`: stop passing userId; rely on context.
   - `libs/modules/sample/src/items.ts`: decide whether `withTx(tenantId, fn)` remains (assertion) or becomes `withTx(fn)`; update `sample.public.ts`, controller, tests, demo.
   - `tools/db/test-db.ts`: mirror the new semantics (or mark as legacy test helper; but it must not give false confidence; update it).
   - `tools/generators/module/generate.ts`: same change, otherwise new modules reintroduce the defect.
   - `tools/demo/phase0.ts`: use background/test intent with an authorizer.
6. Consumer path: either route through a validated helper or add an explicit documented exemption + guard; add tests.
7. Enforcement: extend `check-*` or add lint/depcruise rule forbidding `set_config('app.tenant_id'` outside kernel and explicit tenantId in API. Fix `.dependency-cruiser.cjs` index exception only if in scope (ISSUE-012), don't conflate.
8. Update traceability `docs/traceability.json` K-04/K-09/K-10 + ISSUE-003 mapping; README status after verification.
9. Run full gates with real PG. Update ADR status to accepted only after owner approval.

Note: security review + code review after implementation.

### Architectural contradictions

1. Worker authorization: SAD §9.3 item 4 says consumer sets context from event; ISSUE-003 demands authorization. No model. Tension/scope addition.
2. Admin cross-tenant: SAD §9.3 item 5 says per-(task,tenant) job_due; ISSUE-003 mentions an admin cross-tenant path; no definition. Single-valued GUC + no BYPASSRLS means a multi-tenant transaction is not representable.
3. "All transactions via withTenantTx" (SAD §9.3 item 1, Phase0 line 158) vs actual direct paths: consumer.ts, audit-chain.service.ts, test-db.ts. The claim is false today.
4. README/status: ISSUE-003 open; AC-039 HTTP exit criterion not evidenced by an HTTP test (module-level only). Not directly ISSUE-003.
5. ISSUE-003 vs ISSUE-004: fixing the override does not fix GUC trust/raw Executor; don't claim RLS is a boundary.
6. `TxProfile` is not a security boundary; using it as one would contradict its current definition and SAD §10.3.
7. `SampleDeps.withTx(tenantId)` cross-module contract still lets a module name a tenant; if the kernel enforces context equality, it's safe, but the contract shape is misleading. Propose either keep as assertion or change to context-only.
8. `platform.tenant` is readable (`USING (true)`) — not a contradiction, but relevant to worker authorization (tenant enumeration).

### Risks and backward compatibility

- Breaking change if `TxOptions` becomes required-discriminated. Mitigation: default request mode when context exists; equality assertions; deprecation window.
- Existing tests/demo no-context calls break; must be updated with a background/test authorizer. Do not weaken.
- Generator: if not updated atomically, new modules reintroduce the bug.
- Consumer: if left untouched, kernel fix is bypassed. Must either update or explicitly exempt with a guard.
- Worker authorizer default deny could break production worker paths if they use `withTenantTx`; currently they don't (they use raw pools), so no immediate break. But the audit-chain/relay/consumer paths need a documented exemption.
- `null` semantics change may break `k04:73` and any internal caller relying on inherit; audit all callers.
- Error contract addition requires i18n keys; unknown error filter masks 500. Use stable codes.
- No DB migration/schema change; no data backfill. If worker auth model requires a table, that's a separate migration (0008+) and owner decision.
- Performance: validation before pool.connect avoids borrowing; no change to pooling/timeouts.
- Audit: rejected attempts may need an audit row; if added, ensure it survives the rejection (own transaction) and is attributed to the caller's tenant; otherwise don't imply it.
- Security: do not claim ISSUE-003 closes ISSUE-004. RLS still trusts GUC; any app role can set it.

### Current implementation status

- Specified: yes.
- Implemented: no (defect present).
- Tested: nested tx yes; override/worker no.
- Verified: no (README open; no commit; tests not run; Postgres down).
- ADR-25: absent.
- Working tree: many modified/untracked files, none touching tenant-database.ts or k04 tests; README modified/untracked traceability. Need caution: do not revert. Since review only, no changes made.

### Git status details

List relevant: `libs/kernel/src/db/tenant-database.ts` clean; `tests/integration/k04-transactions.int.spec.ts` clean; `docs/issues/phase0/issues.md` clean; `README.md` modified (M); `docs/traceability.json` untracked. Other changes are agent environment, apps/api, apps/worker, tools, etc. from prior work. I should note that the working tree is dirty with pre-existing changes and that I did not modify anything.

I should mention that `Ai/UCS-Project-main` is a copy/overlay and not authoritative; it contains the same "what to do next" text but no decision record.

Now, the "eight decisions" section. I'll say:

> I could not verify the eight decisions because no such record exists in the repository. Exhaustive search ... found no "eight approved decisions" and no ADR-25. Therefore I cannot certify them as approved. To avoid inventing approval, I list the eight decisions that ISSUE-003 + SAD imply and mark each as *verified against code* (as a requirement), not as an approved decision. If your actual eight differ, please provide them; the report must be re-validated.

Then the table with:
1. Request tenant only from context; mismatch rejected. Status: not implemented (line 165).
2. Request actor only from context; userId override rejected. Status: not implemented (166).
3. Correlation bound to request; override rejected. Status: not implemented (167).
4. Worker explicit tenant only with task identity + source + authorization. Status: not implemented (152-160; no model).
5. Admin cross-tenant explicit + protected + audited. Status: not defined/implemented.
6. Nested transactions remain prohibited. Status: implemented + tested (162; k04:155-169).
7. Preserve transaction-local set_config, P-05, timeouts, no raw client. Status: implemented + tested (176-185, 203-211; k04 T04-T09), with weak leak tests.
8. Fail-closed defaults / null semantics; no synthetic trusted worker. Status: not implemented (152-160, `??`).
Maybe 8 includes no DB schema/RLS claim. I'll choose 8 as above and note that "no DB schema change + ISSUE-004 remains separate" as a scope decision, not one of the 8. Hmm. Let me make the eight exactly the security/architecture decisions:

D1 request tenant source & mismatch
D2 request actor source & mismatch
D3 correlation binding
D4 worker explicit tenant + identity/source/authorization
D5 admin cross-tenant path
D6 fail-closed no-context/null semantics
D7 preserve nested/PgBouncer/P-05/no-raw-client
D8 scope: kernel + callers + consumer; no DB migration; ISSUE-004 separate; no claim RLS stops GUC retargeting

That's a coherent eight. Verification table with "implemented? tested? approved record?".

I'll also state which are "accepted" by SAD vs "proposed": D1-D3, D6-D8 are implied by ISSUE-003/security invariants; D4-D5 require owner architecture decisions; D7 is accepted SAD/Phase 0.

Now, the "proposed public API changes" should map to D1-D6. I'll write code snippets.

One more check: are there i18n message files? Let me check quickly so the API proposal mentions correct files. `libs/shared/src/i18n.ts` maybe.

**Tool: bash**

**Input:**
```json
{
  "command": "ls libs/shared/src; grep -rn \"errors\\.\" libs/shared/src/i18n* 2>/dev/null | head -20"
}
```

**Output:**
```
errors.ts
i18n.ts
ids.ts
index.ts
logger.ts
money.ts
public-id.ts
shared.spec.ts
time.ts
7:  'errors.invalid_public_id': { ar: 'معرّف غير صالح', en: 'Invalid identifier' },
8:  'errors.cross_tenant_access': { ar: 'غير مصرّح بالوصول إلى هذا المورد', en: 'Access denied' },
9:  'errors.context_missing': { ar: 'سياق الطلب مفقود', en: 'Request context missing' },
10:  'errors.tx_boundary_violation': { ar: 'نداء خارجي داخل معاملة', en: 'External call inside transaction' },
11:  'errors.nested_transaction': { ar: 'معاملة متداخلة غير مسموحة', en: 'Nested transaction not allowed' },
12:  'errors.event_contract_violation': { ar: 'حدث لا يطابق العقده', en: 'Event contract violation' },
13:  'errors.idempotency_key_missing': { ar: 'مفتاح التكرار مطلوب', en: 'Idempotency-Key required' },
14:  'errors.idempotency_key_reused': { ar: 'مفتاح التكرار مستعمل بحمولة مختلفة', en: 'Idempotency key reused' },
15:  'errors.tenant_required': { ar: 'المستأجر مطلوب لهذه العملية', en: 'Tenant required' },
16:  'errors.user_required': { ar: 'المستخدم مطلوب لهذه العملية', en: 'User required' },
17:  'errors.not_found': { ar: 'المورد غير موجود', en: 'Not found' },
18:  'errors.validation_failed': { ar: 'بيانات غير صحيحة', en: 'Validation failed' },
19:  'errors.rate_limited': { ar: 'تجاوزت حد الطلبات', en: 'Too many requests' },

```

**Tool: bash**

**Input:**
```json
{
  "command": "grep -rn \"TENANT_REQUIRED\\|context_missing\" libs apps --include=*.ts --include=*.json | head -20"
}
```

**Output:**
```
libs/kernel/src/idempotency/idempotency-service.ts:80:    if (!tenantId) throw new AppError('TENANT_REQUIRED', 'errors.tenant_required', 400);
libs/shared/src/errors.ts:64:    super('CONTEXT_MISSING', 'errors.context_missing', 500);
libs/shared/src/i18n.ts:9:  'errors.context_missing': { ar: 'سياق الطلب مفقود', en: 'Request context missing' },
apps/api/src/idempotency/idempotency.adapter.ts:65:      throw new AppError('TENANT_REQUIRED', 'errors.tenant_required', 400);
apps/api/src/sample/sample.controller.ts:32:      throw new AppError('TENANT_REQUIRED', 'errors.tenant_required', 401);

```

---

## Assistant (Ucs-Orchestrator · DeepSeek V4.1 Flash Free · 11.6s)

_Thinking:_

Good. Now I'm ready to write the report. I should be thorough but not absurdly long. The user asked for a lot of sections; I'll cover each.

Let me also consider: should I run any tests? Postgres is down; unit tests might run, but the user asked review only. Running read-only tests is allowed but not necessary. I can report NOT RUN. However, to establish the current state, I could run `npm run test:unit` (no DB) to see if the unit suite passes. But that's not relevant to ISSUE-003 and might take time. The user asked "review only", not verification. I'll report integration tests as BLOCKED/NOT RUN due to no live PG. Maybe run `git diff` on tenant-database to confirm no changes, done.

One more thing: the user asked "Check whether ADR-25 already exists." Answer: No. ADR register ends at ADR-24. Good.

"Check the current Git status and identify any existing changes." I'll summarize the relevant ones and note the pre-existing dirty tree. I should mention that `libs/kernel/src/db/tenant-database.ts` and `tests/integration/k04-transactions.int.spec.ts` are unmodified; `README.md` is modified; `docs/traceability.json` untracked; `docs/issues/phase0/issues.md` unmodified.

Also mention `Ai/UCS-Project-main/README.md` is a copy with remediation instructions, not a decision record.

Now let's think about "Requirements traceability" more rigorously. The repo has `docs/traceability.json` for Phase 0 K-IDs, not ISSUE-IDs. ISSUE-003 has no entry. So traceability is missing. I'll propose adding entries after implementation:
- `K-04` test entries for the new cases.
- Maybe a new `ISSUE-003` entry? The traceability file's source is Phase0 plan; `required-ids.ts` enforces K-IDs. Check `tools/ci/traceability/required-ids.ts` to see if adding ISSUE IDs is appropriate. Let me check quickly.

**Tool: bash**

**Input:**
```json
{
  "command": "sed -n '1,120p' tools/ci/traceability/required-ids.ts"
}
```

**Output:**
```
/**
 * Required Phase 0 traceability IDs, derived from the authoritative plan
 * `docs/Implementation Plan/Phase0_Kernel_TDD_Plan.md`.
 *
 * Two kinds of IDs are required:
 *
 *   1. Phase 0 task IDs `K-01`..`K-15` (headings in §4). Each task must point
 *      at real implementation and at least one real test/check.
 *   2. AC / BR / E / G requirement IDs referenced by those tasks (§4 and the
 *      §6 coverage map). The Phase 0 plan says `check:traceability` must fail
 *      when an AC/BR assigned to the phase has no test (§2.3, K-15).
 *
 * Excluded IDs are not "whitelisted missing evidence": the accepted Phase 0
 * plan itself defers them, or the plan states they are not tested in Phase 0.
 * The reasons are recorded next to each exclusion so the gate report is
 * auditable.
 *
 * K##-T## identifiers are test IDs used as evidence in `docs/traceability.json`;
 * they are not the required key set. This mirrors the plan's own wording:
 * `docs/traceability.json` links AC/BR/E-xx to test IDs.
 */
import { readFileSync } from 'node:fs';
import { join } from 'node:path';

export const PHASE0_PLAN_PATH = 'docs/Implementation Plan/Phase0_Kernel_TDD_Plan.md';

/**
 * IDs the accepted Phase 0 plan explicitly defers or does not test in this
 * phase. Keeping them excluded is a scope decision from the source document,
 * not a convenience to make the gate green.
 */
export const EXCLUSIONS: Readonly<Record<string, string>> = {
  'K-12':
    'K-12 timers are explicitly recorded as "not started" in the repository status snapshot (README K-12 row). The accepted env-fix remediation scope does not include implementing the timer queue; the final remediation report records this as a pre-existing Phase 0 gap.',
  'K-13': 'Files-lite is deferred to Phase 2 (Phase0 plan §5, "ما يُؤجَّل عمداً").',
  'E-05': 'E-05 (Failover) is deferred to Phase 7 (Phase0 plan §5).',
  'E-10': 'E-10 (Valkey) is deferred to Phase 7 (Phase0 plan §5).',
  'AC-010': 'AC-010 is marked "مستقبلاً" (future) under K10-T09, not a Phase 0 criterion.',
  'AC-040': 'AC-040 (banned notification templates) is structure-only in K-15 and activates with the Notifications module.',
};

const TASK_HEADING = /^###\s+(K-\d{2})\b/gm;
const REQUIREMENT_TOKEN = /\b(AC-\d{2,3}|BR-\d{3}|E-\d{2}|G\d)\b/g;

export interface RequiredIds {
  /** Sorted IDs the traceability document must cover. */
  required: string[];
  /** IDs present in the plan but excluded, with the source reason. */
  excluded: Record<string, string>;
}

/**
 * Parse task headings and requirement tokens from the plan text. This avoids a
 * hand-maintained duplicate of the plan and makes a newly added K-task or
 * AC/BR/E/G reference fail the gate until it is mapped.
 */
export function deriveRequiredIds(planText: string): RequiredIds {
  const tasks = new Set<string>();
  for (const match of planText.matchAll(TASK_HEADING)) {
    tasks.add(match[1]!);
  }

  const requirements = new Set<string>();
  for (const match of planText.matchAll(REQUIREMENT_TOKEN)) {
    requirements.add(match[1]!);
  }

  const excluded: Record<string, string> = {};
  const required = new Set<string>();

  for (const id of [...tasks, ...requirements]) {
    const reason = EXCLUSIONS[id];
    if (reason) excluded[id] = reason;
    else required.add(id);
  }

  return {
    required: [...required].sort(compareIds),
    excluded,
  };
}

/** Load and derive the required set from the checked-in plan. */
export function loadRequiredIds(rootDir: string): RequiredIds {
  const plan = readFileSync(join(rootDir, PHASE0_PLAN_PATH), 'utf8');
  return deriveRequiredIds(plan);
}

function compareIds(a: string, b: string): number {
  const rank = (id: string): number => {
    if (id.startsWith('K-')) return 0;
    if (id.startsWith('AC-')) return 1;
    if (id.startsWith('BR-')) return 2;
    if (id.startsWith('E-')) return 3;
    return 4;
  };
  const byRank = rank(a) - rank(b);
  if (byRank !== 0) return byRank;
  return a.localeCompare(b, 'en', { numeric: true });
}

```

---

## Assistant (Ucs-Orchestrator · DeepSeek V4.1 Flash Free · 62.3s)

_Thinking:_

Good. Traceability file is K-ID/AC-ID based, not ISSUE-ID. Adding new K04 test names to `K-04` entry is sufficient; no ISSUE-003 entry required by the gate, but could add a `requirement` note. I'll propose updating `K-04` tests list and maybe K-09/K-10 if consumer/idempotency changes.

Now, let me write the final report. I'll keep it structured with headings and tables. I need to be honest about:
- No files modified.
- No tests run; PG unavailable.
- The eight decisions are not recorded; cannot verify.
- ADR-25 absent.

I'll include exact line references.

Let me draft.

Potential issue: The user asked "Verify the eight previously approved architectural decisions." If I say they're missing, they may be annoyed. But it's the truth per repo. I should be clear and offer a reconstructed list. Maybe the previous session's decisions were in the conversation not saved; the user can paste them. I'll make the report useful either way.

Also, I should mention the possibility that the eight decisions are in an external artifact not in the repo, and ask them to provide it.

Let me compose with enough detail but not overlong. I'll use tables.

One more detail: "Exact integration test specifications" — I'll include test IDs, file, setup, action, expected, why, status (RED/GREEN/BLOCKED). I'll make a table with 12-14 rows. Also exact commands.

"Implementation sequence" — numbered phases with owned files and stop conditions.

"Risks and backward compatibility implications" — table.

"Current implementation status" — separate specified/implemented/tested/verified.

"Proposed public API changes" — code block plus compatibility notes.

"Architectural contradictions" — numbered.

Let me write the final answer now.

# ISSUE-003 Security Remediation — Review-Only Report

**Report date:** 2026-11-17  
**Mode:** Review only. **No files were modified.**  
**Repository:** `/data/data/com.termux/files/home/UCS-Project`  
**Branch:** `main`  
**Working tree:** dirty (pre-existing changes; see §2)

---

## 1. Executive summary

ISSUE-003 is **confirmed open** and remains exploitable as an internal-code guardrail defect:

- `libs/kernel/src/db/tenant-database.ts:165-167` still lets `options.tenantId`, `options.userId`, and `options.correlationId` override the authenticated request context.
- The worker path at `:152-160` synthetically trusts any explicit tenant with **no task identity, source, or authorization**.
- `TxProfile` (`:46`, `:54-65`) is timeouts-only and does not separate HTTP/worker/admin transactions.
- The nested-transaction prohibition (`:162`) is already implemented and tested.
- The consumer bypasses `withTenantTx` and sets `app.tenant_id` directly (`libs/platform/messaging/src/consumer.ts:471-472`), so a kernel-only fix does **not** close every tenant-context path.

**Two review blockers:**

1. **The “eight previously approved architectural decisions” are not recorded anywhere in this repository.** I searched the entire repo (including `.opencode/`, `docs/`, `README.md`, `Ai/`, and the exported prior session `session-ses_e15c.md`) and found no decision list. I cannot certify them as approved without the actual source.
2. **ADR-25 does not exist.** The SAD ADR register ends at **ADR-24** (`docs/SAD Document/HLD/SAD_v2-1.md:1343`); ADR-25 is the next free ID.

I have reconstructed the eight decisions that ISSUE-003 + SAD imply, and verified each against the live code in §5. **Please confirm or replace this list before implementation.**

**Acceptance status:** Specified ✅ / Implemented ❌ / Tested ⚠️ partial / Verified ❌ (no live PostgreSQL; `pg_isready` returns `no response`).

---

## 2. Current Git status and existing changes

`git status --short` shows a large pre-existing dirty tree from prior work. The files relevant to ISSUE-003 are **not modified**:

| Path | Status | Relevance |
|---|---|---|
| `libs/kernel/src/db/tenant-database.ts` | clean | **Defect site — unchanged** |
| `tests/integration/k04-transactions.int.spec.ts` | clean | Existing K-04 tests — no override tests |
| `tests/integration/k05-ac039-cross-tenant.int.spec.ts` | clean | Module-level AC-039 only |
| `docs/issues/phase0/issues.md` | clean | ISSUE-003 spec — unchanged |
| `README.md` | **modified (M)** | Pre-existing status edits; still records ISSUE-003 **Open** |
| `docs/traceability.json` | **untracked (??)** | Phase 0 mapping; no ISSUE-003 entry |
| `libs/modules/sample/src/index.ts` | modified (M) | Pre-existing facade re-export |
| `apps/api/`, `apps/worker/`, `tools/ci/`, `.github/`, `vitest.workspace.ts` | untracked/modified | Prior Phase 0 work; not part of this review |

Other modified/untracked areas include `.opencode/**`, `AGENTS.md`, `package.json`, `tsconfig.json`, `vitest.config.ts`, and `Ai/`. **None were touched during this review.**

`git diff --name-only` for the relevant paths confirms no pending diff to `tenant-database.ts`, `k04`, `issues.md`, or `k05`.

---

## 3. Current implementation status

### 3.1 What the spec requires

From `docs/issues/phase0/issues.md:181-189` (ISSUE-003):

1. Separate HTTP request transactions from background worker transactions and administrative cross-tenant transactions.
2. HTTP: tenant comes from the authenticated context; reject any different tenant; `TxOptions` must not override the context.
3. Workers: explicit tenant allowed **with task identity, source, and authorization verification**.
4. Administrative cross-tenant access: explicit, protected path only.
5. Tests: tenant A request + tenant B must fail; authorized worker for B succeeds; unauthorized worker fails; nested transactions remain forbidden.

The diagnostic evidence at `:815-834` adds:
- `userId` and `correlationId` are also overridden → actor impersonation in audit.
- `null` does not clear the context tenant because of `??`.
- Nested transactions are already forbidden.
- Tenant ID comes from internal `TxOptions`, **not directly from HTTP input** today.

### 3.2 Current code behavior — verified

| Location | Behavior |
|---|---|
| `tenant-database.ts:148` | `withTenantTx(options, fn)` entry point |
| `:152-160` | No context → builds synthetic `client: 'worker'` context from `options` and recurses. **No job identity, source, or authorization.** |
| `:162` | Nested guard: `transactionDepth() > 0` → `NestedTransaction` |
| `:165` | `tenantId = options.tenantId ?? ctx?.tenant_id ?? null` — explicit option wins |
| `:166` | `userId = options.userId ?? ctx?.user_id ?? null` — actor override |
| `:167` | `correlationId = options.correlationId ?? ctx?.correlation_id ?? null` — correlation override |
| `:176-178` | Transaction-local `set_config(..., true)` — correct PgBouncer semantics |
| `:181-185` | `SET LOCAL` statement/lock/idle timeouts |
| `:203-211` | P-05 external-call guard |
| `:78-93` | Raw `Executor.query()` still permits a caller to re-run `set_config('app.tenant_id', ...)` mid-transaction (ISSUE-004) |

### 3.3 Callers that pass tenant/user explicitly

| Caller | Evidence | Shape |
|---|---|---|
| API sample deps | `apps/api/src/app.module.ts:57-61` | `withTenantTx({ tenantId, profile: 'interactive' }, fn)` |
| API idempotency adapter | `apps/api/src/idempotency/idempotency.adapter.ts:68-70` | `{ tenantId, userId, profile: 'interactive' }` |
| Sample module facade | `libs/modules/sample/src/items.ts:23-27` | `withTx(tenantId, fn)` |
| Sample controller | `apps/api/src/sample/sample.controller.ts:29-42` | Passes `ctx.tenant_id` into module |
| Demo | `tools/demo/phase0.ts:164,200,222,423,521,574,586` | Explicit tenant; some with explicit user |
| Integration tests | `tests/integration/k04-transactions.int.spec.ts` (many lines) | Explicit tenant, often with **no context** |
| Test helper mirror | `tools/db/test-db.ts:131-166` | Direct `set_config`; no mismatch check |
| Generator template | `tools/generators/module/generate.ts:383,644-652,1577` | Re-generates the explicit-tenant shape |
| Consumer (bypass) | `libs/platform/messaging/src/consumer.ts:471-472` | Direct `set_config('app.tenant_id', event.tenantId, true)` |
| Audit chainer (bypass) | `apps/worker/src/runtime/audit-chain.service.ts:61-88` | Raw pool + `audit.chain_pending(tenantId)` |
| Relay (tenantless) | `apps/worker/src/runtime/relay-loop.service.ts:60-64` | `buildContext({ client: 'worker' })`, no tenant |

### 3.4 Audit attribution impact

`audit.append` reads the actor and tenant from the GUC, not from a parameter:

- `db/migrations/0005_audit.sql:105-107`: `v_tenant := current_setting('app.tenant_id')`, `v_actor := current_setting('app.user_id')`, `v_corr := current_setting('app.correlation_id')`.
- `:116-122`: inserts those values into `audit.audit_entry`.

Therefore `options.userId` is an audit-actor impersonation vector, and `options.correlationId` breaks trace correlation.

### 3.5 Test status

| Coverage | Status |
|---|---|
| Nested transaction rejection | ✅ Implemented and tested (`tenant-database.ts:162`; `k04:155-169`) |
| P-05 guard | ✅ Implemented and tested (`k04:107-139`) |
| No raw client exposure | ✅ Implemented and tested (`k04:141-153`) |
| Tenant-local `set_config` | ✅ Implemented; tested but weak for leak proof (`k04:63-81`, `k04:215-228`) |
| HTTP context A + option B rejection | ❌ **No test** |
| `userId` / `correlationId` override rejection | ❌ **No test** |
| No-context worker fail-closed | ❌ **No test** |
| Authorized worker for B succeeds | ❌ **No test** (no authorization model) |
| Unauthorized worker fails | ❌ **No test** |
| `tenantId: null` semantics in a context | ❌ **No test** |
| Consumer event-tenant integration | ❌ **No test of the kernel guard on this path** |

**No tests were run in this review.** `pg_isready -h 127.0.0.1 -p 5432` returns `no response`. Integration verification is **BLOCKED** until a real PostgreSQL instance, cluster roles, and `ucs_template` are available.

---

## 4. Requirements traceability

| Requirement / source | Text / intent | ISSUE-003 relation | Status |
|---|---|---|---|
| `docs/issues/phase0/issues.md:165-189` | Primary ISSUE-003 specification | Direct | **Open** |
| `docs/issues/phase0/issues.md:815-834` | Verified diagnostic evidence | Direct | **Confirmed** |
| `docs/issues/phase0/issues.md:59` | “Value comes from internal `TxOptions`, not direct HTTP input” | Scopes severity | Confirmed |
| `BRD.md:282` — **FR-OWN-002** | Complete logical isolation between universities; no user may access another university’s data | Governing requirement | **Not met by the current helper contract** |
| `BRD.md:967` — **AC-039** | Foreign data ID returns refusal, not empty result, and is recorded as a security incident | Related application boundary | Tested at module level, not HTTP |
| `BRD.md:708` — **NFR-SEC-008** | Full isolation at access, query, and backup level | Governing NFR | Partially addressed |
| `BRD.md:702` — **NFR-SEC-002** | Least privilege | Supports worker separation | Open |
| `BRD.md:1687-1693` — §18 Tenant Isolation | “`tenant_id` in the request alone must not be sufficient” | Explicitly relevant | Open |
| `SAD_v2-1.md:431-445` — §9.2 | Roles and grants; no `BYPASSRLS` | Authorization baseline | Implemented in migrations |
| `SAD_v2-1.md:447-467` — §9.3 | FORCE RLS; `NULLIF`; transactions solely via `withTenantTx`; events carry tenant; cross-tenant via `kernel.job_due` per tenant | Core architecture | Partially contradicted by code |
| `SAD_v2-1.md:542-563` — §10.2/§10.3 | Transaction-local `set_config`; interactive/background timeouts | Must preserve | Implemented |
| `SAD_v2-1.md:759-770` — §12.3 | Consumer sets context from event tenant | Worker/consumer path | Implemented directly, bypassing helper |
| `SAD_v2-1.md:938-956` — §14.5 | Audit row carries tenant, actor, correlation; append inside unit tx | Audit attribution | Implemented, but GUC-driven |
| `Phase0_Kernel_TDD_Plan.md:144-158` — **K-04** | `withTenantTx`, P-05, nesting, timeouts, PgBouncer | Direct | Mostly implemented; override not covered |
| `Phase0_Kernel_TDD_Plan.md:243-260` — **K-09** | Consumer writes via tenant context | Worker path | Consumer bypasses helper |
| `Phase0_Kernel_TDD_Plan.md:262-277` — **K-10** | Idempotency key inside work transaction | Uses ctx tenant/user | Implemented, but explicit override |
| `MVP_Implementation_Plan.md:97` | `FORCE RLS` + `withTenantTx()` exclusively | Accepted constraint | Partially contradicted |
| `MVP_Implementation_Plan.md:35` | Approved decisions D-1…D-10 | No ISSUE-003 decision recorded | **Gap** |
| `README.md:249` | ISSUE-003 — **Open** | Dated snapshot | Consistent with code |
| `docs/traceability.json` K-04 | Maps helper to three tests | No override test | **Gap** |

**Traceability conclusion:** ISSUE-003 has no dedicated requirement ID; it traces upward to FR-OWN-002, AC-039, NFR-SEC-008, SAD §9.3, and K-04. The traceability file does not yet record the override/worker tests. After implementation, add the new test names under the `K-04` entry (and `K-09`/`K-10` if those paths change).

---

## 5. Verification of the eight decisions

### 5.1 Critical finding — the approved record is absent

I searched for:

- `ADR-25`, `ADR 25`, `adr_25`, `ADR-2[5-9]`
- `eight previously approved`, `eight decisions`, `8 decisions`, `architectural decisions`
- Arabic equivalents: `ثماني قرار`, `ثمانية قرار`, `قرارات معمارية`, `قرارات معتمدة`
- Entire repo excluding `node_modules`/`.git`, plus `.opencode/`, `docs/`, `README.md`, `AGENTS.md`, `Ai/`, and `session-ses_e15c.md`

**No record exists.** The only “eight” references in the docs are unrelated (notification categories, dashboard cards, settings sections). The SAD register ends at ADR-24. The MVP plan records D-1…D-10 only, none about tenant-context overrides.

**Therefore I cannot certify any of the eight as “previously approved.”** Below is the eight-decision set reconstructed from ISSUE-003 + SAD + the security invariants, verified against current code. If your approved list differs, please provide it — the verification must be repeated.

### 5.2 Reconstructed eight decisions and code verification

| # | Candidate decision | Source basis | Code status | Evidence |
|---|---|---|---|---|
| D1 | A request transaction’s tenant comes only from the authenticated context; any different `TxOptions.tenantId` is rejected. | ISSUE-003 `:182-183`; FR-OWN-002; SAD §9.3 | ❌ **Not implemented** | `tenant-database.ts:165`; no comparison |
| D2 | A request transaction’s actor (`userId`) comes only from context; a different value is rejected to preserve audit attribution. | ISSUE-003 `:822-823`; SAD §14.5 | ❌ **Not implemented** | `:166`; `0005_audit.sql:105-107` |
| D3 | A request transaction’s `correlationId` is bound to the request; a different value is rejected. | ISSUE-003 `:822` | ❌ **Not implemented** | `:167`, `:178` |
| D4 | A background transaction may name a tenant only with a task identity, source, and an authorization check. | ISSUE-003 `:184-185`; SAD §9.3 item 5 | ❌ **Not implemented** | `:152-160`; no authorizer, no job model |
| D5 | Administrative cross-tenant access is an explicit, separately protected and audited path, not a normal override. | ISSUE-003 `:185-186` | ❌ **Not defined or implemented** | No admin path in code or SAD |
| D6 | Fail closed: no request context does not silently synthesize a trusted worker; explicit `null` does not implicitly inherit. | ISSUE-003 `:832`; security invariant | ❌ **Not implemented** | `:152-160`; `??` at `:165` |
| D7 | Existing invariants are preserved: nested transactions forbidden, transaction-local `set_config`, P-05, timeouts, no raw client. | SAD §9.3/§10.2; K-04 | ✅ **Implemented and tested** | `:162`, `:176-185`, `:203-211`; `k04:107-169` |
| D8 | Scope is kernel + callers + consumer; no DB schema change; ISSUE-004 remains separate; RLS must not be claimed as a defence against GUC retargeting. | ISSUE-003; ISSUE-004; SAD §9.2/§9.3 | ⚠️ **Partially acknowledged; not enforced** | `consumer.ts:471`; `tenant-database.ts:78-93`; `issues.md:198-211` |

**Status of D7:** implemented, but two existing leak tests are weak:
- `k04:63-81` calls `withTenantTx({ tenantId: null })`, which sets the GUC to `''` **inside the new transaction** before asserting, so it cannot prove the prior value was cleared.
- `k04:215-228` opens a **new** client, not the pooled backend, so it cannot observe a session-level leak on the reused connection.

---

## 6. Architectural contradictions / tensions

1. **Worker authorization has no model.**
   - SAD §9.3 item 4 (`SAD:465`) says the consumer sets context from the event tenant; it does not require an authorization step.
   - ISSUE-003 (`:184-185`) demands task identity, source, and authorization verification.
   - There is no job table, worker role, per-tenant ACL, or `kernel.job_due` implementation. The only related artifact is `db/schemas-contract/kernel.job_due.v1.json` (contract only).
   - Current worker paths do not use `withTenantTx`: consumer (`consumer.ts:471`), audit chainer (`audit-chain.service.ts:81-88`), relay (tenantless, `relay-loop.service.ts:60-64`).
   - **A literal “authorized/unauthorized worker” test is not testable end-to-end without inventing a new authorization model.** That is new design, not implementation detail.

2. **Administrative cross-tenant path conflicts with the RLS model.**
   - SAD §9.3 (`:452-453`, `:462`) is single-tenant per transaction; item 5 (`:466`) says cross-tenant work is `kernel.job_due` per (task, tenant), processed in that tenant’s context.
   - A single transaction spanning multiple tenants is not representable without `BYPASSRLS` (forbidden, SAD §9.2 `:445`) or a multi-valued GUC.
   - **Proposed interpretation:** “administrative” means an explicitly authorized, audited **per-tenant** transaction (loop over tenants), not a multi-tenant transaction. Needs owner confirmation.

3. **“All transactions go through `withTenantTx`” is false in the current tree.**
   - `Phase0_Kernel_TDD_Plan.md:158` asserts no code path reaches the DB without `withTenantTx`.
   - Counterexamples: `consumer.ts:465-476`, `audit-chain.service.ts:80-88`, `tools/db/test-db.ts:148-155`, and several RLS tests using `set_config` directly.
   - A remediation ADR must either route these paths through a validated helper or record explicit, tested exemptions.

4. **`TxProfile` is not a security boundary.**
   - It currently switches only timeouts (`:46`, `:54-65`, `:168`).
   - Using `profile: 'background'` as an authorization signal would be unsafe because the caller supplies it. The intent must be explicit and validated.

5. **The module facade contract still accepts a tenant ID.**
   - `SampleDeps.withTx(tenantId, fn)` (`items.ts:23-27`) lets a module name a tenant.
   - If the kernel enforces equality with the context, this is safe but misleading. If the facade becomes context-only, it is a cross-module contract change affecting the controller, demo, tests, and generator.

6. **ISSUE-003 vs ISSUE-004.**
   - Fixing the override does not fix the GUC trust model. `Executor.query()` still permits `set_config('app.tenant_id', B)` mid-transaction (`tenant-database.ts:78-93`); any app role can retarget the GUC.
   - RLS enforces “the transaction sees the tenant it claims,” not “the transaction may only claim its authenticated tenant.” Do not claim ISSUE-003 closes ISSUE-004 or that RLS prevents the override.

7. **README exit criterion is stronger than the evidence.**
   - README lists an HTTP AC-039 route exit criterion, but the existing test exercises the module with a client-side `inTenantTx` helper (`k05-ac039:53-57`), not the Nest controller/guard. This is adjacent, not ISSUE-003, but it affects any “Phase 0 exit” claim.

8. **Enforcement gap.**
   - `.dependency-cruiser.cjs:11` still permits `libs/modules/*/src/index.ts`, so the public-facade-only rule is not fully enforced.
   - No executable rule forbids `set_config('app.tenant_id'` outside the kernel or explicit tenant selection in API code. Prompt rules alone cannot prevent regression.

---

## 7. Proposed public API changes

### 7.1 Recommended shape — explicit transaction intent

Keep `withTenantTx` as the single kernel entry point, but make the tenant source explicit and fail-closed. `profile` remains a timeout concept only.

```ts
// libs/kernel/src/db/tenant-database.ts

export type TxIntent = 'request' | 'background' | 'administrative';

export interface BackgroundTaskIdentity {
  readonly jobId: string;        // kernel.job_due / task identity
  readonly task: string;         // task type
  readonly source: string;       // relay | consumer | scheduler | audit-chainer
  readonly principalId: string;  // audited system actor
}

export interface AdministrativeContext {
  readonly actorId: string;      // privileged principal
  readonly reason: string;
  readonly ticketRef?: string;
}

export interface TxOptions {
  /** Defaults to 'request' when a context is bound; required otherwise. */
  intent?: TxIntent;

  /** Request: optional assertion; background/admin: selector. */
  tenantId?: string | null;

  /** Request: optional assertion; background: system actor. */
  userId?: string | null;

  /** Request: optional assertion. */
  correlationId?: string | null;

  /** Required for intent='background'. */
  task?: BackgroundTaskIdentity;

  /** Required for intent='administrative'. */
  admin?: AdministrativeContext;

  /** Timeouts only — never an authorization selector. */
  profile?: TxProfile;

  /** Test hook: fake clock. */
  now?: () => Date;
}

export interface WorkerAuthorizer {
  authorize(input: {
    task: BackgroundTaskIdentity;
    tenantId: string;
  }): boolean | Promise<boolean>;
}

export interface TenantDatabaseOptions {
  /** Default: deny-all. */
  workerAuthorizer?: WorkerAuthorizer;
  /** Required only if administrative intent is enabled. */
  administrativeAuthorizer?: WorkerAuthorizer;
}
```

**Runtime rules:**

1. **Context bound + `intent` omitted or `'request'`:**
   - `tenantId` / `userId` / `correlationId` may be omitted or **must equal** the context values.
   - Any mismatch → `TenantContextMismatch` (403) **before** `pool.connect()`.
   - `tenantId: null` is a mismatch if the context has a tenant — it does not inherit.
   - Missing `ctx.tenant_id` for a request transaction → fail closed (`ContextMissingError` or `TenantRequired`), not a synthetic worker.
2. **Context bound + `intent: 'background'` or `'administrative'`:** reject with `TxIntentNotAllowed` (403). An HTTP request must never take the worker/admin path.
3. **No context + `intent: 'request'` or omitted:** reject with `ContextMissingError`. **Remove the synthetic trusted fallback.**
4. **No context + `intent: 'background'`:**
   - `tenantId` and `task` required.
   - `workerAuthorizer.authorize({ task, tenantId })` must return true.
   - Build a synthetic context with `client: 'worker'`, `tenant_id`, `user_id = task.principalId`, and job metadata (or keep job metadata in the transaction scope for audit).
5. **No context + `intent: 'administrative'`:**
   - `tenantId`, `admin.actorId`, `admin.reason` required.
   - `administrativeAuthorizer` must allow.
   - Write an audit entry in a separate transaction or a dedicated audit path; **one tenant per transaction**.
6. **All paths preserve:** nested guard first, transaction-local `set_config(..., true)`, timeouts, P-05, Executor-only surface, connection release in `finally`.

**New error types** (add to `libs/shared/src/errors.ts` + `libs/shared/src/i18n.ts`):

```ts
TenantContextMismatch      // code: TENANT_CONTEXT_MISMATCH, 403
                           // details: { field, contextValue, requestedValue }

TxIntentNotAllowed         // code: TX_INTENT_NOT_ALLOWED, 403

WorkerTenantUnauthorized   // code: WORKER_TENANT_UNAUTHORIZED, 403
                           // details: { tenantId, task, reason }

WorkerIdentityMissing      // code: WORKER_IDENTITY_MISSING, 403/500
```

### 7.2 Alternative shapes (for the ADR)

| Option | Description | Trade-off |
|---|---|---|
| **A. Discriminated `TxOptions`** (recommended) | One method, explicit `intent`, injected authorizers | Smallest API surface; requires caller updates; default request mode preserves most call sites |
| **B. Separate methods** | `withRequestTx(fn)`, `withBackgroundTx({ tenantId, task }, fn)`, `withAdministrativeTx(...)` | Clearest call sites; larger kernel surface; generator/template churn |
| **C. Capability tokens** | Opaque `TenantScope` minted only by trusted layers; a bare UUID cannot be passed | Strongest against misuse; largest change; new kernel exports |

**Do not overload `profile`** as the security selector. That would contradict its current definition and SAD §10.3.

### 7.3 Public contract / caller changes

| File | Proposed change |
|---|---|
| `apps/api/src/app.module.ts:57-61` | `withTx` should not select a tenant; use context-only or equality assertion |
| `apps/api/src/idempotency/idempotency.adapter.ts:68-70` | Stop passing `userId`; rely on context, or assert equality |
| `libs/modules/sample/src/items.ts:23-27` | Decide: keep `withTx(tenantId, fn)` as an assertion, or change to `withTx(fn)` context-only; update `sample.public.ts`, controller, tests, demo |
| `tools/db/test-db.ts:131-166` | Mirror the new semantics, or clearly mark as a legacy helper and stop using it for ISSUE-003 tests |
| `tools/generators/module/generate.ts:383,644-652,1577` | Update in the same release; otherwise every generated module reintroduces the defect |
| `tools/demo/phase0.ts` | Use `intent: 'background'` with a test authorizer, or bind a context |
| `libs/platform/messaging/src/consumer.ts:471-472` | Route through the validated helper, or document an explicit exemption with a guard |
| `apps/worker/src/runtime/audit-chain.service.ts` | Document as a legitimate per-tenant raw-pool exemption; add a test |
| `apps/worker/src/runtime/relay-loop.service.ts` | Document as a legitimate tenantless/global exemption |

**Backward-compatible default:** If a context is bound and `intent` is omitted, treat it as `request` and allow **equal** explicit values. This keeps `app.module.ts`, `idempotency.adapter.ts`, and the sample facade working without a flag day while closing the mismatch exploit. A stricter “request may never name a tenant” rule is cleaner but breaks the facade contract and requires a broader change.

---

## 8. Exact integration test specifications

**Recommended new file:** `tests/integration/k04-tenant-context.int.spec.ts`  
Keep `k04-transactions.int.spec.ts` intact as the regression baseline.

**Required setup:**
- Real PostgreSQL, `createTestDatabase('ucs_k04_tenant')`, `app_sample` pool with `max: 1`.
- `ContextStore` bound via `buildContext` for request cases.
- `TENANT_A`, `TENANT_B`, `USER_A`, `USER_B`, `CORRELATION_A` from `tools/db/test-db.ts`.
- `migrator` only for audit-row inspection; never for application-isolation assertions.
- Use the real `TenantDatabase`, **not** `inTenantTx` (the helper does not enforce mismatch checks and would give false confidence).

### 8.1 Test matrix

| ID | Scenario | Setup / action | Exact expected observable | Catches | Status |
|---|---|---|---|---|---|
| **K04-T10** | Context A + `{ tenantId: B }` | `store.run(ctxA, () => db.withTenantTx({ tenantId: B }, spy))` | Rejects `TenantContextMismatch`, `code='TENANT_CONTEXT_MISMATCH'`, 403, `details.field='tenant_id'`, `contextValue=A`, `requestedValue=B`; `spy` never called; no B rows; follow-up A tx works; `stats().waiting===0` | Core ISSUE-003 override | **RED** (current code opens B) |
| **K04-T11** | Context A + `{ tenantId: A }` | Same with equal tenant | Succeeds; inside tx `app.tenant_id=A`; `spy` called once; A row visible, B not | Backward compatibility / over-strict fix | **GREEN** |
| **K04-T12** | Context A/U1 + `{ userId: U2 }` | `withTenantTx({ tenantId: A, userId: U2 }, spy)` | Rejects `TenantContextMismatch`, `details.field='user_id'`, `contextValue=U1`, `requestedValue=U2`; `spy` not called; no audit row attributed to U2 | Actor impersonation | **RED** |
| **K04-T13** | Context A/C1 + `{ correlationId: C2 }` | `withTenantTx({ correlationId: C2 }, spy)` | Rejects `TenantContextMismatch`, `details.field='correlation_id'`; `spy` not called | Trace/audit correlation spoofing | **RED** |
| **K04-T14** | Context A + `{ tenantId: null }` | `withTenantTx({ tenantId: null }, spy)` | Rejects, or explicitly runs as A **only if** the approved semantics say null inherits; assertion must pin one behavior; `spy` not called on reject | The `??` null trap | **RED/decision** |
| **K04-T15** | Context A + `{ intent: 'background', tenantId: B, task }` | Bound request context; background intent | Rejects `TxIntentNotAllowed`; `spy` not called | HTTP must not use worker path | **RED** |
| **K04-T16** | No context + `{ tenantId: B }` | `db.withTenantTx({ tenantId: B }, spy)` | Rejects `ContextMissingError` or `WorkerIdentityMissing`; `spy` not called; no borrowed/leaked connection; `transactionDepth()===0` | Fail-closed default; removes synthetic trust | **RED** |
| **K04-T17** | No context + `{ intent: 'background', tenantId: B, task }` with authorizer allow | Inject `workerAuthorizer.authorize => true`; assert GUC and synthetic context | Succeeds; `app.tenant_id=B`, `app.user_id=task.principalId`; `store.get().client==='worker'`, `tenant_id=B`; authorizer called once with `{task, tenantId:B}`; B row visible, A not; `store.tryGet()===undefined` after return | Authorized worker path | **BLOCKED** (needs authorizer seam) |
| **K04-T18** | No context + background with authorizer deny | Inject `authorize => false` | Rejects `WorkerTenantUnauthorized`, `reason='tenant_not_granted'`; `spy` not called; no B rows; no leak | Unauthorized worker | **BLOCKED** (needs seam) |
| **K04-T19** | No context + background missing `task` | `{ intent: 'background', tenantId: B }` | Rejects `WorkerIdentityMissing`; `spy` not called | Missing identity | **RED** |
| **K04-T20a** | Nested same-tenant | Context A; outer A; inner A | Rejects `NestedTransaction`; inner spy not called; depth returns to 0; follow-up tx works | Nested regression | **GREEN** |
| **K04-T20b** | Nested cross-tenant | Context A; outer A; inner B | Rejects `NestedTransaction` (nesting check must precede override check); no B GUC; depth 0 | Precedence / nested bypass | **GREEN** |
| **K04-T21a** | P-05 inside/outside tx | Authorized tx; call `assertOutsideTransaction` inside then outside | Inside throws `TxBoundaryViolation`; outside does not | P-05 regression | **GREEN** |
| **K04-T21b** | Rejection does not corrupt tx state | Denied A→B; then inspect depth and run valid A tx | `transactionDepth()===0`; `assertOutsideTransaction` does not throw; valid tx succeeds | Early-throw bug after `enterTransaction()` | **RED** |
| **K04-T22** | PgBouncer transaction-local leak proof | Requires injectable pool/client seam; after success A, denied B, and background B, inspect the **same pooled backend** for `app.tenant_id`, `app.user_id`, `app.correlation_id`, `statement_timeout` | All app GUCs empty/unchanged; session `statement_timeout` unchanged; no session-level `SET` | Weak existing K04-T02/T09 | **BLOCKED** (needs pool seam) |
| **K04-T23** | Admin cross-tenant path (if approved) | Define admin actor, grant, reason, target tenant | Authorized: succeeds, GUC B, audit row records actor, target, reason; unauthorized: rejects, no rows/GUC/leak | Admin path becoming a bare override | **BLOCKED** (no admin model) |
| **K04-T24** | Consumer event tenant integration | Register a consumer for B; event tenant B; inspect handler effects and inbox | Handler applies once under B; wrong/unauthorized tenant rejects; no cross-tenant effect | Consumer bypass | **BLOCKED** (consumer integration decision) |
| **K04-T25** | API idempotency adapter compatibility | Context A/U; real adapter; insert item twice | First succeeds with GUC A/U; second is duplicate/replay; no `TenantContextMismatch`; one row | Over-strict fix breaks adapter | **GREEN** |

### 8.2 Notes on test quality

- **Do not assert only `toThrow()`.** Assert the exact error class, `code`, and `httpStatus`, plus that the callback was never invoked.
- **Do not use `inTenantTx`** for the negative cases: it sets `opts.tenantId` directly and would make the override succeed, producing a false green.
- **Do not use `skip`** for blocked worker/admin/consumer cases. Record them as BLOCKED with the missing contract.
- **`stats().total===0` is not required**; an implementation may borrow, validate, and release. Assert `waiting===0`, `idle===total`, and a successful follow-up transaction.
- **The existing K04-T02/T09 leak tests are weak** for the reasons in §3.5. Add the same-backend observation seam if PgBouncer guarantees are claimed.

### 8.3 Commands (to run after PostgreSQL is available)

```bash
# Confirm prerequisites; do not reset/drop shared DBs
pg_isready -h 127.0.0.1 -p 5432

# Targeted new suite
./node_modules/.bin/vitest run --project integration tests/integration/k04-tenant-context.int.spec.ts

# Existing K-04 regression
./node_modules/.bin/vitest run --project integration tests/integration/k04-transactions.int.spec.ts

# Full integration / full suite
npm run test:integration
npm test

# Static gates
npm run typecheck
npm run check:boundaries
npm run check:rls
npm run check:traceability
```

**Current environment result:** `pg_isready` → `no response` (exit 2). All DB-backed tests are **NOT RUN / BLOCKED**. No pass/fail is claimed.

---

## 9. Implementation sequence

### Phase 0 — Owner decisions (blocking)

Resolve and record:

1. The actual eight approved decisions (or approve the reconstructed set in §5).
2. Worker authorization source: DB role + event provenance/per-(task,tenant) job identity, or a new authority model?
3. Administrative cross-tenant semantics: per-tenant audited loop, or a genuine multi-tenant transaction (the latter conflicts with RLS)?
4. Scope of `userId` / `correlationId` overrides: also forbidden, or only tenant?
5. `tenantId: null` semantics: reject in request context, or explicit “no tenant”?
6. Exact error codes/types and whether denied overrides are audited.
7. Backward-compatibility strategy: equality assertions first, or a clean breaking change?
8. Whether relay / audit chainer / consumer remain documented exemptions to “all transactions via `withTenantTx`”.

**Stop condition:** no code changes until 1–3 are decided. Do not invent a worker authorization table or an admin path.

### Phase 1 — ADR-25 (proposed)

Add ADR-25 to `docs/SAD Document/HLD/SAD_v2-1.md` §25 (status `[مقترح]`), covering:

- The three transaction intents and that `profile` remains timeout-only.
- Tenant/actor/correlation source per intent; fail-closed rules; removal of synthetic request fallback.
- Worker authorization decision and its source.
- Admin cross-tenant = per-tenant audited transactions (if confirmed).
- Explicit exemptions: relay, audit chainer, consumer, test harness.
- Audit attribution rules.
- Compatibility/rollout statement; new SAD-OI if needed (likely SAD-OI-18).

### Phase 2 — Red tests

Add `tests/integration/k04-tenant-context.int.spec.ts` with K04-T10…T21. Run against current code and confirm the intended failures (mismatch, user override, null, no-context, tx state). Do not weaken existing tests.

### Phase 3 — Kernel implementation

Files: `libs/kernel/src/db/tenant-database.ts`, `libs/shared/src/errors.ts`, `libs/shared/src/i18n.ts`, `libs/kernel/src/index.ts`.

- Add intent/task/admin options and authorizer hook.
- Rewrite tenant/user/correlation selection; keep nested check first; validate before `pool.connect()`.
- Remove synthetic trusted fallback for request intent; build synthetic context only for authorized background mode.
- Preserve `set_config(..., true)`, timeouts, P-05, Executor-only surface, `finally` release.
- Add error types and message keys.
- Update unit tests if any.

### Phase 4 — Caller migration (one bounded change at a time)

Order to avoid broken intermediate states:

1. `apps/api/src/app.module.ts` and `idempotency.adapter.ts` — context-only or equality assertion.
2. `libs/modules/sample/src/items.ts` / `sample.public.ts` — decide facade shape; update `sample.controller.ts`.
3. `tools/db/test-db.ts` — mirror semantics or mark legacy.
4. `tools/generators/module/generate.ts` — update template; add a generator test asserting the generated module does not pass an unvalidated tenant.
5. `tools/demo/phase0.ts` — background intent + test authorizer.
6. `libs/platform/messaging/src/consumer.ts` — route through the helper or add a documented/guarded exemption.
7. `apps/worker/src/runtime/*` — document relay/audit-chain exemptions; add tests.

**Stop condition:** after each step, run `typecheck`, the targeted tests, and `check:boundaries`. Do not batch overlapping files in parallel.

### Phase 5 — Enforcement

- Add a CI/lint check forbidding direct `set_config('app.tenant_id'` outside the kernel helper (or an allowlist for documented exemptions).
- Add a check forbidding `withTenantTx({ tenantId` in `apps/api` (or require equality).
- Do **not** silently fix the `.dependency-cruiser.cjs` `index.ts` exception as part of ISSUE-003; that is ISSUE-012 and should be tracked separately.

### Phase 6 — Verification and documentation

- Run targeted tests, full integration, `npm test`, all gates with real PostgreSQL.
- Update `docs/traceability.json` K-04 (and K-09/K-10 if changed) with the new test names.
- Update `README.md` ISSUE-003 status only after observed green.
- Request Security Engineer review and independent Code Reviewer review of the diff.
- Update ADR-25 from proposed to accepted only on owner approval.
- Context Impact Assessment: likely no context-file change unless the repository map/known-gaps list changes.

---

## 10. Risks and backward-compatibility implications

| Risk | Severity | Impact | Mitigation |
|---|---|---|---|
| **Breaking `TxOptions` change** | High | Every caller passing `{ tenantId }` may fail to compile/run | Default to request intent when a context exists; allow equal explicit values first; deprecate the old shape |
| **Existing tests/demo break** | Medium | K-04 tests and demo call with no context + explicit tenant | Update them to background intent with a test authorizer; do not add a production bypass |
| **Generator reintroduces the defect** | High | Every future generated module copies the old `withTx(tenantId)` shape | Update `tools/generators/module/generate.ts` in the same release; add a generator test |
| **Consumer remains a bypass** | High | Kernel-only fix leaves `consumer.ts:471` able to set any tenant | Route through the helper or document an exemption with a guard and test |
| **Audit-chain/relay exemptions** | Medium | A blanket “all transactions via helper” rule would break legitimate raw-pool paths | Explicitly document and test the exemptions; do not weaken the kernel rule |
| **`null` semantics change** | Medium | `k04:73` and internal callers relying on inherit may break | Decide explicitly; add a test for both context-present and context-absent cases |
| **Over-strict `userId` rule** | Medium | `idempotency.adapter.ts` passes `ctx.user_id` explicitly | Allow equality, or remove the explicit pass in the adapter |
| **Error contract churn** | Low | New error types require i18n keys and client mapping | Use stable codes; add `errors.*` entries; test exact codes |
| **No DB schema change** | Low | No migration/backfill risk for the core fix | Keep it that way; a worker-authorization table is a separate decision/migration |
| **ISSUE-004 misclaim** | High | Stakeholders may believe RLS prevents GUC retargeting | State clearly in ADR/docs: RLS is not a boundary against arbitrary SQL by the app role; ISSUE-004 remains open |
| **Performance** | Low | Validation before `pool.connect()` is cheap; no change to pooling/timeouts | Validate first; keep transaction-local settings |
| **Audit of denied attempts** | Medium | If denied overrides are audited, the evidence must survive the rejection | Use a separate committed transaction, attributed to the caller’s tenant; otherwise do not claim it |

**Rollout:** API and worker are a single modular-monolith deployment unit per the MVP plan. No schema migration is expected for the core fix. If a worker-authorization model is introduced, it becomes migration `0008+` with role/grants/test-template impact and needs a separate approved scope.

**Rollback:** revert the release; no data migration to unwind if no new table is added. If a table is added, use expand/contract and a forward corrective migration; never edit applied migrations.

---

## 11. Decisions required from you before implementation

1. **Provide or confirm the eight approved decisions.** The repository has no record; I cannot verify them. A paste of the prior decision list is sufficient.
2. **Worker authorization:** should the first implementation use an injected `WorkerAuthorizer` (default deny) with no per-tenant job model, or wait for a real job/authorization model?
3. **Administrative path:** confirm “per-tenant audited loop” or defer the admin intent entirely.
4. **`userId` / `correlationId`:** are they in scope for rejection alongside `tenantId`?
5. **`tenantId: null`:** reject in request context, or treat as explicit “no tenant”?
6. **Backward compatibility:** approve the “equality assertion + default request intent” strategy, or require a clean context-only API?
7. **Consumer:** integrate it with the new helper now, or document and guard it as an exemption?
8. **ADR-25:** approve creating it in SAD §25; confirm ADR-25 is the correct next ID (it is currently free).

---

## 12. Sources inspected

- `AGENTS.md`
- `.opencode/context/source-map.md`, `.opencode/context/repository-map.md`, `.opencode/context/handoff-protocol.md`
- `docs/issues/phase0/issues.md` — ISSUE-003 and ISSUE-004 (both sections)
- `docs/SAD Document/HLD/SAD_v2-1.md` — §9.2, §9.3, §10.2/§10.3, §12.3, §14.5, §25 ADR register, SAD-OI list
- `docs/Implementation Plan/MVP_Implementation_Plan.md` — D-1…D-10, §4.1, Phase 0
- `docs/Implementation Plan/Phase0_Kernel_TDD_Plan.md` — K-03, K-04, K-09, K-10, coverage map
- `docs/BRD Document/BRD.md` — FR-OWN-002, FR-OWN-003, AC-039, NFR-SEC-002/008, §18
- `docs/traceability.json`
- `README.md`
- `libs/kernel/src/db/tenant-database.ts`
- `libs/kernel/src/context/request-context.ts`, `libs/kernel/src/context/authn.ts`, `libs/kernel/src/index.ts`
- `libs/shared/src/errors.ts`, `libs/shared/src/i18n.ts`
- `apps/api/src/app.module.ts`, `apps/api/src/sample/sample.controller.ts`, `apps/api/src/idempotency/idempotency.adapter.ts`, `apps/api/src/context/request-context.middleware.ts`, `apps/api/src/auth/authn.guard.ts`
- `apps/worker/src/runtime/audit-chain.service.ts`, `apps/worker/src/runtime/relay-loop.service.ts`, `apps/worker/src/runtime/consumer-registry.service.ts`
- `libs/platform/messaging/src/consumer.ts`
- `libs/modules/sample/src/items.ts`, `libs/modules/sample/src/sample.public.ts`
- `tools/db/test-db.ts`, `tools/demo/phase0.ts`, `tools/generators/module/generate.ts`, `tools/ci/traceability/required-ids.ts`
- `db/migrations/0005_audit.sql`, `db/migrations/0003_tenants.sql`, `db/migrations/0004_sample_schema.sql`, `db/migrations/cluster/0001_roles.sql`
- `tests/integration/k04-transactions.int.spec.ts`, `tests/integration/k05-ac039-cross-tenant.int.spec.ts`, `tests/integration/k05-rls.int.spec.ts`
- `Ai/UCS-Project-main/README.md` (copy/overlay; not authoritative)

---

## Final status

**Outcome:** Review complete; **no implementation performed**; **no files modified**.

**Traceability:** ISSUE-003 → FR-OWN-002 / AC-039 / NFR-SEC-008 / SAD §9.3 / K-04.

**Verification:** Static inspection PASS. Live PostgreSQL verification **BLOCKED** (`pg_isready` no response). No tests run.

**Review:** Parallel read-only specialist reviews completed (Requirements Analyst, Architect, Security Engineer, QA Engineer, Database Engineer). Their findings were independently spot-checked against the live files in §2–§8.

**Remaining gap:** The eight approved decisions and ADR-25 are absent from the repository. **Awaiting your confirmation and approval before proceeding.**

---

