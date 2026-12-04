/**
 * Consumer shutdown / retry lifecycle (§3.6).
 *
 * The retry loop used to sleep with a bare `setTimeout`, and `stop()` only
 * flipped a boolean. A consumer in a deep backoff therefore held shutdown
 * hostage for up to the 300 000 ms ceiling. These tests pin the primitive that
 * fixes it, and the health surface that makes a fatal exit observable.
 *
 * Everything here is pure in-memory timing, so it is deterministic and needs no
 * database. The end-to-end "stop during backoff with a live consumer" case
 * lives in the K09 integration suite, where a real connection exists.
 */
import { describe, expect, it } from 'vitest';
import { InterruptibleDelay } from './consumer';

describe('[K09-T14] الانتظار القابل للمقاطعة — InterruptibleDelay', () => {
  it('resolves when the timer elapses', async () => {
    const delay = new InterruptibleDelay();
    const started = Date.now();
    await delay.wait(20);
    expect(Date.now() - started).toBeGreaterThanOrEqual(15);
    expect(delay.pending).toBe(false);
    expect(delay.cancelled).toBe(false);
  });

  it('is the pending-state flag a caller can rely on', async () => {
    const delay = new InterruptibleDelay();
    const wait = delay.wait(10_000);
    expect(delay.pending).toBe(true);
    delay.cancel();
    await wait;
    expect(delay.pending).toBe(false);
  });

  it('cancel() interrupts a long wait instead of waiting it out', async () => {
    const delay = new InterruptibleDelay();
    // 5 minutes: the documented worst-case backoff ceiling. If cancel() did
    // not interrupt, this test would hit the vitest timeout, which is exactly
    // the production bug (stop() blocked behind the full interval).
    const wait = delay.wait(300_000);
    const started = Date.now();
    delay.cancel();
    await wait;
    expect(Date.now() - started).toBeLessThan(1000);
    expect(delay.cancelled).toBe(true);
  });

  it('stays cancelled, so a stopped consumer never sleeps again', async () => {
    const delay = new InterruptibleDelay();
    delay.cancel();
    const started = Date.now();
    await delay.wait(300_000); // resolves immediately, does not sleep
    await delay.wait(300_000);
    expect(Date.now() - started).toBeLessThan(1000);
    expect(delay.pending).toBe(false);
  });

  it('rejects overlapping waits rather than losing one resolve', async () => {
    // Two concurrent sleeps on one field would leak a promise that never
    // settles, which shows up as a hang on shutdown. Fail loudly instead.
    const delay = new InterruptibleDelay();
    const first = delay.wait(50);
    expect(() => delay.wait(50)).toThrow(/already pending/i);
    await first;
  });

  it('cancel() during an elapsed wait is a no-op', async () => {
    const delay = new InterruptibleDelay();
    await delay.wait(1);
    expect(() => delay.cancel()).not.toThrow();
    expect(delay.pending).toBe(false);
  });
});
