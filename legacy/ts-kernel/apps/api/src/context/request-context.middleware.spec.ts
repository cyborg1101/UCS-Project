import { describe, expect, it } from 'vitest';
import type { Request, Response } from 'express';
import { contextStore } from '@ucs/kernel';
import { createRequestContextMiddleware } from './request-context.middleware';

const VALID_ULID = '01JGZ0000000000000000000AB';

function requestWith(headers: Record<string, string>): Request {
  return { headers } as unknown as Request;
}

describe('request context middleware', () => {
  it('honours a well-formed correlation id and carries the idempotency key', () => {
    let observed: ReturnType<typeof contextStore.get> | undefined;

    createRequestContextMiddleware(contextStore)(
      requestWith({
        'x-correlation-id': VALID_ULID,
        'idempotency-key': ' key-1 ',
      }),
      {} as Response,
      () => {
        observed = contextStore.get();
      },
    );

    expect(observed?.correlation_id).toBe(VALID_ULID);
    expect(observed?.idempotency_key).toBe('key-1');
  });

  it('replaces a malformed correlation id with a server ULID', () => {
    let observed: ReturnType<typeof contextStore.get> | undefined;

    createRequestContextMiddleware(contextStore)(
      requestWith({ 'x-correlation-id': 'not-a-ulid' }),
      {} as Response,
      () => {
        observed = contextStore.get();
      },
    );

    expect(observed?.correlation_id).toMatch(/^[0-9A-HJKMNP-TV-Z]{26}$/);
    expect(observed?.correlation_id).not.toBe('not-a-ulid');
  });

  it('never accepts tenant or user identity from client headers', () => {
    let observed: ReturnType<typeof contextStore.get> | undefined;

    createRequestContextMiddleware(contextStore)(
      requestWith({
        'x-tenant-id': '00000000-0000-7000-8000-0000000000bb',
        'x-tenant-code': 'BB',
        'x-user-id': '00000000-0000-7000-8000-0000000000ff',
        'x-roles': 'admin',
      }),
      {} as Response,
      () => {
        observed = contextStore.get();
      },
    );

    expect(observed?.tenant_id).toBeNull();
    expect(observed?.tenant_code).toBeNull();
    expect(observed?.user_id).toBeNull();
    expect(observed?.roles).toEqual([]);
  });
});
