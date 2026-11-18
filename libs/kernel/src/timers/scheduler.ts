import type { Executor } from '../db/tenant-database';

/**
 * Kernel timer scheduling API (K-12).
 *
 * Modules never touch `kernel.job_schedule` directly. They call these helpers
 * inside their existing tenant transaction, so scheduling participates in the
 * same commit/rollback as the business change that caused it.
 *
 * The tenant is taken from `app.tenant_id` by `kernel.schedule_job()`, not from
 * the arguments: a caller cannot schedule work for a different tenant.
 */
export interface ScheduleJobInput {
  module: string;
  jobType: string;
  /** Absolute instant at which the job should be published. */
  dueAt: Date;
  payload?: Record<string, unknown>;
  /** PostgreSQL interval literal, e.g. `'1 hour'`. Null/omitted = one-shot. */
  recurrence?: string | null;
  /**
   * Optional idempotency key, unique per tenant + module. Scheduling the same
   * key again updates the existing pending job instead of creating a second.
   */
  uniqueKey?: string | null;
}

/** Schedule (or idempotently re-schedule) a job and return its public id. */
export async function scheduleJob(tx: Executor, input: ScheduleJobInput): Promise<string> {
  const rows = await tx.query<{ job_id: string }>(
    `SELECT kernel.schedule_job($1, $2, $3, $4::jsonb, $5::interval, $6) AS job_id`,
    [
      input.module,
      input.jobType,
      input.dueAt,
      JSON.stringify(input.payload ?? {}),
      input.recurrence ?? null,
      input.uniqueKey ?? null,
    ],
  );
  const jobId = rows[0]?.job_id;
  if (!jobId) throw new Error('kernel.schedule_job returned no job id');
  return jobId;
}

/**
 * Cancel a pending job. Returns false when the job is already due, already
 * published, or belongs to another tenant (RLS filters it out).
 */
export async function cancelJob(tx: Executor, jobId: string): Promise<boolean> {
  const rows = await tx.query<{ cancelled: boolean }>(
    `SELECT kernel.cancel_job($1) AS cancelled`,
    [jobId],
  );
  return rows[0]?.cancelled === true;
}
