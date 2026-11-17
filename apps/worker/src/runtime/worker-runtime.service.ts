import { Inject, Injectable } from '@nestjs/common';
import type { OnApplicationBootstrap, OnApplicationShutdown } from '@nestjs/common';
import type { Logger } from '@ucs/shared';
import { WORKER_LOGGER, WorkerConfigService } from '../worker-config.service';
import { AuditChainService } from './audit-chain.service';
import { ConsumerRegistryService } from './consumer-registry.service';
import { RelayLoopService } from './relay-loop.service';

/**
 * Single start/stop owner for every background loop. Nest's application
 * lifecycle invokes these hooks exactly once, so there is one shutdown path.
 */
@Injectable()
export class WorkerRuntimeService implements OnApplicationBootstrap, OnApplicationShutdown {
  readonly #config: WorkerConfigService;
  readonly #logger: Logger;
  readonly #relay: RelayLoopService;
  readonly #auditChain: AuditChainService;
  readonly #consumers: ConsumerRegistryService;

  constructor(
    @Inject(WorkerConfigService) config: WorkerConfigService,
    @Inject(WORKER_LOGGER) logger: Logger,
    @Inject(RelayLoopService) relay: RelayLoopService,
    @Inject(AuditChainService) auditChain: AuditChainService,
    @Inject(ConsumerRegistryService) consumers: ConsumerRegistryService,
  ) {
    this.#config = config;
    this.#logger = logger.child({ component: 'runtime' });
    this.#relay = relay;
    this.#auditChain = auditChain;
    this.#consumers = consumers;
  }

  onApplicationBootstrap(): void {
    this.#logger.info(
      {
        relaySchemas: this.#config.value.relaySchemas,
        relayIntervalMs: this.#config.value.relayIntervalMs,
        auditChainIntervalMs: this.#config.value.auditChainIntervalMs,
        consumers: this.#consumers.count,
      },
      'worker starting',
    );

    this.#consumers.start();
    this.#auditChain.start();
    this.#relay.start();

    this.#logger.info({ consumers: this.#consumers.count }, 'worker started');
  }

  async onApplicationShutdown(signal?: string): Promise<void> {
    this.#logger.info({ signal }, 'worker stopping');
    await this.#safeStop('consumers', () => this.#consumers.stop());
    await this.#safeStop('relay', () => this.#relay.stop());
    await this.#safeStop('audit-chain', () => this.#auditChain.stop());
    this.#logger.info('worker stopped');
  }

  async #safeStop(name: string, stop: () => Promise<void>): Promise<void> {
    try {
      await stop();
    } catch (err) {
      this.#logger.error({ component: name, err }, 'failed to stop worker component');
    }
  }
}
