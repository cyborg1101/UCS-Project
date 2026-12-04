import { describe, expect, it } from 'vitest';
import { loadConfig } from '../config';
import { buildAuthnProvider } from './dev-auth';

const BASE_ENV = {
  DATABASE_URL: 'postgres://app_sample@127.0.0.1:5432/ucs',
  PUBLIC_ID_SECRET: 'local-demo-secret-that-is-long-enough',
} as const;

describe('development authentication provider', () => {
  it('fails closed when the bypass is disabled', async () => {
    const provider = buildAuthnProvider(loadConfig({ ...BASE_ENV }));

    await expect(
      provider.authenticate({ authorizationHeader: 'Bearer anything', headers: {} }),
    ).resolves.toBeNull();
  });

  it('maps only the configured token to the configured principal', async () => {
    const config = loadConfig({
      ...BASE_ENV,
      NODE_ENV: 'development',
      DEV_AUTH_BYPASS: '1',
      DEV_AUTH_TOKEN: 'dev-token',
      DEV_TENANT_ID: '00000000-0000-7000-8000-0000000000aa',
      DEV_TENANT_CODE: 'AA',
      DEV_USER_ID: '00000000-0000-7000-8000-000000000001',
    });
    const provider = buildAuthnProvider(config);

    const principal = await provider.authenticate({
      authorizationHeader: 'Bearer dev-token',
      headers: {},
    });
    expect(principal).toMatchObject({
      tenantId: '00000000-0000-7000-8000-0000000000aa',
      tenantCode: 'AA',
      userId: '00000000-0000-7000-8000-000000000001',
    });

    // A different token, and a token-shaped tenant header, cannot authenticate.
    await expect(
      provider.authenticate({
        authorizationHeader: 'Bearer wrong-token',
        headers: { 'x-tenant-id': '00000000-0000-7000-8000-0000000000bb' },
      }),
    ).resolves.toBeNull();
  });
});
