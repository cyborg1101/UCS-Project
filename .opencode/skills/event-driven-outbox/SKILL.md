---
name: event-driven-outbox
description: Designs reliable UCS event publishing and consumption.
compatibility: opencode
metadata:
  project: UCS
  version: "1.0"
---

# Event-Driven Outbox
Use the accepted local Outbox + Relay + central event log + Inbox/offset approach. A business state change and its Outbox record must commit atomically. Delivery is at-least-once; consumers must be idempotent/deduplicated. Preserve single-writer/relay fencing behavior already implemented. Events need tenant context, correlation, stable event identity, versioned schema and validated payload. Do not publish by directly calling a broker from business transaction. Never assume exactly-once delivery. Check contracts under `db/schemas-contract/` and existing relay/consumer implementation before changes.
