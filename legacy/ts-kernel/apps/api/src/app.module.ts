import 'reflect-metadata';
import { Module, type DynamicModule } from '@nestjs/common';
import { APP_INTERCEPTOR } from '@nestjs/core';
import {
  contextStore,
  IdempotencyService,
  TenantDatabase,
  type ContextStore,
} from '@ucs/kernel';
import { PublicIdCodec } from '@ucs/shared';
import type { SampleDeps } from '@ucs/module-sample';
import { buildAuthnProvider } from './auth/dev-auth';
import { AuthnGuard } from './auth/authn.guard';
import type { ApiConfig } from './config';
import { IdempotencyAdapter } from './idempotency/idempotency.adapter';
import { IdempotencyInterceptor } from './idempotency/idempotency.interceptor';
import { SampleController } from './sample/sample.controller';
import {
  APP_CONFIG,
  AUTHN_PROVIDER,
  CONTEXT_STORE,
  IDEMPOTENCY_SERVICE,
  SAMPLE_DEPS,
  TENANT_DATABASE,
  TENANT_TX_RUNNER,
} from './tokens';

@Module({})
export class AppModule {
  static forRoot(config: ApiConfig): DynamicModule {
    return {
      module: AppModule,
      controllers: [SampleController],
      providers: [
        { provide: APP_CONFIG, useValue: config },
        { provide: CONTEXT_STORE, useValue: contextStore },
        {
          provide: TENANT_DATABASE,
          useFactory: (store: ContextStore) =>
            new TenantDatabase(
              store,
              {
                connectionString: config.databaseUrl,
                max: config.databasePoolMax,
                applicationName: 'ucs-api',
              },
              { mode: config.nodeEnv },
            ),
          inject: [CONTEXT_STORE],
        },
        { provide: TENANT_TX_RUNNER, useExisting: TENANT_DATABASE },
        {
          provide: IDEMPOTENCY_SERVICE,
          useFactory: (store: ContextStore) => new IdempotencyService(store),
          inject: [CONTEXT_STORE],
        },
        {
          provide: SAMPLE_DEPS,
          useFactory: (database: TenantDatabase): SampleDeps => ({
            codec: new PublicIdCodec({ secret: config.publicIdSecret }),
            withTx: (tenantId, fn) =>
              database.withTenantTx({ tenantId, profile: 'interactive' }, fn),
          }),
          inject: [TENANT_DATABASE],
        },
        {
          provide: AUTHN_PROVIDER,
          useValue: buildAuthnProvider(config),
        },
        AuthnGuard,
        IdempotencyAdapter,
        // Global pass-through that activates only for `@Idempotent()` handlers.
        { provide: APP_INTERCEPTOR, useClass: IdempotencyInterceptor },
      ],
      exports: [TENANT_DATABASE, IdempotencyAdapter],
    };
  }
}
