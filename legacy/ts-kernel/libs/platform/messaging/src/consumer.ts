import { Client } from 'pg';
import type { Logger } from '@ucs/shared';
import { TIMEOUTS } from '@ucs/kernel';
import { schemaIdentifierValidator } from './schema-identifier';

/**
 * Consumer framework (K-09).
 *
 * The correctness rules live in the database; this class expresses the protocol.
 *
 *  - G4  : handler writes, inbox row and cursor advance share ONE transaction per
 *          event, so a failure leaves all three untouched.
 *  - E-07: a crash after handling but before commit replays the event; the inbox
 *          primary key makes the second attempt a no-op.
 *  - E-08: replicas exclude each other with a session advisory lock held for the
 *          whole batch. A row lock released after reading would let both handle
 *          the same events.
 *  - E-09: a forward gap in aggregate_seq parks the event in `parked_event`,
 *          recording why and since when, so the condition is observable rather
 *          than an in-process counter nothing can alert on.
 *  - E-11: a persistently failing event moves to dead_letter, parking only its
 *          aggregate; dlq_replay_aggregate() rewinds the cursor after the fix.
 *
 * ## Why one database session at a time, not a pool
 *
 * The E-08 lock is *session* scoped: it lives and dies with the backend that
 * took it. A pool hands a different borrower to each statement sequence, so the
 * lock would either be taken on a connection we then give away (releasing it
 * invisibly) or re-entered on a connection we already hold (the counter grows
 * and one unlock can never clear it). Owning exactly one session at a time
 * makes the lock's scope identical to the object's scope, and removes the whole
 * class of "released twice" / "released by someone else" bugs by construction:
 * nothing here ever releases a connection back to a pool, because there is no
 * pool. A lost connection is replaced with a fresh session, which re-acquires
 * the lock per batch. `close()` closes the socket, and PostgreSQL drops every
 * session-level lock with it.
 *
 * Consumer state is cross-tenant by nature (a cursor spans every tenant's
 * events), and it must be read before an event — and therefore a tenant — is
 * known. Every such read/write therefore goes through a `sample.consumer_*`
 * SECURITY DEFINER function owned by the NOLOGIN `consumer_reader` role, which
 * the RLS policies admit. Reading `sample.offset` directly here would leave
 * `app.tenant_id` unset, so FORCE RLS would filter every row away and the cursor
 * would stay at 0 forever.
 */
export interface ConsumerConfig {
  connectionString: string;
  /** Consumer name, unique across the cluster; used as the inbox/offset key. */
  name: string;
  /** Module schema that owns this consumer's inbox/offset/dead_letter tables. */
  schema: string;
  /** Event types this consumer subscribes to. */
  subscriptions: string[];
  batchSize?: number;
  pollIntervalMs?: number;
  /** E-11: attempts before dead-lettering. */
  maxAttempts?: number;
  /** K09-T07: alert when an aggregate stays parked longer than this. */
  parkedAlertSeconds?: number;
  logger?: Logger;
}

export interface ConsumedEvent {
  logSeq: number;
  eventId: string;
  tenantId: string;
  producer: string;
  eventType: string;
  eventVersion: number;
  aggregateType: string | null;
  aggregateId: string | null;
  aggregateSeq: number | null;
  payload: Record<string, unknown>;
  correlationId: string | null;
  causationId: string | null;
  occurredAt: Date;
}

/**
 * A handler receives the event plus a tenant-scoped transaction executor. All
 * effects must go through `tx` so they share the inbox/cursor transaction.
 */
export type ConsumerHandler = (event: ConsumedEvent, tx: ConsumerTx) => Promise<void>;

export interface ConsumerTx {
  query<T extends Record<string, unknown> = Record<string, unknown>>(
    sql: string,
    params?: unknown[],
  ): Promise<T[]>;
  execute(sql: string, params?: unknown[]): Promise<number>;
}

export type BatchOutcome =
  | { kind: 'idle' }
  | { kind: 'lost-lock' }
  | {
      kind: 'processed';
      handled: number;
      parked: number;
      deadLettered: number;
      /** Events whose handler failed and must be retried on a later poll. */
      retried: number;
    };

interface LogRow {
  log_seq: string;
  event_id: string;
  tenant_id: string;
  producer: string;
  event_type: string;
  event_version: number;
  aggregate_type: string | null;
  aggregate_id: string | null;
  aggregate_seq: string | null;
  payload: Record<string, unknown>;
  correlation_id: string | null;
  causation_id: string | null;
  occurred_at: Date;
}

function toEvent(r: LogRow): ConsumedEvent {
  return {
    logSeq: Number(r.log_seq),
    eventId: r.event_id,
    tenantId: r.tenant_id,
    producer: r.producer,
    eventType: r.event_type,
    eventVersion: r.event_version,
    aggregateType: r.aggregate_type,
    aggregateId: r.aggregate_id,
    aggregateSeq: r.aggregate_seq === null ? null : Number(r.aggregate_seq),
    payload: r.payload,
    correlationId: r.correlation_id,
    causationId: r.causation_id,
    occurredAt: r.occurred_at,
  };
}

/**
 * K09-T08: exponential backoff with jitter, 1s .. 5min.
 *
 * The ceiling is applied to the FINAL value, after jitter. Capping only the
 * base would let the +30% jitter push a long-delay retry past five minutes,
 * which silently breaks the documented contract.
 */
export function backoffDelayMs(attempt: number, random: () => number = Math.random): number {
  const base = Math.min(1000 * 2 ** Math.max(0, attempt - 1), 300_000);
  const jitter = base * 0.3 * (random() * 2 - 1);
  return Math.max(0, Math.min(300_000, Math.round(base + jitter)));
}

export const MAX_ATTEMPTS = 10;

/**
 * A `stop()`-interruptible wait.
 *
 * The retry loop used to `await new Promise(r => setTimeout(r, delay))`, and
 * `stop()` only flipped a boolean. A consumer in a deep backoff therefore held
 * shutdown hostage for up to the 300 000 ms ceiling, because the loop could not
 * observe `#stopped` until the sleep finished. Resolution here is driven by
 * either the timer or `cancel()`, so the loop returns to its `while` condition
 * immediately.
 *
 * Cancellation is terminal: after `stop()` the loop must never sleep again, so
 * every later `wait()` resolves at once.
 */
export class InterruptibleDelay {
  #timer: NodeJS.Timeout | null = null;
  #resolve: (() => void) | null = null;
  #cancelled = false;

  /** True while a wait is outstanding (used by tests). */
  get pending(): boolean {
    return this.#timer !== null;
  }

  get cancelled(): boolean {
    return this.#cancelled;
  }

  wait(ms: number): Promise<void> {
    if (this.#cancelled) return Promise.resolve();
    if (this.#timer !== null) {
      throw new Error('InterruptibleDelay.wait called while a wait is already pending');
    }
    return new Promise<void>((resolve) => {
      this.#resolve = resolve;
      this.#timer = setTimeout(() => this.#settle(), ms);
      // A retry wait must not be the only thing keeping the process alive:
      // shutdown should not have to wait out a backoff.
      this.#timer.unref?.();
    });
  }

  cancel(): void {
    this.#cancelled = true;
    this.#settle();
  }

  #settle(): void {
    if (this.#timer !== null) {
      clearTimeout(this.#timer);
      this.#timer = null;
    }
    const resolve = this.#resolve;
    this.#resolve = null;
    resolve?.();
  }
}

/**
 * Failure classes used to decide whether an event is retried or moved to the
 * dead-letter table. Only `temporary` and `connection` failures are retryable:
 * a malformed payload (contract) or a broken handler query (permanent) will not
 * change on a later attempt, so retrying it only delays operator visibility.
 */
export type FailureClass = 'temporary' | 'permanent' | 'contract' | 'connection';

/** A handler rejects an event contract (bad payload/schema), so retrying is pointless. */
export class ConsumerContractError extends Error {
  readonly code = 'CONSUMER_CONTRACT_VIOLATION';
  constructor(message: string) {
    super(message);
    this.name = 'ConsumerContractError';
  }
}

/** The database connection is gone; the event itself is not at fault. */
export class ConsumerConnectionError extends Error {
  readonly code = 'CONSUMER_CONNECTION_LOST';
  constructor(message: string) {
    super(message);
    this.name = 'ConsumerConnectionError';
  }
}

/** SQLSTATE class 08 plus the common socket errors raised by `pg`. */
const CONNECTION_SQLSTATES = new Set([
  '08000',
  '08001',
  '08003',
  '08004',
  '08006',
  '53300',
  '57P01',
  '57P02',
  '57P03',
]);

const CONNECTION_SYSCALL_CODES = new Set([
  'ECONNRESET',
  'ECONNREFUSED',
  'EPIPE',
  'ETIMEDOUT',
  'ENOTFOUND',
  'EHOSTUNREACH',
  'ENETUNREACH',
]);

function errorCode(err: unknown): string | undefined {
  const code = (err as { code?: unknown } | null | undefined)?.code;
  return typeof code === 'string' ? code : undefined;
}

/** True when the failure means the backend connection is no longer usable. */
export function isConnectionFailure(err: unknown): boolean {
  if (err instanceof ConsumerConnectionError) return true;
  const code = errorCode(err);
  if (code) {
    if (CONNECTION_SQLSTATES.has(code) || code.startsWith('08')) return true;
    if (CONNECTION_SYSCALL_CODES.has(code)) return true;
  }
  const message = String((err as { message?: unknown } | null | undefined)?.message ?? '');
  return /connection (?:terminated|closed|lost|error)|not queryable|server closed the connection|terminating connection/i.test(
    message,
  );
}

/**
 * Classify a handler failure. Unknown errors are `temporary` so that the
 * existing max-attempts/dead-letter path remains the safe default for poison
 * events.
 */
export function classifyFailure(err: unknown): FailureClass {
  if (isConnectionFailure(err)) return 'connection';

  const code = errorCode(err);
  const name = (err as { name?: unknown } | null | undefined)?.name;
  // 22xxx = data exception: the payload/value itself is invalid, so it will
  // never become valid on retry.
  if (
    err instanceof ConsumerContractError ||
    code === 'CONSUMER_CONTRACT_VIOLATION' ||
    name === 'ConsumerContractError' ||
    name === 'ZodError' ||
    (code !== undefined && /^22/.test(code))
  ) {
    return 'contract';
  }

  // 42xxx = undefined object or syntax, 28xxx = authorization, 3D/3F = missing
  // schema/object. None of these become valid on retry either.
  if (code && /^(?:28|42|3D|3F)/.test(code)) return 'permanent';

  return 'temporary';
}

export interface ParkedAggregate {
  consumer: string;
  aggregateId: string;
  aggregateSeq: number;
  expectedSeq: number;
  parkedAt: Date;
  ageSeconds: number;
}

export class Consumer {
  /** Replaced on every reconnect: a dead backend cannot be revived. */
  #client: Client;
  readonly #config: Required<Omit<ConsumerConfig, 'connectionString' | 'logger'>> & {
    connectionString: string;
    logger?: Logger;
  };
  readonly #handler: ConsumerHandler;
  #connected = false;
  #closed = false;
  #stopped = false;
  /** Truth of "this session currently holds the advisory lock" — never inferred
   *  from which object we happened to be handed. Reset whenever the connection
   *  dies, because PostgreSQL drops the session lock with the backend. */
  #lockHeld = false;
  #polling = false;
  /** Increments on every connection loss. An in-flight batch compares its
   *  captured epoch before COMMIT so it cannot write through a dead session. */
  #connectionEpoch = 0;
  #batchEpoch: number | null = null;
  /** Re-register subscriptions and the cursor after a reconnect (idempotent). */
  #needsResubscribe = true;
  /** Consecutive failed cycles, used by the exponential retry delay. */
  #failureStreak = 0;
  /** Cancelled by stop(), so a retry wait never delays shutdown. */
  readonly #retryWait = new InterruptibleDelay();
  /** Set when the run loop exits because of a fatal, non-retryable error. */
  #fatalError: Error | null = null;
  /** True once run() has returned, for any reason. */
  #finished = false;

  constructor(config: ConsumerConfig, handler: ConsumerHandler) {
    // ISSUE-011: the module schema is interpolated into SQL throughout this
    // class, so validate it against the allowlist before constructing a client.
    schemaIdentifierValidator.assertValid(config.schema);
    this.#config = {
      batchSize: 50,
      pollIntervalMs: 500,
      maxAttempts: MAX_ATTEMPTS,
      parkedAlertSeconds: 300,
      ...config,
    };
    this.#handler = handler;
    this.#client = this.#newClient();
    this.#attachErrorHandler(this.#client);
  }

  /** True while the consumer believes it has a live backend connection. */
  get connected(): boolean {
    return this.#connected;
  }

  /**
   * Effective sleep between poll cycles: normal cadence while healthy, and the
   * exponential backoff (with jitter/cap) while consecutive cycles fail.
   */
  nextPollDelayMs(consecutiveFailures: number, random: () => number = Math.random): number {
    return consecutiveFailures <= 0
      ? this.#config.pollIntervalMs
      : backoffDelayMs(consecutiveFailures, random);
  }

  async close(): Promise<void> {
    if (this.#closed) return;
    this.#closed = true;
    if (this.#connected) await this.#unlock();
    this.#connected = false;
    this.#lockHeld = false;
    // end() closes the socket; PostgreSQL drops every session-level lock with
    // the backend, so there is nothing left to release and nothing that can be
    // released twice.
    await this.#client.end().catch(() => undefined);
  }

  stop(): void {
    // Cooperative shutdown: the loop exits after the batch in flight. A lock is
    // per batch here, so there is no long-lived lease to wait for.
    this.#stopped = true;
    // Release any retry sleep immediately. Without this a stop() during a deep
    // backoff waited for the full interval (up to the 5-minute ceiling).
    this.#retryWait.cancel();
  }

  /**
   * Non-null once the run loop exited because of a fatal, non-retryable error.
   *
   * `run()` used to reject and the rejection was only logged, which left the
   * worker looking healthy while a required consumer had silently stopped
   * consuming. The registry reads this to surface a degraded state.
   */
  get fatalError(): Error | null {
    return this.#fatalError;
  }

  /** True once run() has returned or thrown for any reason. */
  get finished(): boolean {
    return this.#finished;
  }

  /**
   * True while the loop is sleeping off a retry backoff.
   *
   * Exposed for observability: an operator (or a test) can tell "idle between
   * polls" apart from "sleeping 4 minutes because it keeps failing".
   */
  get retryPending(): boolean {
    return this.#retryWait.pending;
  }

  /** Register this consumer's subscriptions (idempotent). */
  async subscribe(): Promise<void> {
    await this.#withConnectionRecovery(() => this.#registerSubscriptions());
  }

  /** One batch. Public so tests drive it deterministically. */
  async pollOnce(): Promise<BatchOutcome> {
    if (this.#closed) throw new Error('consumer is closed');
    if (this.#polling) {
      // The batch owns an explicit transaction and a session lock; running two
      // at once on one connection would interleave them. Callers that need
      // concurrency create another Consumer (E-08 covers that case).
      throw new Error(`consumer '${this.#config.name}' already has a batch in flight`);
    }
    this.#polling = true;
    try {
      try {
        return await this.#pollBatch();
      } catch (err) {
        // The connection died mid-poll. PostgreSQL has already rolled back the
        // open event transaction and dropped the session advisory lock; the DB
        // inbox/cursor make replay safe. Reconnect once and re-run the batch so
        // a transient outage does not require a process restart.
        if (!isConnectionFailure(err)) throw err;
        this.#markDisconnected();
        this.#config.logger?.warn({ err }, 'consumer connection lost; reconnecting');
        await this.#ensureConnected();
        return await this.#pollBatch();
      }
    } finally {
      // The lock is per batch, so it is always given back here — on the very
      // session that took it.
      await this.#unlock();
      this.#polling = false;
    }
  }

  async run(): Promise<void> {
    try {
      try {
        await this.subscribe();
      } catch (err) {
        // A database that is still starting/restarting must not kill the loop:
        // the next cycle reconnects and re-registers subscriptions idempotently.
        // Any other failure (bad configuration, invalid contract) is fatal.
        if (!isConnectionFailure(err)) {
          this.#recordFatal(err);
          throw err;
        }
        this.#markDisconnected();
        this.#config.logger?.warn({ err }, 'consumer subscribe failed; will retry');
      }
      while (!this.#stopped) {
        try {
          const outcome = await this.pollOnce();
          // Only a cycle that actually left an event for retry (or threw) feeds
          // the backoff. Idle, lost-lock and fully-successful cycles reset it.
          if (outcome.kind === 'processed' && outcome.retried > 0) {
            this.#failureStreak += 1;
          } else {
            this.#failureStreak = 0;
          }
        } catch (err) {
          if (isConnectionFailure(err)) this.#markDisconnected();
          this.#failureStreak += 1;
          this.#config.logger?.error({ err }, 'consumer batch failed');
        }
        if (!this.#stopped) {
          const delay = this.nextPollDelayMs(this.#failureStreak);
          // stop() cancels this wait, so shutdown never blocks on a backoff.
          await this.#retryWait.wait(delay);
        }
      }
    } finally {
      this.#finished = true;
    }
  }

  /**
   * Record a fatal exit and log it at error level.
   *
   * The run loop deliberately does not restart itself: a configuration or
   * contract error reproduces on every attempt, so an automatic retry loop
   * would only spin. The owning runtime observes `fatalError` and reports
   * degraded health instead of looking healthy.
   */
  #recordFatal(err: unknown): void {
    const fatal = err instanceof Error ? err : new Error(String(err));
    this.#fatalError = fatal;
    this.#config.logger?.error(
      { consumer: this.#config.name, err: fatal },
      'consumer stopped on a fatal error; it will not restart automatically',
    );
  }

  /** K09-T07: aggregates parked longer than the alert threshold. */
  async staleAggregates(): Promise<ParkedAggregate[]> {
    const parked = await this.parkedAggregates();
    return parked.filter((p) => p.ageSeconds >= this.#config.parkedAlertSeconds);
  }

  async parkedAggregates(): Promise<ParkedAggregate[]> {
    return this.#withConnectionRecovery(async () => {
      const res = await this.#client.query<{
        consumer: string;
        aggregate_id: string;
        aggregate_seq: string;
        expected_seq: string;
        parked_at: Date;
        age_seconds: string;
      }>(`SELECT * FROM ${this.#config.schema}.parked_for_consumer($1)`, [this.#config.name]);
      return res.rows.map((r) => ({
        consumer: r.consumer,
        aggregateId: r.aggregate_id,
        aggregateSeq: Number(r.aggregate_seq),
        expectedSeq: Number(r.expected_seq),
        parkedAt: r.parked_at,
        ageSeconds: Number(r.age_seconds),
      }));
    });
  }

  async #pollBatch(): Promise<BatchOutcome> {
    await this.#ensureConnected();
    // A reconnect gets a fresh session: re-register subscriptions and ensure
    // the cursor row on that session before taking its advisory lock.
    if (this.#needsResubscribe) await this.#registerSubscriptions();

    // E-08: the lock spans the whole batch, not one statement.
    if (!(await this.#tryLock())) return { kind: 'lost-lock' };
    this.#batchEpoch = this.#connectionEpoch;

    const headRes = await this.#client.query<{ max_log_seq: string }>(
      `SELECT messaging.max_log_seq()::text AS max_log_seq`,
    );
    await this.#client.query(`SELECT ${this.#config.schema}.consumer_ensure($1, $2)`, [
      this.#config.name,
      Number(headRes.rows[0]?.max_log_seq ?? 0),
    ]);

    const offsetRes = await this.#client.query<{ consumer_offset: string }>(
      `SELECT ${this.#config.schema}.consumer_offset($1) AS consumer_offset`,
      [this.#config.name],
    );
    const offset = Number(offsetRes.rows[0]?.consumer_offset ?? 0);

    const events = await this.#client.query<LogRow>(
      `SELECT * FROM messaging.read_subscribed($1, $2, $3)`,
      [this.#config.name, offset, this.#config.batchSize],
    );
    if ((events.rowCount ?? 0) === 0) return { kind: 'idle' };

    let handled = 0;
    let parked = 0;
    let deadLettered = 0;
    let retried = 0;
    /**
     * Earliest log_seq that must be attempted again (K09-T02 partial failure).
     * Later events may legitimately be handled — a poison event holds back
     * only its own aggregate — but the cursor must never move past the
     * failure, because the cursor only moves forward and the retry would
     * otherwise never happen.
     */
    let blockedAt: number | null = null;

    for (const row of events.rows) {
      const event = toEvent(row);

      if (await this.#isParked(event)) {
        parked += 1;
        continue;
      }

      // An event that already exhausted its attempts is finished: it waits for
      // an operator (dlq_replay_aggregate / dlq_skip). Re-running the handler
      // on every rewind would just burn attempts and repeat side effects.
      if (await this.#isDeadLettered(event)) {
        await this.#advance(event.logSeq);
        continue;
      }

      const state = await this.#aggregateState(event);
      if (state.kind === 'gap') {
        await this.#park(event, state.expected);
        parked += 1;
        // Everything after a gap must wait: advancing past it would apply a
        // later state on top of a missing one.
        break;
      }
      if (state.kind === 'duplicate') {
        // K09-T06: a repeated or older sequence is already applied. Move the
        // cursor past it, but never run the handler a second time.
        await this.#advance(event.logSeq);
        handled += 1;
        continue;
      }

      const result = await this.#handleOne(event);
      if (result === 'ok' || result === 'duplicate') {
        handled += 1;
      } else if (result === 'dead') {
        deadLettered += 1;
      } else {
        retried += 1;
        if (blockedAt === null || event.logSeq < blockedAt) {
          // Not exhausted yet: remember the position and keep draining, so one
          // poison event cannot stall every other tenant's events.
          blockedAt = event.logSeq;
        }
      }
    }

    if (blockedAt !== null) {
      // Hand the failed position back to the next poll. Effects already
      // applied in this batch stay applied; the inbox key makes their replay
      // a no-op, so rewinding costs nothing.
      await this.#client.query(`SELECT ${this.#config.schema}.consumer_rewind($1, $2)`, [
        this.#config.name,
        blockedAt - 1,
      ]);
    }

    return { kind: 'processed', handled, parked, deadLettered, retried };
  }

  #newClient(): Client {
    return new Client({
      connectionString: this.#config.connectionString,
      application_name: `ums-consumer-${this.#config.name}`,
    });
  }

  #attachErrorHandler(client: Client): void {
    client.on('error', (err) => {
      // Ignore late errors from a client we already replaced by a reconnect.
      if (this.#client !== client) return;
      this.#config.logger?.warn({ err }, 'consumer connection error');
      this.#markDisconnected();
    });
  }

  #markDisconnected(): void {
    if (!this.#connected && !this.#lockHeld) return;
    // The backend is gone, so PostgreSQL has already released the session lock.
    // Never query it to "unlock" again; just stop believing we hold it.
    this.#connected = false;
    this.#lockHeld = false;
    this.#connectionEpoch += 1;
    this.#needsResubscribe = true;
  }

  async #ensureConnected(): Promise<void> {
    if (this.#closed) throw new Error('consumer is closed');
    if (this.#connected) return;

    // A dead backend cannot be revived: replace it with a fresh Client.
    const previous = this.#client;
    previous.removeAllListeners('error');
    await previous.end().catch(() => undefined);

    const client = this.#newClient();
    this.#attachErrorHandler(client);
    this.#client = client;
    this.#lockHeld = false;
    try {
      await client.connect();
      this.#connected = true;
      this.#needsResubscribe = true;
    } catch (err) {
      this.#markDisconnected();
      throw err;
    }
  }

  async #registerSubscriptions(): Promise<void> {
    await this.#ensureConnected();
    for (const type of this.#config.subscriptions) {
      await this.#client.query(`SELECT messaging.subscribe($1, $2)`, [
        this.#config.name,
        type,
      ]);
    }
    const head = await this.#client.query<{ max_log_seq: string }>(
      `SELECT messaging.max_log_seq()::text AS max_log_seq`,
    );
    // Subscribe at head on first use: a consumer that starts today must not
    // replay the whole history of its event types. consumer_ensure is
    // ON CONFLICT DO NOTHING, so a reconnect never rewinds an existing cursor.
    await this.#client.query(`SELECT ${this.#config.schema}.consumer_ensure($1, $2)`, [
      this.#config.name,
      Number(head.rows[0]?.max_log_seq ?? 0),
    ]);
    this.#needsResubscribe = false;
  }

  async #withConnectionRecovery<T>(operation: () => Promise<T>): Promise<T> {
    await this.#ensureConnected();
    try {
      return await operation();
    } catch (err) {
      if (!isConnectionFailure(err)) throw err;
      this.#markDisconnected();
      await this.#ensureConnected();
      return await operation();
    }
  }

  #lockKey(): string {
    return `${this.#config.schema}.consumer.${this.#config.name}`;
  }

  async #tryLock(): Promise<boolean> {
    // Advisory locks are re-entrant per session: a second pg_try_advisory_lock on
    // the same backend increments a counter that a single unlock cannot clear.
    // The flag is the guard, so the lock is taken exactly once per batch.
    if (this.#lockHeld) return true;
    const res = await this.#client.query<{ locked: boolean }>(
      `SELECT pg_try_advisory_lock(hashtextextended($1, 0)) AS locked`,
      [this.#lockKey()],
    );
    this.#lockHeld = res.rows[0]?.locked ?? false;
    return this.#lockHeld;
  }

  async #unlock(): Promise<void> {
    if (!this.#lockHeld || !this.#connected) return;
    this.#lockHeld = false;
    await this.#client
      .query(`SELECT pg_advisory_unlock(hashtextextended($1, 0))`, [this.#lockKey()])
      .catch(() => undefined);
  }

  async #advance(logSeq: number): Promise<void> {
    await this.#client.query(`SELECT ${this.#config.schema}.consumer_advance($1, $2)`, [
      this.#config.name,
      logSeq,
    ]);
  }

  /**
   * Classify the event against the aggregate's progress.
   *
   *  - 'ok'        : it is exactly the next sequence, so apply it.
   *  - 'gap'       : it jumps forward, so park it and wait for the hole.
   *  - 'duplicate' : it is at or below what was already applied, so skip it.
   *
   * Collapsing 'duplicate' into 'ok' would re-apply the effect; collapsing
   * 'gap' into 'ok' would apply a later state on top of a missing one.
   */
  async #aggregateState(
    event: ConsumedEvent,
  ): Promise<{ kind: 'ok' | 'duplicate' } | { kind: 'gap'; expected: number }> {
    if (!event.aggregateId || event.aggregateSeq === null) return { kind: 'ok' };
    const r = await this.#client.query<{ consumer_applied_seq: string | null }>(
      `SELECT ${this.#config.schema}.consumer_applied_seq($1, $2) AS consumer_applied_seq`,
      [this.#config.name, event.aggregateId],
    );
    const applied = r.rows[0]?.consumer_applied_seq;
    const expected = applied === null || applied === undefined ? 1 : Number(applied) + 1;
    if (event.aggregateSeq < expected) return { kind: 'duplicate' };
    if (event.aggregateSeq > expected) return { kind: 'gap', expected };
    return { kind: 'ok' };
  }

  async #isParked(event: ConsumedEvent): Promise<boolean> {
    const r = await this.#client.query<{ consumer_is_parked: boolean }>(
      `SELECT ${this.#config.schema}.consumer_is_parked($1, $2) AS consumer_is_parked`,
      [this.#config.name, event.eventId],
    );
    return r.rows[0]?.consumer_is_parked ?? false;
  }

  async #isDeadLettered(event: ConsumedEvent): Promise<boolean> {
    const r = await this.#client.query<{ consumer_is_dead: boolean }>(
      `SELECT ${this.#config.schema}.consumer_is_dead($1, $2, $3) AS consumer_is_dead`,
      [this.#config.name, event.eventId, this.#config.maxAttempts],
    );
    return r.rows[0]?.consumer_is_dead ?? false;
  }

  async #park(event: ConsumedEvent, expected: number): Promise<void> {
    await this.#client.query(
      `SELECT ${this.#config.schema}.consumer_park($1,$2,$3,$4,$5,$6,$7)`,
      [
        this.#config.name,
        event.eventId,
        event.tenantId,
        event.aggregateId,
        event.aggregateSeq,
        expected,
        event.logSeq,
      ],
    );
  }

  /**
   * The batch captured the connection epoch it started on. If the backend died
   * while the handler was running, do not COMMIT through it — PostgreSQL has
   * rolled the transaction back, and a reconnect will replay from the cursor.
   */
  #assertConnectionLive(): void {
    if (!this.#connected || this.#batchEpoch !== this.#connectionEpoch) {
      throw new ConsumerConnectionError('consumer connection lost during batch');
    }
  }

  async #handleOne(event: ConsumedEvent): Promise<'ok' | 'duplicate' | 'dead' | 'retry'> {
    this.#assertConnectionLive();
    const t = TIMEOUTS.background;
    // G4 / E-07: handler effects + inbox + cursor advance in a single tx.
    await this.#client.query('BEGIN');
    let inTx = true;
    try {
      await this.#client.query(`SELECT set_config('app.tenant_id', $1, true)`, [event.tenantId]);
      await this.#client.query(`SELECT set_config('app.correlation_id', $1, true)`, [
        event.correlationId ?? '',
      ]);
      await this.#client.query(`SET LOCAL statement_timeout = ${Number(t.statementTimeoutMs)}`);
      await this.#client.query(`SET LOCAL lock_timeout = ${Number(t.lockTimeoutMs)}`);

      const seen = await this.#client.query<{ consumer_seen: boolean }>(
        `SELECT ${this.#config.schema}.consumer_seen($1, $2) AS consumer_seen`,
        [this.#config.name, event.eventId],
      );
      if (seen.rows[0]?.consumer_seen) {
        // Idempotent replay: advance the cursor, do not re-run the handler.
        await this.#advance(event.logSeq);
        this.#assertConnectionLive();
        await this.#client.query('COMMIT');
        inTx = false;
        return 'duplicate';
      }

      const client = this.#client;
      const tx: ConsumerTx = {
        async query<T extends Record<string, unknown>>(sql: string, params: unknown[] = []) {
          const res = await client.query(sql, params);
          return res.rows as T[];
        },
        async execute(sql: string, params: unknown[] = []) {
          const res = await client.query(sql, params);
          return res.rowCount ?? 0;
        },
      };

      await this.#handler(event, tx);

      await this.#client.query(
        `SELECT ${this.#config.schema}.consumer_record($1,$2,$3,$4,$5,$6)`,
        [
          this.#config.name,
          event.eventId,
          event.tenantId,
          event.aggregateId,
          event.aggregateSeq,
          event.logSeq,
        ],
      );

      // A gap filled by this event unblocks the aggregate's followers.
      if (event.aggregateId && event.aggregateSeq !== null) {
        const rel = await this.#client.query<{ consumer_release_followers: string | null }>(
          `SELECT ${this.#config.schema}.consumer_release_followers($1,$2,$3) AS consumer_release_followers`,
          [this.#config.name, event.aggregateId, event.aggregateSeq],
        );
        const earliest = rel.rows[0]?.consumer_release_followers;
        if (earliest !== null && earliest !== undefined) {
          // Rewind so the followers are re-read, in order, on the next poll.
          await this.#client.query(`SELECT ${this.#config.schema}.consumer_rewind($1, $2)`, [
            this.#config.name,
            Number(earliest) - 1,
          ]);
        }
      }

      this.#assertConnectionLive();
      await this.#client.query('COMMIT');
      inTx = false;
      return 'ok';
    } catch (err) {
      if (inTx) await this.#client.query('ROLLBACK').catch(() => undefined);
      // A connection failure says nothing about the event: reconnect and replay
      // it instead of counting an attempt against it.
      if (isConnectionFailure(err)) throw err;

      const failure = classifyFailure(err);
      const retryable = failure === 'temporary';
      const exhausted = await this.#deadLetter(event, err as Error, !retryable);
      // Only an exhausted (or immediately non-retryable) event may be skipped
      // past; anything else must be retried at the same position.
      return exhausted ? 'dead' : 'retry';
    }
  }

  /**
   * E-11: after maxAttempts the event goes to dead_letter, holding back only
   * its aggregate. A non-retryable (contract/permanent) failure is dead-lettered
   * immediately so it does not burn attempts on a condition that cannot change.
   */
  async #deadLetter(event: ConsumedEvent, err: Error, force = false): Promise<boolean> {
    try {
      const res = await this.#client.query<{ consumer_dead_letter: number }>(
        `SELECT ${this.#config.schema}.consumer_dead_letter($1,$2,$3,$4,$5,$6::jsonb,$7,$8) AS consumer_dead_letter`,
        [
          this.#config.name,
          event.eventId,
          event.tenantId,
          event.aggregateId,
          event.aggregateSeq,
          JSON.stringify(event.payload),
          err.message,
          event.logSeq,
        ],
      );
      const attempts = Number(res.rows[0]?.consumer_dead_letter ?? 0);
      if (force || attempts >= this.#config.maxAttempts) {
        // Only this aggregate is held back; advance past this event so the rest
        // of the log keeps flowing. Followers of the same aggregate then park on
        // their own forward gap, which is what makes the stall observable.
        await this.#advance(event.logSeq);
        return true;
      }
      return false;
    } catch (e) {
      if (isConnectionFailure(e)) throw e;
      this.#config.logger?.error({ err: e }, 'failed to dead-letter event');
      return false;
    }
  }
}
