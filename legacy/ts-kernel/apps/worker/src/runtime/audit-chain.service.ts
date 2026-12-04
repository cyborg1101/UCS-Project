import { Inject, Injectable, type OnApplicationShutdown } from '@nestjs/common';
import { buildContext, contextStore } from '@ucs/kernel';
import type { Logger } from '@ucs/shared';
import type { Pool } from 'pg';
import { WORKER_LOGGER, WorkerConfigService } from '../worker-config.service';
import { createBackgroundPool } from './background-db';
import { PeriodicLoop } from './periodic-loop';

/**
 * K-07 audit hash-chainer loop.
 *
 * Tenant ids come from platform.tenant through app_sample (the role already
 * has SELECT there). Sealing runs per tenant as app_audit_chainer, whose
 * connection limit is 1, so the pool is max 1 and the loop is serial. A failure
 * for one tenant is logged and the next tenant still runs.
 */
@Injectable()
export class AuditChainService implements OnApplicationShutdown {
  readonly #logger: Logger;
  readonly #tenants: Pool;
  readonly #chainer: Pool;
  readonly #loop: PeriodicLoop;
  #closed = false;

  constructor(
    @Inject(WorkerConfigService) config: WorkerConfigService,
    @Inject(WORKER_LOGGER) logger: Logger,
  ) {
    this.#logger = logger.child({ component: 'audit-chain' });
    this.#tenants = createBackgroundPool(
      config.value.databaseUrlSample,
      'ums-worker-audit-tenants',
    );
    this.#chainer = createBackgroundPool(
      config.value.databaseUrlAuditChainer,
      'ums-worker-audit-chainer',
    );
    this.#loop = new PeriodicLoop({
      name: 'audit-chain',
      intervalMs: config.value.auditChainIntervalMs,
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
    await this.#loop.stop();
    await Promise.all([this.#tenants.end(), this.#chainer.end()]);
  }

  async onApplicationShutdown(): Promise<void> {
    await this.stop();
  }

  async #tick(): Promise<void> {
    const tenants = await this.#tenants.query<{ id: string }>(
      'SELECT id FROM platform.tenant ORDER BY id',
    );

    let sealedTotal = 0;
    for (const tenant of tenants.rows) {
      sealedTotal += await contextStore.run(
        buildContext({ tenantId: tenant.id, client: 'worker' }),
        () => this.#sealTenant(tenant.id),
      );
    }

    this.#logger.info(
      { tenants: tenants.rowCount ?? 0, sealed: sealedTotal },
      'audit chain tick',
    );
  }

  async #sealTenant(tenantId: string): Promise<number> {
    const client = await this.#chainer.connect();
    try {
      await client.query('BEGIN');
      try {
        const res = await client.query<{ chain_pending: number }>(
          'SELECT audit.chain_pending($1) AS chain_pending',
          [tenantId],
        );
        await client.query('COMMIT');
        const sealed = Number(res.rows[0]?.chain_pending ?? 0);
        if (sealed > 0) {
          this.#logger.info({ tenantId, sealed }, 'audit chain sealed tenant entries');
        }
        return sealed;
      } catch (err) {
        await client.query('ROLLBACK').catch(() => undefined);
        this.#logger.error({ tenantId, err }, 'audit chain failed for tenant');
        return 0;
      }
    } finally {
      client.release();
    }
  }
}
