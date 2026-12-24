---
description: Decompose a UCS module task into traceable requirements, architecture, data, tests and implementation steps.
agent: ucs-orchestrator
---

Module/task: $ARGUMENTS

First inspect the live module tree and its public facade. Trace requirements to the accepted general plan (`rising_up.md`) and BRD. Ask Architect to map ownership/dependencies/contracts and QA to define acceptance tests.

Read the canonical planning and record documents before proposing a plan: `docs/how_to_build/workflows/start-work.md` (starting state, scope, lane), `docs/how_to_build/workflows/component-lifecycle.md`, `docs/how_to_build/policies/component-records.md` (the four component records: `properties.md`, `execution_log.md`, `Issues.md`, `edit_log.md`) and the canonical templates in `docs/how_to_build/templates/` (`component-*`, `plan.md`, `work-item.md`). Name the component record and the lane it would occupy, and the evidence that would settle each acceptance criterion (`docs/how_to_build/standards/evidence-standard.md`).

Return an ordered, bounded plan with affected files, migration/event/API impact, risks, stop conditions and acceptance gates. Do not start implementation until material decisions are clear.
