---
description: Validate a UCS change against release quality gates.
agent: ucs-orchestrator
---

Validate this change/release candidate: $ARGUMENTS

Follow `.opencode/workflows/release-validation.md`. Inspect scripts and execute relevant checks. Include the aggregate `npm run check` and specialist scripts where relevant. Distinguish PASS, FAIL, NOT RUN and BLOCKED. Do not deploy or perform destructive actions.
