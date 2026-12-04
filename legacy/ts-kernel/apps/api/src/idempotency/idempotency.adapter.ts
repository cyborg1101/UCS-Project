import 'reflect-metadata';
import { Inject, Injectable } from '@nestjs/common';
import {
  runIdempotent,
  type ContextStore,
  type Executor,
  type IdempotencyService,
  type IdempotentResult,
  type TxOptions,
} from '@ucs/kernel';
import { AppError, IdempotencyKeyMissing } from '@ucs/shared';
import { CONTEXT_STORE, IDEMPOTENCY_SERVICE, TENANT_TX_RUNNER } from '../tokens';

/**
 * The slice of `TenantDatabase` the adapter depends on. Keeping the interface
 * minimal lets unit tests supply a fake transaction runner without weakening
 * the real database path (the Nest provider uses the actual TenantDatabase).
 */
export interface TenantTxRunner {
  withTenantTx<T>(options: TxOptions, fn: (tx: Executor) => Promise<T>): Promise<T>;
}

export interface IdempotentCommand {
  /** Module schema that owns the `idempotency_key` table. */
  schema: string;
  /** Request body the key is bound to. */
  payload: unknown;
  /** Optional per-endpoint retention override (hours). */
  ttlHours?: number;
  /** Injectable clock for tests. */
  now?: () => Date;
}

/**
 * HTTP-facing adapter over the kernel's K-10 interceptor logic.
 *
 * It owns three things and nothing else:
 *  1. read the key and caller identity from the bound request context
 *     (never from a route handler or trust-the-client parameter);
 *  2. open the tenant-scoped transaction that the key claim and the work share;
 *  3. delegate to `runIdempotent`, so the replay/`DUPLICATE` contract is exactly
 *     the one covered by the real-PostgreSQL K-10 suite.
 *
 * A missing key is rejected before `withTenantTx`, so a bad write is cheap and
 * never borrows a connection.
 */
@Injectable()
export class IdempotencyAdapter {
  constructor(
    @Inject(TENANT_TX_RUNNER) private readonly runner: TenantTxRunner,
    @Inject(IDEMPOTENCY_SERVICE) private readonly service: IdempotencyService,
    @Inject(CONTEXT_STORE) private readonly store: ContextStore,
  ) {}

  async execute(
    command: IdempotentCommand,
    work: (tx: Executor) => Promise<unknown>,
  ): Promise<IdempotentResult> {
    const ctx = this.store.get();
    const key = ctx.idempotency_key?.trim();
    if (!key) throw new IdempotencyKeyMissing();

    const tenantId = ctx.tenant_id;
    if (!tenantId) {
      throw new AppError('TENANT_REQUIRED', 'errors.tenant_required', 400);
    }

    return this.runner.withTenantTx(
      { tenantId, userId: ctx.user_id, profile: 'interactive' },
      (tx) =>
        runIdempotent(this.service, {
          metadata: {
            schema: command.schema,
            ...(command.ttlHours === undefined ? {} : { ttlHours: command.ttlHours }),
          },
          request: { idempotencyKey: key, payload: command.payload },
          tx,
          work,
          ...(command.now === undefined ? {} : { now: command.now }),
        }),
    );
  }
}
