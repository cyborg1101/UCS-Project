import 'reflect-metadata';
import { NestFactory } from '@nestjs/core';
import { contextStore, createContextLogger, type TenantDatabase } from '@ucs/kernel';
import { AppModule } from './app.module';
import { loadConfig } from './config';
import { createRequestContextMiddleware } from './context/request-context.middleware';
import { AppExceptionFilter } from './errors/app-exception.filter';
import { TENANT_DATABASE } from './tokens';

async function bootstrap(): Promise<void> {
  // Validate every required value before Nest (and therefore any database
  // connection) exists. There is no fallback secret and no default database.
  const config = loadConfig(process.env);
  const logger = createContextLogger(contextStore, {
    service: 'ucs-api',
    level: config.logLevel,
  });

  const app = await NestFactory.create(AppModule.forRoot(config), {
    logger: false,
    abortOnError: true,
  });

  app.use(createRequestContextMiddleware(contextStore));
  app.useGlobalFilters(new AppExceptionFilter(contextStore, logger));

  const database = app.get<TenantDatabase>(TENANT_DATABASE);

  await app.listen(config.apiPort);

  logger.info(
    { port: config.apiPort, node_env: config.nodeEnv, dev_auth_bypass: config.devAuthBypass },
    'api.listening',
  );

  let shuttingDown = false;
  const shutdown = async (signal: string): Promise<void> => {
    if (shuttingDown) return;
    shuttingDown = true;
    logger.info({ signal }, 'api.shutdown_started');

    let exitCode = 0;
    try {
      await app.close();
    } catch (error) {
      exitCode = 1;
      logger.error(
        { error_message: error instanceof Error ? error.message : 'unknown' },
        'api.shutdown_failed',
      );
    }
    try {
      // The pool is owned outside Nest's lifecycle; close it explicitly so a
      // signal does not leave idle server connections until the VM exits.
      await database.close();
    } catch (error) {
      exitCode = 1;
      logger.error(
        { error_message: error instanceof Error ? error.message : 'unknown' },
        'api.pool_close_failed',
      );
    }

    process.exit(exitCode);
  };

  process.once('SIGTERM', () => void shutdown('SIGTERM'));
  process.once('SIGINT', () => void shutdown('SIGINT'));
}

bootstrap().catch((error: unknown) => {
  const message = error instanceof Error ? error.message : String(error);
  process.stderr.write(`[ucs-api] startup failed: ${message}\n`);
  process.exit(1);
});
