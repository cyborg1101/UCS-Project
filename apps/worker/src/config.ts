import { z } from 'zod';

/**
 * Worker configuration (K-07/K-08/K-09 background runtime).
 *
 * The three database URLs are mandatory and have no defaults: a worker that
 * quietly falls back to a shared/superuser connection would defeat the SAD
 * §10.4 role separation. Optional scheduling values do have documented
 * defaults. Nothing here is logged, so connection strings never reach the
 * log stream.
 */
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

function postgresUrl(name: string) {
  return z
    .string({ required_error: `${name} is required` })
    .trim()
    .min(1, `${name} is required`)
    .superRefine((value, ctx) => {
      let parsed: URL;
      try {
        parsed = new URL(value);
      } catch {
        ctx.addIssue({
          code: z.ZodIssueCode.custom,
          message: `${name} must be a valid PostgreSQL connection URL`,
        });
        return;
      }
      if (parsed.protocol !== 'postgres:' && parsed.protocol !== 'postgresql:') {
        ctx.addIssue({
          code: z.ZodIssueCode.custom,
          message: `${name} must use the postgres:// or postgresql:// scheme`,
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
    return {
      databaseUrlRelay: parsed.data.DATABASE_URL_RELAY,
      databaseUrlSample: parsed.data.DATABASE_URL_SAMPLE,
      databaseUrlAuditChainer: parsed.data.DATABASE_URL_AUDIT_CHAINER,
      databaseUrlKernel: parsed.data.DATABASE_URL_KERNEL,
      relayIntervalMs: parsed.data.RELAY_INTERVAL_MS,
      auditChainIntervalMs: parsed.data.AUDIT_CHAIN_INTERVAL_MS,
      kernelIntervalMs: parsed.data.KERNEL_INTERVAL_MS,
      relaySchemas: parseSchemas(parsed.data.RELAY_SCHEMAS),
    };
  } catch (err) {
    if (err instanceof WorkerConfigError) throw err;
    throw new WorkerConfigError(err instanceof Error ? err.message : String(err));
  }
}
