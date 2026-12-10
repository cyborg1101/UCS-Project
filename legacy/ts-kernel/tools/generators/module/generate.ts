/**
 * K-14 module generator.
 *
 * Usage:
 *   npm run g:module -- --name <kebab-case> --schema <snake_case> \
 *     [--out <parent-dir>] [--dry-run] [--force]
 *
 * Exit codes: 0 on success, 1 on any validation or I/O error.
 *
 * The generated module mirrors `libs/modules/sample` and the mandatory template
 * in SAD §24 / Phase 0 K-14:
 *   - public/internal boundary with a single `*.public.ts` facade;
 *   - tenant-scoped PostgreSQL schema with FORCE RLS and a `tenant_isolation`
 *     policy on every table;
 *   - outbox/inbox/offset/DLQ/idempotency tables and the outbox/DLQ/consumer
 *     functions;
 *   - withTenantTx, IdempotencyService, AuditService and an outbox publisher
 *     wired into one business transaction;
 *   - a module-local notification manifest and event contract, plus test and
 *     traceability skeletons.
 *
 * The generator deliberately does NOT edit `libs/platform/messaging/src/envelope.ts`
 * or `db/schemas-contract/`. Registering a module event there would mutate the
 * platform and, if the registration were forgotten, create an orphan schema that
 * `check:contracts` rejects. The module-local contract is the safe template; the
 * README records the registration step.
 */
import {
  existsSync,
  lstatSync,
  mkdirSync,
  readdirSync,
  readFileSync,
  unlinkSync,
  writeFileSync,
} from 'node:fs';
import { dirname, join, resolve } from 'node:path';

export interface CliIo {
  stdout: (line: string) => void;
  stderr: (line: string) => void;
  cwd?: string;
}

export interface CliOptions {
  name: string;
  schema: string;
  outDir: string;
  dryRun: boolean;
  force: boolean;
}

export interface PlannedFile {
  /** Path relative to the generated module directory. */
  path: string;
  content: string;
}

const REPO_ROOT = resolve(__dirname, '../../..');
const DEFAULT_OUT = join(REPO_ROOT, 'libs/modules');

const NAME_RE = /^[a-z][a-z0-9]*(?:-[a-z0-9]+)*$/;
const SCHEMA_RE = /^[a-z][a-z0-9]*(?:_[a-z0-9]+)*$/;
const MAX_NAME_LENGTH = 64;
/** PostgreSQL identifiers are silently truncated beyond NAMEDATALEN - 1. */
const MAX_SCHEMA_LENGTH = 63;

const RESERVED_MODULE_NAMES = new Set([
  'app',
  'apps',
  'audit',
  'common',
  'config',
  'core',
  'database',
  'db',
  'dist',
  'docs',
  'files',
  'generated',
  'index',
  'internal',
  'kernel',
  'libs',
  'messaging',
  'migration',
  'migrations',
  'node-modules',
  'node_modules',
  'package',
  'platform',
  'public',
  'schema',
  'shared',
  'src',
  'temp',
  'test',
  'tests',
  'tmp',
  'tools',
]);

const RESERVED_SCHEMA_NAMES = new Set([
  'app',
  'apps',
  'audit',
  'db',
  'docs',
  'information_schema',
  'kernel',
  'libs',
  'messaging',
  'pg_catalog',
  'pg_temp',
  'pg_toast',
  'pg_toast_temp',
  'platform',
  'public',
  'shared',
  'tests',
  'tools',
]);

const USAGE = [
  'Usage: npm run g:module -- --name <kebab-case> --schema <snake_case> [options]',
  '',
  'Required:',
  '  --name <kebab-case>   Module/package name, e.g. demo-widget',
  '  --schema <snake_case> PostgreSQL schema, e.g. demo_widget',
  '',
  'Options:',
  '  --out <dir>           Parent directory for the module (default: libs/modules)',
  '  --dry-run             Print the planned files and write nothing',
  '  --force               Overwrite files in an existing module directory',
  '  --help                Show this help',
].join('\n');

class CliError extends Error {}

function fail(message: string): never {
  throw new CliError(message);
}

function defaultIo(): CliIo {
  return {
    stdout: (line) => console.log(line),
    stderr: (line) => console.error(line),
  };
}

export function parseArgs(argv: string[], cwd: string = process.cwd()): CliOptions & { help: boolean } {
  const values = new Map<string, string>();
  const booleans = new Set<string>();
  let help = false;

  for (let i = 0; i < argv.length; i += 1) {
    const arg = argv[i]!;

    if (arg === '--help' || arg === '-h') {
      help = true;
      continue;
    }
    if (arg === '--dry-run' || arg === '--force') {
      if (booleans.has(arg)) fail(`duplicate option ${arg}`);
      booleans.add(arg);
      continue;
    }
    if (arg === '--name' || arg === '--schema' || arg === '--out') {
      if (values.has(arg)) fail(`duplicate option ${arg}`);
      const value = argv[i + 1];
      if (value === undefined || value.startsWith('--')) {
        fail(`missing value for ${arg}`);
      }
      values.set(arg, value);
      i += 1;
      continue;
    }
    if (arg.startsWith('-')) {
      fail(`unknown option ${arg}`);
    }
    fail(`unexpected argument "${arg}"`);
  }

  if (help) {
    return { help: true, name: '', schema: '', outDir: DEFAULT_OUT, dryRun: false, force: false };
  }

  const name = values.get('--name') ?? '';
  const schema = values.get('--schema') ?? '';
  const outDirArg = values.get('--out');

  if (!name) fail('missing required option --name');
  if (!schema) fail('missing required option --schema');

  return {
    help: false,
    name,
    schema,
    outDir: outDirArg ? resolve(cwd, outDirArg) : DEFAULT_OUT,
    dryRun: booleans.has('--dry-run'),
    force: booleans.has('--force'),
  };
}

export function validateModuleName(name: string): void {
  if (name.length === 0) fail('invalid --name: module name must not be empty');
  if (name.includes('/') || name.includes('\\') || name.includes('..') || name.includes('\0')) {
    fail(`invalid --name "${name}": path traversal is not allowed`);
  }
  if (name.length > MAX_NAME_LENGTH) {
    fail(`invalid --name "${name}": maximum length is ${MAX_NAME_LENGTH}`);
  }
  if (!NAME_RE.test(name)) {
    fail(
      `invalid --name "${name}": expected kebab-case (lowercase words separated by a single hyphen)`,
    );
  }
  if (RESERVED_MODULE_NAMES.has(name)) {
    fail(`module name "${name}" is reserved by the platform`);
  }
}

export function validateSchemaName(schema: string): void {
  if (schema.length === 0) fail('invalid --schema: schema name must not be empty');
  if (schema.includes('/') || schema.includes('\\') || schema.includes('..') || schema.includes('\0')) {
    fail(`invalid --schema "${schema}": path traversal is not allowed`);
  }
  if (schema.length > MAX_SCHEMA_LENGTH) {
    fail(`invalid --schema "${schema}": maximum length is ${MAX_SCHEMA_LENGTH}`);
  }
  if (!SCHEMA_RE.test(schema)) {
    fail(
      `invalid --schema "${schema}": expected snake_case (lowercase words separated by a single underscore)`,
    );
  }
  if (schema.startsWith('pg_')) {
    fail(`schema "${schema}" is reserved for PostgreSQL internals`);
  }
  if (RESERVED_SCHEMA_NAMES.has(schema)) {
    fail(`schema name "${schema}" is reserved by the platform`);
  }
}

export function existingModuleNames(root: string = REPO_ROOT): string[] {
  const modulesDir = join(root, 'libs/modules');
  if (!existsSync(modulesDir)) return [];
  return readdirSync(modulesDir, { withFileTypes: true })
    .filter((entry) => entry.isDirectory())
    .map((entry) => entry.name)
    .sort();
}

export function existingSchemaNames(root: string = REPO_ROOT): string[] {
  const migrationsDir = join(root, 'db/migrations');
  const schemas = new Set<string>();
  if (!existsSync(migrationsDir)) return [];

  for (const file of readdirSync(migrationsDir).filter((f) => f.endsWith('.sql')).sort()) {
    const sql = readFileSync(join(migrationsDir, file), 'utf8');
    for (const match of sql.matchAll(
      /CREATE\s+SCHEMA\s+(?:IF\s+NOT\s+EXISTS\s+)?([a-z_][a-z0-9_]*)/gi,
    )) {
      const name = match[1];
      if (name) schemas.add(name.toLowerCase());
    }
  }
  return [...schemas].sort();
}

export function assertNoCollision(
  name: string,
  schema: string,
  root: string = REPO_ROOT,
): void {
  const modules = existingModuleNames(root);
  const schemas = new Set(existingSchemaNames(root));
  const schemaAsKebab = schema.replace(/_/g, '-');
  const nameAsSnake = name.replace(/-/g, '_');

  if (modules.includes(name) || modules.includes(schemaAsKebab)) {
    fail(
      `module "${name}" already exists (existing modules: ${modules.join(', ') || 'none'})`,
    );
  }
  if (schemas.has(schema) || schemas.has(nameAsSnake)) {
    fail(
      `schema "${schema}" is already used by an existing module (existing schemas: ${
        [...schemas].join(', ') || 'none'
      })`,
    );
  }
}

function pascal(name: string): string {
  return name
    .split('-')
    .map((part) => `${part.charAt(0).toUpperCase()}${part.slice(1)}`)
    .join('');
}

function upperSnake(name: string): string {
  return name.replace(/-/g, '_').toUpperCase();
}

function eventSlug(name: string): string {
  return name.replace(/-/g, '_');
}

function nextMigrationNumber(dir: string): string {
  const max = existsSync(dir)
    ? readdirSync(dir)
        .map((file) => /^(\d{4})_.*\.sql$/.exec(file))
        .filter((m): m is RegExpExecArray => m !== null)
        .reduce((acc, m) => Math.max(acc, Number(m[1])), 0)
    : 0;
  return String(max + 1).padStart(4, '0');
}

function resolveTarget(options: CliOptions, cwd: string): string {
  if (!options.outDir) fail('invalid --out: output directory must not be empty');
  return join(resolve(cwd, options.outDir), options.name);
}

function assertCanWrite(target: string, force: boolean): void {
  if (!existsSync(target)) return;
  const stat = lstatSync(target);
  if (stat.isSymbolicLink()) {
    fail(`refusing to write through symlink at ${target}`);
  }
  if (!force) {
    fail(`target ${target} already exists; pass --force to overwrite`);
  }
  if (!stat.isDirectory() && !stat.isFile()) {
    fail(`target ${target} is not a regular file or directory`);
  }
}

function writeFiles(target: string, files: PlannedFile[], force: boolean): void {
  if (existsSync(target)) {
    const stat = lstatSync(target);
    if (force && stat.isFile()) unlinkSync(target);
  }
  mkdirSync(target, { recursive: true });
  for (const file of files) {
    const absolute = join(target, file.path);
    mkdirSync(dirname(absolute), { recursive: true });
    writeFileSync(absolute, file.content, 'utf8');
  }
}

function renderPublicFacade(name: string, P: string): string {
  return `/**
 * The ONLY cross-module contract for the ${name} module.
 *
 * Consumers import from this facade (or from the package root, which re-exports
 * it). Nothing under ./internal may be imported by another module; the
 * dependency-cruiser rule and check:boundaries enforce that boundary.
 */
export type { ${P}Deps, ${P}ItemView, ${P}RequestContext } from './public/${name}.contract';
export {
  CROSS_TENANT_AUDIT_ACTION,
  ITEM_CREATED_AUDIT_ACTION,
  MODULE_NAME,
  MODULE_SCHEMA,
  create${P},
  get${P},
  validate${P}Name,
} from './${name}';
`;
}

function renderContract(name: string, P: string): string {
  return `import type { Executor, IdempotencyService } from '@ucs/kernel';
import type { PublicIdCodec } from '@ucs/shared';

/**
 * Public types for the ${name} module. Re-exported only through
 * ../${name}.public.ts; this file is not a cross-module entry point.
 */
export interface ${P}Deps {
  codec: PublicIdCodec;
  idempotency: IdempotencyService;
  /** Opens a tenant-scoped transaction, exactly as withTenantTx does. */
  withTx: <T>(tenantId: string, fn: (tx: Executor) => Promise<T>) => Promise<T>;
}

export interface ${P}RequestContext {
  tenantId: string;
  userId: string | null;
  correlationId: string;
}

export interface ${P}ItemView {
  publicId: string;
  name: string;
  seq: number;
}
`;
}

function renderErrors(schema: string, P: string, U: string): string {
  return `import { AppError } from '@ucs/shared';

/**
 * Module-specific error. Keep messages as i18n keys, never user-facing prose.
 * Shared errors (NotFound, CrossTenantAccess, ...) stay in @ucs/shared.
 */
export class Invalid${P}Input extends AppError {
  constructor(details: Record<string, unknown> = {}) {
    super('${U}_INVALID_INPUT', 'errors.${schema}.invalid_input', 400, details);
  }
}
`;
}

function renderRepository(name: string, schema: string, P: string): string {
  return `import { NotFound } from '@ucs/shared';
import type { Executor } from '@ucs/kernel';
import type { ${P}ItemView } from '../public/${name}.contract';

export interface Insert${P}Item {
  id: string;
  tenantId: string;
  publicId: string;
  name: string;
  seq: number;
  createdBy: string | null;
}

/** The authoritative tenant code. Read from the database, never from a header. */
export async function tenantCodeOf(tx: Executor, tenantId: string): Promise<string> {
  const row = await tx.queryOne<{ code: string }>(
    'SELECT code FROM platform.tenant WHERE id = $1',
    [tenantId],
  );
  if (!row) throw new NotFound({ reason: 'tenant_not_found' });
  return row.code;
}

export async function insertItem(tx: Executor, input: Insert${P}Item): Promise<void> {
  await tx.execute(
    'INSERT INTO ${schema}.item (id, tenant_id, public_id, name, seq, created_by) ' +
      'VALUES ($1, $2, $3, $4, $5, $6)',
    [input.id, input.tenantId, input.publicId, input.name, input.seq, input.createdBy],
  );
}

export async function findItem(tx: Executor, id: string): Promise<${P}ItemView | null> {
  const row = await tx.queryOne<{ public_id: string; name: string; seq: string }>(
    'SELECT public_id, name, seq FROM ${schema}.item WHERE id = $1',
    [id],
  );
  if (!row) return null;
  return { publicId: row.public_id, name: row.name, seq: Number(row.seq) };
}
`;
}

function renderEvents(name: string, schema: string, P: string, U: string): string {
  const event = eventSlug(name);
  return `import { EventContractViolation, uuidv7 } from '@ucs/shared';
import type { Executor } from '@ucs/kernel';
import { buildEnvelope, type EventEnvelope } from '@ucs/platform-messaging';

/**
 * Outbox publisher for the ${name} module.
 *
 * The event is validated locally, built with the shared envelope helper, and
 * inserted into ${schema}.outbox inside the caller's transaction. That is what
 * makes the state change and the event commit or roll back together (SAD §12.2).
 *
 * Registration with the platform Contract Registry is a deliberate manual step:
 * the generator must not edit libs/platform. See README.md.
 */
export const ${U}_EVENTS = {
  itemCreated: '${schema}.${event}_created',
} as const;

export interface ${P}EventInput {
  tenantId: string;
  aggregateId: string;
  aggregateSeq: number;
  itemId: string;
  name: string;
  correlationId?: string | null;
}

export interface ${P}ItemCreatedPayload {
  itemId: string;
  name: string;
  seq: number;
}

export function assert${P}EventPayload(payload: ${P}ItemCreatedPayload): void {
  if (!payload.itemId) {
    throw new EventContractViolation({
      eventType: ${U}_EVENTS.itemCreated,
      reason: 'item_id_required',
    });
  }
  if (payload.name.trim().length === 0) {
    throw new EventContractViolation({
      eventType: ${U}_EVENTS.itemCreated,
      reason: 'name_required',
    });
  }
  if (!Number.isInteger(payload.seq) || payload.seq < 1) {
    throw new EventContractViolation({
      eventType: ${U}_EVENTS.itemCreated,
      reason: 'seq_must_be_positive_integer',
    });
  }
}

export async function append${P}Event(
  tx: Executor,
  input: ${P}EventInput,
): Promise<EventEnvelope> {
  const payload: ${P}ItemCreatedPayload = {
    itemId: input.itemId,
    name: input.name,
    seq: input.aggregateSeq,
  };
  assert${P}EventPayload(payload);

  const envelope = buildEnvelope({
    eventId: uuidv7(),
    tenantId: input.tenantId,
    producer: '${name}',
    eventType: ${U}_EVENTS.itemCreated,
    eventVersion: 1,
    aggregateType: '${schema}_item',
    aggregateId: input.aggregateId,
    aggregateSeq: input.aggregateSeq,
    payload,
    correlationId: input.correlationId ?? null,
  });

  await tx.execute(
    'INSERT INTO ${schema}.outbox (id, tenant_id, aggregate_type, aggregate_id, ' +
      'aggregate_seq, event_type, event_version, payload, metadata, correlation_id, ' +
      'causation_id, occurred_at) VALUES ($1,$2,$3,$4,$5,$6,$7,$8::jsonb,$9::jsonb,$10,$11,$12)',
    [
      envelope.event_id,
      envelope.tenant_id,
      envelope.aggregate_type,
      envelope.aggregate_id,
      envelope.aggregate_seq,
      envelope.event_type,
      envelope.event_version,
      JSON.stringify(envelope.payload),
      JSON.stringify(envelope.metadata),
      envelope.correlation_id,
      envelope.causation_id,
      envelope.occurred_at,
    ],
  );

  return envelope;
}
`;
}

function renderService(name: string, schema: string, P: string, U: string): string {
  return `import { CrossTenantAccess, NotFound, uuidv7, type AppError } from '@ucs/shared';
import { AuditService } from '@ucs/platform-audit';
import type {
  ${P}Deps,
  ${P}ItemView,
  ${P}RequestContext,
} from './public/${name}.contract';
import { Invalid${P}Input } from './errors';
import { append${P}Event } from './events';
import { findItem, insertItem, tenantCodeOf } from './internal/${name}.repository';

export const MODULE_NAME = '${name}';
export const MODULE_SCHEMA = '${schema}';
export const CROSS_TENANT_AUDIT_ACTION = 'SECURITY.CROSS_TENANT_ACCESS';
export const ITEM_CREATED_AUDIT_ACTION = '${U}.ITEM_CREATED';

/** Pure input validation, kept exported so the generated unit test is real. */
export function validate${P}Name(input: { name: string }): string {
  const value = input.name.trim();
  if (value.length === 0) {
    throw new Invalid${P}Input({ field: 'name', reason: 'empty' });
  }
  if (value.length > 200) {
    throw new Invalid${P}Input({ field: 'name', reason: 'too_long', max: 200 });
  }
  return value;
}

/**
 * AC-039: a valid public id from another tenant is a 403 with an audit entry,
 * never a 404. The audit row is written in its own transaction after the failed
 * request's transaction has rolled back.
 */
async function recordCrossTenantAccess(
  deps: ${P}Deps,
  ctx: ${P}RequestContext,
  publicId: string,
  targetTenantCode: string,
): Promise<void> {
  await deps.withTx(ctx.tenantId, async (tx) => {
    await new AuditService(tx).append({
      action: CROSS_TENANT_AUDIT_ACTION,
      resourceType: '${schema}.item',
      details: {
        attempted_public_id: publicId,
        target_tenant_code: targetTenantCode,
        caller_tenant_id: ctx.tenantId,
      },
    });
  });
}

/**
 * Create one item. The idempotency claim, business row, outbox event and audit
 * entry all ride in the same tenant transaction.
 */
export async function create${P}(
  deps: ${P}Deps,
  ctx: ${P}RequestContext,
  input: { name: string; idempotencyKey: string },
): Promise<${P}ItemView> {
  const name = validate${P}Name(input);
  const tenantCode = await deps.withTx(ctx.tenantId, (tx) => tenantCodeOf(tx, ctx.tenantId));
  const itemId = uuidv7();
  const publicId = deps.codec.encode(tenantCode, itemId);

  return deps.withTx(ctx.tenantId, async (tx) => {
    const outcome = await deps.idempotency.run(
      tx,
      { schema: MODULE_SCHEMA, key: input.idempotencyKey, payload: { name } },
      async (workTx) => {
        const rows = await workTx.query<{ next_aggregate_seq: string }>(
          'SELECT ${schema}.next_aggregate_seq($1, $2) AS next_aggregate_seq',
          [itemId, ctx.tenantId],
        );
        const seq = Number(rows[0]!.next_aggregate_seq);

        await insertItem(workTx, {
          id: itemId,
          tenantId: ctx.tenantId,
          publicId,
          name,
          seq,
          createdBy: ctx.userId,
        });

        await append${P}Event(workTx, {
          tenantId: ctx.tenantId,
          aggregateId: itemId,
          aggregateSeq: seq,
          itemId,
          name,
        });

        await new AuditService(workTx).append({
          action: ITEM_CREATED_AUDIT_ACTION,
          resourceType: '${schema}.item',
          resourceId: itemId,
          details: { public_id: publicId, name, seq },
        });

        return { publicId, name, seq };
      },
    );
    return outcome.response;
  });
}

export async function get${P}(
  deps: ${P}Deps,
  ctx: ${P}RequestContext,
  publicId: string,
): Promise<${P}ItemView> {
  const tenantCode = await deps.withTx(ctx.tenantId, (tx) => tenantCodeOf(tx, ctx.tenantId));

  let itemId: string;
  try {
    itemId = deps.codec.decodeForTenant(publicId, tenantCode);
  } catch (err) {
    const appErr = err as AppError;
    if (appErr instanceof CrossTenantAccess) {
      const target = String((appErr.details as { targetTenant?: unknown }).targetTenant ?? '');
      await recordCrossTenantAccess(deps, ctx, publicId, target);
    }
    throw err;
  }

  const row = await deps.withTx(ctx.tenantId, (tx) => findItem(tx, itemId));
  if (!row) throw new NotFound({ publicId });
  return row;
}
`;
}

function renderRolesMigration(schema: string, number: string): string {
  return `-- =====================================================================
-- ${number}_${schema}_roles  (cluster level, runs as superuser)
-- Generated by npm run g:module. Copy to db/migrations/cluster/ in the target
-- repository before applying ${schema}_*.sql.
-- =====================================================================
DO $$
DECLARE
  r record;
BEGIN
  FOR r IN
    SELECT * FROM (VALUES
      ('owner_${schema}', false, -1),
      ('app_${schema}',   true,   3)
    ) AS t(name, canlogin, connlimit)
  LOOP
    IF NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = r.name) THEN
      EXECUTE format(
        'CREATE ROLE %I %s CONNECTION LIMIT %s',
        r.name,
        CASE WHEN r.canlogin THEN 'LOGIN' ELSE 'NOLOGIN' END,
        r.connlimit
      );
    END IF;
  END LOOP;
END $$;

ALTER ROLE owner_${schema} NOSUPERUSER NOBYPASSRLS NOCREATEDB NOCREATEROLE NOLOGIN;
ALTER ROLE app_${schema}   NOSUPERUSER NOBYPASSRLS NOCREATEDB NOCREATEROLE LOGIN CONNECTION LIMIT 3;

-- migrator must be able to create objects owned by the module owner.
GRANT owner_${schema} TO migrator;
`;
}

function renderMigration(schema: string, number: string): string {
  return `-- =====================================================================
-- ${number}_${schema}  (runs as migrator)
-- Generated module template (K-14 / SAD §24).
--
-- Invariants:
--   * every table has ENABLE + FORCE RLS and a tenant_isolation policy;
--   * every secondary index leads with tenant_id;
--   * outbox/inbox/offset/dead_letter/idempotency_key exist from day one;
--   * outbox_fetch/outbox_ack and the dlq_* functions are installed;
--   * no generated function is executable by PUBLIC.
-- =====================================================================

CREATE SCHEMA IF NOT EXISTS ${schema} AUTHORIZATION owner_${schema};

GRANT USAGE ON SCHEMA ${schema} TO app_${schema}, app_relay, reporting_reader;

-- ---------------------------------------------------------------------
-- Business table
-- ---------------------------------------------------------------------
CREATE TABLE ${schema}.item (
  id          uuid PRIMARY KEY,
  tenant_id   uuid NOT NULL REFERENCES platform.tenant(id),
  public_id   text NOT NULL,
  name        text NOT NULL,
  seq         bigint NOT NULL,
  created_by  uuid,
  created_at  timestamptz NOT NULL DEFAULT now(),
  updated_at  timestamptz NOT NULL DEFAULT now(),
  CONSTRAINT item_public_id_unique UNIQUE (tenant_id, public_id)
);

CREATE INDEX item_tenant_created_idx ON ${schema}.item (tenant_id, created_at DESC);
CREATE INDEX item_tenant_seq_idx     ON ${schema}.item (tenant_id, seq);

ALTER TABLE ${schema}.item ENABLE ROW LEVEL SECURITY;
ALTER TABLE ${schema}.item FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON ${schema}.item
  USING  (tenant_id = NULLIF(current_setting('app.tenant_id', true), '')::uuid)
  WITH CHECK (tenant_id = NULLIF(current_setting('app.tenant_id', true), '')::uuid);

-- ---------------------------------------------------------------------
-- Outbox (K-08): written inside the business transaction.
-- ---------------------------------------------------------------------
CREATE TABLE ${schema}.outbox (
  id             uuid PRIMARY KEY,
  tenant_id      uuid NOT NULL,
  aggregate_type text NOT NULL,
  aggregate_id   uuid NOT NULL,
  aggregate_seq  bigint NOT NULL,
  event_type     text NOT NULL,
  event_version  int  NOT NULL DEFAULT 1,
  payload        jsonb NOT NULL,
  metadata       jsonb NOT NULL DEFAULT '{}'::jsonb,
  correlation_id text,
  causation_id   uuid,
  occurred_at    timestamptz NOT NULL DEFAULT now(),
  published_at   timestamptz,
  CONSTRAINT outbox_aggregate_seq_unique UNIQUE (aggregate_id, aggregate_seq)
);

CREATE INDEX outbox_unpublished_idx ON ${schema}.outbox (tenant_id, aggregate_id, aggregate_seq)
  WHERE published_at IS NULL;

ALTER TABLE ${schema}.outbox ENABLE ROW LEVEL SECURITY;
ALTER TABLE ${schema}.outbox FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON ${schema}.outbox
  USING  (tenant_id = NULLIF(current_setting('app.tenant_id', true), '')::uuid
          OR pg_has_role(current_user, 'relay_reader', 'member'))
  WITH CHECK (tenant_id = NULLIF(current_setting('app.tenant_id', true), '')::uuid
          OR pg_has_role(current_user, 'relay_reader', 'member'));

-- Monotonic per-aggregate sequence, serialised by a row lock (K08-T04).
CREATE TABLE ${schema}.aggregate_sequence (
  aggregate_id uuid PRIMARY KEY,
  tenant_id    uuid NOT NULL,
  last_seq     bigint NOT NULL DEFAULT 0
);
CREATE INDEX aggregate_sequence_tenant_idx ON ${schema}.aggregate_sequence (tenant_id);

ALTER TABLE ${schema}.aggregate_sequence ENABLE ROW LEVEL SECURITY;
ALTER TABLE ${schema}.aggregate_sequence FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON ${schema}.aggregate_sequence
  USING  (tenant_id = NULLIF(current_setting('app.tenant_id', true), '')::uuid)
  WITH CHECK (tenant_id = NULLIF(current_setting('app.tenant_id', true), '')::uuid);

-- ---------------------------------------------------------------------
-- Consumer state (K-09)
-- ---------------------------------------------------------------------
CREATE TABLE ${schema}.inbox (
  consumer      text NOT NULL,
  event_id      uuid NOT NULL,
  tenant_id     uuid NOT NULL,
  aggregate_id  uuid,
  aggregate_seq bigint,
  processed_at  timestamptz NOT NULL DEFAULT now(),
  PRIMARY KEY (consumer, event_id)
);
CREATE INDEX inbox_tenant_idx ON ${schema}.inbox (tenant_id, processed_at DESC);

ALTER TABLE ${schema}.inbox ENABLE ROW LEVEL SECURITY;
ALTER TABLE ${schema}.inbox FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON ${schema}.inbox
  USING  (tenant_id = NULLIF(current_setting('app.tenant_id', true), '')::uuid
          OR pg_has_role(current_user, 'consumer_reader', 'member'))
  WITH CHECK (tenant_id = NULLIF(current_setting('app.tenant_id', true), '')::uuid
          OR pg_has_role(current_user, 'consumer_reader', 'member'));

CREATE TABLE ${schema}.offset (
  consumer   text PRIMARY KEY,
  tenant_id  uuid,
  log_seq    bigint NOT NULL DEFAULT 0,
  updated_at timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX offset_tenant_idx ON ${schema}.offset (tenant_id);

ALTER TABLE ${schema}.offset ENABLE ROW LEVEL SECURITY;
ALTER TABLE ${schema}.offset FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON ${schema}.offset
  USING  (tenant_id = NULLIF(current_setting('app.tenant_id', true), '')::uuid
          OR pg_has_role(current_user, 'consumer_reader', 'member'))
  WITH CHECK (tenant_id = NULLIF(current_setting('app.tenant_id', true), '')::uuid
          OR pg_has_role(current_user, 'consumer_reader', 'member'));

CREATE TABLE ${schema}.dead_letter (
  id             uuid PRIMARY KEY,
  consumer       text NOT NULL,
  event_id       uuid NOT NULL,
  tenant_id      uuid NOT NULL,
  aggregate_id   uuid,
  aggregate_seq  bigint,
  payload        jsonb,
  error          text NOT NULL,
  attempts       int NOT NULL DEFAULT 0,
  log_seq        bigint,
  skipped_reason text,
  created_at     timestamptz NOT NULL DEFAULT now(),
  CONSTRAINT dlq_unique UNIQUE (consumer, event_id)
);
CREATE INDEX dead_letter_tenant_idx ON ${schema}.dead_letter (tenant_id, created_at DESC);
CREATE INDEX dead_letter_aggregate_idx ON ${schema}.dead_letter (tenant_id, aggregate_id);

ALTER TABLE ${schema}.dead_letter ENABLE ROW LEVEL SECURITY;
ALTER TABLE ${schema}.dead_letter FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON ${schema}.dead_letter
  USING  (tenant_id = NULLIF(current_setting('app.tenant_id', true), '')::uuid
          OR pg_has_role(current_user, 'consumer_reader', 'member'))
  WITH CHECK (tenant_id = NULLIF(current_setting('app.tenant_id', true), '')::uuid
          OR pg_has_role(current_user, 'consumer_reader', 'member'));

CREATE TABLE ${schema}.parked_event (
  consumer      text NOT NULL,
  event_id      uuid NOT NULL,
  tenant_id     uuid NOT NULL,
  aggregate_id  uuid NOT NULL,
  aggregate_seq bigint NOT NULL,
  expected_seq  bigint NOT NULL,
  log_seq       bigint NOT NULL,
  parked_at     timestamptz NOT NULL DEFAULT now(),
  PRIMARY KEY (consumer, event_id)
);
CREATE INDEX parked_event_tenant_idx ON ${schema}.parked_event (tenant_id, parked_at);
-- Tenant-first so check:indexes passes without a per-schema exemption.
CREATE INDEX parked_event_agg_idx ON ${schema}.parked_event (tenant_id, consumer, aggregate_id, aggregate_seq);

ALTER TABLE ${schema}.parked_event ENABLE ROW LEVEL SECURITY;
ALTER TABLE ${schema}.parked_event FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON ${schema}.parked_event
  USING  (tenant_id = NULLIF(current_setting('app.tenant_id', true), '')::uuid
          OR pg_has_role(current_user, 'consumer_reader', 'member'))
  WITH CHECK (tenant_id = NULLIF(current_setting('app.tenant_id', true), '')::uuid
          OR pg_has_role(current_user, 'consumer_reader', 'member'));

-- ---------------------------------------------------------------------
-- Idempotency (K-10)
-- ---------------------------------------------------------------------
CREATE TABLE ${schema}.idempotency_key (
  tenant_id    uuid NOT NULL,
  user_id      uuid NOT NULL,
  key          text NOT NULL,
  request_hash text NOT NULL,
  status       text NOT NULL DEFAULT 'IN_PROGRESS',
  response     jsonb,
  created_at   timestamptz NOT NULL DEFAULT now(),
  expires_at   timestamptz NOT NULL DEFAULT now() + interval '48 hours',
  PRIMARY KEY (tenant_id, user_id, key)
);

ALTER TABLE ${schema}.idempotency_key ENABLE ROW LEVEL SECURITY;
ALTER TABLE ${schema}.idempotency_key FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON ${schema}.idempotency_key
  USING  (tenant_id = NULLIF(current_setting('app.tenant_id', true), '')::uuid)
  WITH CHECK (tenant_id = NULLIF(current_setting('app.tenant_id', true), '')::uuid);

-- ---------------------------------------------------------------------
-- Privileges
-- ---------------------------------------------------------------------
GRANT SELECT, INSERT, UPDATE, DELETE ON
  ${schema}.item, ${schema}.outbox, ${schema}.aggregate_sequence,
  ${schema}.inbox, ${schema}.offset, ${schema}.dead_letter,
  ${schema}.idempotency_key, ${schema}.parked_event
  TO app_${schema};
GRANT SELECT ON ${schema}.item TO reporting_reader;

-- ---------------------------------------------------------------------
-- Ownership: the module owner owns its objects; FORCE RLS still filters it.
-- ---------------------------------------------------------------------
ALTER TABLE ${schema}.item               OWNER TO owner_${schema};
ALTER TABLE ${schema}.outbox             OWNER TO owner_${schema};
ALTER TABLE ${schema}.aggregate_sequence OWNER TO owner_${schema};
ALTER TABLE ${schema}.inbox              OWNER TO owner_${schema};
ALTER TABLE ${schema}.offset             OWNER TO owner_${schema};
ALTER TABLE ${schema}.dead_letter        OWNER TO owner_${schema};
ALTER TABLE ${schema}.idempotency_key    OWNER TO owner_${schema};
ALTER TABLE ${schema}.parked_event       OWNER TO owner_${schema};

GRANT ALL ON SCHEMA ${schema} TO migrator;
GRANT ALL ON ALL TABLES IN SCHEMA ${schema} TO migrator;

-- A new object owner must hold CREATE on the schema (PostgreSQL rule).
GRANT USAGE, CREATE ON SCHEMA ${schema} TO relay_reader;
GRANT USAGE, CREATE ON SCHEMA ${schema} TO consumer_reader;

-- Functions and their owner roles.
ALTER DEFAULT PRIVILEGES FOR ROLE migrator IN SCHEMA ${schema}
  REVOKE EXECUTE ON FUNCTIONS FROM PUBLIC;

CREATE OR REPLACE FUNCTION ${schema}.next_aggregate_seq(p_aggregate_id uuid, p_tenant_id uuid)
RETURNS bigint
LANGUAGE plpgsql
SECURITY DEFINER
SET search_path = ${schema}, public
AS $$
DECLARE
  v_seq bigint;
BEGIN
  INSERT INTO ${schema}.aggregate_sequence (aggregate_id, tenant_id, last_seq)
  VALUES (p_aggregate_id, p_tenant_id, 1)
  ON CONFLICT (aggregate_id) DO UPDATE
    SET last_seq = ${schema}.aggregate_sequence.last_seq + 1
  RETURNING last_seq INTO v_seq;
  RETURN v_seq;
END $$;

-- Relay read path: SECURITY DEFINER so app_relay never gains table SELECT.
CREATE OR REPLACE FUNCTION ${schema}.outbox_fetch(p_limit int)
RETURNS TABLE (
  id uuid, tenant_id uuid, aggregate_type text, aggregate_id uuid,
  aggregate_seq bigint, event_type text, event_version int,
  payload jsonb, metadata jsonb, correlation_id text, causation_id uuid,
  occurred_at timestamptz
)
LANGUAGE sql
SECURITY DEFINER
SET search_path = ${schema}, public
AS $$
  SELECT o.id, o.tenant_id, o.aggregate_type, o.aggregate_id,
         o.aggregate_seq, o.event_type, o.event_version,
         o.payload, o.metadata, o.correlation_id, o.causation_id, o.occurred_at
    FROM ${schema}.outbox o
   WHERE o.published_at IS NULL
   ORDER BY o.aggregate_id, o.aggregate_seq
   LIMIT p_limit
   FOR UPDATE SKIP LOCKED
$$;

CREATE OR REPLACE FUNCTION ${schema}.outbox_ack(p_ids uuid[])
RETURNS int
LANGUAGE sql
SECURITY DEFINER
SET search_path = ${schema}, public
AS $$
  WITH ack AS (
    UPDATE ${schema}.outbox SET published_at = now()
     WHERE id = ANY(p_ids) AND published_at IS NULL
     RETURNING 1
  )
  SELECT count(*)::int FROM ack
$$;

-- DLQ replay for one aggregate (K09-T09).
CREATE OR REPLACE FUNCTION ${schema}.dlq_replay_aggregate(p_consumer text, p_aggregate_id uuid)
RETURNS int
LANGUAGE plpgsql
SECURITY DEFINER
SET search_path = ${schema}, public
AS $$
DECLARE
  v_min_log bigint;
  v_count   int;
BEGIN
  SELECT min(log_seq) INTO v_min_log
    FROM ${schema}.dead_letter
   WHERE consumer = p_consumer AND aggregate_id = p_aggregate_id AND skipped_reason IS NULL;

  IF v_min_log IS NULL THEN
    RETURN 0;
  END IF;

  WITH cleared AS (
    DELETE FROM ${schema}.dead_letter
     WHERE consumer = p_consumer AND aggregate_id = p_aggregate_id AND skipped_reason IS NULL
     RETURNING 1
  )
  SELECT count(*)::int INTO v_count FROM cleared;

  UPDATE ${schema}.offset
     SET log_seq = v_min_log - 1, updated_at = now()
   WHERE consumer = p_consumer AND log_seq >= v_min_log;

  DELETE FROM ${schema}.parked_event
   WHERE consumer = p_consumer AND aggregate_id = p_aggregate_id;

  PERFORM audit.append('MESSAGING.DLQ_REPLAY', 'aggregate', p_aggregate_id, NULL,
                       jsonb_build_object('consumer', p_consumer, 'replayed', v_count));
  RETURN v_count;
END $$;

CREATE OR REPLACE FUNCTION ${schema}.dlq_skip(p_id uuid, p_reason text)
RETURNS void
LANGUAGE plpgsql
SECURITY DEFINER
SET search_path = ${schema}, public
AS $$
BEGIN
  IF p_reason IS NULL OR length(btrim(p_reason)) = 0 THEN
    RAISE EXCEPTION 'dlq_skip requires a reason';
  END IF;
  UPDATE ${schema}.dead_letter
     SET skipped_reason = p_reason
   WHERE id = p_id;
  IF NOT FOUND THEN
    RAISE EXCEPTION 'dead_letter % not found', p_id;
  END IF;
  PERFORM audit.append('MESSAGING.DLQ_SKIP', 'dead_letter', p_id, NULL,
                       jsonb_build_object('reason', p_reason));
END $$;

-- ---------------------------------------------------------------------
-- Consumer cursor (K-09). Consumer state is cross-tenant by nature, so it is
-- reached only through these SECURITY DEFINER functions owned by consumer_reader.
-- ---------------------------------------------------------------------
CREATE OR REPLACE FUNCTION ${schema}.consumer_offset(p_consumer text)
RETURNS bigint
LANGUAGE sql
SECURITY DEFINER
SET search_path = ${schema}, public
AS $$
  SELECT coalesce((SELECT log_seq FROM ${schema}.offset WHERE consumer = p_consumer), 0)
$$;

CREATE OR REPLACE FUNCTION ${schema}.consumer_ensure(p_consumer text, p_start_seq bigint DEFAULT 0)
RETURNS void
LANGUAGE sql
SECURITY DEFINER
SET search_path = ${schema}, public
AS $$
  INSERT INTO ${schema}.offset (consumer, log_seq) VALUES (p_consumer, p_start_seq)
  ON CONFLICT (consumer) DO NOTHING
$$;

CREATE OR REPLACE FUNCTION ${schema}.consumer_advance(p_consumer text, p_log_seq bigint)
RETURNS void
LANGUAGE sql
SECURITY DEFINER
SET search_path = ${schema}, public
AS $$
  UPDATE ${schema}.offset SET log_seq = p_log_seq, updated_at = now()
   WHERE consumer = p_consumer AND log_seq < p_log_seq
$$;

CREATE OR REPLACE FUNCTION ${schema}.consumer_rewind(p_consumer text, p_log_seq bigint)
RETURNS void
LANGUAGE sql
SECURITY DEFINER
SET search_path = ${schema}, public
AS $$
  UPDATE ${schema}.offset SET log_seq = p_log_seq, updated_at = now()
   WHERE consumer = p_consumer
$$;

CREATE OR REPLACE FUNCTION ${schema}.consumer_applied_seq(p_consumer text, p_aggregate_id uuid)
RETURNS bigint
LANGUAGE sql
SECURITY DEFINER
SET search_path = ${schema}, public
AS $$
  SELECT max(aggregate_seq) FROM ${schema}.inbox
   WHERE consumer = p_consumer AND aggregate_id = p_aggregate_id
$$;

CREATE OR REPLACE FUNCTION ${schema}.consumer_seen(p_consumer text, p_event_id uuid)
RETURNS boolean
LANGUAGE sql
SECURITY DEFINER
SET search_path = ${schema}, public
AS $$
  SELECT EXISTS (SELECT 1 FROM ${schema}.inbox
                  WHERE consumer = p_consumer AND event_id = p_event_id)
$$;

CREATE OR REPLACE FUNCTION ${schema}.consumer_record(
  p_consumer text, p_event_id uuid, p_tenant_id uuid,
  p_aggregate_id uuid, p_aggregate_seq bigint, p_log_seq bigint
) RETURNS boolean
LANGUAGE plpgsql
SECURITY DEFINER
SET search_path = ${schema}, public
AS $$
BEGIN
  INSERT INTO ${schema}.inbox (consumer, event_id, tenant_id, aggregate_id, aggregate_seq)
  VALUES (p_consumer, p_event_id, p_tenant_id, p_aggregate_id, p_aggregate_seq)
  ON CONFLICT (consumer, event_id) DO NOTHING;

  PERFORM ${schema}.consumer_advance(p_consumer, p_log_seq);
  RETURN TRUE;
END $$;

CREATE OR REPLACE FUNCTION ${schema}.consumer_park(
  p_consumer text, p_event_id uuid, p_tenant_id uuid, p_aggregate_id uuid,
  p_aggregate_seq bigint, p_expected_seq bigint, p_log_seq bigint
) RETURNS void
LANGUAGE sql
SECURITY DEFINER
SET search_path = ${schema}, public
AS $$
  INSERT INTO ${schema}.parked_event
    (consumer, event_id, tenant_id, aggregate_id, aggregate_seq, expected_seq, log_seq)
  VALUES (p_consumer, p_event_id, p_tenant_id, p_aggregate_id, p_aggregate_seq, p_expected_seq, p_log_seq)
  ON CONFLICT (consumer, event_id) DO NOTHING
$$;

CREATE OR REPLACE FUNCTION ${schema}.consumer_is_parked(p_consumer text, p_event_id uuid)
RETURNS boolean
LANGUAGE sql
SECURITY DEFINER
SET search_path = ${schema}, public
AS $$
  SELECT EXISTS (SELECT 1 FROM ${schema}.parked_event
                  WHERE consumer = p_consumer AND event_id = p_event_id)
$$;

CREATE OR REPLACE FUNCTION ${schema}.consumer_is_dead(
  p_consumer text, p_event_id uuid, p_max_attempts int
) RETURNS boolean
LANGUAGE sql
SECURITY DEFINER
SET search_path = ${schema}, public
AS $$
  SELECT EXISTS (SELECT 1 FROM ${schema}.dead_letter
                  WHERE consumer = p_consumer
                    AND event_id = p_event_id
                    AND (attempts >= p_max_attempts OR skipped_reason IS NOT NULL))
$$;

CREATE OR REPLACE FUNCTION ${schema}.consumer_release_followers(
  p_consumer text, p_aggregate_id uuid, p_after_seq bigint
) RETURNS bigint
LANGUAGE plpgsql
SECURITY DEFINER
SET search_path = ${schema}, public
AS $$
DECLARE
  v_min bigint;
BEGIN
  SELECT min(log_seq) INTO v_min FROM ${schema}.parked_event
   WHERE consumer = p_consumer AND aggregate_id = p_aggregate_id AND aggregate_seq > p_after_seq;

  IF v_min IS NULL THEN
    RETURN NULL;
  END IF;

  DELETE FROM ${schema}.parked_event
   WHERE consumer = p_consumer AND aggregate_id = p_aggregate_id AND aggregate_seq > p_after_seq;

  RETURN v_min;
END $$;

CREATE OR REPLACE FUNCTION ${schema}.consumer_dead_letter(
  p_consumer text, p_event_id uuid, p_tenant_id uuid, p_aggregate_id uuid,
  p_aggregate_seq bigint, p_payload jsonb, p_error text, p_log_seq bigint
) RETURNS int
LANGUAGE plpgsql
SECURITY DEFINER
SET search_path = ${schema}, public
AS $$
DECLARE
  v_attempts int;
BEGIN
  INSERT INTO ${schema}.dead_letter
    (id, consumer, event_id, tenant_id, aggregate_id, aggregate_seq,
     payload, error, attempts, log_seq)
  VALUES (gen_random_uuid(), p_consumer, p_event_id, p_tenant_id, p_aggregate_id,
          p_aggregate_seq, p_payload, p_error, 1, p_log_seq)
  ON CONFLICT (consumer, event_id)
  DO UPDATE SET attempts = ${schema}.dead_letter.attempts + 1,
                error = p_error, log_seq = p_log_seq
  RETURNING attempts INTO v_attempts;
  RETURN v_attempts;
END $$;

CREATE OR REPLACE FUNCTION ${schema}.consumer_dead_letters(p_consumer text)
RETURNS TABLE (
  id uuid, event_id uuid, tenant_id uuid, aggregate_id uuid, aggregate_seq bigint,
  attempts int, log_seq bigint, error text, skipped_reason text, created_at timestamptz
)
LANGUAGE sql
SECURITY DEFINER
SET search_path = ${schema}, public
AS $$
  SELECT d.id, d.event_id, d.tenant_id, d.aggregate_id, d.aggregate_seq,
         d.attempts, d.log_seq, d.error, d.skipped_reason, d.created_at
    FROM ${schema}.dead_letter d
   WHERE d.consumer = p_consumer
   ORDER BY d.created_at
$$;

CREATE OR REPLACE FUNCTION ${schema}.consumer_inbox_count(p_consumer text)
RETURNS bigint
LANGUAGE sql
SECURITY DEFINER
SET search_path = ${schema}, public
AS $$
  SELECT count(*) FROM ${schema}.inbox WHERE consumer = p_consumer
$$;

CREATE OR REPLACE FUNCTION ${schema}.parked_for_consumer(p_consumer text)
RETURNS TABLE (
  consumer text, aggregate_id uuid, aggregate_seq bigint, expected_seq bigint,
  parked_at timestamptz, age_seconds numeric
)
LANGUAGE sql
SECURITY DEFINER
SET search_path = ${schema}, public
AS $$
  SELECT p.consumer, p.aggregate_id, p.aggregate_seq, p.expected_seq, p.parked_at,
         extract(epoch FROM now() - p.parked_at) AS age_seconds
    FROM ${schema}.parked_event p
   WHERE p.consumer = p_consumer
   ORDER BY p.parked_at
$$;

-- ---------------------------------------------------------------------
-- Function ownership and grants.
-- ---------------------------------------------------------------------
ALTER FUNCTION ${schema}.consumer_offset(text) OWNER TO consumer_reader;
ALTER FUNCTION ${schema}.consumer_ensure(text, bigint) OWNER TO consumer_reader;
ALTER FUNCTION ${schema}.consumer_advance(text, bigint) OWNER TO consumer_reader;
ALTER FUNCTION ${schema}.consumer_rewind(text, bigint) OWNER TO consumer_reader;
ALTER FUNCTION ${schema}.consumer_applied_seq(text, uuid) OWNER TO consumer_reader;
ALTER FUNCTION ${schema}.consumer_seen(text, uuid) OWNER TO consumer_reader;
ALTER FUNCTION ${schema}.consumer_record(text, uuid, uuid, uuid, bigint, bigint) OWNER TO consumer_reader;
ALTER FUNCTION ${schema}.consumer_park(text, uuid, uuid, uuid, bigint, bigint, bigint) OWNER TO consumer_reader;
ALTER FUNCTION ${schema}.consumer_is_parked(text, uuid) OWNER TO consumer_reader;
ALTER FUNCTION ${schema}.consumer_is_dead(text, uuid, int) OWNER TO consumer_reader;
ALTER FUNCTION ${schema}.consumer_release_followers(text, uuid, bigint) OWNER TO consumer_reader;
ALTER FUNCTION ${schema}.consumer_dead_letter(text, uuid, uuid, uuid, bigint, jsonb, text, bigint) OWNER TO consumer_reader;
ALTER FUNCTION ${schema}.consumer_dead_letters(text) OWNER TO consumer_reader;
ALTER FUNCTION ${schema}.consumer_inbox_count(text) OWNER TO consumer_reader;
ALTER FUNCTION ${schema}.parked_for_consumer(text) OWNER TO consumer_reader;

ALTER FUNCTION ${schema}.outbox_fetch(int) OWNER TO relay_reader;
ALTER FUNCTION ${schema}.outbox_ack(uuid[]) OWNER TO relay_reader;
ALTER FUNCTION ${schema}.dlq_replay_aggregate(text, uuid) OWNER TO migrator;

GRANT SELECT, INSERT, UPDATE, DELETE ON
  ${schema}.inbox, ${schema}.offset, ${schema}.dead_letter, ${schema}.parked_event
  TO consumer_reader;
GRANT SELECT, INSERT, UPDATE, DELETE ON ${schema}.outbox TO relay_reader;
GRANT SELECT, UPDATE ON ${schema}.dead_letter TO relay_reader;

GRANT EXECUTE ON FUNCTION ${schema}.next_aggregate_seq(uuid, uuid) TO app_${schema};
GRANT EXECUTE ON FUNCTION ${schema}.outbox_fetch(int) TO app_relay;
GRANT EXECUTE ON FUNCTION ${schema}.outbox_ack(uuid[]) TO app_relay;
GRANT EXECUTE ON FUNCTION ${schema}.dlq_replay_aggregate(text, uuid) TO app_${schema}, app_relay;
GRANT EXECUTE ON FUNCTION ${schema}.dlq_skip(uuid, text) TO app_${schema}, app_relay;
GRANT EXECUTE ON FUNCTION ${schema}.parked_for_consumer(text) TO app_${schema}, app_relay;
GRANT EXECUTE ON FUNCTION
  ${schema}.consumer_offset(text),
  ${schema}.consumer_ensure(text, bigint),
  ${schema}.consumer_advance(text, bigint),
  ${schema}.consumer_rewind(text, bigint),
  ${schema}.consumer_applied_seq(text, uuid),
  ${schema}.consumer_seen(text, uuid),
  ${schema}.consumer_record(text, uuid, uuid, uuid, bigint, bigint),
  ${schema}.consumer_park(text, uuid, uuid, uuid, bigint, bigint, bigint),
  ${schema}.consumer_is_parked(text, uuid),
  ${schema}.consumer_is_dead(text, uuid, int),
  ${schema}.consumer_release_followers(text, uuid, bigint),
  ${schema}.consumer_dead_letter(text, uuid, uuid, uuid, bigint, jsonb, text, bigint),
  ${schema}.consumer_dead_letters(text),
  ${schema}.consumer_inbox_count(text)
  TO app_${schema};

-- The module needs audit and messaging entry points too.
GRANT USAGE ON SCHEMA audit TO app_${schema};
GRANT EXECUTE ON FUNCTION audit.append(text, text, uuid, text, jsonb, text) TO app_${schema};
GRANT USAGE ON SCHEMA messaging TO app_${schema};
GRANT EXECUTE ON FUNCTION messaging.read_subscribed(text, bigint, int) TO app_${schema};
GRANT EXECUTE ON FUNCTION messaging.subscribe(text, text) TO app_${schema};
GRANT EXECUTE ON FUNCTION messaging.max_log_seq() TO app_${schema};

-- The project-wide rule: no new function is executable by PUBLIC.
REVOKE EXECUTE ON ALL FUNCTIONS IN SCHEMA ${schema} FROM PUBLIC;
REVOKE EXECUTE ON ALL FUNCTIONS IN SCHEMA audit FROM PUBLIC;
`;
}

function renderManifest(
  name: string,
  schema: string,
  event: string,
  contractPath: string,
): string {
  return `${JSON.stringify(
    {
      module: name,
      schema,
      publicFacade: `src/${name}.public.ts`,
      ownerRole: `owner_${schema}`,
      appRole: `app_${schema}`,
      migration: 'db/migrations',
      events: {
        produces: [
          {
            type: `${schema}.${event}`,
            version: 1,
            notification: true,
            contract: contractPath,
          },
        ],
        consumes: [],
      },
    },
    null,
    2,
  )}\n`;
}

function renderContractSchema(name: string, schema: string, event: string): string {
  return `${JSON.stringify(
    {
      $schema: 'https://json-schema.org/draft/2020-12/schema',
      $id: `${schema}.${event}.v1`,
      title: `${schema}.${event} v1`,
      description: `Generated contract for the ${name} module's item_created event`,
      type: 'object',
      properties: {
        itemId: { type: 'string', format: 'uuid' },
        name: { type: 'string', minLength: 1 },
        seq: { type: 'integer', minimum: 1 },
      },
      required: ['itemId', 'name', 'seq'],
      additionalProperties: false,
    },
    null,
    2,
  )}\n`;
}

function renderReadme(name: string, schema: string, P: string): string {
  return `# ${P} module

Generated by \`npm run g:module\` (K-14 / SAD §24). Copy this directory into
\`libs/modules/${name}\` after reviewing the generated migration.

## Boundary

- \`src/${name}.public.ts\` is the **only** cross-module contract.
- \`src/public/\` holds its types; \`src/internal/\` is private implementation.
- No module imports another module's internals. Use the public facade or a
  versioned event contract.

## Database

- \`db/migrations/cluster/*_${schema}_roles.sql\` creates \`owner_${schema}\` and
  \`app_${schema}\`; move it to \`db/migrations/cluster/\`.
- \`db/migrations/*_${schema}.sql\` creates the schema, business table, outbox,
  inbox, offset, dead_letter, parked_event, idempotency_key, the consumer/outbox
  functions, FORCE RLS and tenant-first indexes.

Every table has:

\`\`\`sql
ALTER TABLE ${schema}.<table> ENABLE ROW LEVEL SECURITY;
ALTER TABLE ${schema}.<table> FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON ${schema}.<table>
  USING (tenant_id = NULLIF(current_setting('app.tenant_id', true), '')::uuid)
  WITH CHECK (tenant_id = NULLIF(current_setting('app.tenant_id', true), '')::uuid);
\`\`\`

## Events and notifications

The module declares its produced events in \`module.manifest.json\` and ships a
module-local JSON Schema under \`contracts/\`. Registering the event in
\`libs/platform/messaging/src/envelope.ts\` and publishing the schema to
\`db/schemas-contract/\` is a deliberate manual step: the generator must not edit
platform code. Until it is registered, \`check:contracts\` does not see the event
and no orphan schema is created.

## Tests

- \`tests/${name}.unit.spec.ts\` — pure validation.
- \`tests/${name}.contract.spec.ts\` — manifest and contract shape.
- \`tests/${name}.int.spec.ts\` — migration/RLS inventory against PostgreSQL.
- \`tests/${name}.isolation.int.spec.ts\` — cross-tenant insert rejection.

Integration tests require \`DATABASE_URL\`; they are skipped, not faked, without it.
`;
}

function renderTraceability(name: string, schema: string): string {
  return `# ${name} module traceability

Generated by \`npm run g:module\`. The module owner must fill in the exact BRD
FR/BR/AC identifiers; this file deliberately does not invent any.

| Template requirement | Evidence |
|---|---|
| K14-T01 public/internal boundary + facade | \`src/${name}.public.ts\`, \`src/public/\`, \`src/internal/\` |
| K14-T02 migration with schema, owner, app, outbox/inbox/offset/DLQ/idempotency, outbox_fetch/outbox_ack/dlq_*, RLS | \`db/migrations/*_${schema}.sql\` |
| K14-T03 passes existing gates unchanged | run \`check:boundaries\`, \`check:rls\`, \`check:grants\`, \`check:indexes\` after integration |
| K14-T04 removing RLS fails check:rls | integration test in \`tests/${name}.int.spec.ts\` |
| K14-T06 test skeleton and AC/BR mapping | \`tests/\` and this file |
| K14-T08 notification manifest | \`module.manifest.json\` |

| BRD identifier | Test | Status |
|---|---|---|
| TODO (assign an approved BR/AC from docs/what_to_build/BRD/BRD.md) | TODO | not mapped |
`;
}

function renderUnitTest(name: string, P: string): string {
  return `import { describe, expect, it } from 'vitest';
import { validate${P}Name } from '../src/${name}';

describe('${name} input validation', () => {
  it('trims a valid name', () => {
    expect(validate${P}Name({ name: '  Widget  ' })).toBe('Widget');
  });

  it('rejects an empty name with the module error', () => {
    expect(() => validate${P}Name({ name: '   ' })).toThrow(/INVALID_INPUT/);
  });

  it('rejects a name longer than the documented maximum', () => {
    expect(() => validate${P}Name({ name: 'x'.repeat(201) })).toThrow(/INVALID_INPUT/);
  });
});
`;
}

function renderContractTest(name: string, schema: string, event: string): string {
  return `import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { describe, expect, it } from 'vitest';

const root = join(__dirname, '..');

describe('${name} event contract', () => {
  it('declares exactly one produced event with a published local schema', () => {
    const manifest = JSON.parse(readFileSync(join(root, 'module.manifest.json'), 'utf8')) as {
      events: { produces: Array<{ type: string; version: number; contract: string }> };
    };
    expect(manifest.events.produces).toHaveLength(1);
    const produced = manifest.events.produces[0]!;
    expect(produced.type).toBe('${schema}.${event}');
    expect(produced.version).toBe(1);

    const contract = JSON.parse(readFileSync(join(root, produced.contract), 'utf8')) as {
      $id: string;
      required: string[];
    };
    expect(contract.$id).toBe('${schema}.${event}.v1');
    expect(contract.required).toEqual(['itemId', 'name', 'seq']);
  });
});
`;
}

function renderIntegrationTest(name: string, schema: string): string {
  return `import { Client } from 'pg';
import { describe, expect, it } from 'vitest';

const databaseUrl = process.env.DATABASE_URL;
const dbDescribe = databaseUrl ? describe : describe.skip;

dbDescribe('${name} database template', () => {
  it('has ENABLE + FORCE RLS and a policy on every table', async () => {
    const url = databaseUrl as string;
    const client = new Client({ connectionString: url });
    await client.connect();
    try {
      const { rows } = await client.query<{
        relname: string;
        relrowsecurity: boolean;
        relforcerowsecurity: boolean;
        policies: number;
      }>(
        \`SELECT c.relname, c.relrowsecurity, c.relforcerowsecurity,
                (SELECT count(*)::int FROM pg_policy p WHERE p.polrelid = c.oid) AS policies
           FROM pg_class c
           JOIN pg_namespace n ON n.oid = c.relnamespace
          WHERE n.nspname = '${schema}'
            AND c.relkind = 'r'
            AND NOT c.relispartition
          ORDER BY c.relname\`,
      );
      expect(rows.length).toBeGreaterThan(0);
      for (const row of rows) {
        expect(row.relrowsecurity, \`\${row.relname} ENABLE RLS\`).toBe(true);
        expect(row.relforcerowsecurity, \`\${row.relname} FORCE RLS\`).toBe(true);
        expect(row.policies, \`\${row.relname} policy\`).toBeGreaterThan(0);
      }
    } finally {
      await client.end();
    }
  });
});
`;
}

function renderIsolationTest(name: string, schema: string): string {
  return `import { Client } from 'pg';
import { describe, expect, it } from 'vitest';

const databaseUrl = process.env.DATABASE_URL;
const dbDescribe = databaseUrl ? describe : describe.skip;

dbDescribe('${name} tenant isolation', () => {
  it('rejects an insert whose tenant_id differs from app.tenant_id', async () => {
    const url = databaseUrl as string;
    const client = new Client({ connectionString: url });
    await client.connect();
    try {
      const tenants = await client.query<{ id: string }>(
        'SELECT id FROM platform.tenant ORDER BY created_at LIMIT 2',
      );
      expect(tenants.rows.length).toBe(2);
      const [tenantA, tenantB] = tenants.rows;

      await client.query('BEGIN');
      try {
        await client.query("SELECT set_config('app.tenant_id', $1, true)", [tenantA!.id]);
        await expect(
          client.query(
            'INSERT INTO ${schema}.item (id, tenant_id, public_id, name, seq) ' +
              'VALUES (gen_random_uuid(), $1, $2, $3, 1)',
            [tenantB!.id, 'isolation-probe', 'isolation-probe'],
          ),
        ).rejects.toThrow();
      } finally {
        await client.query('ROLLBACK');
      }
    } finally {
      await client.end();
    }
  });
});
`;
}

export function planFiles(options: CliOptions, root: string = REPO_ROOT): PlannedFile[] {
  const { name, schema } = options;
  const P = pascal(name);
  const U = upperSnake(name);
  const event = `${eventSlug(name)}_created`;
  const migrationNumber = nextMigrationNumber(join(root, 'db/migrations'));
  const clusterNumber = nextMigrationNumber(join(root, 'db/migrations/cluster'));
  const contractPath = `contracts/${schema}.${event}.v1.json`;

  return [
    { path: 'README.md', content: renderReadme(name, schema, P) },
    { path: 'module.manifest.json', content: renderManifest(name, schema, event, contractPath) },
    { path: 'src/index.ts', content: `export * from './${name}.public';\n` },
    { path: `src/${name}.public.ts`, content: renderPublicFacade(name, P) },
    { path: `src/${name}.ts`, content: renderService(name, schema, P, U) },
    { path: 'src/errors.ts', content: renderErrors(schema, P, U) },
    { path: 'src/events.ts', content: renderEvents(name, schema, P, U) },
    { path: `src/public/${name}.contract.ts`, content: renderContract(name, P) },
    {
      path: `src/internal/${name}.repository.ts`,
      content: renderRepository(name, schema, P),
    },
    {
      path: `db/migrations/${migrationNumber}_${schema}.sql`,
      content: renderMigration(schema, migrationNumber),
    },
    {
      path: `db/migrations/cluster/${clusterNumber}_${schema}_roles.sql`,
      content: renderRolesMigration(schema, clusterNumber),
    },
    { path: contractPath, content: renderContractSchema(name, schema, event) },
    { path: `tests/${name}.unit.spec.ts`, content: renderUnitTest(name, P) },
    { path: `tests/${name}.contract.spec.ts`, content: renderContractTest(name, schema, event) },
    { path: `tests/${name}.int.spec.ts`, content: renderIntegrationTest(name, schema) },
    {
      path: `tests/${name}.isolation.int.spec.ts`,
      content: renderIsolationTest(name, schema),
    },
    { path: `docs/traceability/${name}.md`, content: renderTraceability(name, schema) },
  ];
}

export function runCli(argv: string[], io: CliIo = defaultIo()): number {
  try {
    const parsed = parseArgs(argv, io.cwd);
    if (parsed.help) {
      io.stdout(USAGE);
      return 0;
    }

    validateModuleName(parsed.name);
    validateSchemaName(parsed.schema);
    assertNoCollision(parsed.name, parsed.schema, REPO_ROOT);

    const options: CliOptions = {
      name: parsed.name,
      schema: parsed.schema,
      outDir: parsed.outDir,
      dryRun: parsed.dryRun,
      force: parsed.force,
    };
    const target = resolveTarget(options, io.cwd ?? process.cwd());
    assertCanWrite(target, options.force);

    const files = planFiles(options, REPO_ROOT);

    if (options.dryRun) {
      io.stdout(`[dry-run] would create ${files.length} files under ${target}`);
      for (const file of files) io.stdout(`  ${file.path}`);
      return 0;
    }

    writeFiles(target, files, options.force);
    io.stdout(`g:module: created ${files.length} files under ${target}`);
    return 0;
  } catch (err) {
    const message = err instanceof Error ? err.message : String(err);
    io.stderr(`g:module: ${message}`);
    return 1;
  }
}

function main(): void {
  const code = runCli(process.argv.slice(2));
  if (code !== 0) process.exitCode = code;
}

if (require.main === module) {
  main();
}
