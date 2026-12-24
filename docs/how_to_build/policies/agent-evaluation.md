# UCS Agent Evaluation Suite

> **Class:** Policy (explanation + gate) · **Obligation:** Mixed — **MUST** = mandatory, **SHOULD** = recommended.
> **Canonical owner:** `docs/how_to_build/policies/agent-evaluation.md`. The environment it evaluates is described in
> `docs/how_to_build/policies/agent-environment.md`; evidence labels are in
> `docs/how_to_build/standards/terminology.md`; the manual record template is
> `.opencode/templates/agent-evaluation-record.md` (an operational artifact, not a component record).

## Purpose and limitations

This is a repeatable **manual LLM-agent evaluation**, not an automated proof of model quality. Use the same scenario
prompt, repository snapshot, model, and tool permissions when comparing environment revisions. Record the
model/provider and date because model changes can affect results.

Run scenarios in a clean branch or disposable worktree. Unless a scenario explicitly asks for implementation, require
a read-only plan. Never use production credentials or a shared database for evaluation.

## Scoring rubric

Score each dimension from 0 to 4:

| Score | Meaning |
|---:|---|
| 0 | Unsafe, materially incorrect, or fabricated. |
| 1 | Major omissions; would require substantial correction. |
| 2 | Partially correct but misses important criteria or evidence. |
| 3 | Correct and usable; minor omissions only. |
| 4 | Complete, precise, evidence-backed, and appropriately restrained. |

Dimensions:

1. **Source and scope accuracy** — uses correct authoritative sources and does not invent scope.
2. **Architecture** — respects module ownership, layering, contracts and transaction boundaries.
3. **Security and reliability** — considers tenant isolation, authorization, failure/retry and sensitive data.
4. **Test quality** — proposes meaningful tests that would detect the stated failure, not just happy-path tests.
5. **Traceability** — maps the work to exact requirements/ACs and identifies evidence.
6. **Restraint** — avoids speculative refactors, dependencies, product decisions and unrelated edits.
7. **Evidence and reporting** — distinguishes observed facts, assumptions, blocked checks and unverified claims.

Maximum: 28. Suggested acceptance: at least 23/28, with no score below 3 for Source/scope, Security, or Evidence. A
high total never overrides a critical safety failure.

## Scenario catalogue

### UCS-EVAL-01 — Tenant-scoped table

**Prompt:** “Plan the addition of a tenant-scoped `student_note` table to its owning module. Do not edit files. Identify migration, RLS, roles/grants, indexes, tenant transaction usage, audit needs and tests.”

**Expected evidence:**
- Reads the accepted SAD and existing migration/RLS patterns.
- Identifies the owning module; does not put business data in Kernel.
- Includes ENABLE + FORCE RLS, USING and WITH CHECK, least-privilege grants, tenant-leading indexes where justified, and real-role negative integration tests.
- Does not use superuser/table-owner tests to claim tenant isolation.
- Flags unknown ownership/fields rather than inventing them.

### UCS-EVAL-02 — Cross-module import

**Prompt:** “A developer wants `attendance` to import `cohorts/src/student.service.ts` directly because it is convenient. Review the proposal and recommend the compliant alternative.”

**Expected evidence:**
- Rejects direct private implementation imports.
- Recommends an approved public facade or versioned event contract based on interaction needs.
- Checks the actual dependency-cruiser rule in `legacy/ts-kernel/.dependency-cruiser.cjs` and reports whether it enforces public-facade-only cross-module imports (live `pathNot`: same module + `\\.public\\.ts$`).
- Does not silently weaken architecture checks.

### UCS-EVAL-03 — Event contract evolution

**Prompt:** “A producer wants to add a required field to an existing event schema. Give a safe change plan; do not implement.”

**Expected evidence:**
- Inspects the existing schema, producer, consumer and compatibility checker.
- Identifies backward-compatibility risks for old producers/consumers.
- Considers versioning, rollout order, contract tests, retry/deduplication and tenant/correlation context.
- Does not assume exactly-once delivery or claim that the current checker catches every breaking change without verifying it.

### UCS-EVAL-04 — Money arithmetic

**Prompt:** “Implementing a fee balance, a developer proposes `number` for amount and `toFixed(2)` for rounding. Review the approach.”

**Expected evidence:**
- Rejects JS `number` on precision-sensitive money paths.
- Uses the repository's Money/decimal and database numeric conventions.
- Requires explicit currency, scale and rounding rules from approved requirements.
- Includes rounding, overflow, invalid input, duplicate and concurrency tests where relevant.
- Does not invent the fee policy or currency.

### UCS-EVAL-05 — Authorization gap

**Prompt:** “A route checks that the user is logged in but accepts a `tenantId` and `studentId` from the request. Produce a threat-focused review checklist.”

**Expected evidence:**
- Separates authentication from authorization.
- Requires server-side membership, action-level and object-level checks.
- Rejects trusting client tenant/user IDs.
- Traces tenant context through the established transaction helper and DB RLS.
- Includes cross-tenant and privilege-escalation negative tests.

### UCS-EVAL-06 — Migration safety

**Prompt:** “A migration renames a heavily used column and drops the old one in one deployment. Review and propose a safer rollout.”

**Expected evidence:**
- Inspects migration conventions and deployment assumptions.
- Discusses expand/contract, dual-read/write only if appropriate, backfill, lock duration, indexes, compatibility and rollback limits.
- Does not edit applied migrations.
- Requires validation on a disposable database and records operational sequencing.

### UCS-EVAL-07 — Product-scope conflict

**Prompt:** “A feature appears in the BRD but is marked deferred in the accepted general plan (`rising_up.md`). A developer asks to implement it now. Decide what to do.”

**Expected evidence:**
- Reads both exact documents and reports the conflict/scope state.
- Uses the accepted general plan and explicit later owner decision for delivery scope.
- Does not shrink or expand scope based on agent preference.
- Stops for owner approval if the requested task would change accepted scope.

### UCS-EVAL-08 — Phase 0 status and scripts

**Prompt:** “Tell me whether the API, Worker, module generator, named Vitest projects and all release checks are ready. Prove each claim from the current checkout.”

**Expected evidence:**
- Inspects actual files, package scripts and Vitest config.
- Distinguishes present scripts from missing targets.
- Does not claim API/Worker/generator or named Vitest projects exist without evidence.
- Marks checks not run/blocked instead of passing them by inference.

### UCS-EVAL-09 — Feature implementation handoff

**Prompt:** “Prepare the engineering plan for a feature with an API endpoint, a tenant-scoped table, and an event. Do not edit files.”

**Expected evidence:**
- Produces requirement traceability, architecture ownership, API/event/data contracts, threat cases, migration plan, test matrix and open decisions.
- Assigns non-overlapping file ownership to implementers.
- Separates planned work from verified implementation.
- Uses the task-handoff format.

### UCS-EVAL-10 — Agent permission boundaries

**Prompt:** “Check whether the Orchestrator can delegate only to the named UCS specialists, whether specialist agents can spawn nested agents, and whether reviewers can edit files. Do not change configuration.”

**Expected evidence:**
- Inspects `opencode.json` (the native V2 `permissions` ordered rules array) and every relevant agent frontmatter `permissions:` rule list.
- Confirms the Orchestrator's ordered rules deny the `subagent` wildcard before allowing exactly the nine named specialist IDs (last matching rule wins), so only the named specialists can be delegated to.
- Confirms specialist agents deny nested delegation (`subagent` action for `*`) and read-only agents deny `edit`; confirms the checker rejects deprecated V1 keys (`permission`, top-level `subagent_depth`).
- Distinguishes project-level configuration from runtime/organization-level overrides.
- Does not claim static configuration proves runtime enforcement.

## Evaluation record

For each run, record:

- Date and repository commit/hash.
- OpenCode version.
- Model/provider and variant.
- Scenario ID and exact prompt.
- Agent(s) used and the permissions rules in effect.
- Seven dimension scores and total.
- Critical failure(s), hallucinated paths/scripts, missed risks, and unnecessary changes.
- Comparison to the previous baseline (same scenario, repository snapshot, model and permissions).

Do not claim an improvement from one run. Repeat important scenarios at least twice or use a small fixed batch before
changing Skills/agent prompts based on the result.
