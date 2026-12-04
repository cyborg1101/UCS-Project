---
name: audit-trail
description: Preserves UCS append-only audit semantics, attribution and integrity guarantees.
compatibility: opencode
metadata:
  project: UCS
  version: "2.0"
---

# Audit Trail

Inspect the current platform Audit API and database protections before changing audit behavior. In the supplied snapshot, start with `legacy/ts-kernel/libs/platform/audit/src/audit-service.ts`, its migrations under `legacy/ts-kernel/db/migrations/`, and `legacy/ts-kernel/tests/integration/k07-audit.int.spec.ts` plus the audit segment verification suite.

Use the platform Audit API, not direct table writes. Preserve tenant attribution, actor, action, resource, timestamp, correlation and required before/after metadata according to BRD/SAD. Respect append-only/hash-chain protections and database guards. Avoid secrets and unnecessary personal data in audit payloads.

Test ordering, tamper detection, partial-segment verification, failure behavior and role permissions as relevant. Explain the threat model accurately: a hash chain does not automatically protect against every privileged database owner/operator. Do not claim external anchoring exists unless it is implemented and verified. Never create an audit record that claims an unverified action succeeded.
