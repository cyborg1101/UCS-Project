import { Inject, Injectable, type OnApplicationShutdown } from '@nestjs/common';
import type { Logger } from '@ucs/shared';
import type { Pool } from 'pg';
import { WORKER_LOGGER, WorkerConfigService } from '../worker-config.service';
import { createBackgroundPool } from './background-db';
import { PeriodicLoop } from './periodic-loop';

/**
 * K-12 kernel timer loop.
 *
 * Runs as `app_kernel` (SAD §10.4 scheduler pool: 1 client, limit 4). Each tick
 * calls `kernel.publish_due_jobs()` inside one transaction. The database owns
 * exactly-once: `FOR UPDATE SKIP LOCKED` excludes a second scheduler, and the
 * Outbox insert plus the schedule advance/delete commit together.
 *
 * This loop never executes module work. It only materialises `kernel.job_due`
 * rows in `kernel.outbox`, which the Relay drains like any other producer.
 */
@Injectable()
export class TimerLoopService implements OnApplicationShutdown {
  readonly #logger: Logger;
  readonly #pool: Pool;
  readonly #loop: PeriodicLoop;
  #closed = false;

  constructor(
    @Inject(WorkerConfigService) config: WorkerConfigService,
    @Inject(WORKER_LOGGER) logger: Logger,
  ) {
    this.#logger = logger.child({ component: 'timer' });
    this.#pool = createBackgroundPool(config.value.databaseUrlKernel, 'ums-worker-timer');
    this.#loop = new PeriodicLoop({
      name: 'timer',
      intervalMs: config.value.kernelIntervalMs,
      logger: this.#logger,
      tick: () => this.#tick(),
    });
  }

  start(): void {
    this.#loop.start();
  }

  /**
   * Run exactly one publication pass and await it.
   *
   * `PeriodicLoop.start()` fires its first tick fire-and-forget, so the runtime
   * cannot rely on call order to guarantee "timers published before the relay's
   * first scan". This awaited pass makes that ordering real: the relay loop is
   * only started after it resolves. A failure here is logged and swallowed so a
   * transient database hiccup cannot stop the worker from starting — the
   * periodic loop will retry on its own cadence.
   */
  async runFirstTick(): Promise<void> {
    try {
      await this.#tick();
    } catch (err) {
      this.#logger.error({ err }, 'timer first tick failed; periodic loop will retry');
    }
  }

  async stop(): Promise<void> {
    if (this.#closed) return;
    this.#closed = true;
    await this.#loop.stop();
    await this.#pool.end();
  }

  async onApplicationShutdown(): Promise<void> {
    await this.stop();
  }

  async #tick(): Promise<void> {
    const startedAt = Date.now();
    const client = await this.#pool.connect();
    try {
      await client.query('BEGIN');
      const res = await client.query<{ published: number }>(
        'SELECT kernel.publish_due_jobs($1, $2) AS published',
        [100, `worker-${process.pid}`],
      );
      await client.query('COMMIT');
      const published = Number(res.rows[0]?.published ?? 0);
      this.#logger.info(
        { published, durationMs: Date.now() - startedAt },
        'timer tick',
      );
    } catch (err) {
      await client.query('ROLLBACK').catch(() => undefined);
      throw err;
    } finally {
      client.release();
    }
  }
}
