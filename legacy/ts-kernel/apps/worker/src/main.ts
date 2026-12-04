import 'reflect-metadata';
import { NestFactory } from '@nestjs/core';
import { WorkerModule } from './worker.module';

/**
 * Phase 0 worker entry point (`npm run worker`).
 *
 * A standalone Nest application context owns the lifecycle. Shutdown uses
 * Nest's single hook path with `useProcessExit` so SIGTERM/SIGINT exit with
 * code 0 after every loop has stopped and every pool has closed.
 */
async function bootstrap(): Promise<void> {
  try {
    const app = await NestFactory.createApplicationContext(WorkerModule, { logger: false });
    app.enableShutdownHooks(['SIGTERM', 'SIGINT'], { useProcessExit: true });
  } catch (err) {
    const message = err instanceof Error ? err.message : String(err);
    // Configuration errors must be visible before any logger/pool exists.
    console.error(`[worker] failed to start: ${message}`);
    process.exitCode = 1;
  }
}

void bootstrap();
