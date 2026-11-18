import 'reflect-metadata';
import { describe, expect, it, vi } from 'vitest';
import { Idempotent, type Executor } from '@ucs/kernel';
import { lastValueFrom, of } from 'rxjs';
import type { CallHandler, ExecutionContext } from '@nestjs/common';
import type { IdempotencyAdapter } from './idempotency.adapter';
import {
  IdempotencyInterceptor,
  currentIdempotencyTx,
} from './idempotency.interceptor';

const TX = { marker: 'tx' } as unknown as Executor;

function fakeContext(
  handler: (...args: never[]) => unknown,
  request: unknown,
  response: unknown,
): ExecutionContext {
  return {
    getHandler: () => handler,
    switchToHttp: () => ({
      getRequest: () => request,
      getResponse: () => response,
    }),
  } as unknown as ExecutionContext;
}

function fakeResponse() {
  return { setHeader: vi.fn() };
}

function callHandler(value: unknown): CallHandler {
  return { handle: () => of(value) };
}

function makeInterceptor(adapter: IdempotencyAdapter): IdempotencyInterceptor {
  return new IdempotencyInterceptor(adapter);
}

describe('IdempotencyInterceptor', () => {
  it('passes through handlers that are not marked @Idempotent', async () => {
    const execute = vi.fn();
    const adapter = { execute } as unknown as IdempotencyAdapter;
    const interceptor = makeInterceptor(adapter);
    const handler = () => 'plain';
    const response = fakeResponse();

    const observable = await interceptor.intercept(
      fakeContext(handler, { body: {} }, response),
      callHandler({ ok: true }),
    );

    expect(await lastValueFrom(observable)).toEqual({ ok: true });
    expect(execute).not.toHaveBeenCalled();
    expect(response.setHeader).not.toHaveBeenCalled();
  });

  it('binds the body, runs the handler inside the transaction and returns replay headers', async () => {
    const seen: { tx?: Executor } = {};
    const execute = vi.fn(
      async (
        _command: unknown,
        work: (tx: Executor) => Promise<unknown>,
      ) => {
        const body = await work(TX);
        return {
          body,
          duplicate: true,
          headers: { 'Idempotency-Key': 'k-1', 'Idempotency-Status': 'DUPLICATE' },
        };
      },
    );
    const adapter = { execute } as unknown as IdempotencyAdapter;

    class Writes {
      @Idempotent({ schema: 'sample' })
      create(): unknown {
        seen.tx = currentIdempotencyTx();
        return { created: true };
      }
    }

    const interceptor = makeInterceptor(adapter);
    const response = fakeResponse();
    const observable = await interceptor.intercept(
      fakeContext(Writes.prototype.create, { body: { name: 'x' } }, response),
      { handle: () => of(Writes.prototype.create.call(new Writes())) },
    );

    expect(await lastValueFrom(observable)).toEqual({ created: true });
    expect(execute).toHaveBeenCalledWith(
      { schema: 'sample', payload: { name: 'x' } },
      expect.any(Function),
    );
    expect(seen.tx).toBe(TX);
    expect(response.setHeader).toHaveBeenCalledWith('Idempotency-Key', 'k-1');
    expect(response.setHeader).toHaveBeenCalledWith('Idempotency-Status', 'DUPLICATE');
  });

  it('forwards an endpoint retention override', async () => {
    const execute = vi.fn(async (_command: unknown, work: (tx: Executor) => Promise<unknown>) => ({
      body: await work(TX),
      duplicate: false,
      headers: {},
    }));
    const adapter = { execute } as unknown as IdempotencyAdapter;

    class Writes {
      @Idempotent({ schema: 'sample', ttlHours: 12 })
      create(): unknown {
        return { ok: true };
      }
    }

    await interceptorIntercept(adapter, Writes.prototype.create);

    expect(execute).toHaveBeenCalledWith(
      { schema: 'sample', payload: null, ttlHours: 12 },
      expect.any(Function),
    );
  });

  it('refuses the transaction accessor outside an @Idempotent handler', () => {
    expect(() => currentIdempotencyTx()).toThrow(/outside an @Idempotent handler/);
  });
});

async function interceptorIntercept(
  adapter: IdempotencyAdapter,
  handler: (...args: never[]) => unknown,
): Promise<void> {
  const interceptor = makeInterceptor(adapter);
  const observable = await interceptor.intercept(
    fakeContext(handler, {}, fakeResponse()),
    callHandler(undefined),
  );
  await lastValueFrom(observable);
}
