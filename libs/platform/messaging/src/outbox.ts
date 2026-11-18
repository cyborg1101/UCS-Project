import { contextStore, type Executor } from '@ucs/kernel';
import { uuidv7 } from '@ucs/shared';
import {
  buildEnvelope,
  contractRegistry,
  type ContractRegistry,
  type EventEnvelope,
} from './envelope';
import { getOutboxAdapter, type OutboxPersistenceAdapter } from './outbox-adapter';

/**
 * Outbox append (K08-T01/T02/T04).
 *
 * Runs inside the caller's business transaction: the event and the state change
 * commit or roll back together, so there is never an event without its effect
 * nor an effect without its event.
 *
 * ISSUE-007: the platform does not know any module schema. The module supplies
 * an `OutboxPersistenceAdapter` (explicitly, or registered by its composition
 * root), which owns the physical outbox table and the per-aggregate sequence.
 * The platform owns the envelope and contract validation only.
 */
export interface AppendEventInput {
  tenantId: string;
  producer: string;
  eventType: string;
  eventVersion?: number;
  aggregateType: string;
  aggregateId: string;
  payload: Record<string, unknown>;
  metadata?: Record<string, unknown>;
  correlationId?: string | null;
  causationId?: string | null;
  occurredAt?: Date;
  /** Optional explicit sequence; otherwise taken from the aggregate counter. */
  aggregateSeq?: number;
  /** Module-owned persistence. Falls back to the registered adapter by producer. */
  adapter?: OutboxPersistenceAdapter;
  registry?: ContractRegistry;
}

export interface AppendedEvent extends EventEnvelope {
  outboxId: string;
}

export async function appendEvent(tx: Executor, input: AppendEventInput): Promise<AppendedEvent> {
  const registry = input.registry ?? contractRegistry;
  const eventVersion = input.eventVersion ?? 1;

  // K08-T03: a bad contract must fail BEFORE the database is touched — not
  // after the module's sequence has already advanced.
  registry.assertPayload(input.eventType, eventVersion, input.payload);

  const adapter = input.adapter ?? getOutboxAdapter(input.producer);
  if (!adapter) {
    throw new Error(
      `no OutboxPersistenceAdapter supplied or registered for producer '${input.producer}'`,
    );
  }

  let seq = input.aggregateSeq;
  if (seq === undefined) {
    seq = await adapter.nextAggregateSeq(tx, {
      tenantId: input.tenantId,
      aggregateId: input.aggregateId,
    });
  }

  // K08-T02: correlation comes from the request context unless overridden, so a
  // module never has to thread it through by hand.
  const ctx = contextStore.tryGet();
  const correlationId = input.correlationId ?? ctx?.correlation_id ?? null;

  const envelope = buildEnvelope({
    eventId: uuidv7(),
    tenantId: input.tenantId,
    producer: input.producer,
    eventType: input.eventType,
    eventVersion,
    aggregateType: input.aggregateType,
    aggregateId: input.aggregateId,
    aggregateSeq: seq,
    payload: input.payload,
    metadata: input.metadata,
    correlationId,
    causationId: input.causationId,
    occurredAt: input.occurredAt,
  });

  // Full envelope validation as well, so a malformed id/tenant cannot slip in.
  registry.validate(envelope);

  await adapter.append(tx, envelope);

  return { ...envelope, outboxId: envelope.event_id };
}
