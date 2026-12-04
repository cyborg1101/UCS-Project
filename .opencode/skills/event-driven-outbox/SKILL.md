---
name: event-driven-outbox
description: Designs reliable UCS event publication and consumption using the transactional Outbox and Inbox model.
compatibility: opencode
metadata:
  project: UCS
  version: "2.0"
---

# Event-Driven Outbox

Follow the accepted local Outbox + Relay + central event log + Inbox/offset approach. Delivery is at-least-once; consumers must be idempotent and deduplicate. Never claim exactly-once delivery.

Useful starting points in the supplied snapshot:
- `legacy/ts-kernel/libs/platform/messaging/src/outbox.ts`
- `legacy/ts-kernel/libs/platform/messaging/src/relay.ts`
- `legacy/ts-kernel/libs/platform/messaging/src/consumer.ts`
- `legacy/ts-kernel/libs/platform/messaging/src/envelope.ts`
- `legacy/ts-kernel/db/schemas-contract/`
- `legacy/ts-kernel/tests/integration/k08-relay.int.spec.ts` and `legacy/ts-kernel/tests/integration/k09-consumer.int.spec.ts`

A business state change and its Outbox record must commit atomically. Preserve tenant context, correlation, stable event identity, schema version and payload validation. Review retry/backoff, deduplication, offset advancement, dead-letter/replay and crash windows.

Inspect the actual implementation for coupling and failure recovery before designing a new producer/consumer. In the supplied snapshot, the Outbox append path has a Sample-specific dependency recorded in the remediation specification; do not assume it is generic. Do not introduce a broker or direct broker publish from a business transaction without an approved architecture decision.
