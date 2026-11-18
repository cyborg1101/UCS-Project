import type { Executor } from '@ucs/kernel';
import type { EventEnvelope } from '@ucs/platform-messaging';

/**
 * Sample module outbox persistence (ISSUE-007).
 *
 * The sample module owns `sample.outbox` and `sample.next_aggregate_seq`.
 * Messaging Platform builds and validates the envelope, then calls this adapter
 * inside the caller's transaction. The platform never learns the schema name.
 */
export const sampleOutboxAdapter = {
  async nextAggregateSeq(
    tx: Executor,
    request: { tenantId: string; aggregateId: string },
  ): Promise<number> {
    const rows = await tx.query<{ next_aggregate_seq: string }>(
      `SELECT sample.next_aggregate_seq($1, $2) AS next_aggregate_seq`,
      [request.aggregateId, request.tenantId],
    );
    return Number(rows[0]!.next_aggregate_seq);
  },

  async append(tx: Executor, envelope: EventEnvelope): Promise<void> {
    await tx.execute(
      `INSERT INTO sample.outbox
         (id, tenant_id, aggregate_type, aggregate_id, aggregate_seq, event_type,
          event_version, payload, metadata, correlation_id, causation_id, occurred_at)
       VALUES ($1,$2,$3,$4,$5,$6,$7,$8::jsonb,$9::jsonb,$10,$11,$12)`,
      [
        envelope.event_id,
        envelope.tenant_id,
        envelope.aggregate_type,
        envelope.aggregate_id,
        envelope.aggregate_seq,
        envelope.event_type,
        envelope.event_version,
        JSON.stringify(envelope.payload),
        JSON.stringify(envelope.metadata),
        envelope.correlation_id,
        envelope.causation_id,
        envelope.occurred_at,
      ],
    );
  },
} as const;
