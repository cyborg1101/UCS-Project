---
description: Run a scoped UCS security audit.
agent: ucs-orchestrator
---

Audit this scope: $ARGUMENTS

Follow `.opencode/workflows/security-audit.md`. Be explicit about scope and limitations. Focus on tenant isolation, RLS, roles/grants, authorization, public IDs, idempotency/replay, events, files, audit and secrets. Use real PostgreSQL evidence where applicable. Do not edit files; report evidence-backed findings by severity.
