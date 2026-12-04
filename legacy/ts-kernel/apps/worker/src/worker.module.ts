import { Module } from '@nestjs/common';
import { WorkerConfigService, workerLoggerProvider } from './worker-config.service';
import { AuditChainService } from './runtime/audit-chain.service';
import { ConsumerRegistryService } from './runtime/consumer-registry.service';
import { RelayLoopService } from './runtime/relay-loop.service';
import { TimerLoopService } from './runtime/timer-loop.service';
import { WorkerRuntimeService } from './runtime/worker-runtime.service';

@Module({
  providers: [
    WorkerConfigService,
    workerLoggerProvider,
    ConsumerRegistryService,
    AuditChainService,
    RelayLoopService,
    TimerLoopService,
    WorkerRuntimeService,
  ],
})
export class WorkerModule {}
