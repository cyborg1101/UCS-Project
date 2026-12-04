import { z } from 'zod';

/**
 * Worker configuration (K-07/K-08/K-09/K-12 background runtime).
 *
 * The four database URLs are mandatory and have no defaults: a worker that
 * quietly falls back to a shared/superuser connection would defeat the SAD
 * §10.4 role separation.
 *
 * Each URL is also pinned to the exact role that owns that background
 * responsibility. A connection string whose username is not the expected role
 * is rejected before any pool exists, so a copy/paste mistake (relay URL pasted
 * into DATABASE_URL_KERNEL) fails closed instead of silently running the kernel
 * loop under relay privileges. The expected mapping comes from
 * `db/migrations/cluster/0001_roles.sql`, `cluster/0002_kernel_roles.sql` and
 * SAD v2.1 §10.4.
 *
 * Optional scheduling values do have documented defaults. Nothing here is
 * logged, so connection strings never reach the log stream.
 */
export const WORKER_ROLE_BY_VARIABLE = {
  DATABASE_URL_RELAY: 'app_relay',
  DATABASE_URL_SAMPLE: 'app_sample',
  DATABASE_URL_AUDIT_CHAINER: 'app_audit_chainer',
  DATABASE_URL_KERNEL: 'app_kernel',
} as const;

export type WorkerDatabaseVariable = keyof typeof WORKER_ROLE_BY_VARIABLE;

/**
 * Roles that must never back a background loop. `migrator` owns every schema
 * object, `owner_*` and `*_reader` are NOLOGIN object owners, and `postgres`
 * bypasses RLS entirely. None of them may appear as a runtime connection
 * identity, even if the operator names the variable correctly.
 */
export const FORBIDDEN_RUNTIME_ROLES: readonly string[] = [
  'postgres',
  'migrator',
  'owner_sample',
  'owner_kernel',
  'relay_reader',
  'consumer_reader',
];

export interface WorkerConfig {
  databaseUrlRelay: string;
  databaseUrlSample: string;
  databaseUrlAuditChainer: string;
  databaseUrlKernel: string;
  relayIntervalMs: number;
  auditChainIntervalMs: number;
  kernelIntervalMs: number;
  relaySchemas: string[];
}

export class WorkerConfigError extends Error {
  constructor(message: string) {
    super(message);
    this.name = 'WorkerConfigError';
  }
}

/** PostgreSQL identifiers are interpolated into relay SQL, so validate tightly. */
const SCHEMA_NAME = /^[a-z_][a-z0-9_]*$/;

/**
 * Validate one background connection URL: PostgreSQL scheme, a username, and
 * exactly the role that variable is documented to use.
 */
function postgresUrl(variable: WorkerDatabaseVariable) {
  const expectedRole = WORKER_ROLE_BY_VARIABLE[variable];
  return z
    .string({ required_error: `${variable} is required` })
    .trim()
    .min(1, `${variable} is required`)
    .superRefine((value, ctx) => {
      let parsed: URL;
      try {
        parsed = new URL(value);
      } catch {
        ctx.addIssue({
          code: z.ZodIssueCode.custom,
          message: `${variable} must be a valid PostgreSQL connection URL`,
        });
        return;
      }
      if (parsed.protocol !== 'postgres:' && parsed.protocol !== 'postgresql:') {
        ctx.addIssue({
          code: z.ZodIssueCode.custom,
          message: `${variable} must use the postgres:// or postgresql:// scheme`,
        });
        return;
      }

      // The username is the only place a connection string names its role.
      let username: string;
      try {
        username = decodeURIComponent(parsed.username);
      } catch {
        ctx.addIssue({
          code: z.ZodIssueCode.custom,
          message: `${variable} has a malformed username`,
        });
        return;
      }

      if (username === '') {
        ctx.addIssue({
          code: z.ZodIssueCode.custom,
          message: `${variable} must name the ${expectedRole} role in its username`,
        });
        return;
      }

      if (FORBIDDEN_RUNTIME_ROLES.includes(username)) {
        ctx.addIssue({
          code: z.ZodIssueCode.custom,
          message: `${variable} must not connect as ${username}: that role is not a runtime identity`,
        });
        return;
      }

      if (username !== expectedRole) {
        // Deliberately names the variable, the expected role and the observed
        // role — never the password or the rest of the URL.
        ctx.addIssue({
          code: z.ZodIssueCode.custom,
          message: `${variable} must connect as ${expectedRole} (got ${username})`,
        });
      }
    });
}

const envSchema = z.object({
  DATABASE_URL_RELAY: postgresUrl('DATABASE_URL_RELAY'),
  DATABASE_URL_SAMPLE: postgresUrl('DATABASE_URL_SAMPLE'),
  DATABASE_URL_AUDIT_CHAINER: postgresUrl('DATABASE_URL_AUDIT_CHAINER'),
  DATABASE_URL_KERNEL: postgresUrl('DATABASE_URL_KERNEL'),
  RELAY_INTERVAL_MS: z.coerce.number().int().positive().default(1000),
  AUDIT_CHAIN_INTERVAL_MS: z.coerce.number().int().positive().default(2000),
  KERNEL_INTERVAL_MS: z.coerce.number().int().positive().default(1000),
  // The kernel outbox must be drained alongside every module's outbox.
  RELAY_SCHEMAS: z.string().default('sample,kernel'),
});

function parseSchemas(raw: string): string[] {
  const schemas: string[] = [];
  for (const part of raw.split(',')) {
    const schema = part.trim();
    if (schema.length === 0) continue;
    if (!SCHEMA_NAME.test(schema)) {
      throw new WorkerConfigError(
        `RELAY_SCHEMAS contains an invalid schema name: "${schema}" (expected [a-z_][a-z0-9_]*)`,
      );
    }
    if (!schemas.includes(schema)) schemas.push(schema);
  }
  if (schemas.length === 0) {
    throw new WorkerConfigError('RELAY_SCHEMAS must list at least one schema');
  }
  return schemas;
}

/**
 * Validate the process environment. Throws WorkerConfigError with a message
 * that names the offending variable before any pool or Nest container exists.
 */
export function loadConfig(env: NodeJS.ProcessEnv = process.env): WorkerConfig {
  const parsed = envSchema.safeParse(env);
  if (!parsed.success) {
    const first = parsed.error.issues[0];
    const field = first?.path.join('.') ?? '';
    const message = first?.message ?? 'invalid worker configuration';
    const prefixed = field && !message.includes(field) ? `${field}: ${message}` : message;
    throw new WorkerConfigError(prefixed);
  }

  try {
    const config: WorkerConfig = {
      databaseUrlRelay: parsed.data.DATABASE_URL_RELAY,
      databaseUrlSample: parsed.data.DATABASE_URL_SAMPLE,
      databaseUrlAuditChainer: parsed.data.DATABASE_URL_AUDIT_CHAINER,
      databaseUrlKernel: parsed.data.DATABASE_URL_KERNEL,
      relayIntervalMs: parsed.data.RELAY_INTERVAL_MS,
      auditChainIntervalMs: parsed.data.AUDIT_CHAIN_INTERVAL_MS,
      kernelIntervalMs: parsed.data.KERNEL_INTERVAL_MS,
      relaySchemas: parseSchemas(parsed.data.RELAY_SCHEMAS),
    };
    assertDistinctConnections(config);
    return config;
  } catch (err) {
    if (err instanceof WorkerConfigError) throw err;
    throw new WorkerConfigError(err instanceof Error ? err.message : String(err));
  }
}

/**
 * Two loops sharing one URL would mean one loop silently running under the
 * other's role — for example the timer loop draining with `app_relay`
 * privileges. Compare the user+host+database triple, so a password-only
 * difference is not reported as distinct and the same database is required.
 */
function assertDistinctConnections(config: WorkerConfig): void {
  const seen = new Map<string, WorkerDatabaseVariable>();
  for (const variable of Object.keys(WORKER_ROLE_BY_VARIABLE) as WorkerDatabaseVariable[]) {
    const url = urlForVariable(config, variable);
    const parsed = new URL(url);
    const identity = `${parsed.username}@${parsed.host}${parsed.pathname}`;
    const previous = seen.get(identity);
    if (previous !== undefined) {
      throw new WorkerConfigError(`${variable} must not reuse the connection of ${previous}`);
    }
    seen.set(identity, variable);
  }
}

function urlForVariable(config: WorkerConfig, variable: WorkerDatabaseVariable): string {
  switch (variable) {
    case 'DATABASE_URL_RELAY':
      return config.databaseUrlRelay;
    case 'DATABASE_URL_SAMPLE':
      return config.databaseUrlSample;
    case 'DATABASE_URL_AUDIT_CHAINER':
      return config.databaseUrlAuditChainer;
    case 'DATABASE_URL_KERNEL':
      return config.databaseUrlKernel;
  }
}

/** The expected runtime role for each configured pool, used by the preflight. */
export function expectedRoleFor(variable: WorkerDatabaseVariable): string {
  return WORKER_ROLE_BY_VARIABLE[variable];
}
