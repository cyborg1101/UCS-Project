---
description: Independently verify that a UCS implementation satisfies its requirements and acceptance criteria.
agent: ucs-orchestrator
---

Verify this implementation: $ARGUMENTS

Follow `.opencode/workflows/implementation-verification.md` and complete `.opencode/templates/implementation-verification-report.md`. Inspect the actual diff and source requirements; do not rely on the implementer's summary. Verify each acceptance criterion against implementation and meaningful test evidence. Run only safe, available checks.

Use the canonical rules: `docs/how_to_build/workflows/review-and-acceptance.md` (what "accepted" may claim), `docs/how_to_build/policies/component-acceptance.md` (the lane-move gate), `docs/how_to_build/standards/evidence-standard.md` (evidence lines) and `docs/how_to_build/standards/terminology.md` (labels and states). Record the evidence in the four component records (`docs/how_to_build/policies/component-records.md`); the verification report is an operational artifact and does not replace them. Return ACCEPT, REJECT, ACCEPT WITH OWNER-ACCEPTED RISKS, or BLOCKED with explicit reasons.
