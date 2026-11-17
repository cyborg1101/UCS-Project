---
name: notifications-domain
description: Implements notification behavior from approved requirements and architecture decisions.
compatibility: opencode
metadata:
  project: UCS
  version: "1.0"
---

# Notifications Domain
Before implementing a notification feature, retrieve its exact approved scope, channels, delivery semantics, categories, priorities, preferences, retention, scheduling and acceptance criteria from the authoritative requirements and architecture documents. Do not encode product-scope lists or deferred-feature decisions in this skill, and do not assume a broker, realtime gateway, provider or delivery guarantee. Preserve idempotency, tenant context, user preferences, privacy and retry safety as required by the approved design.
