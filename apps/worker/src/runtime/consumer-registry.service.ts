import { Inject, Injectable, type OnApplicationShutdown } from '@nestjs/common';
import type { Logger } from '@ucs/shared';
import {
  Consumer,
  type ConsumerHandler,
  type ConsumerTx,
  type ConsumedEvent,
} from '@ucs/platform-messaging';
import { WORKER_LOGGER, WorkerConfigService } from '../worker-config.service';

/**
 * A real subscription. Registration is explicit; the Phase 0 worker registers
 * none, so the default state processes no events.
 */
export interface ConsumerRegistration {
  name: string;
  schema: string;
  subscriptions: string[];
  handler: ConsumerHandler;
  batchSize?: number;
  pollIntervalMs?: number;
  maxAttempts?: number;
}

export type { ConsumerHandler, ConsumerTx, ConsumedEvent };

/**
 * K-09 consumer runtime.
 *
 * Owns `Consumer` instances but creates one only when a registration exists.
 * With zero registrations it starts nothing and logs `consumers: 0`, which is
 * the correct behaviour for a worker that has no subscriptions yet. Adding a
 * real consumer later means registering it before `start()`; no polling or
 * database connection happens until then.
 */
@Injectable()
export class ConsumerRegistryService implements OnApplicationShutdown {
  readonly #logger: Logger;
  readonly #databaseUrl: string;
  readonly #registrations = new Map<string, ConsumerRegistration>();
  readonly #consumers = new Map<string, Consumer>();
  readonly #runs: Array<Promise<void>> = [];
  #started = false;
  #closed = false;

  constructor(
    @Inject(WorkerConfigService) config: WorkerConfigService,
    @Inject(WORKER_LOGGER) logger: Logger,
  ) {
    this.#logger = logger.child({ component: 'consumers' });
    this.#databaseUrl = config.value.databaseUrlSample;
  }

  get count(): number {
    return this.#registrations.size;
  }

  /** Register a real subscription. Must happen before start(). */
  register(registration: ConsumerRegistration): void {
    if (this.#started) {
      throw new Error('cannot register a consumer after the registry has started');
    }
    if (this.#registrations.has(registration.name)) {
      throw new Error(`consumer '${registration.name}' is already registered`);
    }
    this.#registrations.set(registration.name, registration);
  }

  start(): void {
    if (this.#started) return;
    this.#started = true;

    if (this.#registrations.size === 0) {
      this.#logger.info({ consumers: 0 }, 'no consumers registered');
      return;
    }

    for (const registration of this.#registrations.values()) {
      const consumer = new Consumer(
        {
          connectionString: this.#databaseUrl,
          name: registration.name,
          schema: registration.schema,
          subscriptions: registration.subscriptions,
          batchSize: registration.batchSize,
          pollIntervalMs: registration.pollIntervalMs,
          maxAttempts: registration.maxAttempts,
          logger: this.#logger,
        },
        registration.handler,
      );
      this.#consumers.set(registration.name, consumer);
      this.#runs.push(
        consumer.run().catch((err: unknown) => {
          this.#logger.error({ consumer: registration.name, err }, 'consumer loop failed');
        }),
      );
    }

    this.#logger.info({ consumers: this.#consumers.size }, 'consumers started');
  }

  async stop(): Promise<void> {
    if (this.#closed) return;
    this.#closed = true;

    for (const consumer of this.#consumers.values()) {
      consumer.stop();
    }
    await Promise.allSettled(this.#runs);
    for (const consumer of this.#consumers.values()) {
      await consumer.close().catch((err: unknown) => {
        this.#logger.error({ err }, 'failed to close consumer');
      });
    }
    this.#consumers.clear();
    this.#logger.info({ consumers: this.#registrations.size }, 'consumers stopped');
  }

  async onApplicationShutdown(): Promise<void> {
    await this.stop();
  }
}
