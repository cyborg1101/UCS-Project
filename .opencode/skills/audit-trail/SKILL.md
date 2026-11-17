---
name: audit-trail
description: Maintains append-only audit semantics and integrity.
compatibility: opencode
metadata:
  project: UCS
  version: "1.0"
---

# Audit Trail
Use the platform Audit API (`audit.append()` or current public API), not direct table writes. Preserve tenant attribution, actor, action, resource, timestamp, correlation and required before/after metadata according to BRD/SAD. Respect append-only/hash-chain protections and database guards. Avoid secrets and unnecessary personal data in audit payloads. Test tamper detection, ordering and failure behavior. Do not create audit records that claim an unverified action succeeded.
