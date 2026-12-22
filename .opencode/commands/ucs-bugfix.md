---
description: Reproduce and fix a UCS defect with a regression test and independent review.
agent: ucs-orchestrator
---

Investigate and fix this bug: $ARGUMENTS

Follow `.opencode/workflows/bug-fixing.md`. Reproduce first, trace the requirement and owning module, identify root cause, add a failing regression test, implement the smallest fix, run relevant checks, and request read-only independent review. Use security review when the defect touches a security boundary.

Register and update the issue per `docs/how_to_build/workflows/issue-handling.md` (unique ID, Master Tracker row, component `Issues.md`, `Issues_tree.md` index) and record the fix per `docs/how_to_build/policies/component-records.md`. Close the tracker row only when `docs/how_to_build/policies/issue-closure.md` holds on recorded evidence. Do not weaken tests or perform destructive DB operations.
