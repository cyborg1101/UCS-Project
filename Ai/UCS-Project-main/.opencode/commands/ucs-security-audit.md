---
description: Run a scoped, evidence-backed UCS security review.
agent: ucs-orchestrator
---

Audit this scope: $ARGUMENTS

Follow `.opencode/workflows/security-audit.md`. Define scope/threat actors, inspect actual trust boundaries, and use Security Engineer as a read-only reviewer. Focus on tenant isolation, RLS, roles/grants, authorization, public IDs, replay/idempotency, events, files, audit and secrets. Use real PostgreSQL evidence where applicable. Report findings by severity and distinguish confirmed issues from hypotheses. Do not edit files or call a scoped review exhaustive.
