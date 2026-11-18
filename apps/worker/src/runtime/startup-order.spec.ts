import 'reflect-metadata';
import { describe, expect, it, vi, beforeEach } from 'vitest';
import type { Logger } from '@ucs/shared';

/**
 * K-12 / §3.7 — the startup ordering guarantee, tested instead of asserted.
 *
 * The runtime comment claims "timers are published before the relay's first
 * scan". That claim is a property of `WorkerRuntimeService.onApplicationBootstrap`
 * — our own orchestrator — not of PostgreSQL, so the collaborators are recorded
 * stubs and the subject is the real service. Nothing about publication or
 * relaying is faked: those have their own integration tests against a real
 * database (K12-T02…T08, K08).
 *
 * The subtle failure this catches: `PeriodicLoop.start()` fires its first tick
 * fire-and-forget. If the runtime merely called `timer.start()` before
 * `relay.start()`, the relay could scan before the timer's first pass had
 * committed. The guarantee only exists when the first pass is *awaited*, so the
 * timer stub resolves asynchronously and the assertions require the whole
 * awaited window to close before the relay is started.
 */

const recorder: string[] = [];

/** Populated by the mocked preflight so the test can assert its position. */
const preflightCalls: string[] = [];

/** variable -> the URL the runtime resolved for it. */
const resolvedUrls = new Map<string, string>();

vi.mock('./role-preflight', () => ({
  verifyRuntimeRoles: async (
    connectionStringFor: (variable: string) => string,
    variables: readonly string[],
  ) => {
    recorder.push('preflight:start');
    const results = variables.map((variable) => {
      preflightCalls.push(variable);
      // Resolve the URL exactly as the real function does, so a runtime that
      // wired the wrong source would surface here as a role mismatch.
      resolvedUrls.set(variable, connectionStringFor(variable));
      return { variable, role: 'stub' };
    });
    recorder.push('preflight:end');
    return results;
  },
}));

// `vi.mock` is hoisted above the imports by Vitest's transform, so this static
// import resolves the mocked `./role-preflight`.
import { WorkerRuntimeService } from './worker-runtime.service';

function sinkLogger(): Logger {
  const logger = {
    info: () => undefined,
    warn: () => undefined,
    error: () => undefined,
    debug: () => undefined,
    child: () => logger,
    level: 'info',
  };
  return logger as unknown as Logger;
}

const DB_URLS = {
  databaseUrlRelay: 'postgres://app_relay@127.0.0.1:5432/x',
  databaseUrlSample: 'postgres://app_sample@127.0.0.1:5432/x',
  databaseUrlAuditChainer: 'postgres://app_audit_chainer@127.0.0.1:5432/x',
  databaseUrlKernel: 'postgres://app_kernel@127.0.0.1:5432/x',
};

function buildRuntime() {
  const config = {
    value: {
      ...DB_URLS,
      relayIntervalMs: 1000,
      auditChainIntervalMs: 2000,
      kernelIntervalMs: 1000,
      relaySchemas: ['sample', 'kernel'],
    },
  };

  const consumers = {
    count: 0,
    health: { registered: 0, running: 0, failed: [], state: 'ok' as const },
    start: () => recorder.push('consumers:start'),
    stop: async () => {
      recorder.push('consumers:stop');
    },
  };

  const auditChain = {
    start: () => recorder.push('audit-chain:start'),
    stop: async () => {
      recorder.push('audit-chain:stop');
    },
  };

  const timer = {
    /**
     * Deliberately asynchronous: the await is the guarantee under test. If the
     * runtime does not await this, `relay:start` lands inside the window.
     */
    runFirstTick: async () => {
      recorder.push('timer:firstTick:start');
      await new Promise((resolve) => setTimeout(resolve, 20));
      recorder.push('timer:firstTick:end');
    },
    start: () => recorder.push('timer:start'),
    stop: async () => {
      recorder.push('timer:stop');
    },
  };

  const relay = {
    start: () => recorder.push('relay:start'),
    stop: async () => {
      recorder.push('relay:stop');
    },
  };

  const runtime = new WorkerRuntimeService(
    config as never,
    sinkLogger(),
    relay as never,
    auditChain as never,
    consumers as never,
    timer as never,
  );

  return { runtime };
}

beforeEach(() => {
  recorder.length = 0;
  preflightCalls.length = 0;
});

describe('[K12] startup ordering: the timer publishes before the relay scans', () => {
  it('awaits the timer first tick to completion before starting the relay', async () => {
    const { runtime } = buildRuntime();

    await runtime.onApplicationBootstrap();

    // The awaited window must be fully closed before the relay starts. Comparing
    // indices (not just presence) is what makes this a real ordering assertion.
    const firstTickEnd = recorder.indexOf('timer:firstTick:end');
    const relayStart = recorder.indexOf('relay:start');
    expect(firstTickEnd).toBeGreaterThanOrEqual(0);
    expect(relayStart).toBeGreaterThanOrEqual(0);
    expect(firstTickEnd).toBeLessThan(relayStart);

    // And the window was not vacuous: the relay did not start before the tick
    // even began either.
    expect(recorder.indexOf('timer:firstTick:start')).toBeLessThan(relayStart);

    await runtime.onApplicationShutdown();
  });

  it('runs the role preflight before any background loop starts', async () => {
    const { runtime } = buildRuntime();

    await runtime.onApplicationBootstrap();

    const preflightEnd = recorder.indexOf('preflight:end');
    for (const after of ['consumers:start', 'audit-chain:start', 'timer:firstTick:start', 'relay:start']) {
      expect(preflightEnd).toBeGreaterThanOrEqual(0);
      expect(recorder.indexOf(after)).toBeGreaterThan(preflightEnd);
    }

    // Every background connection string was actually inspected, and the
    // runtime resolved each variable to the URL of the matching role.
    expect(preflightCalls).toEqual([
      'DATABASE_URL_RELAY',
      'DATABASE_URL_SAMPLE',
      'DATABASE_URL_AUDIT_CHAINER',
      'DATABASE_URL_KERNEL',
    ]);
    for (const [variable, url] of resolvedUrls) {
      const expectedRole = variable.replace('DATABASE_URL_', '').toLowerCase();
      expect(new URL(url).username).toBe(
        expectedRole === 'audit_chainer' ? 'app_audit_chainer' : `app_${expectedRole}`,
      );
    }
    expect(resolvedUrls.size).toBe(4);

    await runtime.onApplicationShutdown();
  });

  it('starts the periodic timer loop only after the first pass it waited for', async () => {
    const { runtime } = buildRuntime();

    await runtime.onApplicationBootstrap();

    expect(recorder.indexOf('timer:firstTick:end')).toBeLessThan(
      recorder.indexOf('timer:start'),
    );

    await runtime.onApplicationShutdown();
  });

  it('stops the relay before the timer on shutdown, so nothing new is queued while draining stops', async () => {
    const { runtime } = buildRuntime();
    await runtime.onApplicationBootstrap();
    recorder.length = 0;

    await runtime.onApplicationShutdown();

    const relayStop = recorder.indexOf('relay:stop');
    const timerStop = recorder.indexOf('timer:stop');
    expect(relayStop).toBeGreaterThanOrEqual(0);
    expect(timerStop).toBeGreaterThan(relayStop);
    // Consumers stop before the relay they feed is torn down.
    expect(recorder.indexOf('consumers:stop')).toBeLessThan(relayStop);
  });

  it('reports the registry health, so a degraded consumer is visible from the runtime', async () => {
    const { runtime } = buildRuntime();
    await runtime.onApplicationBootstrap();

    expect(runtime.health()).toMatchObject({ state: 'ok', registered: 0 });

    await runtime.onApplicationShutdown();
  });
});
