---
description: Independently verify that a UCS implementation satisfies its requirements and acceptance criteria.
agent: ucs-orchestrator
---

Verify this implementation: $ARGUMENTS

Follow `.opencode/workflows/implementation-verification.md` and complete `.opencode/templates/implementation-verification-report.md`. Inspect the actual diff and source requirements; do not rely on the implementer's summary. Verify each acceptance criterion against implementation and meaningful test evidence. Run only safe, available checks. Return ACCEPT, REJECT, ACCEPT WITH OWNER-ACCEPTED RISKS, or BLOCKED with explicit reasons.
