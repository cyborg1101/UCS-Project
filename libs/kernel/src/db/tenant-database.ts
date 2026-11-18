import { Pool, type PoolClient, type PoolConfig } from 'pg';
import {
  NestedTransaction,
  TenantAuthorityMissing,
  TenantOverrideViolation,
  TxBoundaryViolation,
} from '@ucs/shared';
import type { ContextStore } from '../context/request-context';
import { buildContext } from '../context/request-context';
import { isBackgroundAuthority, type BackgroundAuthority } from '../context/background-authority';

/**
 * withTenantTx (K-04).
 *
 * Design rules, all enforced here rather than by convention:
 *  - The raw pool is never exported; callers get a transaction handle only.
 *  - Tenant/user/correlation are set with set_config(..., true) — LOCAL to the
 *    transaction, which is what PgBouncer transaction pooling requires
 *    (SAD §10.2). A session-level SET would leak across borrowers.
 *  - Every transaction carries statement_timeout / lock_timeout /
 *    idle_in_transaction_session_timeout.
 *  - A nested call throws instead of silently opening a second transaction.
 *  - While the transaction is open the context is flagged; external I/O guards
 *    (fetch / module facades / mail) raise TxBoundaryViolation (P-05).
 */
export type Executor = {
  query<T extends Record<string, unknown> = Record<string, unknown>>(
    sql: string,
    params?: unknown[],
  ): Promise<T[]>;
  queryOne<T extends Record<string, unknown> = Record<string, unknown>>(
    sql: string,
    params?: unknown[],
  ): Promise<T | null>;
  execute(sql: string, params?: unknown[]): Promise<number>;
};

export interface TxOptions {
  /** Defaults to the tenant in the active request context. */
  tenantId?: string | null;
  userId?: string | null;
  correlationId?: string | null;
  /** 'interactive' (api) or 'background' (jobs/relay). SAD §10.3. */
  profile?: TxProfile;
  /** Test hook: fake clock for time-dependent work inside the tx. */
  now?: () => Date;
}

export type TxProfile = 'interactive' | 'background';

export interface TimeoutProfile {
  statementTimeoutMs: number;
  lockTimeoutMs: number;
  idleInTransactionMs: number;
}

export const TIMEOUTS: Record<TxProfile, TimeoutProfile> = {
  interactive: {
    statementTimeoutMs: 5_000,
    lockTimeoutMs: 2_000,
    idleInTransactionMs: 10_000,
  },
  background: {
    statementTimeoutMs: 30_000,
    lockTimeoutMs: 5_000,
    idleInTransactionMs: 30_000,
  },
};

export interface TenantDatabaseConfig {
  connectionString: string;
  max?: number;
  applicationName?: string;
  connectionTimeoutMillis?: number;
  idleTimeoutMillis?: number;
  /**
   * ISSUE-003: the only way this instance may open a tenant transaction
   * *outside* an HTTP request. A worker passes
   * `grantBackgroundAuthority({...})`; the test harness and the demo pass
   * `grantTestAuthority({...})`, which refuses to run in production.
   *
   * Without it, `withTenantTx` refuses the no-context path instead of inventing
   * a `client: 'worker'` context and letting the caller choose any tenant.
   */
  backgroundAuthority?: BackgroundAuthority;
}

/** Minimal queryable surface, so a pg client and the pool both fit. */
type RawClient = Pick<PoolClient, 'query' | 'release'>;

function makeExecutor(client: RawClient): Executor {
  return {
    async query<T extends Record<string, unknown>>(sql: string, params: unknown[] = []) {
      const res = await client.query(sql, params);
      return res.rows as T[];
    },
    async queryOne<T extends Record<string, unknown>>(sql: string, params: unknown[] = []) {
      const res = await client.query(sql, params);
      return (res.rows[0] as T | undefined) ?? null;
    },
    async execute(sql: string, params: unknown[] = []) {
      const res = await client.query(sql, params);
      return res.rowCount ?? 0;
    },
  };
}

export interface P05Options {
  /** 'development'|'test' throws, 'production' logs and counts (K04-T05). */
  mode?: 'development' | 'test' | 'production';
  onViolation?: (operation: string) => void;
}

export class TenantDatabase {
  readonly #pool: Pool;
  private readonly store: ContextStore;
  private readonly p05: P05Options;
  /** ISSUE-003: the only grant that may open a non-HTTP tenant transaction. */
  readonly #backgroundAuthority: BackgroundAuthority | undefined;
  violationCount = 0;

  constructor(store: ContextStore, config: TenantDatabaseConfig, p05: P05Options = {}) {
    this.store = store;
    this.p05 = p05;
    this.#backgroundAuthority = config.backgroundAuthority;
    this.#pool = new Pool({
      connectionString: config.connectionString,
      max: config.max ?? 3,
      application_name: config.applicationName ?? 'ums',
      connectionTimeoutMillis: config.connectionTimeoutMillis ?? 1_000,
      idleTimeoutMillis: config.idleTimeoutMillis ?? 30_000,
    } satisfies PoolConfig);
  }

  /** Only used by readiness checks; never hands out a query interface. */
  async healthy(): Promise<boolean> {
    const client = await this.#pool.connect();
    try {
      await client.query('SELECT 1');
      return true;
    } catch {
      return false;
    } finally {
      client.release();
    }
  }

  stats(): { total: number; idle: number; waiting: number } {
    return {
      total: this.#pool.totalCount,
      idle: this.#pool.idleCount,
      waiting: this.#pool.waitingCount,
    };
  }

  async close(): Promise<void> {
    await this.#pool.end();
  }

  /**
   * Run `fn` inside a tenant-scoped transaction.
   * The callback receives only the Executor — never the raw client.
   */
  async withTenantTx<T>(options: TxOptions, fn: (tx: Executor) => Promise<T>): Promise<T> {
    // Background loops (relay, timers, audit chainer) run outside an HTTP
    // request and need an async scope for the P-05 marker and nesting guard.
    // ISSUE-003: that scope is only created when this instance was handed an
    // explicit authority capability. There is no longer an implicit
    // `client: 'worker'` fallback that lets any caller walk in with any tenant.
    if (!this.store.tryGet()) {
      const authority = this.#backgroundAuthority;
      if (!authority) {
        throw new TenantAuthorityMissing({
          reason: 'no_context_and_no_granted_authority',
          tenantId: options.tenantId ?? null,
        });
      }
      const synthetic = buildContext({
        tenantId: options.tenantId ?? null,
        userId: options.userId ?? null,
        correlationId: options.correlationId ?? undefined,
        client: 'worker',
        authority,
      });
      return this.store.run(synthetic, () => this.withTenantTx(options, fn));
    }

    if (this.store.transactionDepth() > 0) throw new NestedTransaction();

    const ctx = this.store.tryGet()!;

    // ISSUE-003: an HTTP/API context is authoritative. A handler may pass the
    // ids it already has (the production call sites do), but it may never pick
    // a *different* tenant, user or correlation id — that would let a request
    // cross the tenant boundary before RLS is even consulted.
    //
    // Background authority is a capability object, not a label: `client` is a
    // diagnostic field and grants nothing. The authority must (a) exist,
    // (b) cover the requested tenant, and (c) the caller must name the tenant —
    // an omitted value is ambiguous and rejected rather than inheriting an
    // ambient tenant. An explicit `null` asks for a tenant-less (global) scope,
    // which is a separate grant.
    // The capability is brand-checked, not merely non-null: a plain object that
    // imitates the shape is not a grant, so it falls through to the strict
    // interactive rules below.
    const authority = isBackgroundAuthority(ctx.authority) ? ctx.authority : null;
    const trustedBackground = authority !== null;
    if (trustedBackground) {
      if (options.tenantId === undefined) {
        throw new TenantOverrideViolation('tenant_id');
      }
      if (!authority!.authorizesTenant(options.tenantId)) {
        throw new TenantAuthorityMissing({
          principal: authority!.principal,
          tenantId: options.tenantId,
          reason: 'tenant_not_granted',
        });
      }
    } else {
      if (options.tenantId != null && options.tenantId !== ctx.tenant_id) {
        throw new TenantOverrideViolation('tenant_id');
      }
      if (options.userId != null && options.userId !== ctx.user_id) {
        throw new TenantOverrideViolation('user_id');
      }
      if (options.correlationId != null && options.correlationId !== ctx.correlation_id) {
        throw new TenantOverrideViolation('correlation_id');
      }
    }

    const tenantId = options.tenantId ?? ctx.tenant_id ?? null;
    const userId = options.userId ?? ctx.user_id ?? null;
    const correlationId = options.correlationId ?? ctx.correlation_id ?? null;
    // An interactive context cannot buy itself background timeouts.
    const effectiveProfile: TxProfile = trustedBackground
      ? (options.profile ?? 'interactive')
      : 'interactive';
    const timeouts = TIMEOUTS[effectiveProfile];

    const client = await this.#pool.connect();
    this.store.enterTransaction();
    try {
      await client.query('BEGIN');

      // PgBouncer-safe: transaction-local settings only (K04-T01, K04-T09).
      await client.query(`SELECT set_config('app.tenant_id', $1, true)`, [tenantId ?? '']);
      await client.query(`SELECT set_config('app.user_id', $1, true)`, [userId ?? '']);
      await client.query(`SELECT set_config('app.correlation_id', $1, true)`, [correlationId ?? '']);

      // K04-T08: timeouts for this transaction only.
      await client.query(`SET LOCAL statement_timeout = ${Number(timeouts.statementTimeoutMs)}`);
      await client.query(`SET LOCAL lock_timeout = ${Number(timeouts.lockTimeoutMs)}`);
      await client.query(
        `SET LOCAL idle_in_transaction_session_timeout = ${Number(timeouts.idleInTransactionMs)}`,
      );

      const result = await fn(makeExecutor(client));
      await client.query('COMMIT');
      return result;
    } catch (err) {
      await client.query('ROLLBACK').catch(() => undefined);
      throw err;
    } finally {
      this.store.exitTransaction();
      client.release();
    }
  }

  /**
   * P-05 guard for external calls (K04-T04 / K04-T05).
   * Call this from injected fetch/module-facade/mail wrappers before acting.
   */
  assertOutsideTransaction(operation: string): void {
    if (this.store.transactionDepth() === 0) return;
    if ((this.p05.mode ?? 'development') === 'production') {
      this.violationCount += 1;
      this.p05.onViolation?.(operation);
      return;
    }
    throw new TxBoundaryViolation(operation);
  }
}
