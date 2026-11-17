---
name: tdd-vitest
description: Applies the repository TDD workflow with Vitest.
compatibility: opencode
metadata:
  project: UCS
  version: "1.0"
---

# TDD with Vitest
1. Translate AC into observable assertions.
2. Add the smallest failing test first; run it and confirm it fails for the expected reason.
3. Implement the minimum production change.
4. Run targeted tests, then relevant regression suites.
5. Refactor only while tests remain green.
Use existing Vitest projects and naming conventions. Unit tests are for pure logic; database guarantees require real PostgreSQL integration tests. Do not mock away RLS, grants, transaction semantics, Outbox persistence or Relay behavior. Never delete/skip/weaken a failing test to achieve green.
