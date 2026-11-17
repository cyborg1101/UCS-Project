---
name: idempotency-reliability
description: Preserves idempotent command processing and retry safety in UCS.
compatibility: opencode
metadata:
  project: UCS
  version: "1.0"
---

# Idempotency and Reliability
Identify the operation's idempotency scope, key, request hash, retention and duplicate response semantics. Persist the idempotency outcome in the same transaction as the business effect when the accepted design requires it. Handle concurrent duplicate requests, mismatched payload reuse and retry after partial failure. For saga steps, use stable saga_id:step keys as documented. Test duplicates and race windows; do not claim exactly-once execution.
