import 'reflect-metadata';
import { describe, expect, it } from 'vitest';
import { AuditChainService } from './runtime/audit-chain.service';
import { ConsumerRegistryService } from './runtime/consumer-registry.service';
import { RelayLoopService } from './runtime/relay-loop.service';
import { TimerLoopService } from './runtime/timer-loop.service';
import { WorkerRuntimeService } from './runtime/worker-runtime.service';
import { WORKER_LOGGER, WorkerConfigService } from './worker-config.service';

/**
 * Guard against implicit constructor injection. The worker runs through
 * `tsx`, whose esbuild transform does not emit `design:paramtypes`; a provider
 * that relies on type-based injection fails at startup with an
 * undefined-dependency error. Nest records explicit `@Inject()` tokens under
 * `self:paramtypes`, so assert them without booting the application or
 * connecting to PostgreSQL.
 */
type DeclaredDependency = { index: number; param: unknown };

function declaredDependencies(target: object): DeclaredDependency[] {
  return (Reflect.getMetadata('self:paramtypes', target) as DeclaredDependency[] | undefined) ?? [];
}

function expectDependency(target: object, index: number, param: unknown): void {
  expect(declaredDependencies(target)).toContainEqual({ index, param });
}

describe('WorkerModule dependency resolution', () => {
  it('declares the config dependency explicitly for every loop', () => {
    for (const service of [
      ConsumerRegistryService,
      RelayLoopService,
      AuditChainService,
      TimerLoopService,
    ]) {
      expectDependency(service, 0, WorkerConfigService);
      expectDependency(service, 1, WORKER_LOGGER);
    }
  });

  it('declares every runtime dependency explicitly', () => {
    expectDependency(WorkerRuntimeService, 0, WorkerConfigService);
    expectDependency(WorkerRuntimeService, 1, WORKER_LOGGER);
    expectDependency(WorkerRuntimeService, 2, RelayLoopService);
    expectDependency(WorkerRuntimeService, 3, AuditChainService);
    expectDependency(WorkerRuntimeService, 4, ConsumerRegistryService);
    expectDependency(WorkerRuntimeService, 5, TimerLoopService);
  });
});
