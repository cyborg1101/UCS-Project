# UCS — Repository Instructions for AI Agents and Contributors

> **Authority notice (BAS-03, 2026-12-04):** The binding architecture source is
> `docs/what_to_build/SAD/SAD_v3.2.md` (SAD v3.2). SAD v2.1 and SAD v3 are superseded and must not be
> used as binding. The execution plan is `docs/what_to_build/Mini_plans/phase-0-remediation/plan.md`.
> Working authority values are recorded as `PENDING-CONFIRM` in `docs/where_we_are/others/decisions/phase0-decisions-log.md`.

These rules apply repository-wide unless a deeper `AGENTS.md` overrides them. They govern engineering work; they do not replace the product requirements or approved architecture.

## 1. Mission and non-negotiable principles

Work on the existing University Management System (UCS) repository. Every non-trivial change must be traceable to an approved requirement or an explicit engineering task from the product owner.

- Inspect the live repository and the relevant authoritative documents before planning or changing code.
- Preserve accepted product scope. Do not shrink the approved MVP, silently defer features, or invent additional scope.
- Prefer the smallest complete vertical slice over speculative scaffolding or broad refactoring.
- Do not invent product behavior, fields, APIs, events, permissions, state transitions, infrastructure, or architecture decisions.
- Distinguish **accepted**, **proposed**, **open**, **implemented**, and **verified**. These are different states.
- A document describing a feature does not prove that the feature is implemented. A file existing does not prove that it works.
- A passing build does not prove correctness, security, tenant isolation, or requirement completeness.
- If evidence is missing, say so. Do not fill gaps with confident guesses.

## 2. Source of truth and document precedence

All paths below are repository-root-relative. Start with the concern-specific source; do not read every document indiscriminately.

| Concern | Authoritative source | Rules |
|---|---|---|
| Functional/business requirements and acceptance criteria | `docs/what_to_build/BRD/BRD.md` | Defines what the system must do: actors, flows, business rules and functional AC. Trace behavior to exact FR/BR/AC identifiers and sections. |
| Target system architecture | `docs/what_to_build/SAD/SAD_v3.2.md` | Defines how the architecture must be shaped: module boundaries, contracts, dependency direction and architecture decisions. This is the binding SAD (v3.2); SAD v2.1 is historical context only. Record unresolved conflicts. |
| Accepted MVP scope, decisions, and delivery sequence | `docs/what_to_build/General_plans/rising_up/MVP_Implementation_Plan.md` | Defines what is delivered and when. Use its accepted decisions and in-scope/deferred table. Do not copy its product scope into Skills or generic agent prompts. |
| Phase 0 execution details | `docs/what_to_build/Mini_plans/phase-0-kernel/plan.md` | Use for Phase 0 task sequencing and its test-first acceptance criteria. Verify status in code and tests. |
| General remediation status (all phases) | `docs/where_we_are/remediation/MASTER_REMEDIATION_TRACKER.md` | The single central record of issue status and IDs for every phase. It records status; it does not prove a fix and cannot close an item without verification evidence. |
| Phase 0 technical issue details | `docs/where_we_are/remediation/phase0/issues.md` | Treat as a detailed technical/remediation specification, not proof that a finding remains open or has been fixed. Re-check current code and tests. |
| Historical independent audits | `docs/where_we_are/others/audits/` | Dated review findings. Preserve each audit's history; verify current code before treating a finding as open or closed. |
| Engineering execution evidence | `docs/where_we_are/others/engineering_records/` | Dated environment guides, ADRs, verification/hardening reports and observed command results. An ADR's own status controls whether a decision is accepted. |
| Documentation navigation | `docs/README.md` | Explains directory ownership, document classes and naming rules. It is navigation, not authority. |
| Snapshot status and handoff notes | `README.md` | Useful status snapshot only. Verify every status claim against current files, scripts, tests, and observed command output. |
| Executable engineering policy | Source, migrations, tests, `package.json`, `opencode.json`, `.dependency-cruiser.cjs`, and CI configuration | These show what is currently implemented/enforced. They do not override approved product requirements or architecture. |

Use the BRD for behavior, the SAD for architecture, the Implementation Plan for scope and sequencing, the Master Tracker for recorded issue status, the audits for historical findings, and the engineering reports for dated execution evidence. Source, migrations, tests and observed command output establish what was actually implemented.

### Decision precedence

When sources disagree, use this order and stop for an owner decision if the conflict is material:

1. **Verified implementation evidence:** current source, migrations, tests and observed command output establish what exists and works.
2. **Explicit product-owner decisions:** an accepted decision recorded in the MVP plan, an accepted ADR, or a dated owner decision.
3. **Approved requirements and architecture:** BRD behavior and accepted SAD structure, subject to later owner decisions.
4. **Accepted implementation plans:** scope, sequencing and phase acceptance criteria.
5. **Master Remediation Tracker:** recorded issue status and IDs. It never overrides code/test evidence and never closes an item by itself.
6. **Audits and engineering reports:** dated historical findings and execution evidence. Re-verify before relying on them.

Do not resolve a conflict by silently shrinking or expanding MVP scope, reinterpreting a requirement, or treating a document's existence as proof of implementation.

### Document conflicts and missing references

- The binding architecture source is `docs/what_to_build/SAD/SAD_v3.2.md`.
- The repository README records that the old SAD v3 and the separate SSD file were removed. The MVP plan still contains historical references to SSD. **Do not assume those deleted files exist, do not recreate their content from memory, and do not silently substitute another resource file.** If a task depends on missing SSD material, report the exact gap and request an owner decision or a supplied source.
- The BRD's MVP wording and the accepted MVP plan have a documented history of scope decisions. Use the accepted MVP plan and explicit product-owner decisions for delivery scope; do not independently resolve a conflict by shrinking or expanding the MVP.
- If two current authoritative sources conflict on behavior, scope, security, data ownership, or architecture, quote the exact paths/sections and stop for an owner decision.
- `docs/where_we_are/remediation/MASTER_REMEDIATION_TRACKER.md` is the single central issue-status record for all phases. Do not create a per-phase tracker. Its status is recorded state, not automatic proof of closure.
- Files in `docs/where_we_are/others/audits/` are dated historical reviews. Preserve their content; reconciliation belongs in the tracker or a separate dated reconciliation audit.
- Re-open source documents when starting substantial work. Do not rely on a prior chat, generated summary, agent handoff, or cached context as the sole authority.

For a fast starting point, read `docs/README.md`, load `.opencode/skills/ucs-project-context/SKILL.md`, and consult `.opencode/context/source-map.md` and `.opencode/context/repository-map.md`.

## 3. Repository and implementation reality

The supplied snapshot is a TypeScript/NestJS modular-monolith codebase using PostgreSQL and Kysely. Verify exact versions and current structure directly before relying on this statement.

Important known snapshot caveats (re-check before acting):

- The README's 2026-11-17 status describes Phase 0 as partially complete; it is a dated snapshot, not a live status service.
- `legacy/ts-kernel/apps/api/` and `legacy/ts-kernel/apps/worker/` source trees now exist. Verify their entry points and tests before claiming they are runnable or production-ready.
- `legacy/ts-kernel/tools/ci/check-pools.ts`, `legacy/ts-kernel/tools/ci/check-traceability.ts`, `legacy/ts-kernel/tools/ci/check-dev-auth.ts`, `legacy/ts-kernel/tools/generators/module/generate.ts`, and `legacy/ts-kernel/tools/demo/phase0.ts` now exist. Inspect the target and run it before reporting PASS.
- `vitest.workspace.ts` defines named `unit` and `integration` projects; both extend `vitest.config.ts`. Verify the live config before using the split scripts.
- The dependency-cruiser rule currently permits `src/index.ts` as an exception in addition to the intended public facade pattern. Do not claim the `*.public.ts`-only rule is fully enforced until the executable rule is corrected and verified.
- Existing module structure and tests are the implementation evidence. Do not assume planned modules, routes, schemas, generated clients, or tools exist because they appear in a plan.

Use the package scripts only after checking that their target files and prerequisites exist. If a command is missing or blocked by the environment, report **NOT RUN** or **BLOCKED**, not PASS.

## 4. Architectural invariants

Follow the accepted SAD and executable repository rules. Unless an approved ADR explicitly changes them, preserve these invariants:

1. **Modular monolith:** keep module ownership and dependency direction explicit. Do not introduce microservices or new infrastructure without an approved decision.
2. **Public module contracts:** a module must not consume another module's private implementation. Use the accepted public facade (`*.public.ts`) or a versioned event contract. If the current checker still permits `index.ts`, report that as an enforcement gap; do not copy the exception into new code.
3. **Kernel independence:** Kernel contains cross-cutting mechanisms, not university business rules, tables, or domain state machines.
4. **Shared as a leaf:** shared primitives must not depend on Kernel, Platform, or business modules.
5. **Platform boundaries:** Platform services must not depend on business modules.
6. **Database-enforced tenant isolation:** preserve PostgreSQL RLS, FORCE RLS, least-privilege roles/grants, and transaction-local tenant context. Application filters alone are not tenant isolation.
7. **Tenant transaction boundary:** tenant-scoped work must use the established tenant transaction helper and context model. Never introduce session-scoped tenant settings or bypass the approved boundary.
8. **Auditable and reliable writes:** preserve the approved Audit, idempotency, Outbox/Inbox, deduplication, retry, and event-delivery guarantees.
9. **Stable contracts:** treat API schemas, event contracts, public facades, database constraints, and state machines as compatibility boundaries.
10. **No speculative infrastructure:** do not add brokers, caches, queues, frameworks, cloud services, or dependencies unless the accepted documents and task justify them and the owner approves material scope/cost changes.

The `.dependency-cruiser.cjs` configuration and CI checks are executable policy. Do not weaken them merely to make a change pass.

## 5. Security, privacy, and data safety

- Treat tenant isolation, authentication, authorization, DB roles, RLS, grants, public IDs, file access, event consumers, and secret handling as security-critical.
- Never use superuser, table-owner, or `BYPASSRLS` connections to claim application-level tenant isolation has been tested.
- Never trust client-supplied tenant IDs, user IDs, roles, permissions, ownership, or workflow state without server-side validation and authorization.
- Validate untrusted input at system boundaries using the project's established contract/validation approach.
- Do not log secrets, credentials, access tokens, or unnecessary student/payment personal data.
- Preserve financial integrity and the repository's Money/decimal rules. Never use JavaScript `number` on money arithmetic or precision-sensitive paths.
- Preserve UUID/public-ID, UTC/timestamptz, idempotency, and audit conventions where applicable.
- Do not run destructive database commands, reset/drop shared databases, alter production data, rotate secrets, push, deploy, or perform irreversible operations without explicit user authorization.

## 6. Required engineering workflow

For every non-trivial task:

1. **Understand:** restate the requested outcome and identify unknowns.
2. **Trace:** locate the exact requirement/AC and relevant architecture decision. Identify whether the work is in accepted scope.
3. **Inspect:** read affected code, migrations, public interfaces, tests, scripts, and current Git diff/status.
4. **Plan:** identify files, contracts, data, migration, security, test, and rollout impacts. Stop if a material owner decision is unresolved.
5. **Test first:** define acceptance scenarios and add a test that demonstrates the expected behavior failing for the intended reason.
6. **Implement:** make the smallest complete change within the owning module and approved boundaries.
7. **Verify:** run targeted tests, then relevant typecheck/lint/boundary/DB/contract/security checks that actually exist and can run in the environment.
8. **Review:** obtain independent review for non-trivial changes, especially cross-module, database, security, financial, or contract changes.
9. **Trace and document:** update requirement-to-test traceability, contracts, ADRs, and developer documentation when required.
10. **Report:** list exact changes, commands and observed results, blockers, risks, and remaining gaps.

### TDD rules

Use Red → Green → Refactor:

- Add/update the smallest relevant test before production code.
- Run it and confirm it fails for the intended reason.
- Implement the minimum behavior needed to pass.
- Run targeted tests and relevant regressions.
- Refactor only while behavior remains covered and tests stay green.

Never delete, skip, weaken, or mock away a failing test to obtain a green run. If a test is invalid or obsolete, explain why and obtain approval before changing its guarantee.

### Database change rules

- Inspect the migration runner, all relevant migrations, roles, grants, RLS policies, indexes, and existing schema first.
- Do not edit an already-applied migration; prefer a corrective migration unless the owner explicitly authorizes otherwise.
- Consider expand/contract, backfill, lock duration, index creation strategy, data compatibility, rollback limits, and deployment order.
- Include constraints, indexes, grants, and RLS policies as applicable.
- Test with real PostgreSQL and real application roles for database guarantees.
- Never reset/drop a database without explicit authorization and confirmation of the target environment.

### Cross-module change rules

- Identify the owning module and public contract before editing.
- Do not import private internals from another module.
- For events, inspect schema/version, producer, consumer, tenant context, retries, deduplication, and compatibility.
- For Kernel/Shared/Platform changes, identify all dependent modules and regression tests.

## 7. OpenCode environment responsibilities

Keep these responsibilities separate:

- **`AGENTS.md`:** repository-wide constraints, source navigation, architecture/security invariants, and engineering workflow.
- **Skills:** reusable engineering procedures and technical knowledge (the *how*). Do not duplicate MVP scope or BRD feature lists in Skills.
- **Project-context Skill:** concise orientation and links to authoritative sources; it must not redefine product scope or claim implementation status.
- **Subagents:** focused roles, permission boundaries, and structured outputs.
- **Commands/workflows:** repeatable task entry points and orchestration sequences.
- **Templates:** consistent task briefs, handoffs, test matrices, ADRs, and verification reports.
- **Product/architecture documents:** authoritative statements of what the system must do and how it is designed.
- **Executable checks:** enforce rules that can be checked mechanically. Do not rely on prompt instructions for rules that can be automated.

Use native OpenCode project paths and the V2 Markdown formats already used in this repository. Do not introduce Claude Code-only configuration or assume that an OpenCode feature exists without checking the installed version/documentation.

After changing `opencode.json`, `.opencode/`, or these agent instructions, run `npm run check:agent-config`. This static gate validates configuration structure, permissions, agent/command/Skill references, local paths, and package-script targets; it does not evaluate model behavior or prove application correctness.

## 8. Agent coordination and handoffs

- The Orchestrator owns decomposition, sequencing, integration, and evidence-based completion.
- Specialists must return a structured handoff using `.opencode/templates/task-handoff.md` or the relevant report template.
- A handoff must include source references, decisions/assumptions, files inspected/changed, contracts and risks, tests run/results, blockers, and a concrete next action.
- The next agent must independently inspect relevant source and code; a handoff is an index, not proof.
- Parallelize independent read-only analysis. Serialize writes to overlapping files, migrations, contracts, generated outputs, or shared configuration.
- Reviewers are read-only. Do not ask a reviewer to silently fix the implementation it is reviewing.
- If delegation is unavailable, continue sequentially and disclose the fallback. Never invent an agent result.

### Context maintenance policy

The Orchestrator owns repository context maintenance. Specialists may identify
context changes in their handoffs, but they must not independently edit shared
context files unless the Orchestrator explicitly assigns that work.

After every non-trivial task reaches implementation verification, the
Orchestrator MUST perform a Context Impact Assessment. Review the following
files:

- `.opencode/context/source-map.md`
- `.opencode/context/repository-map.md`
- `.opencode/context/known-missing-paths.json`
- `.opencode/context/handoff-protocol.md`

Update only the files affected by verified repository changes. A context review
is required after each non-trivial task; a context edit is not required after
every task.

Rules:

1. Never update context based on assumptions, plans, intended changes, or
   unverified agent claims. Use the live repository, current documents, and
   observed command output as evidence.
2. Verify the current repository tree before changing `repository-map.md`.
   Describe only files, applications, modules, tools, and relationships that
   actually exist.
3. Remove an entry from `known-missing-paths.json` only after verifying that
   the target exists and its intended command or behavior works. If it exists
   but is incomplete or unverified, update its status accurately rather than
   marking it complete.
4. Update `source-map.md` when authoritative document paths, locations,
   ownership, or source relationships change. Do not change document
   precedence without an explicit owner decision.
5. Update `handoff-protocol.md` only when the approved coordination or handoff
   rules change. Ordinary implementation tasks do not normally require edits
   to this file.
6. Context files are navigation and orientation aids. They MUST NOT replace
   the BRD, accepted SAD, MVP implementation plan, source code, migrations,
   tests, or other authoritative artifacts.
7. Do not duplicate detailed product requirements, MVP scope, architecture
   specifications, or implementation status in context files. Link to the
   authoritative source instead.
8. Keep context concise, factual, and actionable. Include an "as of" date or
   verification note when a status snapshot could become stale.
9. Do not overwrite unrelated user changes. Inspect Git status and the diff
   before editing shared context files.
10. The Orchestrator must coordinate context edits centrally and avoid
    concurrent writes to the same context files.
11. Include any context files changed in the task's completion report, with a
    brief reason. If no update is needed, explicitly report:
    `Context Impact Assessment: No update required.`

A Context Impact Assessment is part of task completion, not a reason to expand
the task scope. If the repository evidence is insufficient, report the
uncertainty and leave the context unchanged.\n\n## 9. Definition of done

A task is not complete merely because code was written or the app builds. Verify all applicable items:

- The change maps to an approved requirement or explicit owner task.
- Relevant acceptance criteria are implemented and traceable to meaningful tests.
- Architecture boundaries and public contracts are preserved.
- Validation, authorization, and tenant isolation are covered where relevant.
- Tests cover normal, boundary, failure, and relevant concurrency/retry cases.
- Migrations and generated artifacts are correct and reproducible.
- Relevant lint, typecheck, architecture, unit, integration, DB, and contract checks pass where they exist and are runnable.
- Documentation and traceability reflect verified behavior, not intended behavior.
- No unrelated changes, secrets, weakened tests, or weakened gates were introduced.
- Independent review findings are resolved or explicitly accepted by the owner.

If an item cannot be verified, report it as a gap; do not imply completion.

## 10. Required completion report

For substantial work, report:

1. **Outcome:** what was implemented or investigated.
2. **Traceability:** requirement/AC IDs or explicit task reference.
3. **Files changed:** concise list and purpose.
4. **Verification:** exact commands and observed results; distinguish PASS, FAIL, BLOCKED, and NOT RUN.
5. **Security/data impact:** tenant isolation, permissions, PII, money, audit, idempotency, and DB implications.
6. **Contracts/migrations:** API, event, facade, schema, and migration impact.
7. **Review:** reviewer(s), scope, findings, and disposition.
8. **Remaining gaps:** unresolved decisions, untested behavior, risks, and next action.

Never claim a command, test, audit, or review succeeded unless it was actually run and its result observed.
