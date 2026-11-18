import { Inject, Injectable } from '@nestjs/common';
import type { OnApplicationBootstrap, OnApplicationShutdown } from '@nestjs/common';
import type { Logger } from '@ucs/shared';
import { WORKER_LOGGER, WorkerConfigService } from '../worker-config.service';
import { AuditChainService } from './audit-chain.service';
import { ConsumerRegistryService } from './consumer-registry.service';
import { RelayLoopService } from './relay-loop.service';
import { TimerLoopService } from './timer-loop.service';
import { verifyRuntimeRoles } from './role-preflight';
import type { WorkerDatabaseVariable } from '../config';

/**
 * Single start/stop owner for every background loop. Nest's application
 * lifecycle invokes these hooks exactly once, so there is one shutdown path.
 *
 * Startup order is deliberate and observable:
 *   1. the role preflight asks the server who each connection actually is, and
 *      aborts startup on a mismatch (SAD §10.4 role separation);
 *   2. the consumers start;
 *   3. the timer loop runs one tick synchronously *before* the relay loop
 *      starts, so a `kernel.job_due` row can never be published after the relay
 *      already scanned. `PeriodicLoop` is fire-and-forget, so this ordering is
 *      enforced here rather than assumed from the call order.
 */
@Injectable()
export class WorkerRuntimeService implements OnApplicationBootstrap, OnApplicationShutdown {
  readonly #config: WorkerConfigService;
  readonly #logger: Logger;
  readonly #relay: RelayLoopService;
  readonly #auditChain: AuditChainService;
  readonly #consumers: ConsumerRegistryService;
  readonly #timer: TimerLoopService;

  constructor(
    @Inject(WorkerConfigService) config: WorkerConfigService,
    @Inject(WORKER_LOGGER) logger: Logger,
    @Inject(RelayLoopService) relay: RelayLoopService,
    @Inject(AuditChainService) auditChain: AuditChainService,
    @Inject(ConsumerRegistryService) consumers: ConsumerRegistryService,
    @Inject(TimerLoopService) timer: TimerLoopService,
  ) {
    this.#config = config;
    this.#logger = logger.child({ component: 'runtime' });
    this.#relay = relay;
    this.#auditChain = auditChain;
    this.#consumers = consumers;
    this.#timer = timer;
  }

  async onApplicationBootstrap(): Promise<void> {
    this.#logger.info(
      {
        relaySchemas: this.#config.value.relaySchemas,
        relayIntervalMs: this.#config.value.relayIntervalMs,
        auditChainIntervalMs: this.#config.value.auditChainIntervalMs,
        kernelIntervalMs: this.#config.value.kernelIntervalMs,
        consumers: this.#consumers.count,
      },
      'worker starting',
    );

    // Fail closed before a single background query runs under a role whose
    // attributes contradict its documented purpose.
    const verified = await verifyRuntimeRoles(
      (variable: WorkerDatabaseVariable) => {
        switch (variable) {
          case 'DATABASE_URL_RELAY':
            return this.#config.value.databaseUrlRelay;
          case 'DATABASE_URL_SAMPLE':
            return this.#config.value.databaseUrlSample;
          case 'DATABASE_URL_AUDIT_CHAINER':
            return this.#config.value.databaseUrlAuditChainer;
          case 'DATABASE_URL_KERNEL':
            return this.#config.value.databaseUrlKernel;
        }
      },
      ['DATABASE_URL_RELAY', 'DATABASE_URL_SAMPLE', 'DATABASE_URL_AUDIT_CHAINER', 'DATABASE_URL_KERNEL'],
    );
    this.#logger.info(
      { roles: verified.map((r) => `${r.variable}=${r.role}`) },
      'worker role preflight passed',
    );

    this.#consumers.start();
    this.#auditChain.start();

    // Publish due jobs before the relay's first scan. `PeriodicLoop.start()`
    // schedules the first tick asynchronously, so the ordering is enforced by
    // running the timer's first pass and only then starting the relay.
    await this.#timer.runFirstTick();
    this.#timer.start();
    this.#relay.start();

    this.#logger.info({ consumers: this.#consumers.count }, 'worker started');
  }

  async onApplicationShutdown(signal?: string): Promise<void> {
    this.#logger.info({ signal }, 'worker stopping');
    await this.#safeStop('consumers', () => this.#consumers.stop());
    await this.#safeStop('relay', () => this.#relay.stop());
    await this.#safeStop('timer', () => this.#timer.stop());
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
