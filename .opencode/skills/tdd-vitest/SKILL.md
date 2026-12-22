---
name: tdd-vitest
description: Applies the repository's test-first workflow with Vitest and real-PostgreSQL integration tests where required.
compatibility: opencode
metadata:
  project: UCS
  version: "2.0"
---

# TDD with Vitest

1. Translate each acceptance criterion into observable assertions.
2. Add the smallest meaningful failing test first and run it; confirm it fails for the intended reason.
3. Implement the minimum production change.
4. Run targeted tests, then relevant regression suites and checks.
5. Refactor only while the behavior remains covered and tests stay green.

Use the live `legacy/ts-kernel/vitest.config.ts`, `legacy/ts-kernel/vitest.workspace.ts` and `legacy/ts-kernel/package.json` scripts. The workspace defines named `unit` and `integration` projects used by `test:unit` (`--project unit`) and `test:integration` (`--project integration`); verify the live configuration before using them. Unit tests suit pure logic. RLS, grants, transaction semantics, Outbox persistence and Relay behavior require real PostgreSQL and real app roles, not mocks. Never delete, skip or weaken a failing test to obtain green.
