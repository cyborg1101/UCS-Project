import { describe, expect, it } from 'vitest';
import {
  buildContext,
  contextStore,
  IdempotencyService,
  payloadHash,
  type Executor,
  type TxOptions,
} from '@ucs/kernel';
import { IdempotencyKeyMissing, IdempotencyKeyReused } from '@ucs/shared';
import {
  IdempotencyAdapter,
  type TenantTxRunner,
} from './idempotency.adapter';

const TENANT = '00000000-0000-7000-8000-0000000000aa';
const USER = '00000000-0000-7000-8000-000000000001';

interface StoredKey {
  request_hash: string;
  response: unknown;
}

/**
 * Small in-memory stand-in for the three SQL shapes the K-10 service issues.
 * This is deliberately a UNIT test of the HTTP adapter's wiring (missing key,
 * duplicate replay, payload reuse). The database-level guarantee itself is
 * covered by the real-PostgreSQL integration suites.
 */
function fakeExecutor(): { tx: Executor; rows: Map<string, StoredKey> } {
  const rows = new Map<string, StoredKey>();

  const tx: Executor = {
    async query<T extends Record<string, unknown>>() {
      return [] as T[];
    },
    async queryOne<T extends Record<string, unknown>>(sql: string, params: unknown[] = []) {
      if (!sql.includes('SELECT request_hash, response')) return null;
      const stored = rows.get(String(params[2]));
      return (stored ? { ...stored } : null) as T | null;
    },
    async execute(sql: string, params: unknown[] = []) {
      const key = String(params[2]);

      if (sql.includes('DELETE FROM')) return 0;

      if (sql.includes('INSERT INTO')) {
        if (rows.has(key)) return 0;
        rows.set(key, { request_hash: String(params[3]), response: null });
        return 1;
      }

      if (sql.includes('UPDATE')) {
        const stored = rows.get(key);
        if (!stored) return 0;
        stored.response = JSON.parse(String(params[3]));
        return 1;
      }

      return 0;
    },
  };

  return { tx, rows };
}

function fakeRunner(): {
  runner: TenantTxRunner;
  calls: () => number;
} {
  let calls = 0;
  // One ledger across calls: a replay must be able to read what the first
  // request committed, exactly as the database would expose it.
  const { tx } = fakeExecutor();
  const runner: TenantTxRunner = {
    async withTenantTx<T>(_options: TxOptions, fn: (tx: Executor) => Promise<T>) {
      calls += 1;
      return fn(tx);
    },
  };
  return { runner, calls: () => calls };
}

describe('IdempotencyAdapter', () => {
  it('rejects a missing Idempotency-Key before opening a transaction or running work', async () => {
    const { runner, calls } = fakeRunner();
    const adapter = new IdempotencyAdapter(runner, new IdempotencyService(contextStore), contextStore);
    const ctx = buildContext({ tenantId: TENANT, userId: USER, client: 'test' });

    let workCalls = 0;
    const error = await contextStore
      .run(ctx, () =>
        adapter.execute({ schema: 'sample', payload: { name: 'x' } }, async () => {
          workCalls += 1;
          return { ok: true };
        }),
      )
      .then(() => null)
      .catch((e: Error) => e);

    expect(error).toBeInstanceOf(IdempotencyKeyMissing);
    expect(calls()).toBe(0);
    expect(workCalls).toBe(0);
  });

  it('replays the stored response without running the work twice', async () => {
    const { runner } = fakeRunner();
    const adapter = new IdempotencyAdapter(runner, new IdempotencyService(contextStore), contextStore);
    const ctx = buildContext({
      tenantId: TENANT,
      userId: USER,
      idempotencyKey: 'key-replay-1',
      client: 'test',
    });

    let workCalls = 0;
    const work: Parameters<typeof adapter.execute>[1] = async () => {
      workCalls += 1;
      return { itemId: 'one' };
    };

    const first = await contextStore.run(ctx, () =>
      adapter.execute({ schema: 'sample', payload: { name: 'x' } }, work),
    );
    const replay = await contextStore.run(ctx, () =>
      adapter.execute({ schema: 'sample', payload: { name: 'x' } }, work),
    );

    expect(first.duplicate).toBe(false);
    expect(first.headers['Idempotency-Replayed']).toBe('false');
    expect(replay.duplicate).toBe(true);
    expect(replay.headers['Idempotency-Status']).toBe('DUPLICATE');
    expect(replay.headers['Idempotency-Replayed']).toBe('true');
    expect(replay.body).toEqual(first.body);
    expect(workCalls).toBe(1);
  });

  it('refuses the same key with a different payload', async () => {
    const { runner } = fakeRunner();
    const adapter = new IdempotencyAdapter(runner, new IdempotencyService(contextStore), contextStore);
    const ctx = buildContext({
      tenantId: TENANT,
      userId: USER,
      idempotencyKey: 'key-reuse-1',
      client: 'test',
    });
    const work = async () => ({ ok: true });

    await contextStore.run(ctx, () =>
      adapter.execute({ schema: 'sample', payload: { name: 'first' } }, work),
    );

    const error = await contextStore
      .run(ctx, () => adapter.execute({ schema: 'sample', payload: { name: 'second' } }, work))
      .then(() => null)
      .catch((e: Error) => e);

    expect(error).toBeInstanceOf(IdempotencyKeyReused);
    expect((error as IdempotencyKeyReused).httpStatus).toBe(422);
  });

  it('hashes the payload through the kernel canonical form', async () => {
    const { runner } = fakeRunner();
    const adapter = new IdempotencyAdapter(runner, new IdempotencyService(contextStore), contextStore);
    const ctx = buildContext({
      tenantId: TENANT,
      userId: USER,
      idempotencyKey: 'key-canonical-1',
      client: 'test',
    });
    const work = async () => ({ ok: true });

    await contextStore.run(ctx, () =>
      adapter.execute({ schema: 'sample', payload: { a: 1, b: { c: 2, d: 3 } } }, work),
    );
    const replay = await contextStore.run(ctx, () =>
      adapter.execute({ schema: 'sample', payload: { b: { d: 3, c: 2 }, a: 1 } }, work),
    );

    expect(replay.duplicate).toBe(true);
    expect(payloadHash({ a: 1, b: { c: 2, d: 3 } })).toBe(
      payloadHash({ b: { d: 3, c: 2 }, a: 1 }),
    );
  });
});
