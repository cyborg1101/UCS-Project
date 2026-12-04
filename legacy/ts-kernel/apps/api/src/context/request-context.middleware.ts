import type { NextFunction, Request, Response } from 'express';
import {
  buildContext,
  normaliseCorrelationId,
  type ContextStore,
} from '@ucs/kernel';

/**
 * Bind one immutable request context around the whole Express request.
 *
 * Only transport-safe, non-identity values are read here:
 *  - `x-correlation-id` is honoured only when the kernel normaliser accepts it
 *    as a ULID; anything else is replaced by a fresh server ULID;
 *  - `Idempotency-Key` is a client request identifier, not identity.
 *
 * Tenant, user, roles and permission scope are absent at this point. The auth
 * guard fills them from the authenticated principal after this middleware has
 * run. Client-supplied tenant/user headers are never read.
 */
export function createRequestContextMiddleware(store: ContextStore) {
  return (req: Request, _res: Response, next: NextFunction): void => {
    const correlationId = normaliseCorrelationId(req.headers['x-correlation-id']);
    const rawKey = req.headers['idempotency-key'];
    const idempotencyKey =
      typeof rawKey === 'string' && rawKey.trim() !== '' ? rawKey.trim() : null;

    const ctx = buildContext({
      correlationId,
      idempotencyKey,
      client: 'web',
    });

    store.run(ctx, () => next());
  };
}
