import { describe, expect, it } from 'vitest';
import { loadConfig, WorkerConfigError } from './config';

/**
 * Worker configuration contract (SAD v2.1 §10.4 role separation).
 *
 * These tests are the regression gate for the finding that a background
 * connection could silently run under the wrong role: every URL is pinned to the
 * role that owns that responsibility, and no dispatcher/owner role is accepted.
 */
const BASE = {
  DATABASE_URL_RELAY: 'postgres://app_relay@127.0.0.1:5432/ucs',
  DATABASE_URL_SAMPLE: 'postgres://app_sample@127.0.0.1:5432/ucs',
  DATABASE_URL_AUDIT_CHAINER: 'postgres://app_audit_chainer@127.0.0.1:5432/ucs',
  DATABASE_URL_KERNEL: 'postgres://app_kernel@127.0.0.1:5432/ucs',
} as const;

describe('worker configuration', () => {
  it('accepts the documented role per variable', () => {
    const config = loadConfig({ ...BASE });

    expect(config.databaseUrlRelay).toContain('app_relay');
    expect(config.databaseUrlSample).toContain('app_sample');
    expect(config.databaseUrlAuditChainer).toContain('app_audit_chainer');
    expect(config.databaseUrlKernel).toContain('app_kernel');
  });

  it('applies documented scheduling defaults', () => {
    const config = loadConfig({ ...BASE });

    expect(config.relayIntervalMs).toBe(1000);
    expect(config.auditChainIntervalMs).toBe(2000);
    expect(config.kernelIntervalMs).toBe(1000);
    expect(config.relaySchemas).toEqual(['sample', 'kernel']);
  });

  it.each([
    ['DATABASE_URL_RELAY', 'app_sample'],
    ['DATABASE_URL_SAMPLE', 'app_relay'],
    ['DATABASE_URL_AUDIT_CHAINER', 'app_kernel'],
    ['DATABASE_URL_KERNEL', 'app_relay'],
  ] as const)('rejects %s pointing at the %s role', (variable, wrongRole) => {
    const url = `postgres://${wrongRole}@127.0.0.1:5432/ucs`;
    // Two variables now share a URL/role, so the mixed-role error and the
    // duplicate-connection error are both correct rejections.
    expect(() => loadConfig({ ...BASE, [variable]: url })).toThrow(WorkerConfigError);

    const message = (() => {
      try {
        loadConfig({ ...BASE, [variable]: url });
        return '';
      } catch (err) {
        return (err as Error).message;
      }
    })();
    expect(message).toMatch(new RegExp(`${variable}.*(app_\\w+|must not reuse)`));
  });

  it.each(['postgres', 'migrator', 'owner_sample', 'relay_reader', 'consumer_reader'])(
    'rejects the non-runtime role %s even when the URL is otherwise well-formed',
    (role) => {
      expect(() =>
        loadConfig({ ...BASE, DATABASE_URL_RELAY: `postgres://${role}@127.0.0.1:5432/ucs` }),
      ).toThrow(/not a runtime identity/);
    },
  );

  it('requires every connection variable without a default', () => {
    for (const variable of Object.keys(BASE) as Array<keyof typeof BASE>) {
      const env: Record<string, string> = { ...BASE };
      delete env[variable];
      expect(() => loadConfig(env)).toThrow(new RegExp(`${variable} is required`));
    }
  });

  it('rejects a non-PostgreSQL scheme', () => {
    expect(() =>
      loadConfig({ ...BASE, DATABASE_URL_KERNEL: 'mysql://app_kernel@127.0.0.1:3306/ucs' }),
    ).toThrow(/postgres:\/\/ or postgresql:\/\//);
  });

  it('rejects a URL with no username at all', () => {
    expect(() =>
      loadConfig({ ...BASE, DATABASE_URL_KERNEL: 'postgres://127.0.0.1:5432/ucs' }),
    ).toThrow(/DATABASE_URL_KERNEL/);
  });

  it('accepts the postgresql:// spelling', () => {
    const config = loadConfig({
      ...BASE,
      DATABASE_URL_KERNEL: 'postgresql://app_kernel@127.0.0.1:5432/ucs',
    });
    expect(config.databaseUrlKernel).toContain('app_kernel');
  });

  it('never echoes a password in a rejection message', () => {
    const message = (() => {
      try {
        loadConfig({
          ...BASE,
          DATABASE_URL_KERNEL: 'postgres://app_sample:super-secret-pw@127.0.0.1:5432/ucs',
        });
        return '';
      } catch (err) {
        return (err as Error).message;
      }
    })();
    expect(message).toMatch(/DATABASE_URL_KERNEL/);
    expect(message).not.toContain('super-secret-pw');
  });

  it('rejects an invalid relay schema name instead of interpolating it', () => {
    expect(() => loadConfig({ ...BASE, RELAY_SCHEMAS: 'sample; DROP TABLE x' })).toThrow(
      /invalid schema name/,
    );
  });

  it('rejects an empty schema list', () => {
    expect(() => loadConfig({ ...BASE, RELAY_SCHEMAS: ' , ' })).toThrow(/at least one schema/);
  });
});
