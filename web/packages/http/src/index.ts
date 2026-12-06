/**
 * @ums/http — the single transport chokepoint for the web apps.
 *
 * DR-W3 (SAD §10.5): the API client is called through `@ums/http` only. This package owns
 * the base URL, the problem+json handling (RFC 9457, SAD §10.6) and the envelope of every
 * call, so no app can bypass it with a bare `fetch`.
 */

import { asMoneyString, type MoneyString } from '@ums/money-time';

/**
 * The path builders are re-exported from `@ums/api-client` so an app can reach them
 * through this package alone. That is what makes DR-W3 enforceable: apps import
 * `@ums/http` and nothing else, so there is exactly one transport path.
 */
export { bff, sync, getBff, postBff, postSync } from '@ums/api-client';
export type { RequestDescriptor } from '@ums/api-client';

/** The only two endpoint families M6 may touch (DR-M3, SAD §10.5). */
export const ALLOWED_PREFIXES = ['/bff', '/sync'] as const;
export type AllowedPrefix = (typeof ALLOWED_PREFIXES)[number];

/** An RFC 9457 problem document, as the server emits it. */
export interface Problem {
  readonly type: string;
  readonly title: string;
  readonly status: number;
  /** `{MODULE}-{nnn}`, e.g. `EXAM-012` (SAD §10.6). */
  readonly code: string;
  readonly correlation_id?: string;
}

export class HttpError extends Error {
  public readonly status: number;
  public readonly problem: Problem | null;

  // Explicit field assignment rather than TS parameter properties: Node's built-in
  // type stripping (used by `node --test` on .ts sources) rejects parameter properties.
  public constructor(status: number, problem: Problem | null) {
    super(problem?.title ?? `HTTP ${status}`);
    this.name = 'HttpError';
    this.status = status;
    this.problem = problem;
  }
}

export interface RequestOptions {
  readonly method?: 'GET' | 'POST' | 'PUT' | 'PATCH' | 'DELETE';
  readonly body?: unknown;
  readonly signal?: AbortSignal;
}

export interface Http {
  get<T>(path: string, options?: RequestOptions): Promise<T>;
  post<T>(path: string, body: unknown, options?: RequestOptions): Promise<T>;
}

/** Reject any path outside the allowed families. Called before every request. */
export function assertAllowedPath(path: string): void {
  const ok = ALLOWED_PREFIXES.some(
    (prefix) => path === prefix || path.startsWith(`${prefix}/`),
  );
  if (!ok) {
    throw new TypeError(
      `@ums/http refuses ${path}: only ${ALLOWED_PREFIXES.join(' and ')} are allowed (DR-M3)`,
    );
  }
}

/** Build an `Http` bound to a base URL. */
export function createHttp(baseUrl: string, fetchImpl: typeof fetch = fetch): Http {
  async function call<T>(path: string, options: RequestOptions): Promise<T> {
    assertAllowedPath(path);
    const headers: Record<string, string> = { Accept: 'application/json' };
    let body: string | undefined;
    if (options.body !== undefined) {
      headers['Content-Type'] = 'application/json';
      body = JSON.stringify(options.body);
    }
    const init: RequestInit = {
      method: options.method ?? 'GET',
      headers,
      ...(body === undefined ? {} : { body }),
      ...(options.signal === undefined ? {} : { signal: options.signal }),
    };
    const response = await fetchImpl(new URL(path, baseUrl).toString(), init);
    if (!response.ok) {
      let problem: Problem | null = null;
      try {
        problem = (await response.json()) as Problem;
      } catch {
        problem = null;
      }
      throw new HttpError(response.status, problem);
    }
    if (response.status === 204) {
      return undefined as T;
    }
    return (await response.json()) as T;
  }

  return {
    get: <T>(path: string, options: RequestOptions = {}) =>
      call<T>(path, { ...options, method: 'GET' }),
    post: <T>(path: string, body: unknown, options: RequestOptions = {}) =>
      call<T>(path, { ...options, method: 'POST', body }),
  };
}

/** Read a money field from a response without letting it become a `number` (DR-W2). */
export function readMoney(payload: Record<string, unknown>, key: string): MoneyString {
  return asMoneyString(payload[key]);
}
