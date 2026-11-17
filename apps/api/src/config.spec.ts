import { describe, expect, it } from 'vitest';
import { ConfigError, loadConfig } from './config';

const BASE = {
  DATABASE_URL: 'postgres://app_sample@127.0.0.1:5432/ucs',
  PUBLIC_ID_SECRET: 'local-demo-secret-that-is-long-enough',
} as const;

describe('API configuration', () => {
  it('requires DATABASE_URL', () => {
    expect(() => loadConfig({ PUBLIC_ID_SECRET: BASE.PUBLIC_ID_SECRET })).toThrow(
      /DATABASE_URL is required/,
    );
  });

  it('requires PUBLIC_ID_SECRET without supplying a default', () => {
    expect(() => loadConfig({ DATABASE_URL: BASE.DATABASE_URL })).toThrow(
      /PUBLIC_ID_SECRET is required/,
    );
  });

  it('applies the documented defaults', () => {
    const config = loadConfig({ ...BASE });

    expect(config.nodeEnv).toBe('development');
    expect(config.apiPort).toBe(3000);
    expect(config.databasePoolMax).toBe(3);
    expect(config.devAuthBypass).toBe(false);
  });

  it('rejects a DATABASE_URL that is not the app_sample role', () => {
    expect(() =>
      loadConfig({
        ...BASE,
        DATABASE_URL: 'postgres://postgres@127.0.0.1:5432/ucs',
      }),
    ).toThrow(/app_sample/);
  });

  it('refuses DEV_AUTH_BYPASS in production', () => {
    expect(() =>
      loadConfig({
        ...BASE,
        NODE_ENV: 'production',
        DEV_AUTH_BYPASS: '1',
        DEV_AUTH_TOKEN: 'dev-token',
        DEV_TENANT_ID: '00000000-0000-7000-8000-0000000000aa',
      }),
    ).toThrow(/DEV_AUTH_BYPASS must not be enabled when NODE_ENV=production/);
  });

  it('requires an explicit token and tenant when the dev bypass is enabled', () => {
    expect(() =>
      loadConfig({
        ...BASE,
        NODE_ENV: 'development',
        DEV_AUTH_BYPASS: 'true',
        DEV_TENANT_ID: '00000000-0000-7000-8000-0000000000aa',
      }),
    ).toThrow(/DEV_AUTH_TOKEN/);

    expect(() =>
      loadConfig({
        ...BASE,
        NODE_ENV: 'development',
        DEV_AUTH_BYPASS: 'true',
        DEV_AUTH_TOKEN: 'dev-token',
      }),
    ).toThrow(/DEV_TENANT_ID/);
  });

  it('rejects an unrecognised boolean flag instead of guessing', () => {
    expect(() =>
      loadConfig({
        ...BASE,
        DEV_AUTH_BYPASS: 'sometimes',
      }),
    ).toThrow(ConfigError);
  });
});
