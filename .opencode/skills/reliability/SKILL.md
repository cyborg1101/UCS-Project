---
name: reliability
description: Idempotent writes, audit entries, outbox/inbox events and state transitions. Use when a command changes state or emits events.
---


# Reliable writes
- Effect, idempotency record, audit entry and outbox record commit in the same transaction.
- Idempotency: `server/crates/platform/idempotency/src/` (table `kernel.idempotency_key`). Same key with a different request hash is an error.
- Audit: `server/crates/platform/audit/src/entry.rs`. Never write audit tables directly or claim unverified success.
- `ums-messaging` may still be a skeleton: check. Do not invent an outbox API; follow SAD and the PF task card. Delivery is at-least-once; consumers deduplicate. Legacy behaviour: `legacy/ts-kernel/libs/platform/messaging/`.
- State machines: states and transitions come from the BRD; reject illegal ones; table-driven tests.
