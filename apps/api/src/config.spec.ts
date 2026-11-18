import { describe, expect, it } from 'vitest';
import { ConfigError, loadConfig, MIN_PUBLIC_ID_SECRET_BYTES } from './config';

/** 32+ bytes of secret material, so the strength gate accepts the baseline. */
const STRONG_SECRET = 'a'.repeat(MIN_PUBLIC_ID_SECRET_BYTES);

const BASE = {
  DATABASE_URL: 'postgres://app_sample@127.0.0.1:5432/ucs',
  PUBLIC_ID_SECRET: STRONG_SECRET,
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

  describe('PUBLIC_ID_SECRET strength (K06-T02)', () => {
    it('rejects an empty secret', () => {
      expect(() => loadConfig({ ...BASE, PUBLIC_ID_SECRET: '' })).toThrow(
        /PUBLIC_ID_SECRET is required/,
      );
    });

    it('rejects a secret shorter than 32 bytes', () => {
      expect(() => loadConfig({ ...BASE, PUBLIC_ID_SECRET: 'too-short' })).toThrow(
        new RegExp(`at least ${MIN_PUBLIC_ID_SECRET_BYTES} bytes`),
      );
    });

    it('rejects a 31-byte secret (one byte short of the minimum)', () => {
      expect(() => loadConfig({ ...BASE, PUBLIC_ID_SECRET: 'a'.repeat(31) })).toThrow(
        /at least 32 bytes/,
      );
    });

    it('accepts a secret of exactly 32 bytes', () => {
      const config = loadConfig({ ...BASE, PUBLIC_ID_SECRET: 'a'.repeat(32) });
      expect(config.publicIdSecret).toHaveLength(32);
    });

    it('measures bytes, not characters, for multi-byte secrets', () => {
      // 16 code points x 2 bytes = 32 bytes: accepted.
      const sixteenWide = 'é'.repeat(16);
      expect(Buffer.byteLength(sixteenWide, 'utf8')).toBe(32);
      expect(() => loadConfig({ ...BASE, PUBLIC_ID_SECRET: sixteenWide })).not.toThrow();

      // 31 characters that are 2 bytes each is 62 bytes, but 20 multi-byte
      // characters is 40 bytes — the guard must not confuse the two units.
      const tenWide = 'é'.repeat(10);
      expect(tenWide.length).toBe(10);
      expect(Buffer.byteLength(tenWide, 'utf8')).toBe(20);
      expect(() => loadConfig({ ...BASE, PUBLIC_ID_SECRET: tenWide })).toThrow(/at least 32 bytes/);
    });

    it('rejects the example placeholder even when it is long enough', () => {
      expect(() =>
        loadConfig({ ...BASE, PUBLIC_ID_SECRET: 'REPLACE_WITH_A_LONG_RANDOM_SECRET' }),
      ).toThrow(/example placeholder/);
      expect(() =>
        loadConfig({ ...BASE, PUBLIC_ID_SECRET: 'CHANGE_ME_to_something_really_long_here' }),
      ).toThrow(/example placeholder/);
    });

    it('never includes the secret value in the error message', () => {
      const secret = 'leaky-secret-value';
      const message = (() => {
        try {
          loadConfig({ ...BASE, PUBLIC_ID_SECRET: secret });
          return '';
        } catch (err) {
          return (err as Error).message;
        }
      })();
      expect(message).toMatch(/at least 32 bytes/);
      expect(message).not.toContain(secret);
    });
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
