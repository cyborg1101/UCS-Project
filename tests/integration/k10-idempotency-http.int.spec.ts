/**
 * K-10 / §3.8 — HTTP idempotency, end to end (real HTTP, real PostgreSQL).
 *
 * The Phase 0 API has exactly one route and it is a `GET`
 * (`GET /api/v1/sample/items/:publicId`). **No production write endpoint uses
 * `@Idempotent()`**, so an HTTP-level guarantee for a business write cannot
 * honestly be claimed for a product route that does not exist. The task
 * specification covers exactly this case: build a test-only Nest route/module
 * that exercises the *actual* interceptor and adapter.
 *
 * The subject is therefore the production stack itself:
 *   Express → request-context middleware → AuthnGuard → global
 *   IdempotencyInterceptor → IdempotencyAdapter → real `withTenantTx` →
 *   `runIdempotent` → real `sample.idempotency_key` + `sample.item` as
 *   `app_sample` under FORCE RLS, with the real `AppExceptionFilter`.
 *
 * The controller body is the only synthetic part.
 *
 * This suite also caught a real latent defect: `IdempotencyInterceptor` relied on
 * implicit constructor injection, and the API runs under `tsx`, whose esbuild
 * transform emits no `design:paramtypes`. The adapter was `undefined`, so the
 * first `@Idempotent()` request threw a `TypeError` that surfaced as a 500 —
 * invisible in production only because no write route existed. See
 * `apps/api/src/dependency-injection.spec.ts`.
 */
import 'reflect-metadata';
import { afterAll, afterEach, beforeAll, beforeEach, describe, expect, it } from 'vitest';
import { NestFactory } from '@nestjs/core';
import type { INestApplication } from '@nestjs/common';
import { contextStore, createContextLogger, idempotentMetadataOf } from '@ucs/kernel';
import { createRequestContextMiddleware } from '../../apps/api/src/context/request-context.middleware';
import { AppExceptionFilter } from '../../apps/api/src/errors/app-exception.filter';
import { TENANT_DATABASE } from '../../apps/api/src/tokens';
import type { ApiConfig } from '../../apps/api/src/config';
import { createTestDatabase, queryInDatabase, TENANT_A, TENANT_B } from '../../tools/db/test-db';
import {
  FIXTURE_PUBLIC_ID_SECRET,
  TestOnlyIdempotencyController,
  TestOnlyIdempotencyModule,
} from './support/idempotency-http.fixture';

const USER_1 = '00000000-0000-7000-8000-000000000001';
const USER_2 = '00000000-0000-7000-8000-000000000002';
const TOKEN_A = 'k10-http-token-tenant-a';
const TOKEN_B = 'k10-http-token-tenant-b';
const ROUTE = '/api/v1/test-only/idempotent-items';

interface Harness {
  app: INestApplication;
  baseUrl: string;
  close: () => Promise<void>;
}

let db: { name: string; drop: () => Promise<void> };
const harnesses: Harness[] = [];

function configFor(tenantId: string, userId: string, token: string): ApiConfig {
  return {
    nodeEnv: 'test',
    databaseUrl: `postgres://app_sample@127.0.0.1:5432/${db.name}`,
    publicIdSecret: FIXTURE_PUBLIC_ID_SECRET,
    apiPort: 0,
    databasePoolMax: 2,
    devAuthBypass: true,
    devAuthToken: token,
    devTenantId: tenantId,
    devUserId: userId,
    devTenantCode: tenantId === TENANT_A ? 'AA' : 'BB',
    logLevel: 'silent',
  };
}

async function startHarness(config: ApiConfig): Promise<Harness> {
  const app = await NestFactory.create(TestOnlyIdempotencyModule.forRoot(config), {
    logger: false,
  });
  app.use(createRequestContextMiddleware(contextStore));
  app.useGlobalFilters(
    new AppExceptionFilter(contextStore, createContextLogger(contextStore, { level: 'silent' })),
  );

  // Port 0: the OS assigns a free port, so runs never collide.
  await app.listen(0);
  const address = app.getHttpServer().address();
  if (address === null || typeof address === 'string') {
    throw new Error('expected an ephemeral TCP port');
  }

  const database = app.get<{ close: () => Promise<void> }>(TENANT_DATABASE);
  const harness: Harness = {
    app,
    baseUrl: `http://127.0.0.1:${address.port}`,
    close: async () => {
      await app.close();
      // The pool is owned by the module factory, not Nest's lifecycle.
      await database.close().catch(() => undefined);
    },
  };
  harnesses.push(harness);
  return harness;
}

interface HttpResult {
  status: number;
  body: Record<string, unknown>;
  headers: Headers;
}

async function post(
  harness: Harness,
  token: string,
  body: unknown,
  opts: { key?: string | null; correlationId?: string } = {},
): Promise<HttpResult> {
  const headers: Record<string, string> = {
    'content-type': 'application/json',
    authorization: `Bearer ${token}`,
  };
  if (opts.key !== undefined && opts.key !== null) headers['idempotency-key'] = opts.key;
  if (opts.correlationId) headers['x-correlation-id'] = opts.correlationId;

  const res = await fetch(`${harness.baseUrl}${ROUTE}`, {
    method: 'POST',
    headers,
    body: JSON.stringify(body),
  });

  const text = await res.text();
  let parsed: Record<string, unknown> = {};
  try {
    parsed = text === '' ? {} : (JSON.parse(text) as Record<string, unknown>);
  } catch {
    parsed = { raw: text };
  }
  return { status: res.status, body: parsed, headers: res.headers };
}

/** Observation only (superuser): never the path under test. */
async function scalar(sql: string): Promise<number> {
  const rows = await queryInDatabase<{ n: string }>(db.name, sql, [], 'postgres');
  return Number(rows[0]!.n);
}

const itemCount = (): Promise<number> => scalar('SELECT count(*)::text AS n FROM sample.item');
const keyCount = (): Promise<number> =>
  scalar('SELECT count(*)::text AS n FROM sample.idempotency_key');

beforeAll(async () => {
  db = await createTestDatabase('ucs_k10_http');
}, 120_000);

beforeEach(async () => {
  // Clean ledger AND effect table: a leftover key would silently replay, and a
  // leftover row would make itemCount() pass for the wrong reason.
  await queryInDatabase(db.name, 'DELETE FROM sample.idempotency_key', [], 'postgres');
  await queryInDatabase(db.name, 'DELETE FROM sample.item', [], 'postgres');
});

afterEach(async () => {
  // `app_sample` carries CONNECTION LIMIT 3 cluster-wide (SAD §10.4). Leaving
  // each case's pools open would exhaust it part-way through the file, and the
  // resulting driver error surfaces as an opaque 500 rather than a test-scoped
  // failure — exactly the kind of misattribution this suite exists to prevent.
  for (const harness of harnesses.splice(0)) {
    await harness.close().catch(() => undefined);
  }
});

afterAll(async () => {
  for (const harness of harnesses) {
    await harness.close().catch(() => undefined);
  }
  await db?.drop();
});

describe('[K10-HTTP] first request and replay', () => {
  it('executes once, then replays the stored response for the same key and body', async () => {
    const harness = await startHarness(configFor(TENANT_A, USER_1, TOKEN_A));
    const body = { name: 'first item' };

    const first = await post(harness, TOKEN_A, body, { key: 'key-1' });
    expect(first.status).toBe(201);
    expect(first.headers.get('idempotency-replayed')).toBe('false');
    expect(first.headers.get('idempotency-key')).toBe('key-1');
    expect(first.headers.get('idempotency-status')).toBeNull();
    expect(first.body).toMatchObject({ name: 'first item', executed: true });
    expect(typeof first.body.publicId).toBe('string');

    expect(await itemCount()).toBe(1);
    expect(await keyCount()).toBe(1);

    const second = await post(harness, TOKEN_A, body, { key: 'key-1' });

    // A replay keeps the handler's 201 but is explicitly flagged.
    expect(second.status).toBe(201);
    expect(second.headers.get('idempotency-replayed')).toBe('true');
    expect(second.headers.get('idempotency-status')).toBe('DUPLICATE');
    // The SAME stored body, including the item id.
    expect(second.body).toEqual(first.body);

    // No second execution.
    expect(await itemCount()).toBe(1);
    expect(await keyCount()).toBe(1);
  });

  it('replays the stored body even when the retry carries a different correlation id', async () => {
    const harness = await startHarness(configFor(TENANT_A, USER_1, TOKEN_A));
    const body = { name: 'correlated' };

    const first = await post(harness, TOKEN_A, body, {
      key: 'key-corr',
      correlationId: '01JC0RRELATIONID00000000001',
    });
    expect(first.status).toBe(201);

    const retry = await post(harness, TOKEN_A, body, {
      key: 'key-corr',
      correlationId: '01JC0RRELATIONID00000000002',
    });
    expect(retry.headers.get('idempotency-replayed')).toBe('true');
    expect(retry.body).toEqual(first.body);
    expect(await itemCount()).toBe(1);
  });
});

describe('[K10-HTTP] same key with a different body is refused', () => {
  it('answers 422 and does not execute the second payload', async () => {
    const harness = await startHarness(configFor(TENANT_A, USER_1, TOKEN_A));

    const first = await post(harness, TOKEN_A, { name: 'original' }, { key: 'key-conflict' });
    expect(first.status).toBe(201);
    expect(await itemCount()).toBe(1);

    const conflict = await post(harness, TOKEN_A, { name: 'different' }, { key: 'key-conflict' });

    expect(conflict.status).toBe(422);
    expect(conflict.body.code).toBe('IDEMPOTENCY_KEY_REUSED');
    expect(typeof conflict.body.correlation_id).toBe('string');

    // The conflicting payload was never written, and the original survives.
    expect(await itemCount()).toBe(1);
    const names = await queryInDatabase<{ name: string }>(
      db.name,
      'SELECT name FROM sample.item',
      [],
      'postgres',
    );
    expect(names.map((r) => r.name)).toEqual(['original']);
  });
});

describe('[K10-HTTP] missing key and unauthenticated access', () => {
  it('rejects a write with no Idempotency-Key before touching the database', async () => {
    const harness = await startHarness(configFor(TENANT_A, USER_1, TOKEN_A));

    const res = await post(harness, TOKEN_A, { name: 'no key' });

    expect(res.status).toBe(400);
    expect(res.body.code).toBe('IDEMPOTENCY_KEY_MISSING');
    expect(await itemCount()).toBe(0);
    expect(await keyCount()).toBe(0);
  });

  it('treats a blank Idempotency-Key as absent', async () => {
    const harness = await startHarness(configFor(TENANT_A, USER_1, TOKEN_A));

    const res = await post(harness, TOKEN_A, { name: 'blank key' }, { key: '   ' });

    expect(res.status).toBe(400);
    expect(res.body.code).toBe('IDEMPOTENCY_KEY_MISSING');
    expect(await itemCount()).toBe(0);
  });

  it('rejects an unknown bearer token with 401 and writes nothing', async () => {
    const harness = await startHarness(configFor(TENANT_A, USER_1, TOKEN_A));

    const res = await post(harness, 'not-a-valid-token', { name: 'nope' }, { key: 'key-x' });

    expect(res.status).toBe(401);
    expect(await itemCount()).toBe(0);
    expect(await keyCount()).toBe(0);
  });
});

describe('[K10-HTTP] transaction boundaries', () => {
  it('rolls back both the row and the key on handler failure, so a retry executes', async () => {
    const harness = await startHarness(configFor(TENANT_A, USER_1, TOKEN_A));

    const failed = await post(
      harness,
      TOKEN_A,
      { name: 'flaky', shouldFail: true },
      { key: 'key-rollback' },
    );

    expect(failed.status).toBe(500);
    expect(failed.body.code).toBe('FIXTURE_FORCED_FAILURE');
    // The insert happened inside the transaction, then failed: neither survives.
    expect(await itemCount()).toBe(0);
    expect(await keyCount()).toBe(0);

    // Because the key rolled back with the work (K10-T04), the same key is free
    // and the retry genuinely executes rather than replaying work that never
    // committed.
    const retry = await post(harness, TOKEN_A, { name: 'flaky' }, { key: 'key-rollback' });

    expect(retry.status).toBe(201);
    expect(retry.headers.get('idempotency-replayed')).toBe('false');
    expect(retry.body).toMatchObject({ name: 'flaky', executed: true });
    expect(await itemCount()).toBe(1);
    expect(await keyCount()).toBe(1);
  });
});

describe('[K10-HTTP] tenant scoping', () => {
  it('does not let one tenant replay or read another tenant’s key', async () => {
    const harnessA = await startHarness(configFor(TENANT_A, USER_1, TOKEN_A));
    const harnessB = await startHarness(configFor(TENANT_B, USER_2, TOKEN_B));

    const inA = await post(harnessA, TOKEN_A, { name: 'tenant a item' }, { key: 'shared-key' });
    expect(inA.status).toBe(201);
    expect(inA.headers.get('idempotency-replayed')).toBe('false');

    // The same key string in another tenant is a different namespace: it must
    // execute, not replay tenant A's response.
    const inB = await post(harnessB, TOKEN_B, { name: 'tenant b item' }, { key: 'shared-key' });
    expect(inB.status).toBe(201);
    expect(inB.headers.get('idempotency-replayed')).toBe('false');
    expect(inB.body.publicId).not.toBe(inA.body.publicId);

    expect(await itemCount()).toBe(2);
    expect(await keyCount()).toBe(2);

    const perTenant = await queryInDatabase<{ tenant_id: string; n: string }>(
      db.name,
      'SELECT tenant_id, count(*)::text AS n FROM sample.item GROUP BY tenant_id ORDER BY tenant_id',
      [],
      'postgres',
    );
    expect(perTenant).toEqual([
      { tenant_id: TENANT_A, n: '1' },
      { tenant_id: TENANT_B, n: '1' },
    ]);

    // Tenant B retrying its own key replays its own body only.
    const replayB = await post(harnessB, TOKEN_B, { name: 'tenant b item' }, { key: 'shared-key' });
    expect(replayB.headers.get('idempotency-replayed')).toBe('true');
    expect(replayB.body).toEqual(inB.body);
    expect(replayB.body).not.toEqual(inA.body);
  });
});

describe('[K10-HTTP] the interceptor is registered globally, not per-handler', () => {
  it('reads its @Idempotent() metadata from the handler the interceptor sees', () => {
    // This is exactly what IdempotencyInterceptor reads to decide whether to
    // activate. Asserting it here pins the decorator/interceptor contract that
    // makes the global registration work.
    expect(idempotentMetadataOf(TestOnlyIdempotencyController.prototype.create)).toMatchObject({
      schema: 'sample',
    });
  });
});
