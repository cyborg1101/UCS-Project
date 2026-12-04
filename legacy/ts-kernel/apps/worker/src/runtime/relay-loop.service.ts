import { Inject, Injectable, type OnApplicationShutdown } from '@nestjs/common';
import { buildContext, contextStore } from '@ucs/kernel';
import type { Logger } from '@ucs/shared';
import { Relay } from '@ucs/platform-messaging';
import { WORKER_LOGGER, WorkerConfigService } from '../worker-config.service';
import { withBackgroundProfile } from './background-db';
import { PeriodicLoop } from './periodic-loop';

/**
 * K-08 relay loop.
 *
 * Owns one `Relay` on app_relay (pool max 1, CONNECTION LIMIT 1) and drives
 * `cycle()` from a serial timer. The Relay itself keeps the single-writer lease
 * in messaging.writer_lease; this service only schedules cycles and logs their
 * counts. A cycle failure is caught by the loop and retried on the next tick.
 */
@Injectable()
export class RelayLoopService implements OnApplicationShutdown {
  readonly #logger: Logger;
  readonly #relay: Relay;
  readonly #loop: PeriodicLoop;
  #closed = false;

  constructor(
    @Inject(WorkerConfigService) config: WorkerConfigService,
    @Inject(WORKER_LOGGER) logger: Logger,
  ) {
    this.#logger = logger.child({ component: 'relay' });
    this.#relay = new Relay({
      // app_relay's pool is internal to Relay (max 1). The background timeout
      // profile is attached to the connection string instead.
      connectionString: withBackgroundProfile(config.value.databaseUrlRelay),
      producers: config.value.relaySchemas.map((schema) => ({ schema, producer: schema })),
      logger: this.#logger,
    });
    this.#loop = new PeriodicLoop({
      name: 'relay',
      intervalMs: config.value.relayIntervalMs,
      logger: this.#logger,
      tick: () => this.#tick(),
    });
  }

  start(): void {
    this.#loop.start();
  }

  async stop(): Promise<void> {
    if (this.#closed) return;
    this.#closed = true;
    this.#relay.stop();
    await this.#loop.stop();
    await this.#relay.close();
  }

  async onApplicationShutdown(): Promise<void> {
    await this.stop();
  }

  async #tick(): Promise<void> {
    const startedAt = Date.now();
    const result = await contextStore.run(buildContext({ client: 'worker' }), () =>
      this.#relay.cycle(),
    );
    this.#logger.info(
      {
        acquired: result.acquired,
        epoch: result.epoch,
        fetched: result.fetched,
        appended: result.appended,
        acked: result.acked,
        durationMs: Date.now() - startedAt,
      },
      'relay tick',
    );
  }
}
