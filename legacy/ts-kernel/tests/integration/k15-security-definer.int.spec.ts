/**
 * K-15 — SECURITY DEFINER surface and grant matrix.
 *
 * These assertions run against a cloned real database and the real cluster
 * roles. Catalog inspection uses migrator (table owner), never a superuser;
 * the negative calls run as the unprivileged application roles themselves so
 * PostgreSQL, not application code, is what rejects them.
 */
import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import type { Client } from 'pg';
import {
  connectAs,
  createTestDatabase,
  expectFailure,
  TENANT_A,
} from '../../tools/db/test-db';

const PROJECT_SCHEMAS = ['sample', 'audit', 'messaging', 'platform', 'kernel'];
const APP_ROLES = [
  'app_sample',
  'app_kernel',
  'app_relay',
  'app_audit_chainer',
  'reporting_reader',
] as const;

/** EXECUTE grants stated by db/migrations/0007_security_hardening.sql. */
const EXPECTED_EXECUTE: Record<string, string[]> = {
  'audit.append(text,text,uuid,text,jsonb,text)': ['app_sample', 'app_relay'],
  'audit.canonical(jsonb)': ['app_audit_chainer', 'reporting_reader'],
  'audit.canonical_entry(audit.audit_entry)': [],
  'audit.chain_pending(uuid,integer)': ['app_audit_chainer'],
  'audit.ensure_month_partition(timestamp with time zone)': [],
  'audit.forbid_audit_drop()': [],
  'audit.forbid_mutation()': [],
  'audit.forbid_truncate()': [],
  'audit.verify_chain(uuid,bigint,bigint)': ['reporting_reader', 'app_audit_chainer'],
  'kernel.cancel_job(uuid)': ['app_kernel', 'app_sample'],
  'kernel.next_aggregate_seq(uuid,uuid)': [],
  'kernel.outbox_ack(uuid[])': ['app_relay'],
  'kernel.outbox_fetch(integer)': ['app_relay'],
  'kernel.publish_due_jobs(integer,text)': ['app_kernel'],
  'kernel.schedule_job(text,text,timestamp with time zone,jsonb,interval,text)': [
    'app_kernel',
    'app_sample',
  ],
  'messaging.acquire_lease(text,integer)': ['app_relay'],
  'messaging.current_epoch()': [],
  'messaging.ensure_month_partition(timestamp with time zone)': [],
  'messaging.max_log_seq()': ['app_sample', 'app_relay'],
  'messaging.outbox_unpublished_age(text)': ['app_relay'],
  'messaging.read_subscribed(text,bigint,integer)': ['app_relay', 'app_sample'],
  'messaging.relay_batch(bigint,jsonb)': ['app_relay'],
  'messaging.release_lease(bigint)': ['app_relay'],
  'messaging.renew_lease(bigint,integer)': ['app_relay'],
  'messaging.subscribe(text,text)': ['app_relay', 'app_sample'],
  'sample.consumer_advance(text,bigint)': ['app_sample'],
  'sample.consumer_applied_seq(text,uuid)': ['app_sample'],
  'sample.consumer_dead_letter(text,uuid,uuid,uuid,bigint,jsonb,text,bigint)': ['app_sample'],
  'sample.consumer_dead_letters(text)': ['app_sample'],
  'sample.consumer_ensure(text,bigint)': ['app_sample'],
  'sample.consumer_inbox_count(text)': ['app_sample'],
  'sample.consumer_is_dead(text,uuid,integer)': ['app_sample'],
  'sample.consumer_is_parked(text,uuid)': ['app_sample'],
  'sample.consumer_offset(text)': ['app_sample'],
  'sample.consumer_park(text,uuid,uuid,uuid,bigint,bigint,bigint)': ['app_sample'],
  'sample.consumer_record(text,uuid,uuid,uuid,bigint,bigint)': ['app_sample'],
  'sample.consumer_release_followers(text,uuid,bigint)': ['app_sample'],
  'sample.consumer_rewind(text,bigint)': ['app_sample'],
  'sample.consumer_seen(text,uuid)': ['app_sample'],
  'sample.dlq_replay_aggregate(text,uuid)': ['app_sample', 'app_relay'],
  'sample.dlq_skip(uuid,text)': ['app_sample', 'app_relay'],
  'sample.next_aggregate_seq(uuid,uuid)': ['app_sample'],
  'sample.outbox_ack(uuid[])': ['app_relay'],
  'sample.outbox_fetch(integer)': ['app_relay'],
  'sample.parked_for_consumer(text)': ['app_sample', 'app_relay'],
};

interface FunctionRow {
  signature: string;
  schema_name: string;
  proname: string;
  owner: string;
  prosecdef: boolean;
  proconfig: string[] | null;
  rolsuper: boolean;
  rolbypassrls: boolean;
  public_exec: boolean;
  app_sample: boolean;
  app_kernel: boolean;
  app_relay: boolean;
  app_audit_chainer: boolean;
  reporting_reader: boolean;
}

interface TablePrivilegeRow {
  schema_name: string;
  table_name: string;
  can_select: boolean;
  can_insert: boolean;
  can_update: boolean;
  can_delete: boolean;
  can_truncate: boolean;
  can_references: boolean;
  can_trigger: boolean;
}

let db: { name: string; drop: () => Promise<void> };
let migrator: Client;
let appSample: Client;
let appKernel: Client;
let appRelay: Client;
let reporting: Client;
const clients: Client[] = [];

beforeAll(async () => {
  db = await createTestDatabase('ucs_k15');
  migrator = await connectAs('migrator', db.name);
  appSample = await connectAs('app_sample', db.name);
  appKernel = await connectAs('app_kernel', db.name);
  appRelay = await connectAs('app_relay', db.name);
  reporting = await connectAs('reporting_reader', db.name);
  clients.push(migrator, appSample, appKernel, appRelay, reporting);
}, 120_000);

afterAll(async () => {
  for (const client of clients) await client?.end().catch(() => undefined);
  await db?.drop();
});

async function expectDenied(client: Client, sql: string, params: unknown[] = []): Promise<void> {
  const err = await expectFailure(client, sql, params);
  expect(err).not.toBeNull();
  expect((err as { code?: string } | null)?.code).toBe('42501');
}

describe('[K15] PUBLIC has no EXECUTE on project functions', () => {
  it('leaves no function executable by PUBLIC in any project schema', async () => {
    const { rows } = await migrator.query<FunctionRow>(
      `SELECT p.oid::regprocedure::text AS signature,
              n.nspname AS schema_name,
              p.proname,
              pg_get_userbyid(p.proowner) AS owner,
              p.prosecdef,
              p.proconfig,
              r.rolsuper,
              r.rolbypassrls,
              has_function_privilege('public', p.oid, 'EXECUTE') AS public_exec,
              has_function_privilege('app_sample', p.oid, 'EXECUTE') AS app_sample,
              has_function_privilege('app_kernel', p.oid, 'EXECUTE') AS app_kernel,
              has_function_privilege('app_relay', p.oid, 'EXECUTE') AS app_relay,
              has_function_privilege('app_audit_chainer', p.oid, 'EXECUTE') AS app_audit_chainer,
              has_function_privilege('reporting_reader', p.oid, 'EXECUTE') AS reporting_reader
         FROM pg_proc p
         JOIN pg_namespace n ON n.oid = p.pronamespace
         JOIN pg_roles r ON r.oid = p.proowner
        WHERE n.nspname = ANY($1::text[])
        ORDER BY signature`,
      [PROJECT_SCHEMAS],
    );

    expect(rows.length).toBeGreaterThan(0);
    expect(rows.filter((r) => r.public_exec).map((r) => r.signature)).toEqual([]);
  });
});

describe('[K15] explicit EXECUTE allowlist matches the migrations', () => {
  it('grants exactly the application roles named by the migrations', async () => {
    const { rows } = await migrator.query<FunctionRow>(
      `SELECT p.oid::regprocedure::text AS signature,
              n.nspname AS schema_name,
              p.proname,
              pg_get_userbyid(p.proowner) AS owner,
              p.prosecdef,
              p.proconfig,
              r.rolsuper,
              r.rolbypassrls,
              has_function_privilege('public', p.oid, 'EXECUTE') AS public_exec,
              has_function_privilege('app_sample', p.oid, 'EXECUTE') AS app_sample,
              has_function_privilege('app_kernel', p.oid, 'EXECUTE') AS app_kernel,
              has_function_privilege('app_relay', p.oid, 'EXECUTE') AS app_relay,
              has_function_privilege('app_audit_chainer', p.oid, 'EXECUTE') AS app_audit_chainer,
              has_function_privilege('reporting_reader', p.oid, 'EXECUTE') AS reporting_reader
         FROM pg_proc p
         JOIN pg_namespace n ON n.oid = p.pronamespace
         JOIN pg_roles r ON r.oid = p.proowner
        WHERE n.nspname = ANY($1::text[])
        ORDER BY signature`,
      [PROJECT_SCHEMAS],
    );

    const expected: Record<string, string[]> = Object.fromEntries(
      Object.entries(EXPECTED_EXECUTE).map(([signature, roles]) => [signature, [...roles].sort()]),
    );
    const actual: Record<string, string[]> = {};
    for (const row of rows) {
      actual[row.signature] = APP_ROLES.filter((role) => row[role]).sort();
    }

    expect(actual).toEqual(expected);
  });
});

describe('[K15] reporting_reader is read-only and narrow', () => {
  it('has no write privilege on any sample/audit/platform table', async () => {
    const { rows } = await migrator.query<TablePrivilegeRow>(
      `SELECT n.nspname AS schema_name,
              c.relname AS table_name,
              has_table_privilege('reporting_reader', c.oid, 'SELECT') AS can_select,
              has_table_privilege('reporting_reader', c.oid, 'INSERT') AS can_insert,
              has_table_privilege('reporting_reader', c.oid, 'UPDATE') AS can_update,
              has_table_privilege('reporting_reader', c.oid, 'DELETE') AS can_delete,
              has_table_privilege('reporting_reader', c.oid, 'TRUNCATE') AS can_truncate,
              has_table_privilege('reporting_reader', c.oid, 'REFERENCES') AS can_references,
              has_table_privilege('reporting_reader', c.oid, 'TRIGGER') AS can_trigger
         FROM pg_class c
         JOIN pg_namespace n ON n.oid = c.relnamespace
        WHERE n.nspname = ANY('{sample,audit,platform}'::text[])
          AND c.relkind IN ('r', 'p')
        ORDER BY schema_name, table_name`,
    );

    expect(rows.length).toBeGreaterThan(0);
    const writable = rows.filter(
      (r) =>
        r.can_insert ||
        r.can_update ||
        r.can_delete ||
        r.can_truncate ||
        r.can_references ||
        r.can_trigger,
    );
    expect(writable).toEqual([]);
  });

  it('has SELECT only on sample.item, audit.audit_entry and platform.tenant', async () => {
    const { rows } = await migrator.query<TablePrivilegeRow>(
      `SELECT n.nspname AS schema_name,
              c.relname AS table_name,
              has_table_privilege('reporting_reader', c.oid, 'SELECT') AS can_select,
              false AS can_insert,
              false AS can_update,
              false AS can_delete,
              false AS can_truncate,
              false AS can_references,
              false AS can_trigger
         FROM pg_class c
         JOIN pg_namespace n ON n.oid = c.relnamespace
        WHERE n.nspname = ANY('{sample,audit,platform}'::text[])
          AND c.relkind IN ('r', 'p')
        ORDER BY schema_name, table_name`,
    );

    const readable = rows
      .filter((r) => r.can_select)
      .map((r) => `${r.schema_name}.${r.table_name}`)
      .sort();
    expect(readable).toEqual(['audit.audit_entry', 'platform.tenant', 'sample.item']);
  });
});

describe('[K15] SECURITY DEFINER functions have safe owners and search_path', () => {
  it('is owned by a non-superuser, non-BYPASSRLS role with a pinned search_path', async () => {
    const { rows } = await migrator.query<FunctionRow>(
      `SELECT p.oid::regprocedure::text AS signature,
              n.nspname AS schema_name,
              p.proname,
              pg_get_userbyid(p.proowner) AS owner,
              p.prosecdef,
              p.proconfig,
              r.rolsuper,
              r.rolbypassrls,
              has_function_privilege('public', p.oid, 'EXECUTE') AS public_exec,
              false AS app_sample,
              false AS app_kernel,
              false AS app_relay,
              false AS app_audit_chainer,
              false AS reporting_reader
         FROM pg_proc p
         JOIN pg_namespace n ON n.oid = p.pronamespace
         JOIN pg_roles r ON r.oid = p.proowner
        WHERE n.nspname = ANY($1::text[])
          AND p.prosecdef
        ORDER BY signature`,
      [PROJECT_SCHEMAS],
    );

    expect(rows.length).toBeGreaterThan(0);
    for (const row of rows) {
      expect(row.prosecdef).toBe(true);
      expect({ fn: row.signature, superuser: row.rolsuper }).toEqual({
        fn: row.signature,
        superuser: false,
      });
      expect({ fn: row.signature, bypassrls: row.rolbypassrls }).toEqual({
        fn: row.signature,
        bypassrls: false,
      });

      const config = row.proconfig ?? [];
      const searchPath = config.find((entry) => entry.startsWith('search_path='));
      expect({ fn: row.signature, searchPath }).toEqual({
        fn: row.signature,
        searchPath: expect.stringMatching(/^search_path=/),
      });
      expect(searchPath!.toLowerCase()).not.toContain('$user');
    }
  });

  /**
   * 0009 hardening. PostgreSQL searches the temporary schema FIRST when it is
   * absent from search_path, so an unqualified relation or helper reference
   * inside a SECURITY DEFINER body resolves to a table the caller created.
   * Naming pg_temp explicitly at the END makes temp the last resort.
   */
  it('pins pg_temp last on every SECURITY DEFINER search_path', async () => {
    const { rows } = await migrator.query<FunctionRow>(
      `SELECT p.oid::regprocedure::text AS signature,
              n.nspname AS schema_name,
              p.proname,
              pg_get_userbyid(p.proowner) AS owner,
              p.prosecdef,
              p.proconfig,
              true AS rolsuper,
              true AS rolbypassrls,
              false AS public_exec,
              false AS app_sample,
              false AS app_kernel,
              false AS app_relay,
              false AS app_audit_chainer,
              false AS reporting_reader
         FROM pg_proc p
         JOIN pg_namespace n ON n.oid = p.pronamespace
        WHERE n.nspname = ANY($1::text[])
          AND p.prosecdef
        ORDER BY signature`,
      [PROJECT_SCHEMAS],
    );

    expect(rows.length).toBeGreaterThan(0);
    for (const row of rows) {
      const searchPath = (row.proconfig ?? []).find((e) => e.startsWith('search_path='));
      const entries = (searchPath ?? '')
        .slice('search_path='.length)
        .split(',')
        .map((part) => part.trim().replace(/^"|"$/g, ''))
        .filter((part) => part.length > 0);

      // pg_temp must be present and it must be the final entry.
      expect({ fn: row.signature, last: entries[entries.length - 1] }).toEqual({
        fn: row.signature,
        last: 'pg_temp',
      });
    }
  });
});

describe('[K15] no runtime role can create objects in schema public (0009)', () => {
  it('revokes CREATE on public from PUBLIC and every application role', async () => {
    const { rows: schema } = await migrator.query<{ public_create: boolean }>(
      `SELECT has_schema_privilege('public', 'public', 'CREATE') AS public_create`,
    );
    expect(schema[0]!.public_create).toBe(false);

    const { rows } = await migrator.query<{ role: string; can_create: boolean }>(
      `SELECT r.rolname AS role,
              has_schema_privilege(r.oid, 'public', 'CREATE') AS can_create
         FROM pg_roles r
        WHERE r.rolname = ANY($1::text[])
        ORDER BY r.rolname`,
      [APP_ROLES],
    );

    expect(rows.length).toBe(APP_ROLES.length);
    expect(rows.filter((r) => r.can_create).map((r) => r.role)).toEqual([]);
  });

  it('keeps USAGE on public so pgcrypto helpers still resolve', async () => {
    const { rows } = await migrator.query<{ usage_ok: boolean }>(
      `SELECT has_schema_privilege('app_sample', 'public', 'USAGE') AS usage_ok`,
    );
    expect(rows[0]!.usage_ok).toBe(true);
  });

  it('rejects an application role creating a table in public', async () => {
    // The privilege check above is a catalog claim; this is the real attempt.
    await expectDenied(appSample, `CREATE TABLE public.k15_should_fail (id int)`);
  });
});

describe('[K15] actual unauthorized calls fail with SQLSTATE 42501', () => {
  it('reporting_reader cannot execute sample.outbox_fetch', async () => {
    await expectDenied(reporting, `SELECT sample.outbox_fetch(1)`);
  });

  it('app_sample cannot execute messaging.relay_batch', async () => {
    await expectDenied(appSample, `SELECT messaging.relay_batch(0, '[]'::jsonb)`);
  });

  it('app_relay cannot execute sample.consumer_offset', async () => {
    await expectDenied(appRelay, `SELECT sample.consumer_offset('k15-none')`);
  });

  it('app_kernel cannot execute sample.outbox_fetch', async () => {
    await expectDenied(appKernel, `SELECT sample.outbox_fetch(1)`);
  });

  it('app_sample cannot execute audit.chain_pending', async () => {
    await expectDenied(appSample, `SELECT audit.chain_pending($1::uuid)`, [TENANT_A]);
  });
});
