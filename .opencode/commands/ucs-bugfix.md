---
description: Investigate and fix a UCS bug with a regression test.
agent: ucs-orchestrator
---

Investigate this bug: $ARGUMENTS

Follow `.opencode/workflows/bug-fixing.md`. Reproduce first, identify root cause, add a failing regression test before the fix, implement minimally, run targeted and relevant regression checks, and request read-only independent review. Do not weaken existing tests or perform destructive DB operations.
