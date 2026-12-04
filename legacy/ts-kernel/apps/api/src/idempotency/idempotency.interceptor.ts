import 'reflect-metadata';
import { AsyncLocalStorage } from 'node:async_hooks';
import {
  Inject,
  Injectable,
  type CallHandler,
  type ExecutionContext,
  type NestInterceptor,
} from '@nestjs/common';
import type { Request, Response } from 'express';
import { defaultIfEmpty, lastValueFrom, of, type Observable } from 'rxjs';
import { idempotentMetadataOf, type Executor } from '@ucs/kernel';
import { IdempotencyAdapter } from './idempotency.adapter';

/**
 * The transaction an `@Idempotent()` handler must use for its writes.
 *
 * The interceptor owns the `withTenantTx` boundary, so a handler must not open
 * its own transaction (that would be a nested transaction). Injecting this
 * accessor keeps the idempotency claim, the work and the stored response on one
 * connection without the handler repeating any idempotency logic.
 */
const txStorage = new AsyncLocalStorage<Executor>();

export function currentIdempotencyTx(): Executor {
  const tx = txStorage.getStore();
  if (!tx) {
    throw new Error('currentIdempotencyTx() called outside an @Idempotent handler');
  }
  return tx;
}

/**
 * HTTP enforcement for `@Idempotent()` (K-10 / ISSUE-016).
 *
 * Registered globally, it is a pass-through for every handler that is not
 * marked idempotent. For a marked write it:
 *  1. reads the key and caller identity from the authenticated request context;
 *  2. binds the request body as the payload;
 *  3. delegates to `IdempotencyAdapter`, which opens the tenant transaction and
 *     calls `runIdempotent` — the same logic covered by the real-PostgreSQL
 *     K-10 suite;
 *  4. returns the stored response and replay headers on a duplicate.
 *
 * Handler authors only add `@Idempotent()` and use `currentIdempotencyTx()`;
 * they never read the key, hash the payload or handle replay themselves.
 */
@Injectable()
export class IdempotencyInterceptor implements NestInterceptor {
  /**
   * The token is explicit on purpose. The API runs through `tsx`, whose esbuild
   * transform does not emit `design:paramtypes`, so Nest cannot resolve a
   * constructor dependency from its TypeScript type. With implicit injection the
   * provider was constructed with `adapter === undefined` and the first
   * `@Idempotent()` request threw a `TypeError` that surfaced as a 500 —
   * invisible in production only because no write route existed yet.
   * `apps/api/src/dependency-injection.spec.ts` now guards every API provider
   * against this class of failure.
   */
  constructor(@Inject(IdempotencyAdapter) private readonly adapter: IdempotencyAdapter) {}

  async intercept(context: ExecutionContext, next: CallHandler): Promise<Observable<unknown>> {
    const metadata = idempotentMetadataOf(context.getHandler());
    if (!metadata) return next.handle();

    const http = context.switchToHttp();
    const request = http.getRequest<Request & { body?: unknown }>();
    const response = http.getResponse<Response>();

    // The key and identity come from the bound context (populated by the
    // context middleware and the auth guard), never from a route parameter.
    const payload = (request.body ?? null) as unknown;

    const result = await this.adapter.execute(
      {
        schema: metadata.schema,
        payload,
        ...(metadata.ttlHours === undefined ? {} : { ttlHours: metadata.ttlHours }),
      },
      (tx) => txStorage.run(tx, () => lastValueFrom(next.handle().pipe(defaultIfEmpty(undefined)))),
    );

    for (const [name, value] of Object.entries(result.headers)) {
      response.setHeader(name, value);
    }
    return of(result.body);
  }
}
