---
description: Validate a UCS change or release candidate against the checks that actually exist.
agent: ucs-orchestrator
---

Validate this change/release candidate: $ARGUMENTS

Follow `.opencode/workflows/release-validation.md`. Inspect package scripts and their target files before execution. Run the aggregate `npm run check` and applicable existing specialist checks. Include independent security/code review where required. Mark each result PASS, FAIL, BLOCKED or NOT RUN with evidence. Do not deploy, push or perform destructive actions.
