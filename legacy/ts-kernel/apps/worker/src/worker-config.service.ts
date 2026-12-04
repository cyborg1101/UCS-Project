import { Injectable } from '@nestjs/common';
import type { Provider } from '@nestjs/common';
import { contextStore } from '@ucs/kernel';
import { createContextLogger, type Logger } from '@ucs/kernel';
import { loadConfig, type WorkerConfig } from './config';

/** DI token for the single structured worker logger. */
export const WORKER_LOGGER = Symbol('UCS_WORKER_LOGGER');

export const workerLoggerProvider: Provider = {
  provide: WORKER_LOGGER,
  useFactory: (): Logger =>
    createContextLogger(contextStore, {
      service: process.env.SERVICE_NAME ?? 'ums-worker',
    }),
};

@Injectable()
export class WorkerConfigService {
  readonly value: WorkerConfig = loadConfig(process.env);
}
