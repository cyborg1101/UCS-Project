---
name: money-financial-safety
description: Applies financial correctness rules to UCS Payment and fee workflows.
compatibility: opencode
metadata:
  project: UCS
  version: "1.0"
---

# Money and Financial Safety
Use the project's approved numeric database representation and decimal arithmetic library. Never use JavaScript number for money arithmetic or comparisons. Define currency and rounding explicitly from approved requirements; do not assume currency if unspecified. Preserve financial-record integrity, idempotency, authorization separation, auditability and concurrency guarantees required by the approved design. Do not hard-code a particular payment workflow or confirmation-stage count in this skill; retrieve the exact workflow from the authoritative requirements for the feature. Never edit financial records destructively or bypass approved controls. Add tests for rounding, duplicate submissions, concurrent updates and invalid transitions.
