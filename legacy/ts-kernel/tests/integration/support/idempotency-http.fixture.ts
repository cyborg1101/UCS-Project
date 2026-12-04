import 'reflect-metadata';
import {
  Body,
  Controller,
  HttpCode,
  Inject,
  Module,
  Post,
  UseGuards,
  type DynamicModule,
} from '@nestjs/common';
import { APP_INTERCEPTOR } from '@nestjs/core';
import { randomUUID } from 'node:crypto';
import {
  contextStore,
  Idempotent,
  IdempotencyService,
  TenantDatabase,
  type ContextStore,
  type Executor,
} from '@ucs/kernel';
import { AppError, PublicIdCodec } from '@ucs/shared';
import { buildAuthnProvider } from '../../../apps/api/src/auth/dev-auth';
import { AuthnGuard } from '../../../apps/api/src/auth/authn.guard';
import type { ApiConfig } from '../../../apps/api/src/config';
import { IdempotencyAdapter } from '../../../apps/api/src/idempotency/idempotency.adapter';
import {
  currentIdempotencyTx,
  IdempotencyInterceptor,
} from '../../../apps/api/src/idempotency/idempotency.interceptor';
import {
  APP_CONFIG,
  AUTHN_PROVIDER,
  CONTEXT_STORE,
  IDEMPOTENCY_SERVICE,
  TENANT_DATABASE,
  TENANT_TX_RUNNER,
} from '../../../apps/api/src/tokens';

/**
 * TEST-ONLY HTTP fixture for §3.8 (HTTP idempotency, end to end).
 *
 * The Phase 0 API exposes exactly one route, `GET /api/v1/sample/items/:publicId`.
 * There is **no** production write endpoint, so nothing legitimately carries
 * `@Idempotent()`. Per the task specification this fixture exists instead of
 * inventing a permanent product endpoint:
 *
 *   "If there is no appropriate production write endpoint yet, create a
 *    test-only Nest route/module for exercising the actual interceptor and
 *    adapter. Do not invent a permanent product endpoint or claim a production
 *    business route is protected when none exists."
 *
 * Nothing here re-implements idempotency. The fixture wires the **real**
 * `IdempotencyInterceptor` (as `APP_INTERCEPTOR`, exactly like `AppModule`), the
 * **real** `IdempotencyAdapter`, `IdempotencyService`, `TenantDatabase`,
 * `AuthnGuard` and `AppExceptionFilter`. The controller body is the only
 * synthetic part — a write route has to exist for anything to be idempotent.
 *
 * Imported only by `tests/integration/k10-idempotency-http.int.spec.ts`.
 */

/** Body accepted by the fixture route. */
export interface CreateItemRequest {
  name?: unknown;
  /** Deliberate failure after the write, to prove the key rolls back with it. */
  shouldFail?: unknown;
}

export interface CreateItemResponse {
  itemId: string;
  publicId: string;
  name: string;
  /** Always true on a fresh execution; a replay returns the stored body. */
  executed: boolean;
}

/**
 * Fixed 32+ byte secret. Fixture-only, unrelated to any deployment secret: it
 * encodes public ids for throwaway test databases.
 */
export const FIXTURE_PUBLIC_ID_SECRET =
  'k10-http-fixture-only-public-id-secret-0123456789';

/**
 * Write the row using the transaction the interceptor owns.
 *
 * This is the contract every real `@Idempotent()` handler must follow: take the
 * tx from `currentIdempotencyTx()` and never open one of its own.
 */
async function createItem(
  tx: Executor,
  input: { tenantId: string; userId: string | null; name: string },
): Promise<{ itemId: string; publicId: string; name: string }> {
  const itemId = randomUUID();

  const tenant = await tx.queryOne<{ code: string }>(
    `SELECT code FROM platform.tenant WHERE id = $1`,
    [input.tenantId],
  );
  if (!tenant) throw new AppError('TENANT_NOT_FOUND', 'errors.not_found', 404);

  const codec = new PublicIdCodec({ secret: FIXTURE_PUBLIC_ID_SECRET });
  const publicId = codec.encode(tenant.code, itemId);

  const seq = await tx.queryOne<{ seq: string }>(
    `SELECT sample.next_aggregate_seq($1, $2) AS seq`,
    [itemId, input.tenantId],
  );

  await tx.execute(
    `INSERT INTO sample.item (id, tenant_id, public_id, name, seq, created_by)
     VALUES ($1, $2, $3, $4, $5, $6)`,
    [itemId, input.tenantId, publicId, input.name, seq!.seq, input.userId],
  );

  return { itemId, publicId, name: input.name };
}

@Controller('api/v1/test-only/idempotent-items')
@UseGuards(AuthnGuard)
export class TestOnlyIdempotencyController {
  constructor(@Inject(CONTEXT_STORE) private readonly store: ContextStore) {}

  @Post()
  @HttpCode(201)
  @Idempotent({ schema: 'sample' })
  async create(@Body() body: CreateItemRequest): Promise<CreateItemResponse> {
    const ctx = this.store.get();
    if (!ctx.tenant_id) {
      throw new AppError('TENANT_REQUIRED', 'errors.tenant_required', 401);
    }

    const name = typeof body?.name === 'string' ? body.name.trim() : '';
    if (name === '') {
      throw new AppError('VALIDATION_FAILED', 'errors.validation_failed', 400);
    }

    const tx = currentIdempotencyTx();
    const created = await createItem(tx, {
      tenantId: ctx.tenant_id,
      userId: ctx.user_id,
      name,
    });

    // Failure AFTER the insert: if the key claim and the row share one
    // transaction (they must), neither survives the rollback.
    if (body?.shouldFail === true) {
      throw new AppError('FIXTURE_FORCED_FAILURE', 'errors.internal', 500);
    }

    return { ...created, executed: true };
  }
}

/**
 * Test-only module: the production `AppModule` graph plus one write route.
 *
 * Mirrors `AppModule.forRoot` so dropping the global interceptor or a provider
 * in production cannot be masked by a divergent setup here.
 */
@Module({})
export class TestOnlyIdempotencyModule {
  static forRoot(config: ApiConfig): DynamicModule {
    return {
      module: TestOnlyIdempotencyModule,
      controllers: [TestOnlyIdempotencyController],
      providers: [
        { provide: APP_CONFIG, useValue: config },
        { provide: CONTEXT_STORE, useValue: contextStore },
        {
          provide: TENANT_DATABASE,
          useFactory: (store: ContextStore) =>
            new TenantDatabase(
              store,
              {
                connectionString: config.databaseUrl,
                max: config.databasePoolMax,
                applicationName: 'ucs-api-k10-http',
              },
              { mode: 'test' },
            ),
          inject: [CONTEXT_STORE],
        },
        { provide: TENANT_TX_RUNNER, useExisting: TENANT_DATABASE },
        {
          provide: IDEMPOTENCY_SERVICE,
          useFactory: (store: ContextStore) => new IdempotencyService(store),
          inject: [CONTEXT_STORE],
        },
        { provide: AUTHN_PROVIDER, useValue: buildAuthnProvider(config) },
        AuthnGuard,
        IdempotencyAdapter,
        { provide: APP_INTERCEPTOR, useClass: IdempotencyInterceptor },
      ],
      exports: [TENANT_DATABASE],
    };
  }
}
