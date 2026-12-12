/**
 * K-12 — Kernel timers.
 *
 * The guarantees under test live in PostgreSQL: row locks (`FOR UPDATE SKIP
 * LOCKED`), the same-transaction Outbox write, and RLS. The harness therefore
 * clones a real database and connects as the real `app_sample` / `app_kernel`
 * roles. No mocks.
 */
import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import type { Client } from 'pg';
import {
  connectAs,
  createTestDatabase,
  executorFor,
  expectFailure,
  inTenantTx,
  queryInDatabase,
  TENANT_A,
  TENANT_B,
} from '../../tools/db/test-db';
import { cancelJob, scheduleJob } from '../../libs/kernel/src/timers/scheduler';

let db: { name: string; drop: () => Promise<void> };
let app: Client;

beforeAll(async () => {
  db = await createTestDatabase('ucs_k12');
  app = await connectAs('app_sample', db.name);
}, 120_000);

afterAll(async () => {
  await app?.end().catch(() => undefined);
  await db?.drop();
});

async function scheduleAt(
  tenantId: string,
  dueAt: Date,
  opts: {
    module?: string;
    jobType?: string;
    payload?: Record<string, unknown>;
    recurrence?: string | null;
    uniqueKey?: string | null;
  } = {},
): Promise<string> {
  return inTenantTx(app, { tenantId }, () =>
    scheduleJob(executorFor(app), {
      module: opts.module ?? 'sample',
      jobType: opts.jobType ?? 'reminder',
      dueAt,
      payload: opts.payload ?? {},
      recurrence: opts.recurrence ?? null,
      uniqueKey: opts.uniqueKey ?? null,
    }),
  );
}

async function cancel(tenantId: string, jobId: string): Promise<boolean> {
  return inTenantTx(app, { tenantId }, () => cancelJob(executorFor(app), jobId));
}

/** Publish in its own committed transaction, as the scheduler role. */
async function publish(limit = 100): Promise<number> {
  const client = await connectAs('app_kernel', db.name);
  try {
    await client.query('BEGIN');
    const res = await client.query<{ published: number }>(
      'SELECT kernel.publish_due_jobs($1, $2) AS published',
      [limit, 'k12-test'],
    );
    await client.query('COMMIT');
    return Number(res.rows[0]?.published ?? 0);
  } catch (err) {
    await client.query('ROLLBACK').catch(() => undefined);
    throw err;
  } finally {
    await client.end();
  }
}

/** Read the surviving schedule row plus whether it is still overdue. */
async function dueState(jobId: string): Promise<{ dueAt: Date; overdue: boolean }> {
  const rows = await queryInDatabase<{ due_at: Date; overdue: boolean }>(
    db.name,
    `SELECT due_at, (due_at <= now()) AS overdue
       FROM kernel.job_schedule WHERE id = $1`,
    [jobId],
  );
  expect(rows).toHaveLength(1);
  return { dueAt: new Date(rows[0]!.due_at), overdue: rows[0]!.overdue };
}

async function outboxFor(jobId: string) {
  return queryInDatabase<{
    event_type: string;
    tenant_id: string;
    aggregate_seq: string;
    payload: Record<string, unknown>;
  }>(
    db.name,
    `SELECT event_type, tenant_id, aggregate_seq, payload
       FROM kernel.outbox WHERE aggregate_id = $1 ORDER BY aggregate_seq`,
    [jobId],
  );
}

describe('[K12-T01] the schedule persists module, type, time, payload and unique key', () => {
  it('stores the row and upserts on the tenant-scoped unique key', async () => {
    const due = new Date(Date.now() + 60_000);
    const first = await scheduleAt(TENANT_A, due, {
      module: 'sample',
      jobType: 'reminder',
      payload: { studentId: 'S-1' },
      uniqueKey: 'reminder-1',
    });
    const second = await scheduleAt(TENANT_A, new Date(due.getTime() + 1000), {
      module: 'sample',
      jobType: 'reminder',
      payload: { studentId: 'S-1', updated: true },
      uniqueKey: 'reminder-1',
    });
    expect(second).toBe(first);

    const rows = await queryInDatabase<{
      module: string;
      job_type: string;
      payload: { studentId: string; updated?: boolean };
      tenant_id: string;
    }>(
      db.name,
      `SELECT module, job_type, payload, tenant_id FROM kernel.job_schedule WHERE id = $1`,
      [first],
    );
    expect(rows).toHaveLength(1);
    expect(rows[0]).toMatchObject({
      module: 'sample',
      job_type: 'reminder',
      tenant_id: TENANT_A,
    });
    expect(rows[0]!.payload.updated).toBe(true);
  });

  it('scopes cancellation to the owning tenant', async () => {
    const jobId = await scheduleAt(TENANT_A, new Date(Date.now() + 60_000));
    expect(await cancel(TENANT_B, jobId)).toBe(false);
    expect(await cancel(TENANT_A, jobId)).toBe(true);
    expect(await cancel(TENANT_A, jobId)).toBe(false);
  });
});

describe('[K12-T02] a due job is published as kernel.job_due through the kernel Outbox', () => {
  it('writes exactly one event and removes the one-shot schedule row', async () => {
    const jobId = await scheduleAt(TENANT_A, new Date(Date.now() - 1_000), {
      module: 'notifications',
      jobType: 'send_reminder',
      payload: { invoiceId: 'INV-9' },
    });

    expect(await publish()).toBe(1);

    const events = await outboxFor(jobId);
    expect(events).toHaveLength(1);
    expect(events[0]!.event_type).toBe('kernel.job_due');
    expect(events[0]!.tenant_id).toBe(TENANT_A);
    expect(events[0]!.payload).toMatchObject({
      jobId,
      module: 'notifications',
      jobType: 'send_reminder',
      payload: { invoiceId: 'INV-9' },
    });

    const remaining = await queryInDatabase<{ n: string }>(
      db.name,
      `SELECT count(*)::text AS n FROM kernel.job_schedule WHERE id = $1`,
      [jobId],
    );
    expect(remaining[0]!.n).toBe('0');
  });

  it('does not publish a job that is not due yet', async () => {
    const jobId = await scheduleAt(TENANT_A, new Date(Date.now() + 3_600_000));
    expect(await publish()).toBe(0);
    expect(await outboxFor(jobId)).toHaveLength(0);
  });
});

describe('[K12-T03] a due job is published once even with two workers', () => {
  it('lets only one concurrent publisher acquire the row', async () => {
    const jobId = await scheduleAt(TENANT_A, new Date(Date.now() - 1_000));

    const a = await connectAs('app_kernel', db.name);
    const b = await connectAs('app_kernel', db.name);
    try {
      await a.query('BEGIN');
      await b.query('BEGIN');
      const ra = await a.query<{ n: number }>(
        'SELECT kernel.publish_due_jobs(10, $1) AS n',
        ['worker-a'],
      );
      const rb = await b.query<{ n: number }>(
        'SELECT kernel.publish_due_jobs(10, $1) AS n',
        ['worker-b'],
      );
      const total = Number(ra.rows[0]!.n) + Number(rb.rows[0]!.n);
      expect(total).toBe(1);
      await a.query('COMMIT');
      await b.query('COMMIT');
    } catch (err) {
      await a.query('ROLLBACK').catch(() => undefined);
      await b.query('ROLLBACK').catch(() => undefined);
      throw err;
    } finally {
      await a.end();
      await b.end();
    }

    expect(await outboxFor(jobId)).toHaveLength(1);
  });
});

describe('[K12-T04] a recurring job reschedules itself after publication', () => {
  it('advances due_at in the same publication and does not publish twice', async () => {
    const jobId = await scheduleAt(TENANT_A, new Date(Date.now() - 1_000), {
      recurrence: '1 hour',
      jobType: 'recurring',
    });

    expect(await publish()).toBe(1);
    const rows = await queryInDatabase<{ future: boolean; seq: string }>(
      db.name,
      `SELECT (due_at > now() + interval '55 minutes') AS future,
              recurrence_interval::text AS seq
         FROM kernel.job_schedule WHERE id = $1`,
      [jobId],
    );
    expect(rows).toHaveLength(1);
    expect(rows[0]!.future).toBe(true);

    expect(await publish()).toBe(0);
    const events = await outboxFor(jobId);
    expect(events).toHaveLength(1);
    expect(events[0]!.aggregate_seq).toBe('1');
  });
});

describe('[K12-T05] cancelling a scheduled job before its time publishes nothing', () => {
  it('publishes only the job that was not cancelled', async () => {
    const cancelled = await scheduleAt(TENANT_A, new Date(Date.now() + 3_600_000));
    const kept = await scheduleAt(TENANT_A, new Date(Date.now() - 1_000));
    expect(await cancel(TENANT_A, cancelled)).toBe(true);

    expect(await publish()).toBe(1);
    expect(await outboxFor(cancelled)).toHaveLength(0);
    expect(await outboxFor(kept)).toHaveLength(1);
  });
});

describe('[K12-T06] a recurring timer that fell behind replays every missed occurrence', () => {
  /**
   * Characterization test for the *current*, owner-approved-pending semantics.
   *
   * `publish_due_jobs` advances `due_at` by exactly one interval
   * (`due_at = r.due_at + r.recurrence_interval`), never to the next future
   * occurrence, so a job that was due N intervals ago is published N times in
   * consecutive passes. See `docs/where_we_are/others/decisions/adr/adr-0001-timer-recurrence-semantics.md`
   * — this test pins the behaviour that ADR describes; it does not endorse a
   * change.
   *
   * The job is 2h30m overdue on a 1-hour recurrence, so exactly three
   * occurrences are in the past and the fourth lands ~30 minutes in the future.
   * That margin is what makes the assertion exact instead of racing the clock.
   */
  it('publishes three occurrences for a job 2h30m overdue, one per pass', async () => {
    const overdueMs = 2.5 * 60 * 60 * 1000;
    const jobId = await scheduleAt(TENANT_A, new Date(Date.now() - overdueMs), {
      recurrence: '1 hour',
      jobType: 'recurring_overdue',
    });

    // Occurrence 1 of 3: the row is still in the past, so it stays eligible.
    const first = await publish();
    expect(first).toBe(1);
    expect(await dueState(jobId)).toMatchObject({ overdue: true });
    expect(await outboxFor(jobId)).toHaveLength(1);

    // Occurrence 2 of 3.
    expect(await publish()).toBe(1);
    expect(await dueState(jobId)).toMatchObject({ overdue: true });
    expect(await outboxFor(jobId)).toHaveLength(2);

    // Occurrence 3 of 3: this pass advances due_at ~30 minutes into the future.
    expect(await publish()).toBe(1);
    expect(await dueState(jobId)).toMatchObject({ overdue: false });
    expect(await outboxFor(jobId)).toHaveLength(3);

    // Nothing is left overdue, so a further pass publishes nothing. This is the
    // replay stopping at the present, not an unbounded loop.
    expect(await publish()).toBe(0);
    expect(await dueState(jobId)).toMatchObject({ overdue: false });

    const events = await outboxFor(jobId);
    expect(events.map((e) => e.aggregate_seq)).toEqual(['1', '2', '3']);
    expect(events.every((e) => e.event_type === 'kernel.job_due')).toBe(true);
    expect(events.every((e) => e.tenant_id === TENANT_A)).toBe(true);
    expect(events[0]!.payload).toMatchObject({ jobId, jobType: 'recurring_overdue' });
  });
});

describe('[K12-T07] a duplicate claim in the same transaction publishes nothing twice', () => {
  /**
   * "Claim again" is the realistic duplicate: a scheduler that retries its own
   * publication call (or a loop that runs twice inside one transaction) must not
   * emit a second event. The first claim advances `due_at` inside the same
   * transaction, so the second claim cannot see the row as due — the guard is the
   * row state, not an in-memory flag.
   */
  it('returns 0 for the second claim and leaves a single event with seq 1', async () => {
    const jobId = await scheduleAt(TENANT_A, new Date(Date.now() - 60_000), {
      recurrence: '1 hour',
      jobType: 'recurring_claim',
    });

    const client = await connectAs('app_kernel', db.name);
    try {
      await client.query('BEGIN');
      const first = await client.query<{ n: number }>(
        'SELECT kernel.publish_due_jobs(100, $1) AS n',
        ['claim-a'],
      );
      const second = await client.query<{ n: number }>(
        'SELECT kernel.publish_due_jobs(100, $1) AS n',
        ['claim-b'],
      );
      await client.query('COMMIT');
      expect(Number(first.rows[0]!.n)).toBeGreaterThanOrEqual(1);
      expect(Number(second.rows[0]!.n)).toBe(0);
    } catch (err) {
      await client.query('ROLLBACK').catch(() => undefined);
      throw err;
    } finally {
      await client.end();
    }

    const events = await outboxFor(jobId);
    expect(events).toHaveLength(1);
    expect(events[0]!.aggregate_seq).toBe('1');
    expect(await dueState(jobId)).toMatchObject({ overdue: false });
  });
});

describe('[K12-T08] two concurrent workers publish each recurring job exactly once', () => {
  /**
   * `FOR UPDATE SKIP LOCKED` is what makes concurrent schedulers safe, and the
   * recurring path is the riskier one: it *updates* the row instead of deleting
   * it, so a bug would leave the same job due and re-claimable by the other
   * worker. Twelve due recurring jobs, two workers in overlapping transactions:
   * every job must end with exactly one event and one interval of advancement.
   */
  it('splits the due set between workers without duplicating an occurrence', async () => {
    const created: string[] = [];
    for (let i = 0; i < 12; i += 1) {
      created.push(
        await scheduleAt(TENANT_A, new Date(Date.now() - 60_000), {
          recurrence: '1 hour',
          jobType: 'recurring_concurrent',
          uniqueKey: `concurrent-${i}`,
        }),
      );
    }
    expect(new Set(created).size).toBe(12);

    const a = await connectAs('app_kernel', db.name);
    const b = await connectAs('app_kernel', db.name);
    try {
      await a.query('BEGIN');
      await b.query('BEGIN');
      const ra = await a.query<{ n: number }>(
        'SELECT kernel.publish_due_jobs(100, $1) AS n',
        ['worker-a'],
      );
      const rb = await b.query<{ n: number }>(
        'SELECT kernel.publish_due_jobs(100, $1) AS n',
        ['worker-b'],
      );
      const total = Number(ra.rows[0]!.n) + Number(rb.rows[0]!.n);
      // Neither worker can publish a row the other holds, and the twelve jobs are
      // the only ones created here, so the union is exactly twelve.
      expect(total).toBe(12);
      await a.query('COMMIT');
      await b.query('COMMIT');
    } catch (err) {
      await a.query('ROLLBACK').catch(() => undefined);
      await b.query('ROLLBACK').catch(() => undefined);
      throw err;
    } finally {
      await a.end();
      await b.end();
    }

    for (const jobId of created) {
      const events = await outboxFor(jobId);
      expect(events).toHaveLength(1);
      expect(events[0]!.aggregate_seq).toBe('1');
      // Advanced by exactly one interval, not left claimable.
      expect(await dueState(jobId)).toMatchObject({ overdue: false });
    }
  });
});

describe('[K12] kernel state is not readable by a module role', () => {
  it('denies app_sample direct access to kernel.outbox', async () => {
    const err = await expectFailure(app, 'SELECT * FROM kernel.outbox');
    expect(err).not.toBeNull();
    expect(err!.message).toMatch(/permission denied/i);
  });
});
