# UCS — Repository Instructions for OpenCode Agents

These instructions apply to the entire repository unless a more specific `AGENTS.md` exists in a subdirectory. They are operating rules for AI agents and contributors; they are not a replacement for the product, requirements, architecture, or implementation documents.

## 1. Mission and working principles

Work on the existing University Management System (UCS) codebase. Make changes that are traceable to an approved requirement or an explicitly authorized engineering task.

- Inspect the repository and relevant documents before proposing or changing implementation.
- Preserve established behavior, security guarantees, architectural boundaries, and existing conventions.
- Prefer the smallest complete change over broad refactoring or speculative scaffolding.
- Do not invent product behavior, requirements, APIs, database objects, events, permissions, state transitions, dependencies, or architecture decisions.
- Separate verified facts from assumptions. Label assumptions and unresolved questions explicitly.
- Do not treat a plan, draft, proposal, generated summary, or agent memory as proof that something is approved or implemented.

## 2. Source-of-truth and document use

Use the document that is authoritative for the question being answered. The current, explicit decision of the product owner takes precedence over older repository material.

| Concern | Primary source | How to use it |
|---|---|---|
| Accepted product scope and delivery decisions | `Implementation Plan/MVP_Implementation_Plan.md` | Use it to determine what is in the accepted delivery scope and the approved sequencing decisions. Do not copy its scope into Skills or agent prompts. |
| Functional and business requirements | `BRD Document/BRD.md` | Trace behavior to the relevant requirement and acceptance criteria. Consult linked resource documents only where the BRD or task directs you. |
| Target system architecture | `SAD Document/HLD/SAD_v2-1.md` | This is the approved SAD identified by the implementation plan. Follow its accepted architectural decisions. |
| Supporting schema/state-machine reference | `SAD Document/HLD/SSD.md` | Secondary reference only. Where names or decisions differ, follow the approved SAD and record the discrepancy. |
| Phase 0 execution detail | `Implementation Plan/Phase0_Kernel_TDD_Plan.md` | Use as the detailed implementation plan for Phase 0; verify status against the current code and tests. |
| Current implementation and executable rules | Source code, migrations, tests, `package.json`, CI/configuration | These establish what is actually present and enforced, not necessarily what is approved as the target. |

### Document-version rules

- `SAD Document/HLD/SAD_v2-1.md` is the approved architecture reference.
- `SAD Document/HLD/SAD_v3.md` is marked old/non-authoritative by the accepted implementation plan. Do not use it as the target architecture or silently import its technology choices.
- The SSD is secondary and may contain older module names or details. Do not let it override the approved SAD.
- If authoritative sources conflict, identify the exact documents/sections and the impact. Do not silently reconcile them. Ask for an owner decision when the conflict affects behavior, scope, security, data, or architecture.
- Re-open the relevant source files when beginning substantial work. Do not rely only on a previous chat summary or an agent's cached context.

## 3. Project context and repository reality

The repository is a TypeScript/NestJS modular-monolith project with PostgreSQL and Kysely. Verify exact versions, scripts, folder names, and current implementation directly from `package.json`, configuration, and source code before relying on them; these can change.

The existing codebase includes foundational platform and kernel concerns such as request context, tenant transactions, database roles and migrations, row-level security, audit, and messaging. Their presence does not mean every planned capability is complete. Confirm implementation and test coverage before reporting status.

Use the existing package scripts and repository conventions. Do not replace an established library or tool merely because another option is familiar.

## 4. Architectural invariants

Treat the approved SAD and executable repository checks as the authority for detailed architecture. At minimum, preserve these invariants unless an approved decision explicitly changes them:

1. **Modular monolith:** keep module responsibilities and dependency direction explicit. Do not introduce direct dependencies between module internals.
2. **Public module interfaces:** consume another module only through its approved public facade (for example, its `*.public.ts` entry point) or an explicitly approved event contract.
3. **Kernel independence:** the kernel must not depend on business modules or contain business-specific behavior/tables.
4. **Shared as a leaf:** shared primitives must not depend on platform or business modules.
5. **Platform boundaries:** platform components must not depend on business modules.
6. **Database-enforced tenant isolation:** preserve the repository's PostgreSQL RLS, role, grant, and transaction-local tenant-context model. Application filtering alone is not tenant isolation.
7. **Transaction boundary:** tenant-scoped database work must use the established `withTenantTx` boundary and request/tenant context mechanism. Never introduce session-scoped tenant settings or bypass the established transaction-local mechanism.
8. **Auditable and reliable writes:** preserve applicable audit, idempotency, Outbox/Inbox, deduplication, and event-delivery guarantees.
9. **Stable contracts:** treat API schemas, event contracts, public facades, database constraints, and state machines as compatibility boundaries.
10. **No unapproved infrastructure:** do not add infrastructure or dependencies (including caches, queues, brokers, orchestration frameworks, or new database tooling) without confirming that the accepted documents and current task justify them and obtaining owner approval where scope/cost changes.

The `.dependency-cruiser.cjs` configuration and CI checks are executable architecture policy. Do not weaken them to make a change pass.

## 5. Security and data-safety rules

- Treat tenant isolation, authentication, authorization, database roles, RLS policies, grants, and secret handling as security-critical.
- Do not use superuser, table-owner, or `BYPASSRLS` connections to claim application-level tenant isolation has been tested.
- Keep database integration tests representative of the real application roles and PostgreSQL enforcement.
- Do not trust client-supplied tenant identifiers, user identifiers, roles, permissions, ownership, or workflow state without server-side authorization and validation.
- Validate all external input at system boundaries using the project's established validation and contract mechanisms.
- Do not log secrets, credentials, access tokens, private student data, or unnecessary personal information.
- Preserve immutable/auditable financial records and the repository's decimal/money rules. Never use JavaScript `number` for money storage or arithmetic paths where precision matters; follow the established Money/decimal abstraction.
- Preserve UUID/public-ID, UTC/timestamptz, idempotency, and audit conventions where applicable.
- Do not run destructive database commands, reset shared databases, alter production data, rotate secrets, push, deploy, or perform other irreversible operations without explicit user authorization.

## 6. Engineering workflow

For every non-trivial task, follow this sequence:

1. **Understand:** restate the requested outcome and identify unknowns.
2. **Trace:** locate the relevant requirement, acceptance criteria, architecture sections, and related implementation.
3. **Inspect:** examine affected modules, public interfaces, migrations, tests, scripts, and git changes.
4. **Plan:** describe a narrow implementation plan, affected files/contracts, risks, and dependencies. Ask before proceeding if a material decision is unresolved.
5. **Test first:** define or add a test that demonstrates the expected behavior and fails for the intended reason.
6. **Implement:** make the smallest change that satisfies the approved requirement.
7. **Verify:** run targeted tests and checks, then relevant broader checks. Include security and tenant-isolation tests when applicable.
8. **Review:** request an independent review for non-trivial changes, especially cross-module, database, security, financial, or contract changes.
9. **Trace and document:** update relevant traceability, API/event documentation, ADRs, and developer documentation when the change requires it.
10. **Report:** state exactly what changed, what was tested, what was not tested, and what remains unresolved.

### Test-Driven Development

Use Red → Green → Refactor:

- Add or update a test before production code.
- Confirm the test fails for the intended reason.
- Implement the minimal behavior needed to pass.
- Refactor without changing externally observable behavior.
- Run relevant regression tests.

Never delete, skip, weaken, mock away, or rewrite a failing test merely to obtain a green run. If a test is invalid or obsolete, explain why and obtain approval before changing its guarantee.

### Database changes

- Review migration conventions and existing schema before changing the database.
- Make migrations safe, ordered, reviewable, and consistent with the project's migration tool.
- Include constraints, indexes, grants, RLS policies, and rollback/operational implications as applicable.
- Test migrations against the supported PostgreSQL setup and the real application roles.
- Do not edit an already-applied migration unless the project convention and owner explicitly authorize it; prefer a new corrective migration.

### Cross-module changes

- Identify producer/consumer ownership and the public contract before editing.
- Avoid importing private implementation from another module.
- For event changes, check schema/versioning, producer behavior, consumer behavior, retries, deduplication, and compatibility.
- For shared or kernel changes, assess all dependent modules and tests before implementation.

## 7. OpenCode agent and Skill responsibilities

This file defines repository-wide operating constraints. Keep the responsibilities of the AI configuration separated:

- **AGENTS.md:** repository-wide instructions, invariants, source navigation, and working rules.
- **Skills:** reusable engineering knowledge and procedures (the *how*). Skills must not become a duplicate of product requirements or a catalogue of MVP features.
- **Project context skill:** concise technical orientation and pointers to authoritative repository documents; it must not redefine product scope.
- **Subagents:** role-specific responsibilities, tools, boundaries, and expected outputs.
- **Workflows/commands:** repeatable task sequences and invocation entry points.
- **Product and architecture documents:** the authoritative definition of what the system must do and how it is designed.

When a task needs product behavior or scope, read the relevant source document. Do not embed a copied subset of the MVP in a Skill, Subagent prompt, or generic workflow. If a reusable Skill needs domain context, it should instruct the agent where to look rather than reproduce the requirements.

OpenCode configuration and agent/skill definitions must follow the current repository configuration and the installed OpenCode version. Do not assume Claude Code-specific paths, frontmatter, commands, or behavior.

## 8. Definition of done

A task is not complete merely because code was written or the application builds. Before reporting completion, verify the applicable items:

- The change maps to an approved requirement or explicit task.
- Relevant acceptance criteria are addressed and traceable.
- Architecture boundaries and public contracts are preserved.
- Validation, authorization, and tenant isolation are covered where relevant.
- Tests cover normal, boundary, failure, and relevant concurrency/retry cases.
- Migrations and generated artifacts are correct and reproducible.
- Relevant lint, typecheck, architecture, unit, and integration checks pass.
- Documentation and traceability are updated where needed.
- No unrelated changes or weakened checks were introduced.

If any item cannot be verified, report it as a gap; do not imply completion.

## 9. Completion report format

For a substantial task, report:

1. **Outcome:** what was implemented or investigated.
2. **Traceability:** requirement and acceptance-criteria identifiers, or the explicit task reference.
3. **Files changed:** concise list with purpose.
4. **Verification:** exact commands run and their observed results. Distinguish `passed`, `failed`, `blocked`, and `not run`.
5. **Security/data impact:** tenant isolation, permissions, PII, money, audit, idempotency, and database implications as applicable.
6. **Contracts/migrations:** API, event, facade, schema, and migration impact.
7. **Remaining gaps:** unresolved decisions, untested behavior, risks, and follow-up work.

Never claim that a command, test, audit, or review succeeded unless it was actually run and its result observed.
