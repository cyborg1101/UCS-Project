---
description: Plan and implement a UCS feature using the complete feature-development workflow.
agent: ucs-orchestrator
---

Handle this feature request: $ARGUMENTS

Start with `AGENTS.md`, `.opencode/skills/ucs-project-context/SKILL.md` and the exact authoritative general-plan/BRD/SAD sections. Then follow `docs/how_to_build/workflows/start-work.md`: fix the starting state, confirm scope, claim or create the component record in `docs/where_we_are/in_building/<component>/` from the four canonical templates, and record the start in `execution_log.md`.

Follow `.opencode/workflows/feature-development.md`. The component lifecycle and records are canonical: `docs/how_to_build/workflows/component-lifecycle.md`, `docs/how_to_build/policies/component-records.md` (the four records: `properties.md`, `execution_log.md`, `Issues.md`, `edit_log.md`) and `docs/how_to_build/policies/component-acceptance.md`. Acceptance follows `docs/how_to_build/workflows/review-and-acceptance.md`; issues follow `docs/how_to_build/workflows/issue-handling.md`; handoffs follow `docs/how_to_build/workflows/handoff.md`. Operational artifacts (feature brief, test matrix, task handoff, verification report) do not add mandatory component records.

Use Requirements Analyst, Architect and QA before implementation for non-trivial work. Confirm scope and owner decisions; do not shrink accepted MVP scope. Use TDD, bounded file ownership, relevant security review and independent code review. Finish with implementation verification and evidence-backed status. Do not invent requirements or claim unrun checks passed.
