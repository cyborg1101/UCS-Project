---
description: Reproduce and fix a UCS defect with a regression test and independent review.
agent: ucs-orchestrator
---

Investigate and fix this bug: $ARGUMENTS

Follow `.opencode/workflows/bug-fixing.md`. Reproduce first, trace the requirement and owning module, identify root cause, add a failing regression test, implement the smallest fix, run relevant checks, and request read-only independent review. Use security review when the defect touches a security boundary. Do not weaken tests or perform destructive DB operations.
