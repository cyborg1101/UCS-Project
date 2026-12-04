import type { Executor } from '@ucs/kernel';
import type { EventEnvelope } from './envelope';

/**
 * Outbox persistence boundary (ISSUE-007).
 *
 * A business module owns its physical schema, outbox table and per-aggregate
 * sequence. The Messaging Platform owns the event envelope, contract validation,
 * relay, event log and consumer infrastructure. This interface is the seam:
 * the platform builds and validates the envelope, then asks the module's adapter
 * to reserve a sequence and persist the row in the caller's transaction.
 *
 * Platform code must never know a module schema. A new module plugs in by
 * implementing this interface and registering its adapter (directly on the
 * append call or through `registerOutboxAdapter`), not by editing the platform.
 */
export interface AggregateSequenceRequest {
  tenantId: string;
  aggregateId: string;
}

export interface OutboxPersistenceAdapter {
  /** Reserve the next per-aggregate sequence inside the caller's transaction. */
  nextAggregateSeq(tx: Executor, request: AggregateSequenceRequest): Promise<number>;

  /** Persist the fully built and validated envelope in the module's own outbox. */
  append(tx: Executor, envelope: EventEnvelope): Promise<void>;
}

const adapters = new Map<string, OutboxPersistenceAdapter>();

/**
 * Register a module adapter by producer name. Module composition roots use this
 * so callers that only know the producer keep working; explicit
 * `AppendEventInput.adapter` always takes precedence.
 */
export function registerOutboxAdapter(producer: string, adapter: OutboxPersistenceAdapter): void {
  adapters.set(producer, adapter);
}

export function unregisterOutboxAdapter(producer: string): boolean {
  return adapters.delete(producer);
}

export function getOutboxAdapter(producer: string): OutboxPersistenceAdapter | undefined {
  return adapters.get(producer);
}

export function registeredOutboxProducers(): string[] {
  return [...adapters.keys()];
}
