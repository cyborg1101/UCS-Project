import { z } from 'zod';

/**
 * Startup configuration for the UCS API.
 *
 * Everything the process needs is read and validated *before* Nest is created,
 * so a half-configured API cannot begin listening. There are deliberately no
 * secret defaults: `PUBLIC_ID_SECRET` must be supplied by the operator.
 */
export type ApiNodeEnv = 'development' | 'test' | 'production';

export interface ApiConfig {
  readonly nodeEnv: ApiNodeEnv;
  /** Application connection; the role must be `app_sample` (RLS applies to it). */
  readonly databaseUrl: string;
  readonly publicIdSecret: string;
  readonly apiPort: number;
  readonly databasePoolMax: number;
  readonly devAuthBypass: boolean;
  readonly devAuthToken: string | null;
  readonly devTenantId: string | null;
  readonly devUserId: string | null;
  readonly devTenantCode: string | null;
  readonly logLevel: string;
}

export class ConfigError extends Error {
  constructor(message: string) {
    super(message);
    this.name = 'ConfigError';
  }
}

const UUID_RE = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i;
const TENANT_CODE_RE = /^[A-Z]{2}$/;

const EnvSchema = z.object({
  NODE_ENV: z.enum(['development', 'test', 'production']).default('development'),
  DATABASE_URL: z
    .string({ required_error: 'DATABASE_URL is required' })
    .min(1, 'DATABASE_URL is required'),
  PUBLIC_ID_SECRET: z
    .string({ required_error: 'PUBLIC_ID_SECRET is required' })
    .min(1, 'PUBLIC_ID_SECRET is required'),
  API_PORT: z.coerce.number().int().min(1).max(65_535).default(3000),
  DATABASE_POOL_MAX: z.coerce.number().int().min(1).max(50).default(3),
  DEV_AUTH_BYPASS: z.string().optional(),
  DEV_AUTH_TOKEN: z.string().optional(),
  DEV_TENANT_ID: z.string().optional(),
  DEV_USER_ID: z.string().optional(),
  DEV_TENANT_CODE: z.string().optional(),
  LOG_LEVEL: z.string().min(1).default('info'),
});

type RawEnv = z.infer<typeof EnvSchema>;

function parseBoolean(value: string | undefined, name: string): boolean {
  if (value === undefined || value.trim() === '') return false;

  const normalised = value.trim().toLowerCase();
  if (['1', 'true', 'yes', 'on'].includes(normalised)) return true;
  if (['0', 'false', 'no', 'off'].includes(normalised)) return false;

  throw new ConfigError(`${name} must be one of 1/0/true/false/yes/no/on/off`);
}

/**
 * Validate the application connection without ever echoing credentials.
 * The API must never connect as an owner, migrator or superuser: those roles
 * would bypass the RLS guarantees this service relies on.
 */
function validateDatabaseUrl(raw: string): string {
  let url: URL;
  try {
    url = new URL(raw);
  } catch {
    throw new ConfigError('DATABASE_URL must be a valid postgres:// connection URL');
  }

  if (url.protocol !== 'postgres:' && url.protocol !== 'postgresql:') {
    throw new ConfigError('DATABASE_URL must use the postgres:// protocol');
  }
  if (decodeURIComponent(url.username) !== 'app_sample') {
    throw new ConfigError('DATABASE_URL must connect as the app_sample role');
  }
  return raw;
}

function validateOptionalUuid(value: string | undefined, name: string): string | null {
  if (value === undefined || value.trim() === '') return null;
  const trimmed = value.trim();
  if (!UUID_RE.test(trimmed)) throw new ConfigError(`${name} must be a UUID`);
  return trimmed;
}

function validateOptionalTenantCode(value: string | undefined): string | null {
  if (value === undefined || value.trim() === '') return null;
  const trimmed = value.trim().toUpperCase();
  if (!TENANT_CODE_RE.test(trimmed)) throw new ConfigError('DEV_TENANT_CODE must be two uppercase letters');
  return trimmed;
}

function formatZodError(error: z.ZodError): string {
  return error.issues
    .map((issue) => {
      const path = issue.path.length > 0 ? `${issue.path.join('.')}: ` : '';
      return `${path}${issue.message}`;
    })
    .join('; ');
}

export function loadConfig(env: NodeJS.ProcessEnv = process.env): ApiConfig {
  let raw: RawEnv;
  try {
    raw = EnvSchema.parse(env);
  } catch (error) {
    if (error instanceof z.ZodError) throw new ConfigError(formatZodError(error));
    throw error;
  }

  const databaseUrl = validateDatabaseUrl(raw.DATABASE_URL);
  const devAuthBypass = parseBoolean(raw.DEV_AUTH_BYPASS, 'DEV_AUTH_BYPASS');

  // The bypass is development-only by construction. Refusing to start is safer
  // than silently ignoring the flag in production, where an operator might
  // believe authentication was disabled on purpose.
  if (raw.NODE_ENV === 'production' && devAuthBypass) {
    throw new ConfigError('DEV_AUTH_BYPASS must not be enabled when NODE_ENV=production');
  }

  const devTenantId = validateOptionalUuid(raw.DEV_TENANT_ID, 'DEV_TENANT_ID');
  const devUserId = validateOptionalUuid(raw.DEV_USER_ID, 'DEV_USER_ID');
  const devTenantCode = validateOptionalTenantCode(raw.DEV_TENANT_CODE);
  const devAuthToken = raw.DEV_AUTH_TOKEN?.trim() ?? '';

  if (devAuthBypass) {
    if (!devAuthToken) {
      throw new ConfigError('DEV_AUTH_TOKEN is required when DEV_AUTH_BYPASS is enabled');
    }
    if (!devTenantId) {
      throw new ConfigError('DEV_TENANT_ID is required when DEV_AUTH_BYPASS is enabled');
    }
  }

  return {
    nodeEnv: raw.NODE_ENV,
    databaseUrl,
    publicIdSecret: raw.PUBLIC_ID_SECRET,
    apiPort: raw.API_PORT,
    databasePoolMax: raw.DATABASE_POOL_MAX,
    devAuthBypass,
    devAuthToken: devAuthBypass ? devAuthToken : null,
    devTenantId,
    devUserId,
    devTenantCode,
    logLevel: raw.LOG_LEVEL,
  };
}
